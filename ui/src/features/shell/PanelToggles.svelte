<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';

  /** 左サイドバーと右パネルの開閉アイコン。窓の右上に 2 つ並べる */
  const { ui } = useApp();
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<div class="ml-auto flex items-center gap-0.5">
  <button class={btn} aria-label={ui.leftOpen ? 'サイドバーを閉じる' : 'サイドバーを開く'} title={ui.leftOpen ? 'サイドバーを閉じる' : 'サイドバーを開く'} aria-pressed={ui.leftOpen} onclick={() => (ui.leftOpen = !ui.leftOpen)}>
    <Icon name="sidebar-left" />
  </button>
  <button class={btn} aria-label={ui.rightOpen ? '右パネルを閉じる' : '右パネルを開く'} title={ui.rightOpen ? '右パネルを閉じる' : '右パネルを開く'} aria-pressed={ui.rightOpen} onclick={() => (ui.rightOpen = !ui.rightOpen)}>
    <Icon name="sidebar-right" />
  </button>
</div>
