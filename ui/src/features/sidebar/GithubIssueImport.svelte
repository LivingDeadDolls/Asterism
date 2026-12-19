<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import { taskFromIssue, type ImportedIssue } from '../../domain/issue-import';
  import type { RepoRef, Task } from '../../domain/task';

  /**
   * タスク作成の「GitHub から取り込む」: Issue の URL か番号を読み、取り込む前にクローズ済み・同じ Issue のタスクを知らせる。
   * 見つからない・見る権限が無い・Pull Request の URL は、理由を出して取り込まない。
   */
  let {
    repo,
    issueRepo = null,
    onImport,
    onOpenTask,
    onCancel,
  }: { repo: RepoRef; issueRepo?: string | null; onImport: (issue: ImportedIssue) => void; onOpenTask: (task: Task) => void; onCancel: () => void } = $props();
  const { ports, tasks } = useApp();

  let ref = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);
  /** 読んだが、取り込む前に確かめてもらうもの */
  let pending = $state<{ issue: ImportedIssue; closed: boolean; existing: Task | undefined } | null>(null);
  /** 閉じたあと（× や取り込み元の切り替え）に届いた答えは使わない */
  let alive = true;
  $effect(() => () => (alive = false));

  async function load() {
    if (!ref.trim() || busy) return;
    busy = true;
    error = null;
    pending = null;
    const asked = ref.trim();
    try {
      const issue = await ports.issues.get(repo, asked, issueRepo);
      // 閉じた・読み込みの間に入力を変えたなら、前の入力の答えは使わない
      if (!alive || ref.trim() !== asked) return;
      const closed = issue.state === 'closed';
      const existing = taskFromIssue(tasks.list, repo.name, issue);
      if (closed || existing) pending = { issue, closed, existing };
      else onImport(issue);
    } catch (e) {
      if (alive && ref.trim() === asked) error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  const input = 'rounded-md border border-line bg-bg px-3 py-1.5 text-xs outline-none focus:border-accent';
</script>

<div class="flex flex-col gap-2 rounded-md border border-line p-3">
  <div class="flex items-center gap-2 text-[11px] text-muted">
    <Icon name="git" size={12} />GitHub の Issue からインポート
    <button type="button" class="ml-auto rounded p-0.5 hover:bg-raised hover:text-fg" aria-label="インポートをキャンセル" onclick={onCancel}><Icon name="close" size={12} /></button>
  </div>
  <div class="flex gap-2">
    <!-- svelte-ignore a11y_autofocus -->
    <input
      class="{input} min-w-0 flex-1 font-mono"
      placeholder="Issue の URL または番号（例: 123、https://github.com/owner/repo/issues/123）"
      aria-label="Issue の URL または番号"
      bind:value={ref}
      autofocus
      autocomplete="off"
      spellcheck="false"
      onkeydown={(e) => {
        // ダイアログの Enter（ターミナルで起動）にしない
        if (e.key === 'Enter' && !e.isComposing) {
          e.preventDefault();
          e.stopPropagation();
          void load();
        }
      }}
    />
    <button type="button" class="rounded-md border border-line px-3 text-xs hover:bg-raised disabled:opacity-50" disabled={!ref.trim() || busy} onclick={load}>
      {busy ? '読み込み中…' : '読み込む'}
    </button>
  </div>
  {#if error}<p class="text-xs whitespace-pre-wrap text-err" role="alert">インポートできません: {error}</p>{/if}
  {#if pending}
    {@const p = pending}
    <div class="flex flex-col gap-1.5 rounded-md border border-warn/50 bg-raised px-3 py-2 text-xs" role="alert">
      <div class="font-semibold">#{p.issue.number} {p.issue.title}</div>
      {#if p.closed}<p class="text-warn">この Issue はクローズ済みです。</p>{/if}
      {#if p.existing}<p class="text-warn">この Issue から作成したタスク「{p.existing.title}」がすでにあります。</p>{/if}
      <div class="flex flex-wrap gap-2">
        {#if p.existing}
          {@const existing = p.existing}
          <button type="button" class="rounded-md bg-accent px-2.5 py-1 font-semibold text-bg" onclick={() => onOpenTask(existing)}>そのタスクを開く</button>
        {/if}
        <button type="button" class="rounded-md border border-line px-2.5 py-1" onclick={() => onImport(p.issue)}>{p.existing ? 'それでも新しく作成' : 'それでもインポート'}</button>
        <button type="button" class="rounded-md border border-line px-2.5 py-1" onclick={() => (pending = null)}>キャンセル</button>
      </div>
    </div>
  {/if}
</div>
