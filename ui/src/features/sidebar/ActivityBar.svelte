<script lang="ts">
  import AgentsButton from './AgentsButton.svelte';
  import InboxButton from './InboxButton.svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';

  /**
   * アクティビティバー（幅 40px）。サイドバーの開閉にかかわらず出し、サイドバーはこの右に開く
   * （workspace/TrafficLightSpacer と、サイドバーの上の行の左の空きは、この幅を引いた値）。
   * 上の 35px（タブ列の高さ）には信号機ボタン（14〜74px）が重なるので、何も置かず境界線も引かない（窓のドラッグ領域）。
   * その下にエージェントの一覧と受信箱、下端に設定。無視した設定があるときは、設定に件数を出す。
   */
  const { commands, config } = useApp();
  const warnings = $derived(config.snapshot?.warnings.length ?? 0);
</script>

<nav class="a-glass flex w-10 shrink-0 flex-col bg-bg" aria-label="アクティビティバー">
  <div data-tauri-drag-region class="h-[35px] shrink-0"></div>
  <div data-tauri-drag-region class="flex flex-1 flex-col items-center gap-1 border-r border-line pt-2 pb-2">
    <AgentsButton />
    <InboxButton />
    <div data-tauri-drag-region class="flex-1 self-stretch"></div>
    <button
      class="relative rounded p-1 text-muted hover:bg-raised hover:text-fg"
      aria-label={warnings ? `設定（設定の誤り ${warnings} 件）` : '設定'}
      title={warnings ? `設定（⌘,）: 設定の誤り ${warnings} 件` : '設定（⌘,）'}
      onclick={() => commands.run('settings.open')}
    >
      <Icon name="gear" />
      {#if warnings}
        <span class="absolute -top-0.5 -right-0.5 grid h-3.5 min-w-3.5 place-items-center rounded-full bg-warn px-0.5 text-[9px] leading-none font-semibold text-bg">{warnings}</span>
      {/if}
    </button>
  </div>
</nav>
