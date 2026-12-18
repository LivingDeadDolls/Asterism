<script lang="ts">
  import { useApp } from '../../app/context';
  import type { PanelParams } from '../../domain/panel';
  import TerminalPanel from './TerminalPanel.svelte';

  /**
   * 半透明（appearance.translucency.enabled）のオン・オフで、ターミナルの描画を作り直す。
   * xterm.js の allowTransparency は開いた後に変えられないため。シェルは core が持つので、付け直して出力を写し直すだけ
   */
  let params: PanelParams = $props();
  const { config } = useApp();
  const translucent = $derived(config.snapshot?.config.appearance.translucency.enabled ?? false);
</script>

{#key translucent}<TerminalPanel {...params} />{/key}
