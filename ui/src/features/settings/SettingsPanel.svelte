<script lang="ts">
  import { useApp } from '../../app/context';
  import type { EditableLayer } from '../../domain/config/snapshot';
  import type { PanelParams } from '../../domain/panel';
  import KeybindingsEditor from './KeybindingsEditor.svelte';
  import LayerPicker from './LayerPicker.svelte';
  import RulesEditor from './RulesEditor.svelte';
  import { deref, type Schema } from './schema';
  import SchemaField from './SchemaField.svelte';
  import WarningList from './WarningList.svelte';

  let { kind }: PanelParams = $props();
  const { config, tasks } = useApp();

  const ORDER = ['appearance', 'keybindings', 'layout', 'project', 'agents', 'approval', 'worktree', 'notifications', 'terminal', 'diff', 'hooks', 'timeline'];
  let category = $state('approval');
  let layer = $state<EditableLayer>('global');
  let openedPath = $state<string | null>(null);

  const root = $derived(config.schema as Schema | null);
  const snap = $derived(config.snapshot);
  const task = $derived(tasks.active);
  const disabled = $derived(!config.writable);
  const catSchema = $derived(root ? deref(root.properties?.[category], root) : null);
  const labels = $derived({
    global: 'グローバル',
    repo: `リポジトリ（${task?.repo.name ?? '-'}）`,
    task: `タスク（${task?.slug ?? '-'}）`,
  });

  const commit = (rel: string[], v: unknown) => void config.set(layer, [category, ...rel], v);
  async function openFile() {
    openedPath = await config.open(layer);
  }
</script>

<div data-panel={kind} class="flex h-full bg-panel">
  <nav class="w-40 shrink-0 overflow-y-auto border-r border-line py-2" aria-label="設定のカテゴリ">
    {#each ORDER as c (c)}
      <button class="block w-full px-3 py-1 text-left text-xs {category === c ? 'bg-raised text-fg' : 'text-muted hover:text-fg'}" onclick={() => (category = c)}>
        {c}
        <span class="block text-[10px] text-muted">{root ? deref(root.properties?.[c], root).description : ''}</span>
      </button>
    {/each}
  </nav>
  <div class="min-w-0 flex-1 overflow-y-auto p-4">
    <div class="mb-3 flex flex-wrap items-center gap-2">
      <span class="text-xs text-muted">書き込む階層</span>
      <LayerPicker bind:layer {labels} />
      <button class="rounded border border-line px-2 py-1 text-xs" onclick={openFile} {disabled}>ファイルを開く</button>
      {#if openedPath}<code class="truncate text-[11px] text-muted">{openedPath}</code>{/if}
    </div>
    {#if config.error}<div class="mb-2 text-xs text-err">{config.error}</div>{/if}
    {#if snap}
      <WarningList warnings={snap.warnings} />
      {#if root && catSchema && snap}
        {#if category === 'keybindings'}
          <KeybindingsEditor bindings={snap.config.keybindings.bindings} provenance={snap.provenance} {layer} {disabled}
            setBinding={(i, b) => void config.set(layer, ['keybindings', 'bindings', String(i)], b)} />
        {:else}
          {#each Object.entries(catSchema.properties ?? {}) as [key, sub] (key)}
            {#if !(category === 'approval' && key === 'rules')}
              <SchemaField label={key} schema={sub} {root} path={`${category}.${key}`}
                value={(snap.config as unknown as Record<string, Record<string, unknown>>)[category][key]}
                provenance={snap.provenance} {layer} {disabled} commit={(rel, v) => commit([key, ...rel], v)} />
            {/if}
          {/each}
          {#if category === 'approval'}
            <RulesEditor rules={snap.rules} {layer} {disabled}
              setRule={(i, rule) => void config.set(layer, ['approval', 'rules', String(i)], rule)} />
          {/if}
        {/if}
      {/if}
    {/if}
  </div>
</div>
