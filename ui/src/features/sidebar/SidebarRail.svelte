<script lang="ts">
  import AgentsButton from './AgentsButton.svelte';
  import InboxButton from './InboxButton.svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';

  /**
   * 左サイドバーを閉じたときに、窓の左端に残す縦の列（幅 40px。workspace/WindowCorner の左の空きはこの幅を引いた値）。
   * 上の 35px（タブの列の高さ）には信号機ボタン（14〜74px）が重なるので、何も置かず境界線も引かない（窓のドラッグ領域）。
   * その下にエージェントの一覧と受信箱、下端に設定。一覧はサイドバーを開かずに、列の右に出す。
   */
  const { commands } = useApp();
  const iconBtn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<nav class="a-glass flex w-10 shrink-0 flex-col bg-bg" aria-label="サイドバー（閉じている）">
  <div data-tauri-drag-region class="h-[35px] shrink-0"></div>
  <div data-tauri-drag-region class="flex flex-1 flex-col items-center gap-1 border-r border-line pt-2 pb-2">
    <AgentsButton at="left-12" />
    <InboxButton at="left-12" />
    <div data-tauri-drag-region class="flex-1 self-stretch"></div>
    <button class={iconBtn} aria-label="設定" title="設定（⌘,）" onclick={() => commands.run('settings.open')}>
      <Icon name="gear" />
    </button>
  </div>
</nav>
