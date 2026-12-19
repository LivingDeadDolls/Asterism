<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import type { EditableLayer } from '../../domain/config/snapshot';
  import CategoryNav from './CategoryNav.svelte';
  import { UI_CATEGORIES } from './category-groups';
  import GithubSettings from './GithubSettings.svelte';
  import { provideInspector, SettingsInspector } from './inspector.svelte';
  import KeybindingsEditor from './KeybindingsEditor.svelte';
  import LayerPicker from './LayerPicker.svelte';
  import RulesEditor from './RulesEditor.svelte';
  import { deref, type Schema } from './schema';
  import SchemaField from './SchemaField.svelte';
  import SettingsHelp from './SettingsHelp.svelte';
  import TranslucencySettings from './TranslucencySettings.svelte';
  import WarningList from './WarningList.svelte';
  import { toTomlText } from '../../domain/toml-text';
  import { configContextOf } from '../../domain/task';
  import { fieldFilter, parseSettingsQuery, PROJECT_WORKTREE_KEYS } from './settings-query';
  import { scheduleLabel, scheduleProblem } from '../../domain/schedule-due';
  import { checkForUpdate } from '../../app/update-check';

  /**
   * 設定のポップアップ。左: 分類、中央: 設定項目、右: 選んでいる（マウスを乗せている）項目の説明。
   * 後ろの画面はぼかして暗くする（::backdrop）。Esc か × で閉じる
   */
  let { onClose }: { onClose: () => void } = $props();
  const app = useApp();
  const { config, tasks, ui, commands } = app;

  // 「ターミナルの設定...」のように、開く場所の指定があればその分類から始める
  let category = $state(ui.settingsCategory ?? 'approval');
  // プロジェクトの「⋯」から開いたときは、そのリポジトリの文脈で、書き込む階層もリポジトリにする。閉じたら開いているタスクの文脈に戻す
  const project = ui.settingsProject;
  let layer = $state<EditableLayer>(project ? 'repo' : 'global');
  onMount(() => {
    if (!project) return;
    return () => void config.useContext(configContextOf(tasks.active));
  });
  // 開いている間に開いているタスクが変わると、App が設定をそのタスクの文脈に読み直す。その後でプロジェクトの文脈に戻す（別のリポジトリに書かないように）
  const activeContext = $derived(JSON.stringify(configContextOf(tasks.active)));
  $effect(() => {
    void activeContext;
    if (project) queueMicrotask(() => void config.useContext({ repoRoot: project.root, repoName: project.name }));
  });
  let openedPath = $state<string | null>(null);
  let query = $state('');
  /** 「TOML でコピー」「既定に戻す」の結果の一言 */
  let notice = $state('');
  /** 「この階層で既定に戻す」は 2 回押して消す（1 回目で確認に変わる） */
  let resetArmed = $state(false);
  /** 消すと一緒に消える、配列で持つもの（階層ごとに連結するので、項目ごとの ↺ が無い） */
  const RESET_ALSO: Record<string, string> = {
    approval: '（この階層の承認ルールもすべて）',
    keybindings: '（この階層のキー割り当てもすべて）',
    project: '（ここに並べた worktree の項目も）',
  };
  let dialog: HTMLDialogElement;

  const inspector = new SettingsInspector();
  provideInspector(inspector);

  const root = $derived(config.schema as Schema | null);
  const snap = $derived(config.snapshot);
  const task = $derived(tasks.active);
  const disabled = $derived(!config.writable);
  const catSchema = $derived(root ? deref(root.properties?.[category], root) : null);
  const show = $derived(root && snap ? fieldFilter(root, category, parseSettingsQuery(query), snap.provenance) : () => true);
  const showWorktree = $derived(root && snap ? fieldFilter(root, 'worktree', parseSettingsQuery(query), snap.provenance) : () => true);
  const labels = $derived({
    global: `グローバル（設定プロファイル: ${config.profiles?.current ?? 'default'}）`,
    repo: `リポジトリ（${project?.name ?? task?.repo.name ?? '-'}）`,
    task: `タスク（${(!project && task?.slug) || '-'}）`,
  });

  // 分類を変えたら、前の分類の項目の説明は消す
  $effect(() => {
    void category;
    void layer;
    inspector.reset();
    resetArmed = false;
    notice = '';
  });

  onMount(() => dialog.showModal());

  const commit = (rel: string[], v: unknown) => void config.set(layer, [category, ...rel], v);
  async function openFile() {
    openedPath = await config.open(layer);
  }
  /** 今の分類の値（全階層を合わせた結果）を、設定ファイルに貼れる TOML でコピーする */
  async function copyCategory() {
    const value = (snap?.config as unknown as Record<string, unknown> | undefined)?.[category];
    await navigator.clipboard.writeText(toTomlText([category], value));
    notice = 'TOML をコピーしました';
  }
  /** 書き込む階層のファイルから、今の分類の表を消す（下の階層の値に戻る） */
  async function resetCategory() {
    if (!resetArmed) return void (resetArmed = true);
    resetArmed = false;
    const keys = [[category], ...(category === 'project' ? PROJECT_WORKTREE_KEYS.map((k) => ['worktree', k]) : [])];
    for (const key of keys) {
      await config.set(layer, key, null);
      // config.set は失敗を config.error に出して戻る（そのときは「消しました」と出さない）
      if (config.error) return;
    }
    notice = `${labels[layer]} の ${category} を消しました`;
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  aria-label="設定"
  class="m-auto h-[min(760px,90vh)] w-[min(1240px,94vw)] overflow-hidden rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="grid h-full grid-cols-[220px_minmax(0,1fr)_280px]">
    <div class="min-h-0 border-r border-line"><CategoryNav bind:category bind:query {root} provenance={snap?.provenance ?? {}} /></div>
    <div class="flex min-h-0 min-w-0 flex-col">
      <header class="flex items-center gap-2 border-b border-line px-4 py-2.5">
        <h2 class="font-mono text-sm">{category}</h2>
        <span class="text-xs text-muted">{UI_CATEGORIES[category] ?? catSchema?.description ?? ''}</span>
        <!-- 新しい版があれば、入れ替えるかを聞くダイアログが設定の上に出る -->
        <button class="ml-auto shrink-0 rounded border border-line px-2 py-1 text-xs" onclick={() => void checkForUpdate(app, true).then((m) => m && (notice = m))}>新しい版を確かめる</button>
      </header>
      <div class="min-h-0 flex-1 overflow-y-auto p-4">
        {#if category === 'github'}
          <GithubSettings close={() => dialog.close()} />
        {:else}
        <div class="mb-3 flex flex-wrap items-center gap-2">
          <span class="text-xs text-muted">書き込む階層</span>
          <LayerPicker bind:layer {labels} />
          <button class="rounded border border-line px-2 py-1 text-xs" onclick={openFile} {disabled}>ファイルを開く</button>
          {#if config.profiles && config.profiles.names.length > 1}
            <label class="flex items-center gap-1 text-xs text-muted" title="グローバル階層のファイルを切り替える（default は config.toml、ほかは profiles/<名前>.toml）。リポジトリに結び付けたものがあれば、そちらが使われる">
              設定プロファイル
              <select class="rounded border border-line bg-bg px-1 py-0.5 text-xs text-fg" value={config.profiles.active} {disabled}
                onchange={(e) => void config.useProfile(e.currentTarget.value)}>
                {#each config.profiles.names as n (n)}<option value={n}>{n}</option>{/each}
              </select>
              {#if config.profiles.repo}<span>（このリポジトリは {config.profiles.repo}）</span>{/if}
            </label>
          {/if}
          <button class="rounded border border-line px-2 py-1 text-xs" onclick={copyCategory} disabled={!snap}>TOML でコピー</button>
          <button class="rounded border px-2 py-1 text-xs {resetArmed ? 'border-err text-err' : 'border-line'}" onclick={resetCategory} {disabled}
            title="書き込む階層のファイルから、この分類の値をすべて消して下の階層に戻す">{resetArmed ? `もう一度押すと ${category}${RESET_ALSO[category] ?? ''} を消します` : 'この階層で既定に戻す'}</button>
          {#if openedPath}<code class="truncate text-[11px] text-muted">{openedPath}</code>{/if}
          {#if notice}<span class="text-[11px] text-muted" role="status">{notice}</span>{/if}
        </div>
        {#if config.error}<div class="mb-2 text-xs text-err">{config.error}</div>{/if}
        {#if snap}
          <WarningList warnings={snap.warnings} />
          {#if root && catSchema}
            {#if category === 'keybindings'}
              <KeybindingsEditor bindings={snap.config.keybindings.bindings} provenance={snap.provenance} warnings={snap.warnings} {layer} {disabled}
                setBinding={(i, b) => void config.set(layer, ['keybindings', 'bindings', String(i)], b)} />
            {:else}
              {#each Object.entries(catSchema.properties ?? {}) as [key, sub] (key)}
                {#if category === 'appearance' && key === 'translucency'}
                  {#if show(key)}
                    <TranslucencySettings schema={deref(sub, root)} value={snap.config.appearance.translucency} provenance={snap.provenance} {layer} {disabled}
                      commit={(rel, v) => commit([key, ...rel], v)} />
                  {/if}
                {:else if !(category === 'approval' && key === 'rules') && show(key)}
                  <SchemaField label={key} schema={sub} {root} path={`${category}.${key}`}
                    value={(snap.config as unknown as Record<string, Record<string, unknown>>)[category][key]}
                    provenance={snap.provenance} {layer} {disabled} commit={(rel, v) => commit([key, ...rel], v)} />
                {/if}
              {/each}
              {#if category === 'approval'}
                <RulesEditor rules={snap.rules} {layer} {disabled}
                  setRule={(i, rule) => void config.set(layer, ['approval', 'rules', String(i)], rule)} />
              {/if}
              {#if category === 'schedules' && snap.config.schedules.list.length}
                {@const ids = snap.config.schedules.list.map((s) => s.id)}
                <div class="mt-4 mb-1 text-[11px] font-semibold text-muted">今すぐ実行（新しいタスクを作り、エージェントに指示を送る）</div>
                <p class="mb-1 text-[11px] text-muted">時刻どおりに動くのは、グローバルの階層に書いた予定だけです（アプリを開いている間）。</p>
                {#each snap.config.schedules.list as s, i (i)}
                  {@const problem = scheduleProblem(s, tasks.repos.map((r) => r.name), ids)}
                  <div class="flex items-center gap-2 py-0.5 text-xs">
                    <span class="min-w-0 flex-1 truncate">{s.name || s.id || '（名前なし）'}<span class="ml-2 text-muted">{scheduleLabel(s)}{s.enabled === false ? '（止めている）' : ''}</span>
                      {#if problem}<span class="ml-2 text-warn">動きません: {problem}</span>{/if}</span>
                    <button class="rounded border border-line px-2 py-0.5 disabled:opacity-40" disabled={!!problem} onclick={() => commands.run('schedule.runNow', { id: s.id })}>今すぐ実行</button>
                  </div>
                {/each}
              {/if}
              <!-- プロジェクトの分類には、プロジェクトごとに決めることが多い worktree の項目も並べる（値の置き場所は worktree のまま） -->
              {#if category === 'project'}
                {@const wt = deref(root.properties?.worktree, root)}
                <div class="mt-4 mb-1 text-[11px] font-semibold text-muted">ワークツリーとブランチ（worktree）</div>
                {#each PROJECT_WORKTREE_KEYS.filter((k) => wt.properties?.[k] && showWorktree(k)) as key (key)}
                  <SchemaField label={key} schema={wt.properties![key]} {root} path={`worktree.${key}`}
                    value={(snap.config.worktree as unknown as Record<string, unknown>)[key]}
                    provenance={snap.provenance} {layer} {disabled} commit={(rel, v) => void config.set(layer, ['worktree', key, ...rel], v)} />
                {/each}
              {/if}
            {/if}
          {/if}
        {/if}
        {/if}
      </div>
    </div>
    <div class="relative min-h-0 border-l border-line bg-bg">
      <button class="absolute top-2 right-2 z-10 rounded p-1 text-lg leading-none text-muted hover:bg-raised hover:text-fg" aria-label="閉じる" onclick={() => dialog.close()}>×</button>
      <SettingsHelp {inspector} {category} categorySchema={catSchema} />
    </div>
  </div>
</dialog>
