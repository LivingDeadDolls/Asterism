<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';

  /** 新しい版があることを知らせ、了承したら落として入れ替え、起動し直す。 */
  let { version, notes, onClose }: { version: string; notes: string | null; onClose: () => void } = $props();
  const { ports } = useApp();

  let dialog: HTMLDialogElement;
  let installing = $state(false);
  let error = $state<string | null>(null);
  onMount(() => dialog.showModal());

  async function install() {
    installing = true;
    error = null;
    try {
      await ports.updates.install(); // 入れ替えたら起動し直すので、ここには戻らない
    } catch (e) {
      error = String(e);
      installing = false;
    }
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  oncancel={(e) => installing && e.preventDefault()}
  onkeydown={(e) => e.stopPropagation()}
  aria-labelledby="update-title"
  class="m-auto w-[min(460px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="update-title" class="text-sm font-semibold">Asterism {version} を利用できます</h2>
    {#if notes}<pre class="max-h-60 overflow-y-auto rounded-md border border-line bg-bg p-2 font-sans whitespace-pre-wrap">{notes}</pre>{/if}
    <p class="leading-relaxed text-muted">アップデートすると Asterism が再起動し、実行中のターミナルとエージェントは停止します。</p>
    {#if error}<p class="text-err" role="alert">アップデートできません: {error}</p>{/if}
    <div class="flex justify-end gap-2 pt-1">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5 disabled:opacity-40" disabled={installing} onclick={() => dialog.close()} autofocus>後で</button>
      <button class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg disabled:opacity-60" disabled={installing} onclick={install}>
        {installing ? 'アップデートしています…' : 'アップデートして再起動'}
      </button>
    </div>
  </div>
</dialog>
