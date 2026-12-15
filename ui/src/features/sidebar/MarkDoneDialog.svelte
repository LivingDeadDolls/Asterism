<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task } from '../../domain/task';
  import { lossWarnings, type WorktreeStatus } from '../../domain/worktree-status';

  /**
   * タスクを対応済みにするときの確認。ついでにワークツリーとローカルブランチを片付けられる（preselect なら初めから両方選んでおく）。
   * ブランチはワークツリーで使っている間は消せないので、ブランチを選ぶとワークツリーも消す。リモートのブランチには触らない。
   */
  let { task, status, preselect, onClose }: { task: Task; status: WorktreeStatus; preselect: boolean; onClose: () => void } = $props();
  const { ports, tasks } = useApp();

  let dialog: HTMLDialogElement;
  // svelte-ignore state_referenced_locally （初期値として一度だけ使う）
  let removeWorktree = $state(preselect);
  // svelte-ignore state_referenced_locally
  let deleteBranch = $state(preselect && status.branchExists);
  let busy = $state(false);
  let error = $state<string | null>(null);

  const worktree = $derived(removeWorktree || deleteBranch);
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
      if (worktree && status.worktreeExists) await ports.worktrees.removeWorktree(task, true);
      if (deleteBranch) await ports.worktrees.deleteBranch(task, true);
      tasks.setDone(task.id, true);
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
      <legend class="mb-1 text-muted">あわせて片付ける</legend>
      {#if status.worktreeExists}
        <label class="flex items-center gap-2"><input type="checkbox" checked={worktree} disabled={deleteBranch} onchange={(e) => (removeWorktree = e.currentTarget.checked)} />ワークツリーを削除</label>
      {/if}
      {#if status.branchExists}
        <label class="flex items-center gap-2"><input type="checkbox" bind:checked={deleteBranch} />ローカルブランチを削除{#if status.worktreeExists}<span class="text-muted">（ワークツリーも消します）</span>{/if}</label>
      {/if}
    </fieldset>
    {#each warnings as w (w)}
      <p class="flex items-start gap-1.5 rounded-md border border-warn/50 bg-warn/10 px-2.5 py-1.5 leading-relaxed text-warn"><Icon name="warning" size={14} />{w}</p>
    {/each}
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2 pt-1">
      <button type="button" class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy}>キャンセル</button>
      <!-- svelte-ignore a11y_autofocus -->
      <button type="submit" class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg disabled:opacity-50" disabled={busy} autofocus>
        {worktree ? '片付けて対応済みにする' : '対応済みにする'}
      </button>
    </div>
  </form>
</dialog>
