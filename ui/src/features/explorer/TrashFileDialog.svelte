<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';

  /** エクスプローラーのファイル・フォルダをゴミ箱に移す確認（Finder のゴミ箱から戻せる）。消えるパスを見せ、赤いボタンにする */
  let { path, onClose }: { path: string; onClose: () => void } = $props();
  const { ports, ui } = useApp();

  let dialog: HTMLDialogElement;
  let busy = $state(false);
  let error = $state<string | null>(null);

  onMount(() => dialog.showModal());

  async function run() {
    busy = true;
    error = null;
    try {
      await ports.trash.trash(path);
      ui.scmChanged++;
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
  aria-labelledby="trash-file-title"
  class="m-auto w-[min(460px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-4 p-5 text-xs">
    <h2 id="trash-file-title" class="text-sm font-semibold">ゴミ箱に移動しますか？</h2>
    <p class="leading-relaxed">次のファイル・フォルダをゴミ箱に移動します。フォルダは .gitignore の対象も含めて中身ごと移動し、Finder のゴミ箱から元に戻せます（シンボリックリンクはリンクだけを削除し、ゴミ箱には入りません。リンク先には触れません）。</p>
    <code class="rounded-md border border-err/40 bg-err/10 px-2.5 py-1.5 font-mono break-all text-err">{path}</code>
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2">
      <!-- 既定のフォーカスは「キャンセル」（Enter で誤って消さないように） -->
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy} autofocus>キャンセル</button>
      <button class="rounded-md bg-err px-3 py-1.5 font-semibold text-white disabled:opacity-50" onclick={run} disabled={busy || !ports.trash.available}>
        ゴミ箱に移動
      </button>
    </div>
  </div>
</dialog>
