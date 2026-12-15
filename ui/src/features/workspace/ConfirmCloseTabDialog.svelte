<script lang="ts">
  import { onMount } from 'svelte';

  /**
   * 動いている途中のタブ（ターミナルでコマンドが動いている・チャットでエージェントが作業している）を閉じる前の確認。
   * 後ろのタブ一覧を閉じないよう、クリックは外に伝えない。
   */
  let { title, reason, onConfirm, onClose }: { title: string; reason: string; onConfirm: () => void; onClose: () => void } = $props();

  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => {
    e.stopPropagation();
    if (e.target === dialog) dialog.close();
  }}
  onkeydown={(e) => e.stopPropagation()}
  aria-labelledby="close-tab-title"
  aria-describedby="close-tab-desc"
  class="m-auto w-[min(420px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="close-tab-title" class="text-sm font-semibold">「{title}」を閉じますか？</h2>
    <p id="close-tab-desc" class="leading-relaxed">{reason}</p>
    <div class="flex justify-end gap-2 pt-1">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} autofocus>キャンセル</button>
      <button
        class="rounded-md bg-err px-3 py-1.5 font-semibold text-white"
        onclick={() => {
          onConfirm();
          dialog.close();
        }}
      >
        閉じる
      </button>
    </div>
  </div>
</dialog>
