<script lang="ts">
  import { configMenu } from '../../app/config-menu';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import RepoAvatar from '../../components/RepoAvatar.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { repoWorkspaceId, type RepoRef, type Task } from '../../domain/task';
  import { doneTasksMenu } from './done-tasks-menu';
  import TaskRow from './TaskRow.svelte';

  let {
    repo,
    list,
    forceOpen,
    dragOver,
    onDragStart,
    onDragEnd,
    onDrop,
  }: { repo: RepoRef; list: Task[]; forceOpen: boolean; dragOver: boolean; onDragStart: () => void; onDragEnd: () => void; onDrop: () => void } = $props();
  const { ports, tasks, config, commands, ui } = useApp();

  const open = $derived(!ui.collapsedRepos.includes(repo.name));
  const project = $derived({ project: repo.name });
  let icon = $state<string | null>(null);
  /** 設定 project.name（サイドバーに出す名前）。無ければフォルダから付けた名前 */
  let displayName = $state<string | null>(null);
  const label = $derived(displayName?.trim() || repo.name);
  let hovered = $state(false);
  /** 持ち上げているタスクの ID（同じプロジェクトの中でだけ並び替える） */
  let draggingTask = $state<string | null>(null);

  // 設定ファイルが変わったら（project.icon・project.name の指定が変わったかもしれないので）取り直す
  $effect(() => {
    void config.snapshot;
    void ports.repoIcon.icon(repo).then((url) => (icon = url));
    if (repo.root) void ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name }).then((s) => (displayName = s.config.project.name ?? null), () => {});
  });

  // プロジェクトそのものを開いているとき、タスク行と同じ選択中の見た目にする
  const active = $derived(tasks.activeId === repoWorkspaceId(repo));

  // ⋯ を押すたびに、設定 layout.menus.project_context から作る。when の文脈に、このプロジェクトの状態を足す
  // 先頭の「対応済み (件数)」は設定に依らず必ず出す（件数と右端の操作は設定のメニューの行では書けないため）
  const menu = (): MenuItem[] => [
    doneTasksMenu(
      tasks.list.filter((t) => t.repo.name === repo.name && tasks.isDone(t.id)),
      (task) => void commands.run('task.focus', { task }),
      // 一覧を取り直してから、メニューを作り直す（件数と行を戻した後のものにする）
      (task) => tasks.setDone(task, false).then(() => tasks.refresh()),
    ),
    'separator',
    ...configMenu(
      commands,
      config.snapshot?.config.layout.menus.project_context ?? [],
      { ...commands.currentContext(), projectTasksOpen: open, projectHasRoot: !!repo.root, projectIsGit: repo.git !== false, gitAvailable: tasks.gitAvailable },
      project,
    ),
  ];
  /**
   * 一覧の下に薄く出す対応済みのタスク: 開いているもの（ほかのタスクに移ったら消える）。
   * 検索中は一致したものすべて（対応済みだけが一致したプロジェクトが空にならないように）
   */
  const shownDone = $derived(
    forceOpen
      ? list.filter((t) => tasks.isDone(t.id))
      : tasks.list.filter((t) => t.id === tasks.activeId && t.repo.name === repo.name && tasks.isDone(t.id)),
  );
  const iconBtn = 'rounded p-0.5 text-muted hover:bg-raised hover:text-fg';
</script>

<div
  role="group"
  aria-label={repo.name}
  draggable="true"
  class="group mt-3 mb-1 flex items-center gap-1 rounded-md px-1 py-0.5 {active ? 'bg-raised' : hovered ? 'bg-raised/60' : ''}"
  ondragstart={(e) => {
    e.dataTransfer?.setData('text/plain', repo.name);
    onDragStart();
  }}
  ondragend={() => {
    hovered = false;
    onDragEnd();
  }}
  ondragover={(e) => {
    if (!dragOver) return;
    e.preventDefault(); // ドロップを受け付ける
    hovered = true;
  }}
  ondragleave={() => (hovered = false)}
  ondrop={(e) => {
    e.preventDefault();
    hovered = false;
    onDrop();
  }}
>
  <!-- プロジェクト名を押すと、ワークツリーを作らずにリポジトリのフォルダそのものを作業場所として開く -->
  <button
    class="flex min-w-0 items-center gap-2 py-0.5 text-left text-xs font-semibold {active ? 'text-fg' : 'text-muted hover:text-fg'}"
    aria-current={active ? 'page' : undefined}
    title="{repo.name} のフォルダを開く"
    onclick={() => commands.run('project.openWorkspace', project)}
  >
    <RepoAvatar src={icon} name={label} />
    <span class="truncate">{label}</span>
    <!-- git ではないプロジェクトにだけ出す（git のプロジェクトと、分からないときは何も出さない） -->
    {#if repo.git === false}
      <span class="shrink-0 rounded border border-line px-1 text-[9px] font-normal text-muted" title="Git で管理されていないため、ブランチとワークツリーを使用できません。⋯ から Git リポジトリを初期化できます。">Git なし</span>
    {/if}
  </button>
  <span class="min-w-0 flex-1"></span>
  <!-- 折りたたみはこの ⌄ だけで行う（右端の ⋯ のすぐ左） -->
  <button
    class="{iconBtn} shrink-0"
    aria-expanded={open}
    aria-label={open ? `${repo.name} のタスク一覧を折りたたむ` : `${repo.name} のタスク一覧を展開`}
    onclick={() => commands.run('project.toggleTasks', project)}
  >
    <span class="block transition-transform {open ? 'rotate-90' : ''}"><Icon name="chevron-right" size={14} /></span>
  </button>
  <Menu label="{repo.name} のメニュー" items={menu} class={iconBtn}>
    {#snippet button()}<Icon name="more" size={14} />{/snippet}
  </Menu>
  <button class={iconBtn} aria-label="{repo.name} の新しいタスク" title="新しいタスク…" onclick={() => commands.run('task.new', project)}>
    <Icon name="plus" size={14} />
  </button>
</div>
<!-- 検索中は、閉じているプロジェクトも一致したタスクを見せる -->
{#if open || forceOpen}
  {#each list.filter((t) => !tasks.isDone(t.id)) as task (task.id)}
    <TaskRow
      {task}
      drag={{
        over: draggingTask !== null && draggingTask !== task.id,
        onStart: () => (draggingTask = task.id),
        onEnd: () => (draggingTask = null),
        onDrop: () => draggingTask && commands.run('task.move', { task: draggingTask, to: task.id }),
      }}
    />
  {/each}
{/if}
{#each shownDone as task (task.id)}
  <div class="opacity-60"><TaskRow {task} /></div>
{/each}
