<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import type { PanelParams } from '../../domain/panel';

  /**
   * Preview タブ: 手元の開発サーバー（localhost）のページを、アプリでは子 WebView としてこのタブの場所に重ねる。
   * 子 WebView は画面（DOM）の上に重なる OS の層なので、タブが見えないとき・ダイアログやパレットが開いているときは隠す。
   */
  let { url: saved, tab }: PanelParams = $props();
  const { ports, ui } = useApp();

  // svelte-ignore state_referenced_locally （保存した URL から始める）
  let url = $state(saved ?? 'http://localhost:3000');
  let opened = $state<string | null>(null);
  let error = $state<string | null>(null);
  let host: HTMLDivElement;
  // ウィンドウの中で一意な名前（同じタスクを別ウィンドウで開いても重ならない）
  const label = `preview-${crypto.randomUUID().slice(0, 8)}`;

  /** 何かが上に重なっているか（子 WebView はそれを覆ってしまうので、その間は隠す） */
  const covered = () => !!ui.palette || !!document.querySelector('dialog[open]');

  /** 利用者が「開く」を押した（次に出すときは、中で移った後でも頼んだ URL へ移る） */
  let navigate = false;

  async function place() {
    if (!opened || !ports.preview.available) return;
    const r = host.getBoundingClientRect();
    try {
      if (r.width < 2 || r.height < 2 || covered()) await ports.preview.hide(label);
      else {
        const go = navigate;
        navigate = false;
        await ports.preview.show(label, opened, { x: r.left, y: r.top, width: r.width, height: r.height }, go);
      }
      error = null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  function open(e?: SubmitEvent) {
    e?.preventDefault();
    opened = url.trim();
    navigate = true;
    tab?.remember({ url: opened });
    void place();
  }

  $effect(() => {
    void ui.palette;
    void place();
  });

  onMount(() => {
    if (saved) open();
    const resized = new ResizeObserver(() => void place());
    resized.observe(host);
    // ダイアログが開いた・閉じた（open 属性）ときにも置き直す
    const dialogs = new MutationObserver(() => void place());
    dialogs.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['open'] });
    window.addEventListener('resize', place);
    return () => {
      resized.disconnect();
      dialogs.disconnect();
      window.removeEventListener('resize', place);
      void ports.preview.close(label);
    };
  });
</script>

<div class="flex h-full flex-col bg-panel">
  <form class="flex gap-1.5 border-b border-line p-1.5 text-xs" onsubmit={open}>
    <input
      bind:value={url}
      aria-label="Preview の URL"
      spellcheck="false"
      autocomplete="off"
      class="min-w-0 flex-1 rounded border border-line bg-bg px-2 py-1 font-mono outline-none focus:border-accent"
    />
    <button class="rounded border border-line px-2 py-1 hover:bg-raised">開く</button>
  </form>
  {#if error}<div class="px-2 py-1 text-xs text-err">{error}</div>{/if}
  <div bind:this={host} class="relative min-h-0 flex-1">
    {#if !ports.preview.available}
      <div class="p-3 text-xs text-muted">Preview はデスクトップアプリでのみ使えます</div>
    {:else if !opened}
      <div class="p-3 text-xs text-muted">ローカルの開発サーバー（localhost）の URL を入力して「開く」をクリックします</div>
    {/if}
  </div>
</div>
