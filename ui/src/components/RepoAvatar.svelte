<script lang="ts">
  /** プロジェクトのアイコン。アプリのアイコンのような角丸の四角に入れる。画像がない・読めない（オフラインの GitHub のアバターなど）なら頭文字 */
  let { src, name }: { src: string | null; name: string } = $props();
  let failed = $state<string | null>(null);
</script>

<span class="grid size-5 shrink-0 place-items-center overflow-hidden rounded-[5px] border border-line bg-raised shadow-sm" aria-hidden="true">
  {#if src && failed !== src}
    <!-- GitHub のアバターは写真なので枠いっぱいに、リポジトリの中の画像は余白を残す -->
    <img {src} alt="" class={src.startsWith('https:') ? 'size-full object-cover' : 'size-3.5 object-contain'} onerror={() => (failed = src)} />
  {:else}
    <span class="text-[10px] font-semibold text-muted uppercase">{name.slice(0, 1)}</span>
  {/if}
</span>
