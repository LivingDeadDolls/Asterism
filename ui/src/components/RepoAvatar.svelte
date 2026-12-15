<script lang="ts">
  /** プロジェクトのアイコン。アプリのアイコンのような角丸の四角に入れる。画像がなければ頭文字 */
  let { src, name }: { src: string | null; name: string } = $props();
</script>

<span class="grid size-5 shrink-0 place-items-center overflow-hidden rounded-[5px] border border-line bg-raised shadow-sm" aria-hidden="true">
  {#if src}
    <img {src} alt="" class="size-3.5 object-contain" />
  {:else}
    <span class="text-[10px] font-semibold text-muted uppercase">{name.slice(0, 1)}</span>
  {/if}
</span>
