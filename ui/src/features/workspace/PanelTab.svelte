<script lang="ts">
  import { useApp } from '../../app/context';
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
    title,
    panelId,
    onTitle,
  }: { kind: PanelKind; taskId: string; title?: string; panelId: string; onTitle?: (set: (t: string) => void) => () => void } = $props();
  // svelte-ignore state_referenced_locally （開いたときの名前から始め、後は onTitle で追う）
  let current = $state(title);
  $effect(() => onTitle?.((t) => (current = t)));
  const name = $derived((kind === 'terminal' && current) || PANEL_TITLES[kind]);
  const { tasks, config, commands, ui } = useApp();
  // × は今までどおり確認せずに閉じる（確認はタブ一覧・キー・パレットから閉じるとき）
  // 動いている途中のもの（シェルで何かが動いている・エージェントが応答中）は、閉じる前に確かめる（tab.close）
  const close = () => commands.run('tab.close', { panel: panelId });

  // Chat タブは、そのタスクのエージェントのプロバイダーのロゴを出す
  const provider = $derived.by(() => {
    const agent = tasks.byId(taskId)?.agent;
    return agent ? config.snapshot?.config.agents.profiles[agent]?.provider : undefined;
  });
  // ターミナルの中でエージェントの CLI（claude・codex など）が動いている間は、そのプロバイダーのロゴにする（終わったらターミナルのアイコン）
  const terminalProvider = $derived(
    kind === 'terminal' ? providerOfCommand(ui.terminalForeground.get(panelId), config.snapshot?.config.agents.profiles) : null,
  );
</script>

<!-- Chat タブは文字を出さず、プロバイダーのロゴと × だけにする（名前はツールチップと読み上げで出す） -->
<div class="flex h-full items-center gap-1.5 pr-1 pl-2.5 text-xs whitespace-nowrap" title={name}>
  {#if kind === 'chat'}
    <ProviderLogo {provider} size={14} />
    <span class="sr-only">{name}</span>
  {:else if terminalProvider}
    <ProviderLogo provider={terminalProvider} size={14} />
    <span>{name}</span>
  {:else}
    <Icon name={PANEL_ICONS[kind]} size={14} />
    <span>{name}</span>
  {/if}
  <!-- タブのドラッグや切り替えが反応しないよう、押下はここで止める -->
  <button
    class="grid size-5 place-items-center rounded text-muted opacity-60 hover:bg-raised hover:text-fg hover:opacity-100"
    aria-label="{name} を閉じる"
    onpointerdown={(e) => e.stopPropagation()}
    onclick={(e) => {
      e.stopPropagation();
      close();
    }}
  >
    <svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
  </button>
</div>
