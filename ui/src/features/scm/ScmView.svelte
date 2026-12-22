<script lang="ts">
  import { untrack } from 'svelte';
  import { configContextOf } from '../../domain/task';
  import { useApp } from '../../app/context';
  import { defaultPrBody, PR_STATE_LABEL, type NewPullRequest } from '../../domain/pr';
  import PrDialog from './PrDialog.svelte';
  import { canCommit, ciSummary, messageExcludes, sideLabels, takeWarning, type ChangeKind, type CiCheck, type Conflict, type ScmStatus } from '../../domain/scm';
  import { shellQuote } from '../../domain/shell-quote';
  import Icon from '../../components/icons/Icon.svelte';

  let { taskId }: { taskId: string } = $props();
  const { ports, tasks, prs, sessions, ui, commands } = useApp();
  /** 途中の操作の表示名（規則 5: マージは日本語、rebase などは英語のまま） */
  const opName = (op: string) => (op === 'merge' ? 'マージ' : op);

  // エージェントのターンが終わったら読み直す（書き換えた分が変更に出るように）
  const finished = $derived(sessions.get(taskId)?.finished ?? null);
  let lastFinished = untrack(() => finished);
  $effect(() => {
    const f = finished;
    if (f === 'done' && lastFinished !== 'done') untrack(() => round++);
    lastFinished = f;
  });

  let status = $state<ScmStatus | null>(null);
  /** 読み直すたびに増やす */
  let round = $state(0);
  let message = $state('');
  /** 直前のコミットを直す（amend） */
  let amend = $state(false);
  let busy = $state<'commit' | 'push' | 'stage' | 'resolve' | 'message' | null>(null);
  /** 今のコミットの CI（push していなければ空） */
  let checks = $state<CiCheck[]>([]);
  const ci = $derived(ciSummary(checks));
  let error = $state<string | null>(null);
  /** 状態を読めなかった理由（読み直して読めたら消す。コミット・push の失敗の error とは分ける） */
  let loadError = $state<string | null>(null);
  let notice = $state<string | null>(null);
  /** PR を GitHub から読めなかった理由（gh が無い・GitHub のリモートが無いなど） */
  let prError = $state<string | null>(null);
  const pr = $derived(prs.get(taskId, tasks.byId(taskId)?.pr ?? null));
  // 作業場所が変わったときだけ読み直す（付帯情報（PR・メモ）を書くたびに一覧が取り直されても、GitHub に聞き直さない）
  const place = $derived.by(() => {
    const t = tasks.byId(taskId);
    return t ? JSON.stringify([t.repo.root, t.launch ?? null]) : null;
  });
  // 最新の状態を取れた読み直しの回。round++ した瞬間に今の回とずれ、取れるまで（失敗したらそのまま）コミットさせない
  // 関連付け直したら（CLI の worktree.attach でも）読み直す。読み直すまでは古い場所でコミットさせない
  const where = $derived(`${place}:${tasks.worktreeEpochs[taskId] ?? 0}`);
  const wanted = $derived(`${round}:${where}`);
  let loaded = $state<string | null>(null);
  /** 表示している状態を読んだ場所（関連付け直した先を読み終えるまでは、確認を開かない。開くと、読み終えたあとに新しい場所で効く） */
  let shown = $state<string | null>(null);
  $effect(() => {
    const key = wanted;
    const at = where;
    const task = untrack(() => tasks.byId(taskId));
    if (!task) return;
    let stale = false;
    ports.scm.status(task).then(
      (s) => {
        if (stale) return;
        status = s;
        // 読み直して直せなくなった（ターミナルで reset されて分岐元だけになった）ら、amend の選択を外す（チェックは無効になって外せない）
        if (!(s.amendable ?? s.commits.length > 0)) amend = false;
        loaded = key;
        shown = at;
        loadError = null;
      },
      (e) => !stale && (loadError = e instanceof Error ? e.message : String(e)),
    );
    // PR は GitHub に聞く（カードにも出すので、覚えておく）
    prError = null;
    ports.scm.pr(task).then(
      (p) => prs.set(taskId, p),
      (e) => (prError = e instanceof Error ? e.message : String(e)),
    );
    // CI は GitHub に聞く（読めなくても、ほかの表示は止めない）。実行中なら 30 秒ごとに読み直す
    let timer: ReturnType<typeof setTimeout> | undefined;
    const poll = () =>
      ports.scm.checks(task).then(
        (c) => {
          if (stale) return;
          checks = c;
          if (ciSummary(c) === 'pending') timer = setTimeout(poll, 30_000);
        },
        () => !stale && (checks = []),
      );
    void poll();
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  const tone: Record<ChangeKind, string> = { M: 'text-warn', A: 'text-ok', D: 'text-err', R: 'text-info', '?': 'text-muted' };
  const staged = $derived(status?.changes.filter((c) => c.staged) ?? []);
  const unstaged = $derived(status?.changes.filter((c) => !c.staged) ?? []);
  // ステージ済みがあればそれだけをコミットし、無ければ全部（まだ追加していないファイルも）
  const commitAll = $derived(staged.length === 0);
  const conflicts = $derived(status?.conflicts ?? []);
  const sides = $derived(sideLabels(status?.operation));
  const commitReady = $derived(canCommit({ status, fresh: loaded === wanted, busy: !!busy, amend, message }));

  /** コミット・push・PR の共通部分: 二度押しを防ぎ、失敗は理由をそのまま出し、終わったら読み直す */
  async function act(kind: 'commit' | 'push' | 'stage' | 'resolve', run: () => Promise<string>) {
    busy = kind;
    error = notice = null;
    try {
      notice = await run();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = null;
      round++;
      ui.scmChanged++;
    }
  }

  function commit() {
    const task = tasks.byId(taskId);
    if (!task || !commitReady) return;
    void act('commit', async () => {
      // 画面が見ていたステージ済みの印を渡し、ターミナルで変わっていたら core に断らせる（古い表示のまま全部コミットしない）
      const hash = await ports.scm.commit(task, message.trim(), { all: commitAll, amend, stagedId: status?.stagedId });
      message = '';
      const done = amend ? `直前のコミットを修正しました（${hash}）` : `${hash} をコミットしました`;
      amend = false;
      return done;
    });
  }

  /** ファイルをステージする・外す（files が空なら何もしない） */
  function stage(files: string[], on: boolean) {
    const task = tasks.byId(taskId);
    // 表示している状態を読んだ場所と違えば何もしない（捨てた読み込みの結果で、アダプターの照合は通ってしまうことがある）
    if (task && files.length && shown === where) void act('stage', async () => (await ports.scm.stage(task, files, on), ''));
  }

  function push() {
    const task = tasks.byId(taskId);
    if (task && shown === where) void act('push', async () => (await ports.scm.push(task, status?.branch), `${status?.branch ?? ''} を push しました`));
  }

  /** 消える操作（片方の版を選ぶ・中止する）の前の確かめ。実行を押すまで何もしない */
  let confirming = $state<{ text: string; label: string; run: () => void } | null>(null);

  /** 設定のコマンドでコミットのメッセージを作り、入力欄に入れる（コミットはしない）。書きかけがあれば、置き換える前に確かめる */
  function generateMessage() {
    const task = tasks.byId(taskId);
    if (!task || busy || shown !== where) return;
    const run = async () => {
      busy = 'message';
      error = notice = null;
      try {
        // 押した時点のそのタスクの設定を読む（承認ルールは config.approval.rules ではなく rules に階層つきで入る）
        const snap = await ports.config.snapshot(configContextOf(task));
        const command = snap.config.scm?.commit_message?.command ?? '';
        const exclude = messageExcludes(snap.rules.map((r) => r.rule));
        message = await ports.scm.commitMessage(task, { command, exclude });
      } catch (e) {
        error = e instanceof Error ? e.message : String(e);
      } finally {
        busy = null;
      }
    };
    if (!message.trim()) return void run();
    confirming = { text: '入力中のメッセージを、生成したメッセージで置き換えます', label: '置き換え', run: () => void run() };
  }

  /** 衝突したファイルを片方の版にする（確かめてから）か、今のファイルを解決済みにする */
  function resolve(c: Conflict, take: 'ours' | 'theirs' | 'mark') {
    const task = tasks.byId(taskId);
    if (!task || shown !== where) return;
    // 確認を出したときの操作の印（そのあとにターミナルで別の操作に替わっていたら core が断る）
    const id = status?.operationId ?? undefined;
    const run = () => void act('resolve', async () => (await ports.scm.resolve(task, c.path, take, id), `${c.path} を解決済みにしました`));
    if (take === 'mark') return run();
    confirming = { text: takeWarning(c, take, status?.operation), label: `${take === 'ours' ? sides.ours : sides.theirs}を使う`, run };
  }

  /** 途中の操作を続ける・中止する（中止は確かめてから）。続けた結果の次の衝突は、読み直した状態に出る */
  function finishOperation(abort: boolean) {
    const task = tasks.byId(taskId);
    const op = status?.operation;
    if (!task || !op || shown !== where) return;
    const id = status?.operationId ?? undefined;
    const run = () =>
      void act('resolve', async () => (await ports.scm.finishOperation(task, abort, id), abort ? `${opName(op)} を中止しました` : `${opName(op)} を続行しました`));
    if (!abort) return run();
    confirming = { text: `${opName(op)} を中止して、開始前の状態に戻します。競合の解決など、途中の作業は失われます`, label: '中止', run };
  }

  /** 衝突したファイルを git mergetool（利用者の git の設定のツール）で、タスクのターミナルで開く */
  const openMergeTool = (path: string) => void (shown === where && (ui.pendingTerminal = { taskId, command: `git mergetool -- ${shellQuote(path)}` }));

  /** PR を作る前の確認（GitHub に公開されるので、タイトルと本文を見せて直せるようにする） */
  let prDraft = $state<NewPullRequest | null>(null);

  // 作業場所が変わったら（CLI の worktree.attach でも）、前の場所で開いた確認（中止・片方の版を使う・PR の作成）を閉じる（押すと新しい場所に効くため）。
  // 読み直して途中の操作の印が変わった（ターミナルで中止して別の操作を始めた・競合が変わった）ときも閉じる
  const operation = $derived(status?.operationId ?? null);
  $effect(() => {
    void where;
    void operation;
    untrack(() => (confirming = prDraft = null));
  });

  /** 確認を開く。既定はタイトルがタスク名、本文が最初の指示と紐付いた Issue。先に push しておくこと */
  function openPr() {
    const task = tasks.byId(taskId);
    if (!task || shown !== where) return;
    prDraft = { title: task.title, body: defaultPrBody(task.launch?.prompt ?? '', (task.issues ?? []).map((i) => i.number)), draft: false };
  }

  async function createPr(pr: NewPullRequest) {
    const task = tasks.byId(taskId);
    if (!task) throw new Error(`タスク ${taskId} がありません`);
    // 確認に出したブランチが今のブランチと違えば core が断る（ターミナルで git switch したあと、別のブランチから作らない）
    const made = await ports.scm.createPr(task, pr, status?.branch);
    prs.set(taskId, made);
    notice = `PR #${made.number} を作成しました`;
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter' && e.metaKey && !e.isComposing) {
      e.preventDefault();
      commit();
    }
  }
</script>

{#snippet changes(title: string, list: ScmStatus['changes'], on: boolean)}
  <div class="mt-3 mb-1 flex items-center px-3 text-[11px] font-semibold text-muted">
    <span class="flex-1">{title} ({list.length})</span>
    {#if list.length}
      <button class="rounded px-1 font-normal hover:bg-raised hover:text-fg disabled:opacity-40" disabled={!!busy} onclick={() => stage(list.map((c) => c.path), on)}>
        {on ? 'すべてステージ' : 'すべてステージング解除'}
      </button>
    {/if}
  </div>
  {#each list as c (c.path)}
    <div class="group flex items-center gap-2 px-3 py-0.5 hover:bg-raised/60">
      <span class="min-w-0 flex-1 truncate">{c.path}</span>
      <button
        class="grid size-5 place-items-center rounded text-muted opacity-0 group-hover:opacity-100 hover:bg-panel hover:text-fg focus-visible:opacity-100 disabled:opacity-40"
        aria-label={on ? `${c.path} をステージ` : `${c.path} のステージングを解除`}
        title={on ? 'ステージ' : 'ステージング解除'}
        disabled={!!busy}
        onclick={() => stage([c.path], on)}
      >
        {#if on}<Icon name="plus" size={12} />{:else}<span class="text-sm leading-none">−</span>{/if}
      </button>
      <span class="w-3 font-mono {tone[c.kind]}">{c.kind}</span>
    </div>
  {:else}
    <div class="px-3 text-muted">なし</div>
  {/each}
{/snippet}

{#if status}
  <div class="text-xs">
    <div class="flex items-start gap-2 border-b border-line px-3 py-2">
      <div class="min-w-0 flex-1">
        <div class="flex items-center gap-1.5">
          <span class="truncate font-mono">⎇ {status.branch}</span>
          {#if ci}
            {@const first = checks.find((c) => c.state === ci) ?? checks[0]}
            <button
              class="shrink-0 rounded-full px-1.5 text-[10px] {ci === 'success' ? 'bg-ok/15 text-ok' : ci === 'failure' ? 'bg-err/15 text-err' : 'bg-info/15 text-info'}"
              title={checks.map((c) => `${c.name}: ${{ pending: '実行中', success: '成功', failure: '失敗', neutral: '結果なし' }[c.state]}`).join('\n')}
              onclick={() => first && void ports.desktop.openUrl(first.url)}
            >
              CI {ci === 'success' ? '成功' : ci === 'failure' ? '失敗' : '実行中'}
            </button>
          {/if}
        </div>
        <div class="mt-0.5 text-[11px] text-muted">{status.base ? `${status.base.slice(0, 12)} より ↑${status.ahead} ↓${status.behind}` : 'ベースなし'}</div>
      </div>
      <button class="rounded px-1.5 text-muted hover:bg-raised" onclick={() => round++}>更新</button>
    </div>
    <div class="border-b border-line px-3 py-2">
      <textarea
        bind:value={message}
        onkeydown={onKey}
        rows="2"
        placeholder="コミットメッセージ（⌘Enter でコミット）"
        aria-label="コミットメッセージ"
        disabled={busy === 'message'}
        class="w-full resize-none rounded border border-line bg-bg px-2 py-1 outline-none focus:border-accent disabled:opacity-60"
      ></textarea>
      <div class="flex justify-end">
        <button
          class="rounded px-1.5 text-[11px] text-muted hover:bg-raised hover:text-fg disabled:opacity-40"
          title="ステージ済みの変更（なければすべての変更）からメッセージを生成します。コミットはしません。"
          disabled={!!busy || !status.changes.length}
          onclick={generateMessage}
        >{busy === 'message' ? 'メッセージを生成中…' : '✦ メッセージを生成'}</button>
      </div>
      <label class="mt-0.5 flex items-center gap-1.5 text-[11px] text-muted" title="現在の変更を直前のコミットに追加します（amend）。メッセージが空なら直前のメッセージを使います。push 済みのコミットを修正すると、次の push には force が必要です。">
        <input type="checkbox" bind:checked={amend} disabled={!(status.amendable ?? status.commits.length > 0)} />直前のコミットを修正
      </label>
      <div class="mt-1 flex gap-1.5">
        <button class="flex-1 rounded bg-accent px-2 py-1 text-bg disabled:opacity-40" disabled={!commitReady} onclick={commit}>
          {busy === 'commit' ? 'コミット中…' : amend ? '直前のコミットを修正' : commitAll ? 'すべてコミット' : 'ステージ済みをコミット'}
        </button>
        <button class="rounded border border-line px-2 py-1 disabled:opacity-40" disabled={!!busy} onclick={push}>{busy === 'push' ? 'push 中…' : 'push'}</button>
      </div>
      {#if error}<div class="mt-1 whitespace-pre-wrap text-err">{error}</div>{/if}
      {#if loadError}<div class="mt-1 whitespace-pre-wrap text-err">更新できません: {loadError}</div>{/if}
      {#if notice}<div class="mt-1 text-ok">{notice}</div>{/if}
      {#if confirming}
        {@const c = confirming}
        <div class="mt-1.5 rounded border border-err/50 bg-err/10 px-2 py-1.5" role="alertdialog" aria-label="確認">
          <div class="whitespace-pre-wrap">{c.text}</div>
          <div class="mt-1 flex justify-end gap-1.5">
            <button class="rounded border border-line px-2 py-0.5" onclick={() => (confirming = null)}>キャンセル</button>
            <button class="rounded bg-err px-2 py-0.5 text-bg disabled:opacity-50" disabled={!!busy} onclick={() => ((confirming = null), c.run())}>{c.label}</button>
          </div>
        </div>
      {/if}
    </div>
    <div class="border-b border-line px-3 py-2">
      {#if pr}
        <div class="flex items-center gap-2">
          <span class="font-semibold">PR #{pr.number}</span>
          <span class="rounded-full bg-raised px-1.5 text-[10px]">{PR_STATE_LABEL[pr.state]}</span>
        </div>
        <div class="mt-0.5 truncate font-mono text-[11px] text-muted select-text" title={pr.url}>{pr.url}</div>
      {:else}
        <button class="w-full rounded border border-line px-2 py-1 disabled:opacity-40" disabled={!!busy || !!prError} onclick={openPr}>
          PR を作成…
        </button>
        {#if prError}<div class="mt-1 whitespace-pre-wrap text-[11px] text-muted">PR を読み込めません: {prError}</div>{/if}
      {/if}
    </div>
    {#if status.operation || conflicts.length}
      <div class="border-b border-line px-3 py-2">
        {#if status.operation}
          <div class="flex items-center gap-1.5">
            <span class="min-w-0 flex-1 font-semibold text-warn">{opName(status.operation)} の途中です</span>
            <button class="rounded border border-line px-2 py-0.5 disabled:opacity-40" disabled={!!busy || conflicts.length > 0} title={conflicts.length ? '先にすべての競合を解決してください' : ''} onclick={() => finishOperation(false)}>続行</button>
            <button class="rounded border border-line px-2 py-0.5 text-err disabled:opacity-40" disabled={!!busy} onclick={() => finishOperation(true)}>中止…</button>
          </div>
        {/if}
        {#if status.operation === 'rebase'}
          <div class="mt-0.5 text-[11px] text-muted">rebase では ours が取り込み先、theirs が自分のコミットです</div>
        {/if}
        {#if conflicts.length}
          <div class="mt-1.5 mb-1 text-[11px] font-semibold text-err">競合 ({conflicts.length})</div>
          {#each conflicts as c (c.path)}
            <div class="py-0.5">
              <div class="flex items-center gap-2">
                <button class="min-w-0 flex-1 truncate text-left hover:underline" title="{c.path} を開く" onclick={() => commands.run('file.open', { path: c.path })}>{c.path}</button>
                <span class="font-mono text-err">U</span>
              </div>
              <div class="mt-0.5 flex flex-wrap gap-1 text-[11px]">
                <button class="rounded border border-line px-1.5 disabled:opacity-40" disabled={!!busy} title={c.ours ? '' : 'この側ではファイルが削除されています（選択するとファイルを削除します）'} onclick={() => resolve(c, 'ours')}>{sides.ours}{c.ours ? '' : '（削除）'}を使う</button>
                <button class="rounded border border-line px-1.5 disabled:opacity-40" disabled={!!busy} title={c.theirs ? '' : 'この側ではファイルが削除されています（選択するとファイルを削除します）'} onclick={() => resolve(c, 'theirs')}>{sides.theirs}{c.theirs ? '' : '（削除）'}を使う</button>
                <button class="rounded border border-line px-1.5 disabled:opacity-40" disabled={!!busy} title="手動で修正した現在のファイルを解決済みにします（git add）。" onclick={() => resolve(c, 'mark')}>解決済みにする</button>
                <button class="rounded border border-line px-1.5" title="git mergetool（git の設定のマージツール）をターミナルで開く" onclick={() => openMergeTool(c.path)}>マージツール</button>
              </div>
            </div>
          {/each}
        {/if}
      </div>
    {/if}
    {@render changes('ステージ済み', staged, false)}
    {@render changes('変更', unstaged, true)}
    <div class="mt-3 mb-1 px-3 text-[11px] font-semibold text-muted">コミット履歴</div>
    {#each status.commits as c (c.hash)}
      <div class="flex gap-2 px-3 py-0.5"><span class="font-mono text-muted">{c.hash}</span><span class="truncate">{c.subject}</span></div>
    {:else}
      <div class="px-3 text-muted">なし</div>
    {/each}
  </div>
{:else if loadError}
  <div class="flex items-start gap-2 px-3 py-2 text-xs">
    <span class="min-w-0 flex-1 whitespace-pre-wrap text-err">{loadError}</span>
    <button class="rounded px-1.5 text-muted hover:bg-raised" onclick={() => round++}>更新</button>
  </div>
{/if}

{#if prDraft && status}
  <PrDialog branch={status.branch} initial={prDraft} onCreate={createPr} onClose={() => (prDraft = null)} />
{/if}
