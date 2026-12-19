<script lang="ts">
  import { useApp } from '../../app/context';
  import type { RightView } from '../../app/stores/ui.svelte';
  import Icon, { type IconName } from '../../components/icons/Icon.svelte';
  import SideChat from '../chat/SideChat.svelte';
  import ExplorerView from '../explorer/ExplorerView.svelte';
  import ScmView from '../scm/ScmView.svelte';
  import SubagentsView from '../subagents/SubagentsView.svelte';
  import TaskInfoSection from '../taskinfo/TaskInfoSection.svelte';
  import PanelToggles from './PanelToggles.svelte';

  const { ui, tasks, commands } = useApp();

  const VIEWS: { id: RightView; label: string; icon: IconName }[] = [
    { id: 'explorer', label: 'エクスプローラー', icon: 'files' },
    { id: 'scm', label: 'ソース管理', icon: 'git' },
    { id: 'sidechat', label: 'サイドチャット', icon: 'chat' },
    { id: 'subagents', label: 'サブエージェント', icon: 'bot' },
  ];
  const current = $derived(VIEWS.find((v) => v.id === ui.rightView)!);
  const btn = 'rounded p-1 hover:bg-raised hover:text-fg';
</script>

<aside class="flex w-72 shrink-0 flex-col border-l border-line bg-bg" aria-label="右パネル">
  <!-- 一番上の行。窓のドラッグ領域。右端に開閉アイコン -->
  <div data-tauri-drag-region class="flex h-10 shrink-0 items-center gap-0.5 border-b border-line px-2">
    <div role="tablist" aria-label="右パネルの表示" class="flex gap-0.5">
      {#each VIEWS as v (v.id)}
        <button
          role="tab"
          aria-selected={ui.rightView === v.id}
          aria-label={v.label}
          title={v.label}
          class="{btn} {ui.rightView === v.id ? 'bg-raised text-fg' : 'text-muted'}"
          onclick={() => commands.run('rightPanel.show', { view: v.id })}
        >
          <Icon name={v.icon} />
        </button>
      {/each}
    </div>
    <PanelToggles />
  </div>
  <!-- エクスプローラーはファイル一覧だけを出す（見出しなし）。ほかの表示は見出しを出す -->
  {#if ui.rightView !== 'explorer'}<div class="px-3 pt-2 pb-1 text-[11px] font-semibold tracking-wide text-muted">{current.label}</div>{/if}
  <div role="tabpanel" class="min-h-0 flex-1 overflow-y-auto">
    {#if tasks.activeId}
      {#key tasks.activeId}
        {#if ui.rightView === 'explorer'}<ExplorerView taskId={tasks.activeId} />
        {:else if ui.rightView === 'scm'}<ScmView taskId={tasks.activeId} />
        {:else if ui.rightView === 'sidechat'}<SideChat taskId={tasks.activeId} />
        {:else}<SubagentsView taskId={tasks.activeId} />{/if}
      {/key}
    {/if}
  </div>
  {#if tasks.activeId}
    {#key tasks.activeId}<TaskInfoSection taskId={tasks.activeId} />{/key}
  {/if}
</aside>
