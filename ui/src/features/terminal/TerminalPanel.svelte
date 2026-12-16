<script lang="ts">
  import { FitAddon } from '@xterm/addon-fit';
  import { SearchAddon } from '@xterm/addon-search';
  import { WebglAddon } from '@xterm/addon-webgl';
  import { Terminal } from '@xterm/xterm';
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import { terminalTitle, type PanelParams } from '../../domain/panel';
  import type { TerminalSession } from '../../ports/TerminalPort';
  import { evenCellWidth } from './even-cell-width';
  import { repaintIfPaused } from './render-pause';
  import { installImagePaste } from './terminal-image-paste';
  import { installLinks } from './terminal-links';
  import TerminalSearch from './TerminalSearch.svelte';

  /**
   * ターミナルのタブ。シェルの持ち主は core（タスクとパネルごと）で、この部品はそれに付けて写すだけ。
   * 部品が消える（タスクの切り替え・配置の作り直し）ときは外すだけで止めない。止めるのはタブを閉じたとき（Workspace）。
   * 保存した command を流すのは、明示の操作でこのパネルを作った 1 回だけ（ui.freshTerminals の印。復元では流さない）。
   */
  let { taskId, profile, command, launcher, panelId, baseTitle, tab }: PanelParams = $props();
  const { ports, tasks, config, ui, commands } = useApp();

  let host: HTMLDivElement;
  let error = $state<string | null>(null);
  /** ⌘F で開く検索（開いている間だけ） */
  let search = $state<SearchAddon | null>(null);
  let searchOpen = $state(false);

  onMount(() => {
    const task = tasks.byId(taskId);
    const cfg = config.snapshot?.config;
    if (!task || !cfg || !panelId) return;
    const term = new Terminal({
      // 日本語はいつも Asterism CJK（ヒラギノを 2 マスちょうどの幅にしたもの）で
      fontFamily: `${cfg.terminal.font_family ?? cfg.appearance.font_mono}, 'Asterism CJK'`,
      fontSize: cfg.terminal.font_size,
      cursorStyle: cfg.terminal.cursor_style,
      cursorBlink: cfg.terminal.cursor_blink,
      scrollback: cfg.terminal.scrollback,
      theme: { background: getComputedStyle(document.documentElement).getPropertyValue('--a-panel').trim() || undefined },
      // 検索で一致したところに色を付ける（decorations）のに要る
      allowProposedApi: true,
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    const finder = new SearchAddon();
    term.loadAddon(finder);
    search = finder;
    term.open(host);
    // ⌘F はこのターミナルにフォーカスがあるときだけ（アプリ全体のキー割り当てには載せない）
    term.attachCustomKeyEventHandler((e) => {
      if (e.type !== 'keydown' || !e.metaKey || e.shiftKey || e.altKey || e.ctrlKey || e.key.toLowerCase() !== 'f') return true;
      searchOpen = true;
      return false;
    });
    // URL とファイルのパスをクリックで開く。パスはワークツリーからの相対で file.open に渡す
    let worktree: string | null = null;
    void ports.taskInfo.info(task).then((i) => (worktree = i.location ?? null));
    const links = installLinks(term, {
      openUrl: (url) => void ports.desktop.openUrl(url).catch((e) => console.error(e)),
      openFile: (path, line) => commands.run('file.open', { path, ...(line ? { line } : {}) }),
      worktree: () => worktree,
    });
    // ⌘V で画像だけが入っているときは、保存してパスを入力する
    const offPaste = installImagePaste(host, { save: (b, m) => ports.desktop.saveImage(b, m), type: (t) => shell?.write(t) });
    // WebGL で描く（ブロック文字・罫線は xterm.js が自分で描くので、行の高さに関係なくすき間なくつながる）。
    // 使えない・途中で失われたときは DOM の描画に戻す
    try {
      const webgl = new WebglAddon();
      webgl.onContextLoss(() => webgl.dispose());
      evenCellWidth(term);
      term.loadAddon(webgl);
    } catch (e) {
      console.warn('WebGL で描けないので DOM で描きます', e);
    }
    fit.fit();

    const name = profile ?? cfg.terminal.default_profile;
    // 前面のコマンドに追従させる前のタブ名。初めて付けたときに引数に残す（追従した名前のまま保存されても戻せるように）
    const base = baseTitle ?? tab?.title() ?? name;
    if (!baseTitle) tab?.remember({ baseTitle: base });
    const p = cfg.terminal.profiles[name];
    const run = command && ui.freshTerminals.delete(`${taskId}\n${panelId}`) ? command : undefined;
    let shell: TerminalSession | null = null;
    let disposed = false;
    const input = term.onData((d) => shell?.write(d));
    const resized = term.onResize(({ cols, rows }) => shell?.resize(cols, rows));
    void ports.terminal
      .open(
        task,
        // ⌄ の列から開いたタブは、そのユーザーコマンドの環境変数を足す（付け直しでも同じ値）
        { panel: panelId, profile: name, program: p?.command ?? '/bin/zsh', args: p?.args ?? ['-l'], run, env: launcher ? cfg.layout.menus.launchers.find((l) => l.id === launcher)?.env : undefined, cols: term.cols, rows: term.rows },
        {
          // 見えているのに描画が止まったままなら描き直す（タブを付け直した後に xterm.js が再開しないことがある）
          data: (chunk) => term.write(chunk, () => void (host.isConnected && host.offsetWidth > 0 && repaintIfPaused(term))),
          status: (fg) => {
            ui.terminalForeground.set(panelId, fg);
            tab?.setTitle(terminalTitle(base, fg, config.snapshot?.config.terminal.tab_title ?? '{command}', name));
          },
          exit: () => term.write('\r\n\x1b[2m[シェルが終わりました。タブを閉じて開き直してください]\x1b[0m\r\n'),
        },
      )
      .then((s) => {
        if (disposed) return s.detach();
        shell = s;
        ui.terminalBusy.set(panelId, () => s.busy());
        // 動いているシェルに付け直したときは、シェルの大きさがこのタブと違うことがあるので、必ず送る
        s.resize(term.cols, term.rows);
      })
      .catch((e) => (error = e instanceof Error ? e.message : String(e)));

    const selection = term.onSelectionChange(() => {
      if (config.snapshot?.config.terminal.copy_on_select && term.hasSelection()) void navigator.clipboard.writeText(term.getSelection());
    });
    const ro = new ResizeObserver(() => fit.fit());
    const offVisible = tab?.onVisible(() =>
      requestAnimationFrame(() => {
        fit.fit();
        repaintIfPaused(term);
      }),
    );
    ro.observe(host);
    return () => {
      disposed = true;
      ro.disconnect();
      offVisible?.();
      input.dispose();
      resized.dispose();
      selection.dispose();
      links.dispose();
      offPaste();
      ui.terminalBusy.delete(panelId);
      ui.terminalForeground.delete(panelId);
      shell?.detach();
      term.dispose();
    };
  });
</script>

<div class="relative h-full bg-panel p-2">
  <div bind:this={host} class="h-full"></div>
  {#if searchOpen && search}
    <TerminalSearch
      {search}
      onClose={() => {
        searchOpen = false;
        host.querySelector<HTMLTextAreaElement>('textarea')?.focus();
      }}
    />
  {/if}
  {#if error}<p class="absolute inset-x-2 bottom-2 rounded bg-err/15 px-2 py-1 text-xs text-err" role="alert">ターミナルを開けません: {error}</p>{/if}
</div>
