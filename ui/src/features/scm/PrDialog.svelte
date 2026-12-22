<script lang="ts">
  import { onMount } from 'svelte';
  import type { NewPullRequest } from '../../domain/pr';

  /**
   * PR を作る前の確認。タイトルと本文は GitHub に公開されるので、送る前に見せて直せるようにする。
   * 作るのは呼ぶ側（`onCreate`）。失敗したら閉じずに理由を出す。
   */
  let {
    branch,
    initial,
    onCreate,
    onClose,
  }: { branch: string; initial: NewPullRequest; onCreate: (pr: NewPullRequest) => Promise<void>; onClose: () => void } = $props();

  let dialog: HTMLDialogElement;
  // svelte-ignore state_referenced_locally （開いたときの値から編集を始める）
  let title = $state(initial.title);
  // svelte-ignore state_referenced_locally
  let body = $state(initial.body);
  // svelte-ignore state_referenced_locally
  let draft = $state(initial.draft);
  let busy = $state(false);
  let error = $state<string | null>(null);

  onMount(() => dialog.showModal());

  async function create() {
    if (!title.trim() || busy) return;
    busy = true;
    error = null;
    try {
      await onCreate({ title: title.trim(), body, draft });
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
  aria-labelledby="pr-title"
  class="m-auto w-[min(520px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="pr-title" class="text-sm font-semibold">PR を作りますか？</h2>
    <p class="leading-relaxed text-muted">
      <code class="font-mono">{branch}</code> から PR を作ります。タイトルと本文は GitHub に公開されます（gh のログインしているアカウントで作ります）。
    </p>
    <label class="flex flex-col gap-1">
      <span class="text-[11px] text-muted">タイトル</span>
      <input bind:value={title} class="rounded-md border border-line bg-bg px-3 py-1.5 outline-none focus:border-accent" />
    </label>
    <label class="flex flex-col gap-1">
      <span class="text-[11px] text-muted">本文</span>
      <textarea bind:value={body} rows="6" class="resize-y rounded-md border border-line bg-bg px-3 py-1.5 outline-none focus:border-accent"></textarea>
    </label>
    <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={draft} />下書きの PR にする</label>
    {#if error}<p class="whitespace-pre-wrap text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2 pt-1">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy} autofocus>キャンセル</button>
      <button class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg disabled:opacity-50" onclick={create} disabled={busy || !title.trim()}>
        {busy ? '作っています…' : 'PR を作る'}
      </button>
    </div>
  </div>
</dialog>
