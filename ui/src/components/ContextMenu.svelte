<script lang="ts">
  import type { MenuItem } from './Menu.svelte';
  import MenuList from './MenuList.svelte';

  /** 右クリックの位置に出すメニュー。外側のクリック・Esc・別の場所での右クリックで閉じる。 */
  let { items, at, onClose }: { items: MenuItem[]; at: { x: number; y: number }; onClose: () => void } = $props();

  const anchor = $derived({ left: at.x, top: at.y, right: at.x, bottom: at.y });
  const boundary = { left: 0, top: 0, right: window.innerWidth, bottom: window.innerHeight };

  $effect(() => {
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && onClose();
    // 開いた右クリックそのものの後に登録されるよう、次のタイミングで付ける
    const timer = setTimeout(() => {
      window.addEventListener('click', onClose);
      window.addEventListener('contextmenu', onClose);
    });
    window.addEventListener('keydown', onKey);
    return () => {
      clearTimeout(timer);
      window.removeEventListener('click', onClose);
      window.removeEventListener('contextmenu', onClose);
      window.removeEventListener('keydown', onKey);
    };
  });
</script>

<MenuList {items} {anchor} placement="below-start" subPlacement="right-start" {boundary} onDone={onClose} />
