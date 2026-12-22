<script lang="ts">
  import { configMenu } from '../../app/config-menu';
  import { useApp } from '../../app/context';
  import ContextMenu from '../../components/ContextMenu.svelte';
  import type { MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import type { PanelKind } from '../../domain/config/types.gen';
  import { PANEL_TITLES } from '../../domain/panel';
  import { providerOfCommand } from '../../domain/terminal-provider';
  import { PANEL_ICONS } from './panel-icons';

  /** title は開いたときに付けた名前（Terminal なら zsh・claude など）。Terminal 以外は種類の名前（保存した古いレイアウトの名前は使わない） */
  /** onTitle はタブの名前が変わったときに呼んでもらう登録（ターミナルは前面のコマンドに合わせて名前を変える）。戻り値で外す */
  let {
    kind,
    taskId,
    launcher,
    title,
    panelId,
    groupId,
    onTitle,
  }: {
    kind: PanelKind;
    taskId: string;
    /** 起動項目から開いたターミナル: その id（タブにはそのロゴと名前を出し続ける） */
    launcher?: string;
    title?: string;
    panelId: string;
    groupId: () => string;
    onTitle?: (set: (t: string) => void) => () => void;
  } = $props();
  // svelte-ignore state_referenced_locally （開いたときの名前から始め、後は onTitle で追う）
  let current = $state(title);
  $effect(() => onTitle?.((t) => (current = t)));
  const { tasks, config, commands, ui } = useApp();
  const launched = $derived(launcher ? config.snapshot?.config.layout.menus.launchers.find((l) => l.id === launcher) : undefined);
  // 起動項目のタブも、タブ名（起動項目の名前。重なれば番号付き）を出す。名前が無い古い配置は起動項目の名前
  const name = $derived((kind === 'terminal' && current) || launched?.label || PANEL_TITLES[kind]);
  // × は今までどおり確認せずに閉じる（確認はタブ一覧・キー・パレットから閉じるとき）
  // 動いている途中のもの（シェルで何かが動いている・エージェントが応答中）は、閉じる前に確かめる（tab.close）
  const close = () => commands.run('tab.close', { panel: panelId });

  // 右クリックのメニュー。中身は設定 layout.menus.tab_context（引数 group・panel はこのタブで埋める）
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  const openMenu = (e: MouseEvent) => {
    e.preventDefault();
    const entries = config.snapshot?.config.layout.menus.tab_context ?? [];
    menu = { x: e.clientX, y: e.clientY, items: configMenu(commands, entries, commands.currentContext(), { group: groupId(), panel: panelId }) };
  };

  // Chat タブは、そのタスクのエージェントのプロバイダーのロゴを出す
  const provider = $derived.by(() => {
    const agent = tasks.byId(taskId)?.agent;
    return agent ? config.snapshot?.config.agents.profiles[agent]?.provider : undefined;
  });
  // ターミナルの中でエージェントの CLI（claude・codex など）が動いている間は、そのプロバイダーのロゴにする（終わったらターミナルのアイコン）
  // 起動項目から開いたものは、その項目のロゴ（無ければターミナルのアイコン）のまま
  const terminalProvider = $derived(
    launched
      ? (launched.icon ?? null)
      : kind === 'terminal'
        ? providerOfCommand(ui.terminalForeground.get(panelId), config.snapshot?.config.agents.profiles)
        : null,
  );
</script>

<!-- Chat タブは文字を出さず、プロバイダーのロゴと × だけにする（名前はツールチップと読み上げで出す） -->
<!-- svelte-ignore a11y_no_static_element_interactions （右クリックのメニュー。同じ操作はパレットとキーからもできる） -->
<div class="flex h-full items-center gap-1 pr-1 pl-2 text-[11px] whitespace-nowrap" title={name} oncontextmenu={openMenu}>
  {#if kind === 'chat'}
    <ProviderLogo {provider} size={13} />
    <span class="sr-only">{name}</span>
  {:else if terminalProvider}
    <ProviderLogo provider={terminalProvider} size={13} />
    <span>{name}</span>
  {:else}
    <Icon name={PANEL_ICONS[kind]} size={13} />
    <span>{name}</span>
  {/if}
  <!-- タブのドラッグや切り替えが反応しないよう、押下はここで止める -->
  <!-- <button> にしない: WebKit はタブ（role=tab）を AXPress で押すと中の native の button を探して click を送るので、タブを押すと閉じる -->
  <!-- Chat タブ（ロゴと × だけ）でも AXPress が当たりを調べるタブの中心が × に乗らないよう、× の左（余白・ロゴ・間）を右（×・余白）より広く保つ -->
  <span
    role="button"
    tabindex="0"
    class="grid size-4 place-items-center rounded text-muted opacity-60 hover:bg-raised hover:text-fg hover:opacity-100"
    aria-label="{name} を閉じる"
    onpointerdown={(e) => e.stopPropagation()}
    onclick={(e) => {
      e.stopPropagation();
      close();
    }}
    onkeydown={(e) => {
      if (e.key !== 'Enter' && e.key !== ' ') return;
      e.preventDefault();
      e.stopPropagation();
      close();
    }}
  >
    <svg viewBox="0 0 24 24" width="10" height="10" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
  </span>
</div>
{#if menu}<ContextMenu items={menu.items} at={menu} onClose={() => (menu = null)} />{/if}
