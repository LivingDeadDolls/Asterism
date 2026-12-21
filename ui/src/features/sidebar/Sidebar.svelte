<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import { filterProjects } from '../../domain/project-filter';
  import RepoGroup from './RepoGroup.svelte';
  import SidebarResizer from './SidebarResizer.svelte';

  const { tasks, commands, ui, ports } = useApp();

  let query = $state('');
  const ordered = $derived(ui.sortRepos(tasks.repos.map((r) => [r.name, r] as [string, typeof r])).map(([, r]) => r));
  const groups = $derived(filterProjects(ordered, tasks.openTasks, query));
  const names = $derived(ordered.map((r) => r.name));
  const iconBtn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg disabled:opacity-40';

  let dragging = $state<string | null>(null);
</script>

<nav class="a-glass relative flex shrink-0 flex-col border-r border-line bg-bg" style:width="{ui.sidebarWidth}px" aria-label="タスク">
  <!--
    一番上の行は名前だけ。macOS の信号機ボタン（窓の左端から 14〜74px）が、アクティビティバー（幅 40px）からこの行の左 34px まではみ出すので、
    その分だけ空け、残りの幅のまん中に名前を置く。行全体が窓のドラッグ領域。文字は選択できず、カーソルも通常の矢印にする
  -->
  <div data-tauri-drag-region class="flex h-[35px] shrink-0 cursor-default items-center justify-center pr-2 pl-[34px] select-none">
    <span data-tauri-drag-region class="truncate text-xs font-semibold tracking-widest text-muted">ASTERISM</span>
  </div>
  <div class="flex items-center gap-1 px-2 pt-1 pb-2" class:hidden={!tasks.repos.length}>
    <input
      type="search"
      class="min-w-0 flex-1 rounded-md border border-line bg-panel px-2.5 py-1 text-xs outline-none focus:border-accent"
      placeholder="プロジェクト・タスクを検索"
      aria-label="プロジェクト・タスクを検索"
      bind:value={query}
    />
    <button
      class={iconBtn}
      aria-label="プロジェクトを追加"
      title={ports.folderPicker.available ? 'フォルダを選択してプロジェクトを追加' : 'ブラウザ版では使用できません'}
      disabled={!ports.folderPicker.available}
      onclick={() => commands.run('project.addFromFolder')}
    >
      <Icon name="folder-plus" />
    </button>
  </div>
  <div class="flex-1 overflow-y-auto px-2">
    {#each groups as g (g.repo.name)}
      <RepoGroup
        repo={g.repo}
        list={g.tasks}
        forceOpen={!!query.trim()}
        dragOver={dragging !== null && dragging !== g.repo.name}
        onDragStart={() => (dragging = g.repo.name)}
        onDragEnd={() => (dragging = null)}
        onDrop={() => dragging && ui.moveRepo(names, dragging, g.repo.name)}
      />
    {:else}
      {#if tasks.repos.length}
        <div class="px-2 py-3 text-xs text-muted">一致するプロジェクト・タスクはありません</div>
      {:else}
        <!-- プロジェクトが 1 つもないときは、追加のボタンだけを出す -->
        <button
          class="mt-1 flex w-full items-center justify-center gap-1.5 rounded-md border border-line px-2 py-2 text-xs hover:bg-raised disabled:opacity-40"
          disabled={!ports.folderPicker.available}
          title={ports.folderPicker.available ? 'フォルダを選択して追加' : 'ブラウザ版では使用できません'}
          onclick={() => commands.run('project.addFromFolder')}
        >
          <Icon name="folder-plus" size={14} />プロジェクトを追加
        </button>
      {/if}
    {/each}
  </div>
  <SidebarResizer />
</nav>
