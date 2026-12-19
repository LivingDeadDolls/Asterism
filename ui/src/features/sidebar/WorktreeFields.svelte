<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import { expandTemplate } from '../../domain/template';

  /**
   * ブランチ名・ワークツリー名・場所の欄（タスク作成と「ブランチとワークツリーを作る」で使う）。
   * 標準の名前は設定の worktree.branch_template / name_template / root を vars で埋めたもの。
   * - optional（タスク作成）: ブランチ名とワークツリー名は空から始め、標準の名前を薄いプレースホルダで出す（空の欄で Tab を押すと入る）。
   *   両方空なら、ブランチとワークツリーは作らずに調査から始める（場所の欄は使わない）
   * - そうでないとき（あとから作る）: 標準の名前を入れておき、自分で書き換えた欄はそれ以降は自動で変えない。reset を変えると初期値に戻す
   */
  let {
    vars,
    reset = 0,
    optional = false,
    branch = $bindable(''),
    worktreeName = $bindable(''),
    location = $bindable(''),
    worktreeConfig,
  }: {
    vars: Record<string, string>;
    reset?: number;
    optional?: boolean;
    branch?: string;
    worktreeName?: string;
    location?: string;
    /** 作る先のプロジェクトの worktree の設定（渡さなければ、開いているタスクの設定） */
    worktreeConfig?: { branch_template?: string; name_template?: string; root?: string } | null;
  } = $props();
  const { config, ports } = useApp();

  let edited = $state({ branch: false, worktree: false, location: false });

  const wt = $derived(worktreeConfig ?? config.snapshot?.config.worktree);
  const defaults = $derived({
    branch: expandTemplate(wt?.branch_template ?? 'asterism/{slug}', vars),
    worktree: expandTemplate(wt?.name_template ?? '{slug}', vars),
    location: expandTemplate(wt?.root ?? '~/.asterism/worktrees/{repo}', vars),
  });
  /** optional で両方空: ブランチとワークツリーは作らない */
  const none = $derived(optional && !branch.trim() && !worktreeName.trim());
  /** optional で片方だけ入っている: 作れない */
  const half = $derived(optional && !branch.trim() !== !worktreeName.trim());

  $effect(() => {
    void reset;
    edited.branch = false;
    edited.worktree = false;
  });
  $effect(() => {
    if (!optional && !edited.branch) branch = defaults.branch;
    if (!optional && !edited.worktree) worktreeName = defaults.worktree;
    if (!edited.location) location = defaults.location;
  });

  /** 空の欄で Tab を押したら、プレースホルダの標準の名前を入れる（欄にとどまる。もう一度 Tab で次へ） */
  function fillOnTab(e: KeyboardEvent, field: 'branch' | 'worktree') {
    if (!optional || e.key !== 'Tab' || e.shiftKey || e.isComposing || (e.currentTarget as HTMLInputElement).value) return;
    e.preventDefault();
    if (field === 'branch') branch = defaults.branch;
    else worktreeName = defaults.worktree;
  }

  async function browse() {
    const picked = await ports.folderPicker.pick('ワークツリーの場所', location);
    if (picked) {
      location = picked;
      edited.location = true;
    }
  }

  const input = 'rounded-md border border-line bg-bg px-3 py-1.5 text-xs outline-none placeholder:text-muted/50 focus:border-accent';
  const fieldLabel = 'text-[11px] text-muted';
</script>

<div class="flex flex-col gap-1">
  <div class="grid grid-cols-2 gap-3">
    <label class="flex flex-col gap-1">
      <span class={fieldLabel}>ブランチ名</span>
      <input class="{input} font-mono" value={branch} placeholder={optional ? defaults.branch : ''} title={optional ? 'Tab キーで既定の名前を入力' : undefined}
        onkeydown={(e) => fillOnTab(e, 'branch')} oninput={(e) => { branch = e.currentTarget.value; edited.branch = true; }} />
    </label>
    <label class="flex flex-col gap-1">
      <span class={fieldLabel}>ワークツリー名</span>
      <input class="{input} font-mono" value={worktreeName} placeholder={optional ? defaults.worktree : ''} title={optional ? 'Tab キーで既定の名前を入力' : undefined}
        onkeydown={(e) => fillOnTab(e, 'worktree')} oninput={(e) => { worktreeName = e.currentTarget.value; edited.worktree = true; }} />
    </label>
  </div>
  {#if half}<p class="text-[11px] text-warn" role="alert">ブランチ名とワークツリー名は両方入力するか、両方空欄にしてください</p>{/if}
</div>
<label class="flex flex-col gap-1">
  <span class={fieldLabel}>場所</span>
  <div class="flex gap-2 {none ? 'opacity-40' : ''}">
    <input class="{input} min-w-0 flex-1 font-mono" value={location} disabled={none} oninput={(e) => { location = e.currentTarget.value; edited.location = true; }} />
    <button type="button" class="flex items-center gap-1.5 rounded-md border border-line px-3 text-xs hover:bg-raised disabled:opacity-50" onclick={browse} disabled={none || !ports.folderPicker.available} title={ports.folderPicker.available ? 'フォルダを選択' : 'ブラウザ版では使用できません'}>
      <Icon name="folder" size={14} />参照
    </button>
  </div>
  {#if none}
    <span class="text-[11px] text-muted">ブランチ名とワークツリー名が空のときは、ワークツリーを作成せずに調査から始めます</span>
  {:else}
    <span class="text-[11px] text-muted">ワークツリー: <code class="font-mono">{location}/{worktreeName}</code></span>
  {/if}
</label>
