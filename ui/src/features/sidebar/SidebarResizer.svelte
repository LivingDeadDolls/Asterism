<script lang="ts">
  import { useApp } from '../../app/context';

  /** サイドバーの右端（メイン領域との境目）をつかんで幅を変える。ダブルクリックで元の幅に戻す */
  const { ui } = useApp();

  let start: { x: number; width: number } | null = null;

  function down(e: PointerEvent) {
    start = { x: e.clientX, width: ui.sidebarWidth };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
  }
  function move(e: PointerEvent) {
    if (start) ui.setSidebarWidth(start.width + e.clientX - start.x);
  }
  function up() {
    start = null;
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowLeft') ui.setSidebarWidth(ui.sidebarWidth - 16);
    if (e.key === 'ArrowRight') ui.setSidebarWidth(ui.sidebarWidth + 16);
  }
</script>

<!-- フォーカスできる separator は WAI-ARIA の Window Splitter の形（矢印キーで幅を変えられる）。svelte の判定はこれを知らない -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  role="separator"
  aria-orientation="vertical"
  aria-label="サイドバーの幅"
  aria-valuenow={ui.sidebarWidth}
  aria-valuemin={180}
  aria-valuemax={480}
  tabindex="0"
  class="absolute top-0 -right-1 z-10 h-full w-2 cursor-col-resize hover:bg-accent/40 focus-visible:bg-accent/40 focus-visible:outline-none"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  ondblclick={() => ui.resetSidebarWidth()}
  onkeydown={key}
></div>
