<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task } from '../../domain/task';
  import type { TaskInfo } from '../../domain/task-info';
  import type { WorktreeStatus } from '../../domain/worktree-status';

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
  const warnings = $derived(
    [
      isWorktree && status.uncommitted ? `まだコミットしていない変更が ${status.uncommitted} 件あります。消すと失われます。` : null,
      status.unpushed
        ? isWorktree
          ? `push していないコミットが ${status.unpushed} 件あります。ワークツリーを消してもブランチには残ります。`
          : `push していないコミットが ${status.unpushed} 件あります。このブランチにしかないコミットは失われます。`
        : null,
    ].filter((w): w is string => !!w),
  );
  // ワークツリーで使っているブランチは git が消させない
  const blocked = $derived(!isWorktree && status.worktreeExists);

  onMount(() => dialog.showModal());

  async function run() {
    busy = true;
    error = null;
    try {
      const force = warnings.length > 0;
      if (isWorktree) await ports.worktrees.removeWorktree(task, force);
      else await ports.worktrees.deleteBranch(task, force);
      onDone();
      dialog.close();
    } catch (e) {
      error = String(e);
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
        <p>次のワークツリーのフォルダを消します。ブランチは残ります。</p>
        <code class="rounded-md border border-line bg-bg px-2.5 py-1.5 font-mono break-all">{info.location}</code>
      {:else}
        <p>手元のブランチを消します。GitHub などリモートのブランチは消しません。</p>
        <code class="rounded-md border border-line bg-bg px-2.5 py-1.5 font-mono break-all">{info.branch}</code>
      {/if}
      {#each warnings as w (w)}
        <p class="flex items-start gap-1.5 rounded-md border border-warn/50 bg-warn/10 px-2.5 py-1.5 text-warn"><Icon name="warning" size={14} />{w}</p>
      {/each}
      {#if blocked}
        <p class="text-muted">このブランチはワークツリーで使っているため、まだ消せません。先に「ワークツリーを削除」してください。</p>
      {/if}
    </div>
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2 pt-1">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy} autofocus>キャンセル</button>
      <button class="rounded-md bg-err px-3 py-1.5 font-semibold text-white disabled:opacity-50" onclick={run} disabled={busy || blocked}>
        {warnings.length ? 'それでも削除' : '削除'}
      </button>
    </div>
  </div>
</dialog>
