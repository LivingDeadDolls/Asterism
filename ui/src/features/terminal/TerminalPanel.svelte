<script lang="ts">
  import { FitAddon } from '@xterm/addon-fit';
  import { Terminal } from '@xterm/xterm';
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import type { PanelParams } from '../../domain/panel';

  let { taskId, profile, command, panelId }: PanelParams = $props();
  const { ports, tasks, config, ui } = useApp();

  let host: HTMLDivElement;

  onMount(() => {
    const task = tasks.byId(taskId);
    const cfg = config.snapshot?.config;
    if (!task || !cfg) return;
    // WebGL の描画は WKWebView で壊れる既知の問題があるので、既定の DOM 描画のまま使う
    const term = new Terminal({
      fontFamily: cfg.terminal.font_family ?? cfg.appearance.font_mono,
      fontSize: cfg.terminal.font_size,
      cursorStyle: cfg.terminal.cursor_style,
      cursorBlink: cfg.terminal.cursor_blink,
      scrollback: cfg.terminal.scrollback,
      theme: { background: getComputedStyle(document.documentElement).getPropertyValue('--a-panel').trim() || undefined },
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(host);
    fit.fit();
    const shell = ports.terminal.open(task, (data) => term.write(data), { profile, command });
    if (panelId) ui.terminalBusy.set(panelId, () => shell.busy());
    const input = term.onData((d) => shell.write(d));
    const selection = term.onSelectionChange(() => {
      if (config.snapshot?.config.terminal.copy_on_select && term.hasSelection()) void navigator.clipboard.writeText(term.getSelection());
    });
    const ro = new ResizeObserver(() => fit.fit());
    ro.observe(host);
    return () => {
      ro.disconnect();
      input.dispose();
      selection.dispose();
      if (panelId) ui.terminalBusy.delete(panelId);
      shell.close();
      term.dispose();
    };
  });
</script>

<div class="h-full bg-panel p-2"><div bind:this={host} class="h-full"></div></div>
