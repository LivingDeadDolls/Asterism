<script lang="ts">
  import { onMount } from 'svelte';

  /** 追加しようとしたフォルダが git で管理されていないときの確認。そのまま追加するか、やめるかを選ぶ */
  let { root, onAdd, onClose }: { root: string; onAdd: () => void; onClose: () => void } = $props();

  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  aria-labelledby="not-git-title"
  aria-describedby="not-git-desc"
  class="m-auto w-[min(440px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="not-git-title" class="text-sm font-semibold">git で管理されていないフォルダです</h2>
    <p id="not-git-desc" class="leading-relaxed">このフォルダは git で管理されていません。ブランチとワークツリーは使えません。</p>
    <code class="rounded-md border border-line bg-bg px-2.5 py-1.5 font-mono break-all text-muted">{root}</code>
    <div class="flex justify-end gap-2 pt-1">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} autofocus>やめる</button>
      <button
        class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg"
        onclick={() => {
          onAdd();
          dialog.close();
        }}
      >
        そのまま追加する
      </button>
    </div>
  </div>
</dialog>
