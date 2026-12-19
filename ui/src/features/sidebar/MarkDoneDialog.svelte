<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import { configContextOf } from '../../domain/task';
  import { teardownWorktree } from '../../app/worktree-teardown';
  import { markDoneAndAdvance } from './mark-done';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task } from '../../domain/task';
  import { lossWarnings, removeOptions, type WorktreeStatus } from '../../domain/worktree-status';

  /**
   * タスクを対応済みにするときの確認。ついでにワークツリーとローカルブランチを片付けられる（preselect なら初めから全部消すを選んでおく）。
   * ブランチはワークツリーで使っている間は消せないので、選択肢は「片付けない / ワークツリーだけ / 両方」の 3 つにする。リモートのブランチには触らない。
   */
  let { task, status, preselect, onClose }: { task: Task; status: WorktreeStatus; preselect: boolean; onClose: () => void } = $props();
  const app = useApp();
  const { ports } = app;
  // 設定 worktree.block_if_unpushed: このブランチにしかないコミットがあれば、ブランチは消さない（core も止める）。
  // 開いているタスクではなく、このタスクの設定で決める（読めるまでは止める側）
  let block = $state(true);
  // svelte-ignore state_referenced_locally （開いたときのタスクで一度だけ読む）
  void ports.config.snapshot(configContextOf(task)).then((s) => (block = s.config.worktree.block_if_unpushed ?? true), () => {});
  const branchBlocked = $derived(block && status.unpushed > 0);

  let dialog: HTMLDialogElement;
  type Choice = 'none' | 'worktree' | 'all';
  // 残っているものだけを選択肢に出す（all は「ブランチまで消す」。ワークツリーが残っていればそれも消す）
  const options = $derived(
    [
      { value: 'none', label: '削除しない' },
      status.worktreeExists && { value: 'worktree', label: status.branchExists ? 'ワークツリーのみ削除' : 'ワークツリーを削除' },
      status.branchExists && !branchBlocked && { value: 'all', label: status.worktreeExists ? 'ワークツリーとローカルブランチを削除' : 'ローカルブランチを削除' },
    ].filter((o): o is { value: Choice; label: string } => !!o),
  );
  // svelte-ignore state_referenced_locally （初期値として一度だけ使う）
  let choice = $state<Choice>(preselect ? (status.branchExists && !branchBlocked ? 'all' : status.worktreeExists ? 'worktree' : 'none') : 'none');
  let busy = $state(false);
  let error = $state<string | null>(null);

  const worktree = $derived(choice !== 'none');
  const deleteBranch = $derived(choice === 'all');
  const warnings = $derived([
    // ブランチも消すなら、push していないコミットの警告はブランチ側の文だけにする（「ブランチには残ります」は当てはまらない）
    ...(worktree && status.worktreeExists ? lossWarnings(deleteBranch ? { ...status, unpushed: 0 } : status, 'worktree') : []),
    ...(deleteBranch ? lossWarnings(status, 'branch') : []),
  ]);

  onMount(() => dialog.showModal());

  async function run() {
    busy = true;
    error = null;
    try {
      // 知らせた上で押されたので、失われる変更があっても消す
      // ワークツリーの中で動いているシェルとエージェントを先に止める
      if (worktree && status.worktreeExists) await teardownWorktree(ports, task);
      if (worktree && status.worktreeExists) await ports.terminal.closeTask(task);
      if (worktree && status.worktreeExists) await ports.conversations?.stop(task.id);
      // 消してよいと知らせたのは、開いた時点の変更（コミットしていない変更・サブモジュールにしか無いコミット）だけ。知らせなかったものは渡さない
      // （確かめている間や後片付けのコマンドで新しくできた変更を、知らせずに消さないように。あれば core が断る）
      if (worktree && status.worktreeExists) {
        const { force, dropSubmoduleCommits } = removeOptions(status);
        await ports.worktrees.removeWorktree(task, force, dropSubmoduleCommits);
      }
      if (deleteBranch) await ports.worktrees.deleteBranch(task, true, block);
      await markDoneAndAdvance(app, task.id, choice === 'all' ? 'worktreeAndBranch' : choice);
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
  onclick={(e) => e.target === dialog && !busy && dialog.close()}
  aria-labelledby="done-title"
  class="m-auto w-[min(440px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <form
    class="flex flex-col gap-3 p-5 text-xs"
    onsubmit={(e) => {
      e.preventDefault();
      void run();
    }}
  >
    <h2 id="done-title" class="text-sm font-semibold">「{task.title}」を対応済みにしますか？</h2>
    <fieldset class="flex flex-col gap-2">
      <legend class="mb-1 text-muted">同時に削除するもの</legend>
      {#each options as o (o.value)}
        <label class="flex items-center gap-2"><input type="radio" name="cleanup" value={o.value} bind:group={choice} />{o.label}</label>
      {/each}
    </fieldset>
    {#if status.branchExists && branchBlocked}
      <p class="text-muted">このブランチにしかないコミットが {status.unpushed} 件あるため、ローカルブランチは削除できません。push するか、設定の「未 push なら削除しない」をオフにしてください。</p>
    {/if}
    {#each warnings as w (w)}
      <p class="flex items-start gap-1.5 rounded-md border border-warn/50 bg-warn/10 px-2.5 py-1.5 leading-relaxed text-warn"><Icon name="warning" size={14} />{w}</p>
    {/each}
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2 pt-1">
      <button type="button" class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy}>キャンセル</button>
      <!-- svelte-ignore a11y_autofocus -->
      <button type="submit" class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg disabled:opacity-50" disabled={busy} autofocus>
        {worktree ? '削除して対応済みにする' : '対応済みにする'}
      </button>
    </div>
  </form>
</dialog>
