<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { useApp } from '../../app/context';
  import type { ConfigSnapshot } from '../../domain/config/snapshot';
  import { createTask, TaskNotStartedError } from '../../app/create-task';
  import SegmentedControl from '../../components/SegmentedControl.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import { issueMeta, issueSlug, type ImportedIssue } from '../../domain/issue-import';
  import { launchPrompt } from '../../domain/research';
  import { slugify } from '../../domain/slug';
  import { agentCommandLine, canStartReadOnly, terminalCommandOf } from '../../domain/agent-command-line';
  import { mcpServersFor, type McpServerSpec } from '../../domain/agent-launch';
  import type { ApprovalModeName } from '../../domain/agent-command-line';
  import { APPROVAL_MODE_LABELS, followSettingsMode } from '../../domain/approval';
  import { configContextOf, EFFORT_LABELS, EFFORTS, type Effort, type RepoRef, type Task, type TaskLaunch } from '../../domain/task';
  import { dateStamp } from '../../domain/template';
  import GithubIssueImport from './GithubIssueImport.svelte';
  import { IMPORT_SOURCES, type ImportSource } from './import-sources';
  import { initialAgent } from './initial-agent';
  import ModelPicker from './ModelPicker.svelte';
  import WorktreeFields from './WorktreeFields.svelte';

  /**
   * プロジェクトにタスクを作るポップアップ。後ろはぼかして暗くする。Esc か「キャンセル」で閉じる。
   * タスクの欄の右の取り込み（GitHub の Issue など）で、タスク・ブランチ名・ワークツリー名を埋める。Issue の URL と本文は欄には入れず、起動するときに渡す。
   * ブランチとワークツリーは「すぐ作る」か「あとで作る（調査から始める）」。あとで作るなら、リポジトリ本体でファイルを書き換えずに調査する。
   */
  let { repo, onClose }: { repo: RepoRef; onClose: () => void } = $props();
  const app = useApp();
  const { tasks, sessions, config, ports, ui, commands } = app;

  let dialog: HTMLDialogElement;
  /** 取り込んだ Issue（取り込んでいなければ null） */
  let issue = $state<ImportedIssue | null>(null);
  /** 取り込みの入力欄を出している取り込み元 */
  let importing = $state<ImportSource['id'] | null>(null);
  /** 取り込み元ごとの、使えない理由（null は使える。無いのは確かめている途中） */
  let unavailable = $state<Record<string, string | null>>({});
  /** このプロジェクトの Issue のリポジトリ（設定 project.issue_repo） */
  let issueRepo = $state<string | null>(null);
  /** Issue のリポジトリの設定を読めたか（undefined は読み込み中、null は読めた、文字は読めなかった理由） */
  let issueRepoError = $state<string | null | undefined>(undefined);
  let title = $state('');
  // svelte-ignore state_referenced_locally
  let agent = $state(config.snapshot?.config.agents.default ?? 'claude');
  let model = $state<string | null>(null);
  // svelte-ignore state_referenced_locally
  let effort = $state<Effort>(config.snapshot?.config.agents.default_effort ?? 'medium');
  // svelte-ignore state_referenced_locally
  let permission = $state<'normal' | 'full'>(config.snapshot?.config.approval.mode === 'full_access' ? 'full' : 'normal');
  let prompt = $state('');
  /** 「最初の指示」の見出しを押すと開閉する（閉じても入力は残す） */
  let promptOpen = $state(false);
  let promptBox = $state<HTMLTextAreaElement>();
  /** 開いたら入力欄にカーソルを入れる（autofocus は、あとから出した欄には効かない） */
  async function togglePrompt() {
    promptOpen = !promptOpen;
    if (!promptOpen) return;
    await tick();
    promptBox?.focus();
  }

  let branch = $state('');
  let worktreeName = $state('');
  let location = $state('');

  /** 作るプロジェクトの設定（開いているタスクが別のプロジェクトでも、そちらの設定を使わない）。読めるまでは作らせない */
  let repoConfig = $state<ConfigSnapshot['config'] | null>(null);
  const profiles = $derived(Object.entries(repoConfig?.agents.profiles ?? {}).filter(([, p]) => p.enabled));
  const profile = $derived(repoConfig?.agents.profiles[agent]);
  const slug = $derived(issue ? issueSlug(issue) : slugify(title) || 'task');
  const vars = $derived({ repo: repo.name, slug, agent, date: dateStamp(), issue: issue ? String(issue.number) : '' });
  // git ではないプロジェクトでは、ブランチとワークツリーを作れない（空のまま作る）
  const noGit = $derived(repo.git === false);
  // ブランチ名とワークツリー名が両方空なら、ブランチとワークツリーは作らずに調査から始める（片方だけは作れない）
  const deferred = $derived(!noGit && !branch.trim() && !worktreeName.trim());
  const half = $derived(!noGit && !branch.trim() !== !worktreeName.trim());
  // 起動できるエージェントを選んでいるときだけ作れる（止めたエージェントは一覧に出ないが、選んだままにはなり得る）
  /** ワークツリー名・ブランチ名で作成できない理由（WorktreeFields が決める） */
  let fieldsProblem = $state<string | null>(null);
  const ready = $derived(!!repoConfig && !!profile?.enabled && !!title.trim() && !half && (noGit || deferred || !!location.trim()) && (noGit || !fieldsProblem));
  /** 調査から始めるのに、ターミナルでは読み取りだけを守れないエージェント（Claude Code・Codex 以外）。チャットなら承認ルールで編集を止められる */
  const terminalUnsafe = $derived(deferred && !canStartReadOnly(terminalCommandOf(profile, agent)));
  /** 取り込んだ Issue が、このプロジェクトの Issue のリポジトリのものでないか */
  const otherRepo = $derived(!!issue && issue.repo !== issue.projectRepo);

  // エージェントを変えたら、前のエージェントのモデルは選び直す
  $effect(() => {
    void agent;
    model = null;
  });

  /** 「設定に従う」のときの、このプロジェクトとエージェントの承認の方法（エージェント別の上書きまで重ねる。起動と同じ読み方） */
  let settingsMode = $state<ApprovalModeName | null>(null);
  $effect(() => {
    let stale = false;
    settingsMode = null;
    void ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name, agent }).then(
      (s) => !stale && (settingsMode = s.config.approval.mode ?? 'supervised'),
      () => {},
    );
    return () => (stale = true);
  });

  onMount(() => {
    dialog.showModal();
    for (const src of IMPORT_SOURCES)
      void src.unavailable(ports).then(
        (reason) => (unavailable[src.id] = reason),
        (e) => (unavailable[src.id] = e instanceof Error ? e.message : String(e)),
      );
    void ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name }).then(
      (s) => {
        issueRepo = s.config.project.issue_repo ?? null;
        issueRepoError = null;
        // 初期値も、このプロジェクトの設定から決め直す
        // 止めてある既定のエージェントは選ばない（Enter の起動は欄を見ずに、選んでいるものをそのまま起動するため）
        agent = initialAgent(s.config.agents.profiles, s.config.agents.default) ?? agent;
        effort = s.config.agents.default_effort ?? effort;
        permission = s.config.approval.mode === 'full_access' ? 'full' : 'normal';
        repoConfig = s.config;
      },
      (e) => (issueRepoError = `Issue のリポジトリの設定を読み込めません: ${e instanceof Error ? e.message : String(e)}`),
    );
  });

  const importItems = (): MenuItem[] =>
    IMPORT_SOURCES.map((src) => {
      // Issue のリポジトリ（設定 project.issue_repo）が分かるまでは取り込ませない（分からないまま origin から取り込まないように）
      const reason =
        !(src.id in unavailable) ? '利用できるか確認しています…'
        : unavailable[src.id] ?? (issueRepoError === undefined ? '設定を読み込んでいます…' : issueRepoError);
      return { label: src.label, icon: src.icon, disabled: reason !== null, title: reason ?? undefined, run: () => (importing = src.id) };
    });

  /** 取り込んだ Issue で、タスク・ブランチ名・ワークツリー名を埋める（あとから手で直せる）。URL と本文は起動するときに渡す */
  function applyIssue(picked: ImportedIssue) {
    issue = picked;
    title = picked.title;
    importing = null;
  }

  function openExisting(task: Task) {
    dialog.close();
    void commands.run('task.focus', { task: task.id });
  }

  let launchError = $state<string | null>(null);
  /** 作っている途中（ワークツリーの作成と準備は時間がかかる）。二度押しで 2 つ作らないように */
  let busy = $state(false);
  /** 作ったか。作った後の手順（権限・起動）で失敗しても押し直させない（2 つ目を作らないように。続きはエラーの文のとおりタスクから） */
  let created = $state(false);

  async function launch(mode: 'chat' | 'terminal') {
    if (!ready || busy || created || (mode === 'terminal' && terminalUnsafe)) return;
    busy = true;
    try {
      await create(mode);
    } finally {
      busy = false;
    }
  }

  async function create(mode: 'chat' | 'terminal') {
    // 押した時点の選択で作る（ワークツリーの準備を待つあいだに選び直しても、保存と起動で食い違わないように）
    const [chosenAgent, chosenProfile, chosenPermission] = [agent, profile, permission];
    const noTree = noGit || deferred;
    const l: TaskLaunch = {
      branch: noTree ? '' : branch.trim(),
      worktreeName: noTree ? '' : worktreeName.trim(),
      location: noTree ? '' : location.trim(),
      model,
      effort,
      permission: chosenPermission,
      prompt: launchPrompt({ issue, prompt, deferred, title }),
      issue: issue?.number ?? null,
      mode,
      ...(deferred ? { deferred: true } : {}),
      // チャットは一覧に載ると自動で始まるので、権限を書き終えるまで止めておく
      ...(mode === 'chat' ? { preparing: true } : {}),
    };
    let task: Task;
    try {
      launchError = null;
      task = await createTask(app, repo, title.trim(), chosenAgent, l, slug, issue ? [issueMeta(issue)] : undefined);
      created = true;
    } catch (e) {
      // 作れなかったらダイアログを閉じずに理由を出す。作れたが起動できなかったときは、作り直させない
      created = e instanceof TaskNotStartedError;
      launchError = created ? (e as Error).message : `タスクを作成できませんでした。理由: ${e instanceof Error ? e.message : String(e)}`;
      return;
    }
    // 選んだ権限を、このタスクの設定（タスク階層）の承認モードにする: 「全許可」は full_access、
    // 「通常（確認あり）」なのに上の階層から全許可を引き継いでいるときは supervised に戻す（調査のあいだは、タスク作成が書いた編集の禁止のほうが先に効く）
    const ctx = configContextOf(task);
    let chosen: Awaited<ReturnType<typeof ports.config.snapshot>>['config']['approval']['mode'];
    let mcp: McpServerSpec[] = [];
    try {
      const cfg = (await ports.config.snapshot(ctx)).config;
      mcp = mcpServersFor(cfg, chosenAgent);
      const inherited = cfg.approval.mode ?? 'supervised';
      chosen = chosenPermission === 'full' ? 'full_access' : followSettingsMode(inherited);
      if (chosen !== inherited) {
        await ports.config.set('task', ctx, ['approval', 'mode'], chosen);
        // エージェント別の上書き（agents.profiles.<名前>.overrides）は全階層の後ろに重なるので、そこに全許可があると上で書いても負ける。
        // そのときはタスク階層の上書きにも書く（再開のときも同じ結果になるように）
        const effective = async () => (await ports.config.snapshot(ctx)).config.approval.mode ?? 'supervised';
        if ((await effective()) !== chosen) await ports.config.set('task', ctx, ['agents', 'profiles', chosenAgent, 'overrides', 'approval', 'mode'], chosen);
        const now = await effective();
        if (now !== chosen) throw new Error(`承認の方法が「${APPROVAL_MODE_LABELS[now]}」のままです`);
      }
    } catch (e) {
      // 選んだ権限にできないまま起動しない（上の階層の全許可で動いてしまうため）
      launchError = `タスクは作成しましたが、承認の方法を設定できなかったため起動していません。設定の「承認の方法」を確認してから起動してください。理由: ${e instanceof Error ? e.message : String(e)}`;
      return;
    }
    if (mode === 'chat') {
      const { preparing: _, ...ready } = l;
      try {
        await tasks.setLaunch(task.id, ready);
      } catch (e) {
        launchError = `タスクは作成しましたが、チャットを開始できませんでした。Chat タブの「開始」から開始してください。理由: ${e instanceof Error ? e.message : String(e)}`;
        return;
      }
      sessions.start({ ...task, launch: ready });
    }
    else {
      const command = terminalCommandOf(chosenProfile, chosenAgent);
      if (!command) {
        launchError = 'タスクは作成しましたが、エージェントのコマンドが空のため起動していません。設定のエージェントの「ターミナルの起動コマンド」を確認してください。';
        return;
      }
      ui.pendingTerminal = { taskId: task.id, command: agentCommandLine(command, l, chosen, mcp), agent: chosenAgent, replaceInitial: true };
    }
    dialog.close();
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter' && e.metaKey && !e.isComposing) {
      e.preventDefault();
      launch('chat');
    }
  }

  const input = 'rounded-md border border-line bg-bg px-3 py-1.5 text-xs outline-none focus:border-accent';
  const fieldLabel = 'text-[11px] text-muted';
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  onkeydown={onKey}
  aria-labelledby="new-task-title"
  class="m-auto max-h-[90vh] w-[min(620px,94vw)] rounded-xl outline-none border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <!-- Enter（入力欄で）は「ターミナルで起動」、⌘Enter は「チャットで起動」 -->
  <form
    class="flex flex-col gap-4 p-5"
    onsubmit={(e) => {
      e.preventDefault();
      launch('terminal');
    }}
  >
    <h2 id="new-task-title" class="text-sm font-semibold">{repo.name} の新しいタスク</h2>

    <div class="flex flex-col gap-1.5">
      <label for="new-task-input" class={fieldLabel}>タスク</label>
      <div class="flex gap-2">
        <!-- svelte-ignore a11y_autofocus -->
        <input id="new-task-input" class="{input} min-w-0 flex-1 text-sm" placeholder="例: ログイン後のリダイレクトを直す" bind:value={title} required autofocus />
        <!-- 取り込み元（今は GitHub だけ）。使えないものは押せず、理由を出す -->
        <Menu label="Issue をインポート" items={importItems} placement="below-end" class="flex items-center rounded-md border border-line px-2 text-muted hover:bg-raised hover:text-fg">
          {#snippet button()}<Icon name="import" size={15} />{/snippet}
        </Menu>
      </div>
      {#if issue}
        {@const i = issue}
        <!-- 取り込んだ Issue の札。プロジェクトの Issue のリポジトリのものでなければ黄色 -->
        <span
          class="flex w-fit items-center gap-1 rounded-full border px-2 py-0.5 text-[11px] {otherRepo ? 'border-warn/60 bg-warn/10 text-warn' : 'border-line text-muted'}"
          title={`${otherRepo ? 'このプロジェクトの Issue のリポジトリではありません\n' : ''}${i.repo}#${i.number} ${i.title}\n${i.url}`}
        >
          <Icon name="git" size={12} />#{i.number}
          <button type="button" class="rounded-full p-0.5 hover:bg-raised hover:text-fg" aria-label="インポートを取り消す" onclick={() => (issue = null)}><Icon name="close" size={10} /></button>
        </span>
      {/if}
    </div>

    {#if importing === 'github'}
      <GithubIssueImport {repo} {issueRepo} onImport={applyIssue} onOpenTask={openExisting} onCancel={() => (importing = null)} />
    {/if}

    {#if noGit}
      <p class="text-[11px] text-muted">このプロジェクトは Git で管理されていないため、ブランチとワークツリーを使用できません。{tasks.gitAvailable ? 'サイドバーのプロジェクトの ⋯ から Git リポジトリを初期化できます。' : ''}</p>
    {:else}
      <!-- 空欄ならリポジトリ本体で調査から始め、あとでタスクの ⋯ か右パネルの「情報」から作る -->
      <WorktreeFields {vars} optional worktreeConfig={repoConfig?.worktree} repoRoot={repo.root} bind:branch bind:worktreeName bind:location bind:problem={fieldsProblem} />
    {/if}

    <fieldset class="flex flex-col gap-1.5">
      <legend class="{fieldLabel} mb-1">エージェント</legend>
      <div class="flex flex-wrap gap-2">
        {#each profiles as [name, p] (name)}
          <label class="flex cursor-pointer items-center gap-1.5 rounded-md border px-2.5 py-1.5 text-xs {agent === name ? 'border-accent bg-raised' : 'border-line'}">
            <input type="radio" class="sr-only" name="agent" value={name} bind:group={agent} />
            <ProviderLogo provider={p.provider} size={14} />{p.label || name}
          </label>
        {/each}
      </div>
    </fieldset>

    <div class="flex flex-col gap-1">
      <span class={fieldLabel}>モデル</span>
      <ModelPicker bind:value={model} models={profile?.models ?? []} />
    </div>

    <div class="flex flex-wrap gap-x-6 gap-y-3">
      <div class="flex flex-col gap-1">
        <span class={fieldLabel}>エフォート</span>
        <SegmentedControl label="エフォート" bind:value={effort} options={EFFORTS.map((e) => ({ value: e, label: EFFORT_LABELS[e] }))} />
      </div>
      <div class="flex flex-col gap-1">
        <span class={fieldLabel}>承認</span>
        <SegmentedControl label="承認" bind:value={permission} options={[{ value: 'normal', label: '設定に従う' }, { value: 'full', label: 'すべて自動で許可する' }]} />
        {#if permission === 'normal' && settingsMode}
          <span class="text-[11px] text-muted">
            「{APPROVAL_MODE_LABELS[followSettingsMode(settingsMode)]}」で起動します。{#if settingsMode === 'full_access'}設定の「{APPROVAL_MODE_LABELS.full_access}」は使いません。{/if}
          </span>
        {/if}
      </div>
    </div>

    <div class="flex flex-col gap-1">
      <!-- 見出しを押すと開閉する。閉じても入力は残し、入力があれば「入力あり」と出す -->
      <button type="button" class="flex w-fit items-center gap-1 text-[11px] text-muted hover:text-fg" aria-expanded={promptOpen} aria-controls="new-task-prompt" onclick={togglePrompt}>
        <span class="transition-transform {promptOpen ? 'rotate-90' : ''}"><Icon name="chevron-right" size={12} /></span>最初の指示
        {#if !promptOpen && prompt.trim()}<span class="ml-1 rounded-full border border-line px-1.5 text-[10px]">入力あり</span>{/if}
      </button>
      {#if promptOpen}
        <textarea bind:this={promptBox} id="new-task-prompt" class="{input} resize-y" rows="3" aria-label="最初の指示" placeholder="エージェントへの最初の指示" bind:value={prompt}></textarea>
        {#if issue}<span class="text-[11px] text-muted">インポートした Issue の URL と本文は、起動時に追加します。</span>{/if}
      {/if}
    </div>

    {#if terminalUnsafe}<p class="text-xs text-warn">このエージェントは、ターミナルでは読み取り専用で起動できません。調査から始める場合は「チャットで起動」を使用してください（承認ルールで編集を禁止します）。</p>{/if}
    {#if launchError}<p class="text-xs text-err" role="alert">{launchError}</p>{/if}
    <div class="flex items-center justify-end gap-2">
      <button type="button" class="rounded-md border border-line px-3 py-1.5 text-xs" onclick={() => dialog.close()}>キャンセル</button>
      <button type="button" class="rounded-md border border-line px-3 py-1.5 text-xs hover:bg-raised disabled:opacity-50" disabled={!ready || busy || created} onclick={() => launch('chat')}>
        チャットで起動 <kbd class="ml-1 text-muted">⌘↩</kbd>
      </button>
      <button type="submit" class="rounded-md bg-accent px-3 py-1.5 text-xs font-semibold text-bg disabled:opacity-50" disabled={!ready || busy || created || terminalUnsafe}>
        ターミナルで起動 <kbd class="ml-1 opacity-70">↩</kbd>
      </button>
    </div>
  </form>
</dialog>
