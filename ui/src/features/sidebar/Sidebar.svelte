<script lang="ts">
  import AgentsButton from './AgentsButton.svelte';
  import InboxButton from './InboxButton.svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import { filterProjects } from '../../domain/project-filter';
  import RepoGroup from './RepoGroup.svelte';
  import SidebarResizer from './SidebarResizer.svelte';

  const { tasks, config, commands, ui, ports } = useApp();

  let query = $state('');
  const ordered = $derived(ui.sortRepos(tasks.repos.map((r) => [r.name, r] as [string, typeof r])).map(([, r]) => r));
  const groups = $derived(filterProjects(ordered, tasks.openTasks, query));
  const names = $derived(ordered.map((r) => r.name));
  const warnings = $derived(config.snapshot?.warnings.length ?? 0);
  const iconBtn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg disabled:opacity-40';

  let dragging = $state<string | null>(null);
</script>

<nav class="a-glass relative flex shrink-0 flex-col border-r border-line bg-bg" style:width="{ui.leftWidth}px" aria-label="タスク">
  <!-- 一番上の行。macOS の信号機ボタンがこの行の左に重なるので、その分だけ空ける。窓のドラッグ領域 -->
  <!--
    左 74px は信号機ボタン（右端が約 74px）。名前は信号機ボタンの右端と、右のアイコンの並びの左端（ボタンの余白 4px の内側）のちょうど真ん中に置く。
    行全体が窓のドラッグ領域。文字は選択できず、カーソルも通常の矢印にする
  -->
  <div data-tauri-drag-region class="flex h-[35px] shrink-0 cursor-default items-center pr-2 pl-[74px] select-none">
    <div data-tauri-drag-region class="flex min-w-0 flex-1 justify-center">
      <span data-tauri-drag-region class="translate-x-0.5 truncate text-xs font-semibold tracking-widest text-muted">ASTERISM</span>
    </div>
    <AgentsButton />
    <InboxButton />
    <button class={iconBtn} aria-label="サイドバーを閉じる" title="サイドバーを閉じる" onclick={() => commands.run('sidebar.toggle')}>
      <Icon name="sidebar-left" />
    </button>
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
  <!-- 下端は一覧をスクロールしても動かない。無視した設定があるときだけ、設定の上に知らせる -->
  <div class="flex shrink-0 flex-col gap-0.5 border-t border-line p-2 text-xs">
    {#if warnings}
      <button class="flex items-center gap-1.5 rounded px-2 py-1 text-warn hover:bg-raised" onclick={() => commands.run('settings.open')}>
        <Icon name="warning" size={14} />設定の誤り {warnings} 件
      </button>
    {/if}
    <button class="flex w-full items-center gap-1.5 rounded px-2 py-1 text-muted hover:bg-raised hover:text-fg" title="設定（⌘,）" onclick={() => commands.run('settings.open')}>
      <Icon name="gear" size={14} />設定
    </button>
  </div>
  <SidebarResizer />
</nav>
