import { mount, unmount } from 'svelte';
import ContextMenu from '../../components/ContextMenu.svelte';
import type { MenuItem } from '../../components/Menu.svelte';

/** メモの送り先のメニューを、画面の座標に出す（差分のパネルが出ていなくても、パレットやキーから開けるように body に置く）。選ぶか外側のクリック・Esc で閉じる */
export function showMenu(items: MenuItem[], at?: { x: number; y: number }) {
  let open = true;
  const menu = mount(ContextMenu, {
    target: document.body,
    props: {
      items,
      at: at ?? { x: window.innerWidth / 2 - 112, y: window.innerHeight / 3 },
      onClose: () => {
        if (open) void unmount(menu);
        open = false;
      },
    },
  });
}
