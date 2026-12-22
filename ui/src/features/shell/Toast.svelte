<script lang="ts">
  import { useApp } from '../../app/context';

  /** ui.notice の一言を、画面の下に 4 秒だけ出す（新しい一言が来たら数え直す）。 */
  const { ui } = useApp();
  $effect(() => {
    if (!ui.notice) return;
    const timer = setTimeout(() => (ui.notice = null), 4000);
    return () => clearTimeout(timer);
  });
</script>

<div class="pointer-events-none fixed inset-x-0 bottom-4 z-50 flex justify-center" role="status" aria-live="polite">
  {#if ui.notice}
    <div class="pointer-events-auto rounded-md border border-line bg-raised px-3 py-1.5 text-xs shadow-xl">{ui.notice}</div>
  {/if}
</div>
