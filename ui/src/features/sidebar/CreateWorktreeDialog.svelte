<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import { createWorktreeLater } from '../../app/create-worktree-later';
  import { issueSlug } from '../../domain/issue-import';
  import type { ConfigSnapshot } from '../../domain/config/snapshot';
  import { configContextOf, type Task } from '../../domain/task';
  import { dateStamp } from '../../domain/template';
  import WorktreeFields from './WorktreeFields.svelte';

  /**
   * 調査から始めたタスクに、ブランチとワークツリーを作るポップアップ。欄の初期値はタスク作成と同じ（Issue から作ったタスクなら Issue の番号とタイトル）。
   * 作ると、そのワークツリーでエージェントを新しく起動し、調査の会話を引き継ぐ。
   */
  let { task, onClose }: { task: Task; onClose: () => void } = $props();
  const app = useApp();

  let dialog: HTMLDialogElement;
  let branch = $state('');
  let worktreeName = $state('');
  let location = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);
  /** このタスクの worktree の設定（開いているタスクが別でも、そちらの設定を使わない）。読めるまでは作らせない */
  let worktreeConfig = $state<ConfigSnapshot['config']['worktree'] | null>(null);

  const issue = $derived(task.issues?.[0]);
  const vars = $derived({
    repo: task.repo.name,
    slug: issue ? issueSlug(issue) : task.slug,
    agent: task.agent,
    date: dateStamp(),
    issue: issue ? String(issue.number) : '',
  });
  /** ワークツリー名で作成できない理由（WorktreeFields が決める） */
  let fieldsProblem = $state<string | null>(null);
  const ready = $derived(!!worktreeConfig && !!branch.trim() && !!worktreeName.trim() && !!location.trim() && !fieldsProblem);

  onMount(() => {
    dialog.showModal();
    void app.ports.config.snapshot(configContextOf(task)).then(
      (s) => (worktreeConfig = s.config.worktree),
      (e) => (error = `このタスクの設定を読み込めません: ${e instanceof Error ? e.message : String(e)}`),
    );
  });

  async function create() {
    if (!ready || busy) return;
    busy = true;
    error = null;
    try {
      await createWorktreeLater(app, task, { branch: branch.trim(), worktreeName: worktreeName.trim(), location: location.trim() });
      dialog.close();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  aria-labelledby="create-worktree-title"
  class="m-auto w-[min(560px,94vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <form class="flex flex-col gap-4 p-5" onsubmit={(e) => (e.preventDefault(), void create())}>
    <div>
      <h2 id="create-worktree-title" class="text-sm font-semibold">ブランチとワークツリーを作成</h2>
      <p class="mt-1 text-xs text-muted">「{task.title}」の調査を引き継ぎ、作成したワークツリーでエージェントを新しく起動します。調査の会話は最初の指示として渡します。</p>
    </div>
    <WorktreeFields {vars} {worktreeConfig} bind:branch bind:worktreeName bind:location bind:problem={fieldsProblem} />
    {#if error}<p class="text-xs text-err" role="alert">作成できませんでした: {error}</p>{/if}
    <div class="flex justify-end gap-2">
      <button type="button" class="rounded-md border border-line px-3 py-1.5 text-xs" onclick={() => dialog.close()}>キャンセル</button>
      <button type="submit" class="rounded-md bg-accent px-3 py-1.5 text-xs font-semibold text-bg disabled:opacity-50" disabled={!ready || busy}>
        {busy ? '作成しています…' : '作成して起動'}
      </button>
    </div>
  </form>
</dialog>
