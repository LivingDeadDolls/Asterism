<script lang="ts">
  import { useApp } from '../../app/context';
  import type { RightView } from '../../app/stores/ui.svelte';
  import Icon, { type IconName } from '../../components/icons/Icon.svelte';
  import SideChat from '../chat/SideChat.svelte';
  import ExplorerView from '../explorer/ExplorerView.svelte';
  import ScmView from '../scm/ScmView.svelte';
  import SessionsView from '../sessions/SessionsView.svelte';
  import SearchView from '../search/SearchView.svelte';
  import PortsView from '../ports/PortsView.svelte';
  import SubagentsView from '../subagents/SubagentsView.svelte';
  import TaskInfoSection from '../taskinfo/TaskInfoSection.svelte';
  import PanelToggles from './PanelToggles.svelte';

  const { ui, tasks, commands, config } = useApp();

  const VIEWS: Record<RightView, { label: string; icon: IconName }> = {
    explorer: { label: 'エクスプローラー', icon: 'files' },
    scm: { label: 'ソース管理', icon: 'git' },
    search: { label: '検索（ファイルの中身）', icon: 'search' },
    sessions: { label: 'セッション（エージェントの履歴）', icon: 'history' },
    ports: { label: 'ポート（ターミナルで起動したサーバー）', icon: 'plug' },
    sidechat: { label: 'サイドチャット', icon: 'chat' },
    subagents: { label: 'サブエージェント', icon: 'bot' },
  };
  // 出すビューと並びは設定 layout.right_panel.views。選んでいるビューを外したら先頭のビューを出す
  const views = $derived(
    [...new Set(config.snapshot?.config.layout.right_panel.views ?? (Object.keys(VIEWS) as RightView[]))].filter((id) => id in VIEWS).map((id) => ({ id, ...VIEWS[id] })),
  );
  const current = $derived(views.find((v) => v.id === ui.rightView) ?? views[0]);
  const btn = 'rounded p-1 hover:bg-raised hover:text-fg';
</script>

<aside class="a-glass flex w-72 shrink-0 flex-col border-l border-line bg-bg" aria-label="右パネル">
  <!-- 一番上の行。窓のドラッグ領域。右端に開閉アイコン -->
  <div data-tauri-drag-region class="flex h-[35px] shrink-0 items-center gap-0.5 border-b border-line px-2">
    <div role="tablist" aria-label="右パネルの表示" class="flex gap-0.5">
      {#each views as v (v.id)}
        <button
          role="tab"
          aria-selected={current?.id === v.id}
          aria-label={v.label}
          title={v.label}
          class="{btn} {current?.id === v.id ? 'bg-raised text-fg' : 'text-muted'}"
          onclick={() => commands.run('rightPanel.show', { view: v.id })}
        >
          <Icon name={v.icon} />
        </button>
      {/each}
    </div>
    <PanelToggles />
  </div>
  <!-- どの表示も見出しを出さず、中身だけを出す（何の表示かは上のアイコンで分かる） -->
  <div role="tabpanel" class="min-h-0 flex-1 overflow-y-auto">
    {#if tasks.activeId && current}
      {#key tasks.activeId}
        {#if current.id === 'explorer'}<ExplorerView taskId={tasks.activeId} />
        {:else if current.id === 'scm'}<ScmView taskId={tasks.activeId} />
        {:else if current.id === 'search'}<SearchView taskId={tasks.activeId} />
        {:else if current.id === 'sessions'}<SessionsView taskId={tasks.activeId} />
        {:else if current.id === 'ports'}<PortsView taskId={tasks.activeId} />
        {:else if current.id === 'sidechat'}<SideChat taskId={tasks.activeId} />
        {:else}<SubagentsView taskId={tasks.activeId} />{/if}
      {/key}
    {/if}
  </div>
  {#if tasks.activeId}
    {#key tasks.activeId}<TaskInfoSection taskId={tasks.activeId} />{/key}
  {/if}
</aside>
