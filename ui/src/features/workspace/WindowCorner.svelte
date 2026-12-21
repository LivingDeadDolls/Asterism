<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';

  /**
   * 左サイドバーを閉じたときの窓の左上（タブ列の左端）。窓のドラッグ領域。
   * 信号機ボタン（x 14〜74px、ボタンどうしの間 9px）の分を空け、サイドバーを開くアイコンを置く。
   * アイコンの絵を信号機ボタンの右端から 9px、絵の右端から最初のタブまでを 12px にする
   * （窓の左端から 78px・右 6px は、ボタンの余白 4px と絵の枠の内側の余白 約 1.5px を引いた値。
   * 左には閉じたサイドバーの縦の列（幅 40px。sidebar/SidebarRail）があるので、ここで空けるのは 38px）。
   * タスク専用の別ウィンドウにはサイドバーがないので、信号機ボタンの分の空きだけにする。
   */
  const { ui, commands } = useApp();
</script>

{#if ui.taskWindow}
  <div data-tauri-drag-region class="h-full w-[76px] shrink-0"></div>
{:else}
  <div data-tauri-drag-region class="flex h-full shrink-0 items-center pr-1.5 pl-[38px]">
    <button class="rounded p-1 text-muted hover:bg-raised hover:text-fg" aria-label="サイドバーを開く" title="サイドバーを開く" onclick={() => commands.run('sidebar.toggle')}>
      <Icon name="sidebar-left" />
    </button>
  </div>
{/if}
