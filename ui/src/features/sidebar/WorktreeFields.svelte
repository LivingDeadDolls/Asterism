<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import { expandTemplate } from '../../domain/template';

  /**
   * ブランチ名・ワークツリー名・場所の欄（タスク作成と「ブランチとワークツリーを作る」で使う）。
   * 初期値は設定の worktree.branch_template / name_template / root を vars で埋めたもので、自分で書き換えた欄はそれ以降は自動で変えない。
   * reset を変えると、書き換えた印を消して初期値に戻す（Issue を取り込んだときなど）。
   */
  let {
    vars,
    reset = 0,
    branch = $bindable(''),
    worktreeName = $bindable(''),
    location = $bindable(''),
  }: { vars: Record<string, string>; reset?: number; branch?: string; worktreeName?: string; location?: string } = $props();
  const { config, ports } = useApp();

  let edited = $state({ branch: false, worktree: false, location: false });
  let branchInput = $state('');
  let worktreeInput = $state('');
  let locationInput = $state('');

  const wt = $derived(config.snapshot?.config.worktree);
  $effect(() => {
    void reset;
    edited.branch = false;
    edited.worktree = false;
  });
  $effect(() => {
    branch = edited.branch ? branchInput : expandTemplate(wt?.branch_template ?? 'asterism/{slug}', vars);
    worktreeName = edited.worktree ? worktreeInput : expandTemplate(wt?.name_template ?? '{slug}', vars);
    location = edited.location ? locationInput : expandTemplate(wt?.root ?? '~/.asterism/worktrees/{repo}', vars);
  });

  async function browse() {
    const picked = await ports.folderPicker.pick(location);
    if (picked) {
      locationInput = picked;
      edited.location = true;
    }
  }

  const input = 'rounded-md border border-line bg-bg px-3 py-1.5 text-xs outline-none focus:border-accent';
  const fieldLabel = 'text-[11px] text-muted';
</script>

<div class="grid grid-cols-2 gap-3">
  <label class="flex flex-col gap-1">
    <span class={fieldLabel}>ブランチ名</span>
    <input class="{input} font-mono" value={branch} oninput={(e) => { branchInput = e.currentTarget.value; edited.branch = true; }} />
  </label>
  <label class="flex flex-col gap-1">
    <span class={fieldLabel}>ワークツリー名</span>
    <input class="{input} font-mono" value={worktreeName} oninput={(e) => { worktreeInput = e.currentTarget.value; edited.worktree = true; }} />
  </label>
</div>
<label class="flex flex-col gap-1">
  <span class={fieldLabel}>場所</span>
  <div class="flex gap-2">
    <input class="{input} min-w-0 flex-1 font-mono" value={location} oninput={(e) => { locationInput = e.currentTarget.value; edited.location = true; }} />
    <button type="button" class="flex items-center gap-1.5 rounded-md border border-line px-3 text-xs hover:bg-raised disabled:opacity-50" onclick={browse} disabled={!ports.folderPicker.available} title={ports.folderPicker.available ? 'フォルダを選ぶ' : 'ブラウザ版では使えません'}>
      <Icon name="folder" size={14} />参照
    </button>
  </div>
  <span class="text-[11px] text-muted">ワークツリー: <code class="font-mono">{location}/{worktreeName}</code></span>
</label>
