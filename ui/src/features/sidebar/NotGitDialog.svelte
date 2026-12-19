<script lang="ts">
  import { onMount } from 'svelte';

  /**
   * 追加しようとしたフォルダが git で管理されていないときの確認。
   * この PC に git があれば、git init してから追加することもできる。
   */
  let { root, gitAvailable, onAdd, onClose }: { root: string; gitAvailable: boolean; onAdd: (initGit: boolean) => Promise<void>; onClose: () => void } =
    $props();

  let dialog: HTMLDialogElement;
  let busy = $state(false);
  let error = $state<string | null>(null);
  onMount(() => dialog.showModal());

  async function add(initGit: boolean) {
    busy = true;
    error = null;
    try {
      await onAdd(initGit);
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
  aria-labelledby="not-git-title"
  aria-describedby="not-git-desc"
  class="m-auto w-[min(460px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="not-git-title" class="text-sm font-semibold">git で管理されていないフォルダです</h2>
    <div id="not-git-desc" class="flex flex-col gap-2 leading-relaxed">
      <p>このフォルダは git で管理されていません。このままではブランチとワークツリーを使用できません。</p>
      {#if gitAvailable}
        <p>「Git リポジトリを初期化」を選ぶと、このフォルダで <code class="font-mono">git init</code> を実行してから追加します。ワークツリーを作成するには、そのあと最初のコミットが必要です。</p>
      {/if}
    </div>
    <code class="rounded-md border border-line bg-bg px-2.5 py-1.5 font-mono break-all text-muted">{root}</code>
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2 pt-1">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy} autofocus>キャンセル</button>
      <button class="rounded-md border border-line px-3 py-1.5 hover:bg-raised" onclick={() => add(false)} disabled={busy}>git なしで追加</button>
      {#if gitAvailable}
        <button class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg disabled:opacity-50" onclick={() => add(true)} disabled={busy}>Git リポジトリを初期化</button>
      {/if}
    </div>
  </div>
</dialog>
