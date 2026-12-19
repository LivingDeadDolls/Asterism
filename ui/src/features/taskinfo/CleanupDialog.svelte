<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import { configContextOf } from '../../domain/task';
  import { teardownWorktree } from '../../app/worktree-teardown';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task } from '../../domain/task';
  import type { TaskInfo } from '../../domain/task-info';
  import { lossWarnings, removeOptions, type WorktreeStatus } from '../../domain/worktree-status';

  /**
   * ワークツリー / ローカルブランチの削除の確認。失われるかもしれない変更（未コミット・未 push）があれば知らせる。
   * 知らせた上で押されたら、それらがあっても消す（force）。リモートのブランチには触らない。
   */
  let {
    task,
    target,
    info,
    status,
    onDone,
    onClose,
  }: { task: Task; target: 'worktree' | 'branch'; info: TaskInfo; status: WorktreeStatus; onDone: () => void; onClose: () => void } = $props();
  const { ports } = useApp();

  let dialog: HTMLDialogElement;
  let busy = $state(false);
  let error = $state<string | null>(null);

  const isWorktree = $derived(target === 'worktree');
  const warnings = $derived(lossWarnings(status, target));
  // ワークツリーで使っているブランチは git が消させない
  const inUse = $derived(!isWorktree && status.worktreeExists);
  // 設定 worktree.block_if_unpushed: このブランチにしかないコミットがあれば消さない（core も止める）
  // 設定 worktree.block_if_unpushed: このブランチにしかないコミットがあれば、ブランチは消さない（core も止める）。
  // 開いているタスクではなく、このタスクの設定で決める（読めるまでは止める側）
  let block = $state(true);
  // svelte-ignore state_referenced_locally （開いたときのタスクで一度だけ読む）
  void ports.config.snapshot(configContextOf(task)).then((s) => (block = s.config.worktree.block_if_unpushed ?? true), () => {});
  const unpushedBlocked = $derived(!isWorktree && block && status.unpushed > 0);
  const blocked = $derived(inUse || unpushedBlocked);

  onMount(() => dialog.showModal());

  async function run() {
    busy = true;
    error = null;
    try {
      // ワークツリーの中で動いているシェルとエージェントを先に止める
      if (isWorktree) await teardownWorktree(ports, task);
      if (isWorktree) await ports.terminal.closeTask(task);
      if (isWorktree) await ports.conversations?.stop(task.id);
      // 消してよいと知らせたのは、開いた時点の変更（コミットしていない変更・サブモジュールにしか無いコミット）だけ。知らせなかったものは渡さない
      // （確かめている間や後片付けのコマンドで新しくできた変更を、知らせずに消さないように。あれば core が断る）
      if (isWorktree) {
        const { force, dropSubmoduleCommits } = removeOptions(status);
        await ports.worktrees.removeWorktree(task, force, dropSubmoduleCommits);
      }
      // このブランチにしかないコミットが無ければ -D でも失うものは無い（-u なしで push した未マージのブランチを -d は断る）。
      // 開いた後に新しくコミットされていたら core が止めるように、そのときは blockIfUnpushed も付ける
      else await ports.worktrees.deleteBranch(task, true, block || status.unpushed === 0);
      onDone();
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
  aria-labelledby="cleanup-title"
  aria-describedby="cleanup-desc"
  class="m-auto w-[min(460px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="cleanup-title" class="text-sm font-semibold">{isWorktree ? 'ワークツリーを削除しますか？' : 'ローカルブランチを削除しますか？'}</h2>
    <div id="cleanup-desc" class="flex flex-col gap-2 leading-relaxed">
      {#if isWorktree}
        <p>次のワークツリーのフォルダを削除します。ブランチは残ります。</p>
        <code class="rounded-md border border-line bg-bg px-2.5 py-1.5 font-mono break-all">{info.location}</code>
      {:else}
        <p>GitHub などのリモートのブランチは削除しません。</p>
        <code class="rounded-md border border-line bg-bg px-2.5 py-1.5 font-mono break-all">{info.branch}</code>
      {/if}
      {#each warnings as w (w)}
        <p class="flex items-start gap-1.5 rounded-md border border-warn/50 bg-warn/10 px-2.5 py-1.5 text-warn"><Icon name="warning" size={14} />{w}</p>
      {/each}
      {#if inUse}
        <p class="text-muted">このブランチはワークツリーで使用中のため、まだ削除できません。先に「ワークツリーを削除」してください。</p>
      {:else if unpushedBlocked}
        <p class="text-muted">このブランチにしかないコミットがあるため削除できません。push するか、設定の「未 push なら削除しない」をオフにしてください。</p>
      {/if}
    </div>
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2 pt-1">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy} autofocus>キャンセル</button>
      <button class="rounded-md bg-err px-3 py-1.5 font-semibold text-white disabled:opacity-50" onclick={run} disabled={busy || blocked}>
        {warnings.length && !blocked ? 'それでも削除' : '削除'}
      </button>
    </div>
  </div>
</dialog>
