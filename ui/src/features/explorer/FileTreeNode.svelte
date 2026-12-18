<script lang="ts">
  import { untrack } from 'svelte';
  import { configMenu } from '../../app/config-menu';
  import { whenContext } from '../../app/when-context';
  import ContextMenu from '../../components/ContextMenu.svelte';
  import type { MenuItem } from '../../components/Menu.svelte';
  import FileIcon from '../../components/icons/FileIcon.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import type { FileNode } from '../../domain/files';
  import { parentOf } from '../../domain/explorer-path';
  import { useApp } from '../../app/context';
  import FileTreeNode from './FileTreeNode.svelte';

  /** writable: 本物の作業ツリー（見本のタスク・ブラウザ版では false。右クリックのメニューで、変える操作を押せなくする） */
  let { node, depth, writable }: { node: FileNode; depth: number; writable: boolean } = $props();
  // 開き具合の初期値だけ depth で決め、あとは利用者の操作に任せる
  let open = $state(untrack(() => depth === 0)); // 一番上の階層のフォルダだけ初めから開いておく
  const isDir = $derived(!!node.children);
  const app = useApp();
  const { commands, config } = app;

  // 右クリックで開くたびに、設定 layout.menus.explorer_context から作る（引数 path・dir と when の文脈は、この行）
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  const openMenu = (e: MouseEvent) => {
    e.preventDefault();
    const entries = config.snapshot?.config.layout.menus.explorer_context ?? [];
    const ctx = { ...whenContext(app), explorerFolder: isDir, explorerWritable: writable };
    const fill = { path: node.path, dir: isDir ? node.path : parentOf(node.path) };
    menu = { x: e.clientX, y: e.clientY, items: configMenu(commands, entries, ctx, fill) };
  };
</script>

<button
  role="treeitem"
  aria-expanded={isDir ? open : undefined}
  aria-selected="false"
  class="flex w-full items-center gap-1.5 py-0.5 pr-2 text-left text-muted hover:bg-raised hover:text-fg"
  style:padding-left={`${6 + depth * 12}px`}
  onclick={() => (isDir ? (open = !open) : commands.run('file.open', { path: node.path }))}
  oncontextmenu={openMenu}
>
  <!-- フォルダの開閉の印。ファイルは同じ幅を空けて、アイコンの位置をそろえる -->
  <span class="inline-grid w-3 place-items-center transition-transform {isDir && open ? 'rotate-90' : ''}" aria-hidden="true">
    {#if isDir}<Icon name="chevron-right" size={11} />{/if}
  </span>
  <FileIcon name={node.name} folder={isDir} {open} size={15} />
  <span class="truncate {isDir ? 'text-fg' : ''}">{node.name}</span>
</button>
{#if menu}<ContextMenu items={menu.items} at={menu} onClose={() => (menu = null)} />{/if}
{#if isDir && open}
  {#each node.children ?? [] as child (child.path)}
    <FileTreeNode node={child} depth={depth + 1} {writable} />
  {/each}
{/if}
