<script lang="ts">
  import { configMenu } from '../../app/config-menu';
  import { useApp } from '../../app/context';
  import Menu from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';

  /**
   * 窓の右上のボタン。設定 layout.menus.toolbar のボタン（既定は無し）と、左サイドバー・右パネルの開閉アイコン。
   * サイドバーを閉じたときは、タブ列の左端にも開くアイコンを出す（workspace/WindowCorner）。
   * ツールバーの行は、行の when で出すか、コマンドの when で押せるかが決まる（メニューと同じ）
   */
  const { ui, commands, config } = useApp();
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg disabled:opacity-40';
  const tools = $derived(configMenu(commands, config.snapshot?.config.layout.menus.toolbar ?? [], commands.currentContext()));
</script>

<div class="ml-auto flex items-center gap-0.5">
  {#each tools as t, i (i)}
    {#if t === 'separator'}
      <span class="mx-0.5 h-4 border-l border-line"></span>
    {:else if t.submenu}
      <Menu label={t.label} items={t.submenu} class={btn} placement="below-end">
        {#snippet button()}{#if t.icon}<Icon name={t.icon} />{:else}<span class="px-0.5 text-xs">{t.label}</span>{/if}{/snippet}
      </Menu>
    {:else}
      <button class={btn} aria-label={t.label} title={t.label} disabled={t.disabled} onclick={t.run}>
        {#if t.icon}<Icon name={t.icon} />{:else}<span class="px-0.5 text-xs">{t.label}</span>{/if}
      </button>
    {/if}
  {/each}
  <!-- タスク専用の別ウィンドウにはサイドバーがない -->
  {#if !ui.taskWindow}
  <button class={btn} aria-label={ui.leftOpen ? 'サイドバーを閉じる' : 'サイドバーを開く'} title={ui.leftOpen ? 'サイドバーを閉じる' : 'サイドバーを開く'} aria-pressed={ui.leftOpen} onclick={() => commands.run('sidebar.toggle')}>
    <Icon name="sidebar-left" />
  </button>
  {/if}
  <button class={btn} aria-label={ui.rightOpen ? '右パネルを閉じる' : '右パネルを開く'} title={ui.rightOpen ? '右パネルを閉じる' : '右パネルを開く'} aria-pressed={ui.rightOpen} onclick={() => commands.run('rightPanel.toggle')}>
    <Icon name="sidebar-right" />
  </button>
</div>
