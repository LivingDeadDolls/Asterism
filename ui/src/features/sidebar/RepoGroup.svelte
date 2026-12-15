<script lang="ts">
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import RepoAvatar from '../../components/RepoAvatar.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { repoWorkspaceId, type RepoRef, type Task } from '../../domain/task';
  import NewTaskDialog from './NewTaskDialog.svelte';
  import RemoveProjectDialog from './RemoveProjectDialog.svelte';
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
  const { ports, tasks, config, sessions } = useApp();

  let open = $state(true);
  let icon = $state<string | null>(null);
  let hovered = $state(false);
  let creating = $state(false);
  let removing = $state(false);

  // 設定ファイルが変わったら（project.icon の指定が変わったかもしれないので）取り直す
  $effect(() => {
    void config.snapshot;
    void ports.repoIcon.icon(repo).then((url) => (icon = url));
  });

  // プロジェクトそのものを開いているとき、タスク行と同じ選択中の見た目にする
  const active = $derived(tasks.activeId === repoWorkspaceId(repo));

  function openWorkspace() {
    const { workspace, created } = tasks.focusRepo(repo, config.snapshot?.config.agents.default ?? 'claude');
    if (created) sessions.startRepo(workspace);
  }

  function addTask() {
    open = true;
    creating = true;
  }
  const menu: MenuItem[] = $derived([
    { label: open ? 'タスク一覧を閉じる' : 'タスク一覧を開く', run: () => (open = !open) },
    { label: 'プロジェクトの設定ファイルを開く', run: () => void ports.config.open('repo', { repoRoot: repo.root, repoName: repo.name }), disabled: !repo.root },
    // git なしのプロジェクトでも、この PC に git があれば後から git init できる
    ...(repo.git === false && tasks.gitAvailable
      ? [{ label: 'git で管理を始める（git init）', icon: 'git', run: () => void tasks.initGit(repo) } satisfies MenuItem]
      : []),
    'separator',
    { label: '削除...', icon: 'trash', run: () => (removing = true) },
  ]);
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
    title="{repo.name} のフォルダそのもので作業する"
    onclick={openWorkspace}
  >
    <RepoAvatar src={icon} name={repo.name} />
    <span class="truncate">{repo.name}</span>
    <!-- git ではないプロジェクトにだけ出す（git のプロジェクトと、分からないときは何も出さない） -->
    {#if repo.git === false}
      <span class="shrink-0 rounded border border-line px-1 text-[9px] font-normal text-muted" title="git で管理されていません。ブランチとワークツリーは使えません（⋯ から git で管理を始められます）">git なし</span>
    {/if}
  </button>
  <!-- 折りたたみはこの ⌄ だけで行う -->
  <button
    class="shrink-0 rounded p-0.5 text-muted hover:bg-raised hover:text-fg"
    aria-expanded={open}
    aria-label={open ? `${repo.name} のタスク一覧を閉じる` : `${repo.name} のタスク一覧を開く`}
    onclick={() => (open = !open)}
  >
    <span class="block transition-transform {open ? 'rotate-90' : ''}"><Icon name="chevron-right" size={12} /></span>
  </button>
  <span class="min-w-0 flex-1"></span>
  {#if repo.git && repo.branch}
    <!-- 狭いときはプロジェクト名より先にブランチ名を縮める -->
    <span class="max-w-20 min-w-0 shrink-[4] truncate font-mono text-[10px] text-muted/70" title="今のブランチ: {repo.branch}">{repo.branch}</span>
  {/if}
  <Menu label="{repo.name} のメニュー" items={menu} class={iconBtn}>
    {#snippet button()}<Icon name="more" size={14} />{/snippet}
  </Menu>
  <button class={iconBtn} aria-label="{repo.name} にタスクを追加" title="タスクを追加" onclick={addTask}>
    <Icon name="plus" size={14} />
  </button>
</div>
<!-- 検索中は、閉じているプロジェクトも一致したタスクを見せる -->
{#if open || forceOpen}
  {#each list as task (task.id)}
    <TaskRow {task} index={tasks.list.indexOf(task) + 1} />
  {/each}
{/if}
{#if creating}<NewTaskDialog {repo} onClose={() => (creating = false)} />{/if}
{#if removing}<RemoveProjectDialog {repo} onClose={() => (removing = false)} />{/if}
