<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import SegmentedControl from '../../components/SegmentedControl.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import type { Issue } from '../../domain/issue';
  import { slugify } from '../../domain/slug';
  import { agentCommandLine } from '../../domain/agent-command-line';
  import { configContextOf, EFFORTS, type Effort, type RepoRef, type Task, type TaskLaunch } from '../../domain/task';
  import { dateStamp, expandTemplate } from '../../domain/template';
  import { baseOf } from '../../domain/worktree-status';
  import IssuePicker from './IssuePicker.svelte';
  import ModelPicker from './ModelPicker.svelte';

  /**
   * プロジェクトにタスクを作るポップアップ。後ろはぼかして暗くする。Esc か「キャンセル」で閉じる。
   * ブランチ名・ワークツリー名・場所の初期値は設定の worktree.branch_template / name_template / root から作り、
   * 自分で書き換えた欄はそれ以降は自動で変えない。
   */
  let { repo, onClose }: { repo: RepoRef; onClose: () => void } = $props();
  const { tasks, sessions, config, ports, ui } = useApp();

  let dialog: HTMLDialogElement;
  let source = $state<'new' | 'issue'>('new');
  let issue = $state<Issue | null>(null);
  let title = $state('');
  // svelte-ignore state_referenced_locally
  let agent = $state(config.snapshot?.config.agents.default ?? 'claude');
  let model = $state<string | null>(null);
  let effort = $state<Effort | null>(null);
  // svelte-ignore state_referenced_locally
  let permission = $state<'normal' | 'full'>(config.snapshot?.config.approval.mode === 'full_access' ? 'full' : 'normal');
  let prompt = $state('');

  // 自分で書き換えた欄は、そのあと自動で変えない
  let edited = $state({ branch: false, worktree: false, location: false });
  let branchInput = $state('');
  let worktreeInput = $state('');
  let locationInput = $state('');

  const wt = $derived(config.snapshot?.config.worktree);
  const profiles = $derived(Object.entries(config.snapshot?.config.agents.profiles ?? {}).filter(([, p]) => p.enabled));
  const profile = $derived(config.snapshot?.config.agents.profiles[agent]);
  const slug = $derived(issue && source === 'issue' ? `issue-${issue.number}` : slugify(title) || 'task');
  const vars = $derived({ repo: repo.name, slug, agent, date: dateStamp(), issue: issue && source === 'issue' ? String(issue.number) : '' });
  const branch = $derived(edited.branch ? branchInput : expandTemplate(wt?.branch_template ?? 'asterism/{slug}', vars));
  const worktreeName = $derived(edited.worktree ? worktreeInput : expandTemplate(wt?.name_template ?? '{slug}', vars));
  const location = $derived(edited.location ? locationInput : expandTemplate(wt?.root ?? '~/.asterism/worktrees/{repo}', vars));
  // git ではないプロジェクトでは、ブランチとワークツリーを作れない（欄は入力できなくし、空のまま作る）
  const noGit = $derived(repo.git === false);
  const ready = $derived(!!title.trim() && (noGit || (!!location.trim() && !!branch.trim() && !!worktreeName.trim())));

  // エージェントを変えたら、前のエージェントのモデルは選び直す
  $effect(() => {
    void agent;
    model = null;
  });

  onMount(() => dialog.showModal());

  function pickIssue(picked: Issue) {
    issue = picked;
    title = picked.title;
  }

  async function browse() {
    const picked = await ports.folderPicker.pick(location);
    if (picked) {
      locationInput = picked;
      edited.location = true;
    }
  }

  let launchError = $state<string | null>(null);
  /** 作っている途中（ワークツリーの作成と準備は時間がかかる）。二度押しで 2 つ作らないように */
  let busy = $state(false);

  async function launch(mode: 'chat' | 'terminal') {
    if (!ready || busy) return;
    busy = true;
    try {
      await create(mode);
    } finally {
      busy = false;
    }
  }

  async function create(mode: 'chat' | 'terminal') {
    const l: TaskLaunch = {
      branch: noGit ? '' : branch.trim(),
      worktreeName: noGit ? '' : worktreeName.trim(),
      location: noGit ? '' : location.trim(),
      model,
      effort,
      permission,
      prompt,
      issue: source === 'issue' ? (issue?.number ?? null) : null,
      mode,
    };
    let task: Task;
    try {
      launchError = null;
      // git のプロジェクトなら、先にワークツリーとブランチを作る（作れなければタスクも作らない）。
      // 分岐元と準備は、作る先のリポジトリの設定（.asterism.toml を含む）から読む
      let base: string | null = null;
      if (!noGit) {
        const target = (await ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name })).config.worktree;
        const made = await ports.worktrees.create(repo, l, { base: target.base_ref, setup: target.setup });
        // shortcut: 準備の失敗はコンソールに出すだけ（ワークツリーは残る）。タスクの通知ができたらそこに出す
        if (made.setup.error) console.error(`ワークツリーの準備が失敗しました（${made.path}）: ${made.setup.error}`, made.setup.ran);
        base = baseOf(made.base);
      }
      task = await tasks.add(repo, title.trim(), agent, l, slug, source === 'issue' && issue ? [issue] : undefined);
      // 片付けに使うので、作ったワークツリーをタスクに結び付ける（失敗してもタスクは使える。画面からの片付けは場所を自分で知っている）
      if (!noGit) await ports.worktrees.attach(task, base).catch((e) => console.error(`ワークツリーをタスク ${task.id} に結び付けられません`, e));
    } catch (e) {
      // 作れなかったらダイアログを閉じずに理由を出す
      launchError = e instanceof Error ? e.message : String(e);
      return;
    }
    // 「全許可」はこのタスクの設定（タスク階層）に承認モードとして書く
    if (permission === 'full') void ports.config.set('task', configContextOf(task), ['approval', 'mode'], 'full_access');
    if (mode === 'chat') sessions.start(task);
    else {
      // エージェントの権限のモードは、そのタスクの文脈の承認モード（設定 approval.mode）に合わせる
      const mode = (await ports.config.snapshot(configContextOf(task))).config.approval.mode ?? 'supervised';
      ui.pendingTerminal = { taskId: task.id, command: agentCommandLine(profile?.terminal_command || agent, l, mode) };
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
  class="m-auto max-h-[90vh] w-[min(620px,94vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <!-- Enter（入力欄で）は「ターミナルで起動」、⌘Enter は「チャットで起動」 -->
  <form
    class="flex flex-col gap-4 p-5"
    onsubmit={(e) => {
      e.preventDefault();
      launch('terminal');
    }}
  >
    <div class="flex items-center gap-3">
      <h2 id="new-task-title" class="text-sm font-semibold">{repo.name} にタスクを作成</h2>
      <div class="ml-auto">
        <SegmentedControl label="作り方" bind:value={source} options={[{ value: 'new', label: '新規' }, { value: 'issue', label: 'GitHub の Issue から' }]} />
      </div>
    </div>

    {#if source === 'issue'}
      <IssuePicker {repo} selected={issue} onPick={pickIssue} />
    {/if}

    <label class="flex flex-col gap-1">
      <span class={fieldLabel}>タスク名</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="{input} text-sm" placeholder="例: ログイン後のリダイレクトを直す" bind:value={title} required autofocus />
    </label>

    <div class="flex flex-col gap-1">
      <div class="grid grid-cols-2 gap-3">
        <label class="flex flex-col gap-1">
          <span class={fieldLabel}>ブランチ名</span>
          <input class="{input} font-mono disabled:opacity-50" value={noGit ? '' : branch} placeholder={noGit ? '使えません' : ''} disabled={noGit} aria-describedby={noGit ? 'no-git-note' : undefined}
            oninput={(e) => { branchInput = e.currentTarget.value; edited.branch = true; }} />
        </label>
        <label class="flex flex-col gap-1">
          <span class={fieldLabel}>ワークツリー名</span>
          <input class="{input} font-mono disabled:opacity-50" value={noGit ? '' : worktreeName} placeholder={noGit ? '使えません' : ''} disabled={noGit} aria-describedby={noGit ? 'no-git-note' : undefined}
            oninput={(e) => { worktreeInput = e.currentTarget.value; edited.worktree = true; }} />
        </label>
      </div>
      {#if noGit}<p id="no-git-note" class="text-[11px] text-muted">このプロジェクトは git で管理されていないため、ブランチとワークツリーは使えません。{tasks.gitAvailable ? "サイドバーのプロジェクトの ⋯ から git で管理を始められます。" : ""}</p>{/if}
    </div>

    <!-- 場所はワークツリーを置くフォルダなので、ワークツリーを作らない git なしのプロジェクトでは出さない -->
    {#if !noGit}
    <label class="flex flex-col gap-1">
      <span class={fieldLabel}>場所</span>
      <div class="flex gap-2">
        <input class="{input} min-w-0 flex-1 font-mono" value={location} oninput={(e) => { locationInput = e.currentTarget.value; edited.location = true; }} />
        <button type="button" class="flex items-center gap-1.5 rounded-md border border-line px-3 text-xs hover:bg-raised disabled:opacity-50" onclick={browse} disabled={!ports.folderPicker.available} title={ports.folderPicker.available ? 'フォルダを選ぶ' : 'ブラウザ版では使えません'}>
          <Icon name="folder" size={14} />参照
        </button>
      </div>
      <span class="text-[11px] text-muted">ワークツリー: <code class="font-mono">{location}/{worktreeName}</code></span>
    </label>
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
        <SegmentedControl label="エフォート" bind:value={effort} options={[{ value: null, label: '既定' }, ...EFFORTS.map((e) => ({ value: e, label: e }))]} />
      </div>
      <div class="flex flex-col gap-1">
        <span class={fieldLabel}>権限</span>
        <SegmentedControl label="権限" bind:value={permission} options={[{ value: 'normal', label: '通常（確認あり）' }, { value: 'full', label: '全許可' }]} />
      </div>
    </div>

    <label class="flex flex-col gap-1">
      <span class={fieldLabel}>最初の指示（任意）</span>
      <textarea class="{input} resize-y" rows="3" placeholder="エージェントに最初に伝えること" bind:value={prompt}></textarea>
    </label>

    {#if launchError}<p class="text-xs text-err" role="alert">タスクを作れませんでした: {launchError}</p>{/if}
    <div class="flex items-center justify-end gap-2">
      <button type="button" class="rounded-md border border-line px-3 py-1.5 text-xs" onclick={() => dialog.close()}>キャンセル</button>
      <button type="button" class="rounded-md border border-line px-3 py-1.5 text-xs hover:bg-raised disabled:opacity-50" disabled={!ready || busy} onclick={() => launch('chat')}>
        チャットで起動 <kbd class="ml-1 text-muted">⌘↩</kbd>
      </button>
      <button type="submit" class="rounded-md bg-accent px-3 py-1.5 text-xs font-semibold text-bg disabled:opacity-50" disabled={!ready || busy}>
        ターミナルで起動 <kbd class="ml-1 opacity-70">↩</kbd>
      </button>
    </div>
  </form>
</dialog>
