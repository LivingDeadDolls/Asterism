<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import { checkForUpdate } from '../../app/update-check';
  import Icon from '../../components/icons/Icon.svelte';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import type { ConfigContext, EditableLayer } from '../../domain/config/snapshot';
  import { scheduleLabel, scheduleProblem } from '../../domain/schedule-due';
  import { configContextOf, type RepoRef } from '../../domain/task';
  import { toTomlText } from '../../domain/toml-text';
  import { pageValue } from './page-value';
  import CategoryNav from './CategoryNav.svelte';
  import { UI_CATEGORIES } from './category-groups';
  import GithubSettings from './GithubSettings.svelte';
  import KeybindingsEditor from './KeybindingsEditor.svelte';
  import { overridingRepos, type RepoProvenance } from './provenance';
  import { provideRowContext } from './row-context';
  import RulesEditor from './RulesEditor.svelte';
  import { childSchema, deref, kindOf, titleOf, type Schema } from './schema';
  import SchemaPage from './SchemaPage.svelte';
  import { fieldFilter, parseSettingsQuery, projectWorktreeKeys, worktreeKeysOutsideProject, worktreeFilter } from './settings-query';
  import SettingsSection from './SettingsSection.svelte';
  import TranslucencySettings from './TranslucencySettings.svelte';
  import WarningList from './WarningList.svelte';

  /**
   * 設定のポップアップ。左: 分類、右: 上の帯（パンくず・編集する対象・⋯・既定に戻す・閉じる）と、真ん中に幅を決めて置いた設定項目。
   * 書き込むのは、いつもグローバルの階層。プロジェクトの「⋯」か右上の編集する対象でプロジェクトを選んだときは、そのリポジトリの階層に、
   * プロジェクトで変えられる項目だけを並べて書く（タスクの階層は画面から書かない）。
   * 後ろの画面はぼかして暗くする（::backdrop）。Esc か × で閉じる
   */
  let { onClose }: { onClose: () => void } = $props();
  const app = useApp();
  const { config, tasks, ui, commands, ports } = app;

  // 「ターミナルの設定...」のように、開く場所の指定があればその分類から始める
  // 「プロジェクト」の分類はプロジェクトの設定にだけある
  let category = $state(ui.settingsCategory === 'project' && !ui.settingsProject ? 'approval' : (ui.settingsCategory ?? 'approval'));
  /** 分類の中で進んだ下の画面（`agents.profiles.claude` なら ['profiles', 'claude']） */
  let sub = $state<string[]>([]);
  const project = $derived(ui.settingsProject);
  const layer = $derived<EditableLayer>(project ? 'repo' : 'global');

  // グローバルの画面はグローバルまで、プロジェクトの設定はそのリポジトリまでの階層で読む（開いているタスクのリポジトリ・タスクの値を見せない）。
  // 閉じたら開いているタスクの文脈に戻す
  const viewContext = $derived<ConfigContext>(project ? { repoRoot: project.root, repoName: project.name } : {});
  onMount(() => () => void config.useContext(configContextOf(tasks.active)));
  // 開いている間に開いているタスクが変わると、App が設定をそのタスクの文脈に読み直す。その後でこの画面の文脈に戻す（別のリポジトリに書かないように）
  const activeContext = $derived(JSON.stringify(configContextOf(tasks.active)));
  /** 読み終えたこの画面の文脈。読み終えるまでは前の文脈の値を出さない（タスクの値をグローバルとして見せたり、札を押した先の分類を前の来歴で付け替えたりしないように） */
  let loaded = $state<string | null>(null);
  $effect(() => {
    void activeContext;
    const ctx = viewContext;
    queueMicrotask(async () => {
      loaded = null;
      await config.useContext(ctx);
      loaded = JSON.stringify(ctx);
    });
  });
  // 無視されている値の警告は、サイドバーの件数と同じ文脈（開いているタスク）で読む。グローバルの画面は {} で読むので、
  // リポジトリ・タスク・エージェント別の上書きの警告が出ず、件数を押しても理由が見えなかった
  let appWarnings = $state<NonNullable<typeof config.snapshot>['warnings']>([]);
  $effect(() => {
    void config.snapshot;
    const ctx = configContextOf(tasks.active);
    let stale = false;
    void ports.config.snapshot(ctx).then(
      (s) => !stale && (appWarnings = s.warnings),
      () => {},
    );
    return () => void (stale = true);
  });
  /** 同じ警告を 1 つにする（画面で編集しているファイルの警告と、開いているタスクの文脈の警告を合わせるため） */
  const uniqueWarnings = <T,>(ws: T[]) => [...new Map(ws.map((w) => [JSON.stringify(w), w])).values()];
  const ready = $derived(loaded !== null && loaded === JSON.stringify(viewContext) && loaded === JSON.stringify(config.ctx));

  let query = $state('');
  /** 「TOML でコピー」「ファイルを開く」「既定に戻す」の結果の一言 */
  let notice = $state('');
  /** 「既定に戻す」は 2 回押して消す（1 回目で確認に変わる） */
  let resetArmed = $state(false);
  /** 消すと一緒に消える、配列で持つもの（階層ごとに連結するので、項目ごとの ↻ が無い） */
  const RESET_ALSO: Record<string, string> = {
    approval: '（承認ルールもすべて）',
    keybindings: '（キー割り当てもすべて）',
    project: '（ここに表示しているワークツリーの項目も）',
  };
  /** 汎用の欄の代わりに、この画面で別の部品を置く項目 */
  const SKIP: Record<string, string[]> = { appearance: ['translucency'], approval: ['rules'] };
  let dialog: HTMLDialogElement;

  const root = $derived(config.schema as Schema | null);
  const snap = $derived(config.snapshot);
  const disabled = $derived(!config.writable);
  const parsed = $derived(parseSettingsQuery(query));
  const show = $derived(root && snap ? fieldFilter(root, category, parsed, snap.provenance, !!project) : () => true);
  const showWorktree = $derived(root && snap ? worktreeFilter(root, parsed, snap.provenance) : () => false);
  const categoryName = $derived(UI_CATEGORIES[category] ?? (root ? titleOf(root.properties?.[category], root, category) : category));

  /** 今の画面の schema・値と、パンくずに出す下の画面の名前 */
  const node = $derived.by(() => {
    if (!root || !snap) return null;
    let raw: Schema | null = root.properties?.[category] ?? null;
    let value: unknown = (snap.config as unknown as Record<string, unknown>)[category];
    const titles: string[] = [];
    for (const seg of sub) {
      if (!raw) break;
      const next = childSchema(raw, root, seg);
      // オブジェクトの項目は名前、マップの要素はキーを出す
      titles.push(kindOf(raw, root) === 'object' ? titleOf(next ?? undefined, root, seg) : seg);
      raw = next;
      value = (value as Record<string, unknown> | undefined)?.[seg];
    }
    return raw ? { raw, value, titles } : null;
  });
  const pageTitle = $derived(node?.titles.at(-1) ?? categoryName);

  // 分類を変えたら、分類のいちばん上から
  $effect(() => {
    void category;
    sub = [];
  });
  // 下の画面の要素が消えたら（ほかの窓で消したなど）、分類のいちばん上へ戻る
  $effect(() => {
    if (ready && root && snap && !node && sub.length) sub = [];
  });
  $effect(() => {
    void category;
    void sub;
    void project;
    resetArmed = false;
    notice = '';
  });

  // グローバルの画面では、プロジェクトごとにリポジトリの階層で決めた項目を読み、行に「<プロジェクト> で上書き中」を出す。書き込みのたびに読み直す
  let repoProvenance = $state<RepoProvenance[]>([]);
  let loadSeq = 0;
  $effect(() => {
    void config.snapshot;
    const repos = project ? [] : tasks.repos.filter((r) => r.root);
    const mine = ++loadSeq;
    void Promise.all(
      repos.map((r) => ports.config.snapshot({ repoRoot: r.root, repoName: r.name }).then((s) => ({ repo: r, provenance: s.provenance }), () => null)),
    ).then((all) => {
      if (mine === loadSeq) repoProvenance = all.filter((x) => x !== null);
    });
  });

  function openProject(repo: RepoRef) {
    ui.settingsProject = repo;
  }
  function openGlobal() {
    ui.settingsProject = null;
  }
  // 画面（グローバル・プロジェクト）が変わったら、下の画面から分類の先頭に戻す（印の無い項目をリポジトリの階層に書かせない）。
  // 「プロジェクト」の分類はプロジェクトの設定にだけある。設定を開いたまま開き直す（cmd+, など）入口でも効くよう、ここでまとめて行う
  $effect(() => {
    const p = project;
    untrack(() => {
      sub = [];
      if (!p && category === 'project') category = 'approval';
    });
  });
  provideRowContext({
    get layer() {
      return layer;
    },
    overridesOf: (path) => (project ? [] : overridingRepos(repoProvenance, path)),
    openProject,
  });

  onMount(() => dialog.showModal());

  const commit = (rel: string[], v: unknown) => void config.set(layer, [category, ...rel], v);
  /** 今の画面の値（読んでいる階層までを合わせた結果）を、設定ファイルに貼れる TOML でコピーする */
  async function copyPage() {
    await navigator.clipboard.writeText(toTomlText([category, ...sub], pageValue([category, ...sub], node?.value, snap?.rules ?? [])));
    notice = 'TOML をコピーしました';
  }
  /** 書き込む階層のファイルから、今の画面の表を消す（下の階層の値に戻る） */
  async function resetPage() {
    if (!resetArmed) return void (resetArmed = true);
    resetArmed = false;
    const worktree = category === 'project' && !sub.length && root ? projectWorktreeKeys(root).map((k) => ['worktree', k]) : [];
    const shown = project && category === 'worktree' && !sub.length && root ? worktreeKeysOutsideProject(root).map((k) => ['worktree', k]) : null;
    for (const key of shown ?? [[category, ...sub], ...worktree]) {
      await config.set(layer, key, null);
      // config.set は失敗を config.error に出して戻る（そのときは「戻しました」と出さない）
      if (config.error) return;
    }
    notice = `「${pageTitle}」を戻しました`;
  }
  const menu = (): MenuItem[] => [
    { label: 'ファイルを開く', icon: 'folder', disabled, run: () => void config.open(layer).then((p) => (notice = p ?? '')) },
    { label: 'TOML でコピー', icon: 'files', disabled: !snap, run: () => void copyPage() },
    ...(config.profiles && config.profiles.names.length > 1 && !project
      ? [
          {
            label: `設定プロファイル（${config.profiles.current}）`,
            title: 'グローバル設定のファイルを切り替える（default は config.toml、ほかは profiles/<名前>.toml）',
            submenu: config.profiles.names.map((n) => ({ label: n, checked: n === config.profiles?.active, disabled, run: () => void config.useProfile(n) })),
          },
        ]
      : []),
    'separator',
    // 新しい版があれば、入れ替えるかを聞くダイアログが設定の上に出る
    { label: 'アップデートを確認…', icon: 'history', run: () => void checkForUpdate(app, true).then((m) => m && (notice = m)) },
  ];
  const crumb = 'rounded px-1 py-0.5 hover:bg-raised hover:text-fg';
  /** 編集する対象（グローバルか、どのプロジェクトか）。開くたびに今のプロジェクトの一覧で作る */
  const scopes = (): MenuItem[] => {
    const repos = tasks.repos.filter((r) => r.root);
    return [
      { label: 'グローバル', icon: 'computer', detail: 'すべてのプロジェクト', checked: !project, run: openGlobal },
      'separator',
      ...(repos.length ? repos.map((r) => ({ label: r.name, icon: 'folder' as const, checked: r.name === project?.name, run: () => openProject(r) })) : [{ label: 'プロジェクトがありません', disabled: true }]),
    ];
  };
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  aria-label="設定"
  class="m-auto h-[min(760px,90vh)] w-[min(1120px,94vw)] overflow-hidden rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="grid h-full grid-cols-[232px_minmax(0,1fr)]">
    <div class="min-h-0 border-r border-line">
      <CategoryNav bind:category bind:query {root} provenance={snap?.provenance ?? {}} {ready} project={!!project} />
    </div>
    <div class="flex min-h-0 min-w-0 flex-col">
      <header class="flex items-center gap-2 border-b border-line px-4 py-2">
        <nav class="flex min-w-0 flex-1 items-center gap-0.5 text-xs text-muted" aria-label="パンくずリスト">
          <button class={crumb} onclick={openGlobal}>設定</button>
          {#if project}
            <Icon name="chevron-right" size={12} /><button class="{crumb} truncate" onclick={() => (sub = [])}>{project.name}</button>
          {/if}
          <Icon name="chevron-right" size={12} />
          {#if sub.length}
            <button class={crumb} onclick={() => (sub = [])}>{categoryName}</button>
            {#each node?.titles ?? [] as t, i (i)}
              <Icon name="chevron-right" size={12} />
              {#if i === sub.length - 1}<span class="truncate px-1 text-fg" aria-current="page">{t}</span>
              {:else}<button class="{crumb} truncate" onclick={() => (sub = sub.slice(0, i + 1))}>{t}</button>{/if}
            {/each}
          {:else}
            <span class="px-1 text-fg" aria-current="page">{categoryName}</span>
          {/if}
        </nav>
        {#if notice}<span class="max-w-64 truncate text-[11px] text-muted" role="status" title={notice}>{notice}</span>{/if}
        <Menu label="編集する対象" items={scopes} placement="below-end" class="flex max-w-48 items-center gap-1 rounded-md border border-line px-2 py-1 text-xs hover:bg-raised">
          {#snippet button()}
            <Icon name={project ? 'folder' : 'computer'} size={13} /><span class="min-w-0 truncate">{project ? project.name : 'グローバル'}</span><Icon name="chevron-down" size={12} />
          {/snippet}
        </Menu>
        {#if category !== 'github'}
          <Menu label="その他の操作" items={menu} placement="below-end" class="grid size-7 place-items-center rounded-md text-muted hover:bg-raised hover:text-fg">
            {#snippet button()}<Icon name="more" size={16} />{/snippet}
          </Menu>
          <button
            class="flex items-center gap-1 rounded-md border px-2 py-1 text-xs disabled:opacity-40 {resetArmed ? 'border-err text-err' : 'border-line hover:bg-raised'}"
            onclick={resetPage}
            {disabled}
            title={project ? 'この画面のプロジェクトの設定を削除して、グローバルの値に戻します。' : 'この画面の設定を既定値に戻します。'}
            ><Icon name="reset" size={13} />{resetArmed ? `もう一度クリックで「${pageTitle}」${sub.length ? '' : (RESET_ALSO[category] ?? '')}を戻します` : '既定に戻す'}</button
          >
        {/if}
        <button class="grid size-7 place-items-center rounded-md text-muted hover:bg-raised hover:text-fg" aria-label="閉じる" onclick={() => dialog.close()}><Icon name="close" size={16} /></button>
      </header>
      <div class="min-h-0 flex-1 overflow-y-auto">
        <div class="mx-auto w-full max-w-[720px] px-8 pt-6 pb-10">
          <h1 class="mb-1 text-xl font-semibold">{pageTitle}</h1>
          {#if project && !sub.length}<p class="mb-5 text-xs text-muted">{project.name} にだけ適用する値です。プロジェクトのフォルダの .asterism.toml に保存します。ほかの項目はグローバルの設定で変更します。</p>
          {:else}<div class="mb-5"></div>{/if}
          {#if category === 'github'}
            <GithubSettings close={() => dialog.close()} />
          {:else}
            {#if config.error}<div class="mb-3 text-xs text-err">{config.error}</div>{/if}
            {#if snap && root && node && ready}
              <WarningList warnings={project ? snap.warnings : uniqueWarnings([...snap.warnings, ...appWarnings])} />
              {#if category === 'keybindings' && !sub.length}
                <KeybindingsEditor bindings={snap.config.keybindings.bindings} provenance={snap.provenance} warnings={snap.warnings} {layer} {disabled}
                  setBinding={(i, b) => void config.set(layer, ['keybindings', 'bindings', String(i)], b)} />
              {:else}
                <SchemaPage schema={node.raw} {root} path={[category, ...sub].join('.')} value={node.value} provenance={snap.provenance} {disabled}
                  commit={(rel, v) => commit([...sub, ...rel], v)} open={(rel) => (sub = [...sub, ...rel])}
                  show={sub.length ? undefined : show} skip={sub.length ? [] : (SKIP[category] ?? [])} basic={!sub.length && SKIP[category] ? '基本' : undefined} />
                {#if !sub.length}
                  {#if category === 'appearance' && show('translucency')}
                    <TranslucencySettings schema={deref(childSchema(node.raw, root, 'translucency') ?? undefined, root)} value={snap.config.appearance.translucency} provenance={snap.provenance} {layer} {disabled}
                      commit={(rel, v) => commit(['translucency', ...rel], v)} />
                  {/if}
                  {#if category === 'approval' && show('rules')}
                    <RulesEditor rules={snap.rules} {layer} {disabled} setRule={(i, rule) => void config.set(layer, ['approval', 'rules', String(i)], rule)} />
                  {/if}
                  {#if category === 'schedules' && snap.config.schedules.list.length}
                    {@const ids = snap.config.schedules.list.map((s) => s.id)}
                    <SettingsSection title="今すぐ実行">
                      <p class="px-4 py-2 text-xs text-muted">新しいタスクを作成して、エージェントに指示を送ります。決まった時刻に実行されるのは、グローバルの設定に書いた予定だけです（アプリの起動中のみ）。</p>
                      {#each snap.config.schedules.list as s, i (i)}
                        {@const problem = scheduleProblem(s, tasks.repos.map((r) => r.name), ids)}
                        <div class="flex items-center gap-2 px-4 py-2 text-xs">
                          <span class="min-w-0 flex-1 truncate">{s.name || s.id || '（名前なし）'}<span class="ml-2 text-muted">{scheduleLabel(s)}{s.enabled === false ? '（停止中）' : ''}</span>
                            {#if problem}<span class="ml-2 text-warn">実行できません: {problem}</span>{/if}</span>
                          <button class="rounded-md border border-line px-2 py-0.5 hover:bg-raised disabled:opacity-40" disabled={!!problem} onclick={() => commands.run('schedule.runNow', { id: s.id })}>今すぐ実行</button>
                        </div>
                      {/each}
                    </SettingsSection>
                  {/if}
                  <!-- プロジェクトの分類には、プロジェクトごとに決めることが多い worktree の項目も並べる（値の置き場所は worktree のまま） -->
                  {#if category === 'project'}
                    <SchemaPage schema={root.properties?.worktree ?? {}} {root} path="worktree" value={snap.config.worktree} provenance={snap.provenance} {disabled}
                      basic="ワークツリーとブランチ" show={showWorktree}
                      commit={(rel, v) => void config.set(layer, ['worktree', ...rel], v)} open={() => {}} />
                    <!-- open: 並べる worktree の項目に下の画面は無い（setup・teardown は見出しの枠で出る） -->
                  {/if}
                {/if}
              {/if}
            {/if}
          {/if}
        </div>
      </div>
    </div>
  </div>
</dialog>
