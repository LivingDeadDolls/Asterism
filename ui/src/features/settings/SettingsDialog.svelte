<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import type { EditableLayer } from '../../domain/config/snapshot';
  import { categoryMatches } from './category-search';
  import KeybindingsEditor from './KeybindingsEditor.svelte';
  import LayerPicker from './LayerPicker.svelte';
  import RulesEditor from './RulesEditor.svelte';
  import { deref, type Schema } from './schema';
  import SchemaField from './SchemaField.svelte';
  import WarningList from './WarningList.svelte';

  /** 設定のポップアップ。後ろの画面はぼかして暗くする（::backdrop）。Esc か × で閉じる */
  let { onClose }: { onClose: () => void } = $props();
  const { config, tasks } = useApp();

  const ORDER = ['appearance', 'keybindings', 'layout', 'project', 'agents', 'approval', 'worktree', 'notifications', 'terminal', 'diff', 'hooks', 'timeline'];
  const { ui } = useApp();
  // 「ターミナルの設定...」のように、開く場所の指定があればそのカテゴリから始める
  let category = $state(ui.settingsCategory ?? 'approval');
  let layer = $state<EditableLayer>('global');
  let openedPath = $state<string | null>(null);
  let query = $state('');
  let dialog: HTMLDialogElement;

  const root = $derived(config.schema as Schema | null);
  const snap = $derived(config.snapshot);
  const task = $derived(tasks.active);
  const disabled = $derived(!config.writable);
  const shown = $derived(root ? ORDER.filter((c) => categoryMatches(root, c, query)) : ORDER);
  const catSchema = $derived(root ? deref(root.properties?.[category], root) : null);
  const labels = $derived({
    global: 'グローバル',
    repo: `リポジトリ（${task?.repo.name ?? '-'}）`,
    task: `タスク（${task?.slug ?? '-'}）`,
  });

  // 検索で今のカテゴリが一覧から消えたら、残った先頭を開く
  $effect(() => {
    if (shown.length && !shown.includes(category)) category = shown[0];
  });

  onMount(() => dialog.showModal());

  const commit = (rel: string[], v: unknown) => void config.set(layer, [category, ...rel], v);
  async function openFile() {
    openedPath = await config.open(layer);
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  aria-label="設定"
  class="m-auto h-[min(720px,88vh)] w-[min(1000px,92vw)] overflow-hidden rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex h-full">
    <nav class="flex w-56 shrink-0 flex-col border-r border-line bg-bg" aria-label="設定の項目">
      <div class="p-3">
        <input
          type="search"
          class="w-full rounded-md border border-line bg-panel px-2.5 py-1.5 text-xs outline-none focus:border-accent"
          placeholder="設定を検索"
          aria-label="設定を検索"
          bind:value={query}
        />
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto pb-2">
        {#each shown as c (c)}
          <button
            class="block w-full px-3 py-1.5 text-left text-xs {category === c ? 'bg-raised text-fg' : 'text-muted hover:text-fg'}"
            aria-current={category === c ? 'page' : undefined}
            onclick={() => (category = c)}
          >
            {c}
            <span class="block text-[10px] text-muted">{root ? deref(root.properties?.[c], root).description : ''}</span>
          </button>
        {:else}
          <div class="px-3 text-xs text-muted">一致する項目はありません</div>
        {/each}
      </div>
    </nav>
    <div class="flex min-w-0 flex-1 flex-col">
      <header class="flex items-center gap-2 border-b border-line px-4 py-2.5">
        <h2 class="font-mono text-sm">{category}</h2>
        <span class="text-xs text-muted">{catSchema?.description ?? ''}</span>
        <button class="ml-auto rounded p-1 text-lg leading-none text-muted hover:bg-raised hover:text-fg" aria-label="閉じる" onclick={() => dialog.close()}>×</button>
      </header>
      <div class="min-h-0 flex-1 overflow-y-auto p-4">
        <div class="mb-3 flex flex-wrap items-center gap-2">
          <span class="text-xs text-muted">書き込む階層</span>
          <LayerPicker bind:layer {labels} />
          <button class="rounded border border-line px-2 py-1 text-xs" onclick={openFile} {disabled}>ファイルを開く</button>
          {#if openedPath}<code class="truncate text-[11px] text-muted">{openedPath}</code>{/if}
        </div>
        {#if config.error}<div class="mb-2 text-xs text-err">{config.error}</div>{/if}
        {#if snap}
          <WarningList warnings={snap.warnings} />
          {#if root && catSchema}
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
  </div>
</dialog>
