<script lang="ts">
  import AgentsButton from './AgentsButton.svelte';
  import InboxButton from './InboxButton.svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';

  /**
   * 左サイドバーを閉じたときに、窓の左端に残す縦の列（幅 40px。workspace/WindowCorner の左の空きはこの幅を引いた値）。
   * 上の 35px（タブの列の高さ）は信号機ボタンが重なるので空け、さらに 8px 下げる（窓のドラッグ領域）。その下にエージェントの一覧と受信箱、下端に設定。
   * 一覧はサイドバーを開かずに、列の右に出す。
   */
  const { commands } = useApp();
  const iconBtn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<nav data-tauri-drag-region class="a-glass flex w-10 shrink-0 flex-col items-center gap-1 border-r border-line bg-bg pt-[43px] pb-2" aria-label="サイドバー（閉じている）">
  <AgentsButton at="left-12" />
  <InboxButton at="left-12" />
  <div data-tauri-drag-region class="flex-1 self-stretch"></div>
  <button class={iconBtn} aria-label="設定" title="設定（⌘,）" onclick={() => commands.run('settings.open')}>
    <Icon name="gear" />
  </button>
</nav>
