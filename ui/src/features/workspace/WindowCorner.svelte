<script lang="ts">
  import { useApp } from '../../app/context';

  /**
   * 左サイドバーを閉じたときの窓の左上（タブ列の左端）の、信号機ボタン（窓の左端から 14〜74px）分の空き。窓のドラッグ領域。
   * 左には閉じたサイドバーの縦の列（幅 40px。sidebar/SidebarRail）があるので、信号機ボタンの右端から 12px 空ける分の 46px にする。
   * タスク専用の別ウィンドウには縦の列がないので、窓の左端から 76px。
   */
  const { ui } = useApp();
</script>

<div data-tauri-drag-region class="h-full shrink-0 {ui.taskWindow ? 'w-[76px]' : 'w-[46px]'}"></div>
