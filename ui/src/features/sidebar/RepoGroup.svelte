<script lang="ts">
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import RepoAvatar from '../../components/RepoAvatar.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import type { RepoRef, Task } from '../../domain/task';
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
  const { ports, tasks, config } = useApp();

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
  class="group mt-3 mb-1 flex items-center gap-1 rounded px-1 {hovered ? 'bg-raised/60' : ''}"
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
  <button class="flex min-w-0 flex-1 items-center gap-2 py-0.5 text-left text-xs font-semibold text-muted hover:text-fg" aria-expanded={open} onclick={() => (open = !open)}>
    <RepoAvatar src={icon} name={repo.name} />
    <span class="truncate">{repo.name}</span>
    <!-- git ではないプロジェクトにだけ出す（git のプロジェクトと、分からないときは何も出さない） -->
    {#if repo.git === false}
      <span class="shrink-0 rounded border border-line px-1 text-[9px] font-normal text-muted" title="git で管理されていません。ブランチとワークツリーは使えません（⋯ から git で管理を始められます）">git なし</span>
    {/if}
    <span class="text-muted transition-transform {open ? 'rotate-90' : ''}" aria-hidden="true"><Icon name="chevron-right" size={12} /></span>
  </button>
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
