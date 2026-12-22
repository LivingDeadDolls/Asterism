<script lang="ts">
  import { FitAddon } from '@xterm/addon-fit';
  import { SearchAddon } from '@xterm/addon-search';
  import { WebglAddon } from '@xterm/addon-webgl';
  import { Terminal } from '@xterm/xterm';
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import { commandName, resumeLine, terminalCommandOf } from '../../domain/agent-command-line';
  import { profileKeyOfCommand } from '../../domain/terminal-provider';
  import { terminalTitle, type PanelParams } from '../../domain/panel';
  import { configContextOf } from '../../domain/task';
  import type { AgentSession } from '../../domain/terminal-saved';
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
  let { taskId, profile, command, launcher, agent: agentKey, panelId, baseTitle, tab }: PanelParams = $props();
  const { ports, tasks, config, ui, commands } = useApp();

  let host: HTMLDivElement;
  let error = $state<string | null>(null);
  /** ⌘F で開く検索（開いている間だけ） */
  let search = $state<SearchAddon | null>(null);
  let searchOpen = $state(false);
  /** 前回（アプリを閉じる前・休止する前）に動いていたエージェント。「再開」を出す */
  let resumable = $state<{ agent: AgentSession; label: string; hibernated: boolean } | null>(null);
  let resume: (fork: boolean) => void = () => {};
  let dismiss: () => void = () => {};

  onMount(() => {
    const task = tasks.byId(taskId);
    // 部品が消えた後に届く書き込みの終わりでも読めるよう、要素は最初に覚えておく（bind:this は消えると null になる）
    const el = host;
    const cfg = config.snapshot?.config;
    if (!task || !cfg || !panelId) return;
    const cssVar = (name: string) => getComputedStyle(document.documentElement).getPropertyValue(name).trim() || undefined;
    // 読み上げの文（xterm の既定は英語）。全ターミナルで共通の値
    Terminal.strings.promptLabel = 'ターミナルの入力';
    Terminal.strings.tooMuchOutput = '出力が多いため読み上げません。行に移動して読んでください';
    const term = new Terminal({
      // 日本語はいつも Asterism CJK（ヒラギノを 2 マスちょうどの幅にしたもの）で
      fontFamily: `${cfg.terminal.font_family ?? cfg.appearance.font_mono}, 'Asterism CJK'`,
      fontSize: cfg.terminal.font_size,
      cursorStyle: cfg.terminal.cursor_style,
      cursorBlink: cfg.terminal.cursor_blink,
      scrollback: cfg.terminal.scrollback,
      // 半透明のときは背景を塗らず、外枠の半透明の面を見せる（オフのときは遅くしないよう不透明のまま）。切り替えは TerminalPanelHost が作り直す
      allowTransparency: cfg.appearance.translucency.enabled,
      theme: {
        background: cfg.appearance.translucency.enabled ? 'rgba(0, 0, 0, 0)' : cssVar('--a-panel'),
        // 文字とカーソルもテーマの色に（xterm の既定は白なので、ライトテーマで白地に白文字になっていた）
        foreground: cssVar('--a-fg'),
        cursor: cssVar('--a-fg'),
      },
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
    void ports.taskInfo.info(task).then((i) => (worktree = i.location ?? null), (e) => console.error(e));
    const links = installLinks(term, {
      openUrl: (url) => void ports.desktop.openUrl(url).catch((e) => console.error(e)),
      openFile: (path, line) => commands.run('file.open', { path, ...(line ? { line } : {}) }),
      worktree: () => worktree,
    });
    // ⌘V で画像だけが入っているときは、保存してパスを入力する
    const offPaste = installImagePaste(host, { save: (b, m) => ports.desktop.saveImage(b, m), type: (t) => shell?.write(t) });
    // WebGL で描く（ブロック文字・罫線は xterm.js が自分で描くので、行の高さに関係なくすき間なくつながる）。
    // 使えない・途中で失われたときは DOM の描画に戻す。
    // shortcut: 半透明のときは DOM で描く（@xterm/addon-webgl 0.19 は allowTransparency のとき、薄い文字（SGR 2）の後ろを不透明な背景色で塗る）。
    // WebKit ではブロック文字の行にすき間が出るかもしれず、重い出力では遅い。addon-webgl がこれを直したら WebGL に戻す
    if (!cfg.appearance.translucency.enabled) try {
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
    let shell: TerminalSession | null = null;
    let exited = false;
    let disposed = false;
    // 今までの出力（付けたときに届く。前に残した出力も含む）を写している間は、中の問い合わせ（端末の種類など）に
    // xterm.js が答えた分をシェルに送らない（答えがプロンプトに打たれてしまうため）
    let replaying = false;
    const input = term.onData((d) => !replaying && shell?.write(d));
    const resized = term.onResize(({ cols, rows }) => shell?.resize(cols, rows));
    const label = (agent: string) => ({ claude: 'Claude Code', codex: 'Codex' })[agent] ?? agent;
    /** シェルを開く（付け直す）。休止から再開するときは、続きから起動するコマンドを run にして開き直す */
    const start = (run: string | undefined) =>
      void ports.terminal
        .open(
          task,
          // 起動項目から開いたタブは、その項目の環境変数を足す（付け直しでも同じ値）
          { panel: panelId, profile: name, program: p?.command ?? '/bin/zsh', args: p?.args ?? ['-l'], run, env: launcher ? cfg.layout.menus.launchers.find((l) => l.id === launcher)?.env : undefined, agent: agentKey, cols: term.cols, rows: term.rows },
          {
            // 見えているのに描画が止まったままなら描き直す（タブを付け直した後に xterm.js が再開しないことがある）
            data: (chunk, replay) => {
              if (replay) replaying = true;
              term.write(chunk, () => {
                if (replay) replaying = false;
                if (el.isConnected && el.offsetWidth > 0) repaintIfPaused(term);
              });
            },
            status: (fg) => {
              ui.terminalForeground.set(panelId, fg);
              // 起動項目のタブは起動項目の名前のまま（見出しと同じ名前で見分ける）。今の名前で付け直すのは、前の版で同じ名前のまま
              // 保存したタブに番号を付けるため（setTitle がほかのタブと重なる名前に番号を付ける）
              if (launcher) tab?.setTitle(tab.title());
              else tab?.setTitle(terminalTitle(base, fg, config.snapshot?.config.terminal.tab_title ?? '{command}', name));
            },
            // アプリを閉じる前・休止する前にエージェントが動いていたなら「再開」を出す（自分で続きを起動したときは出さない）
            resumable: (r) => {
              resumable = r && !run ? { agent: r.agent, label: label(r.agent.agent), hibernated: r.hibernated } : null;
              // エージェントの履歴に無いセッション（発言せずに閉じたもの）は続きから始められないので、「再開」を出さない
              const id = r && !run ? r.agent.id : undefined;
              if (id)
                void ports.taskInfo
                  .info(task)
                  .then((i) => ports.core.run('agentHistory.list', { cwd: i.location, limit: 10000 }) as Promise<{ id: string }[]>)
                  .then((found) => {
                    if (found.some((f) => f.id === id) || resumable?.agent.id !== id) return;
                    resumable = null;
                    shell?.clearResumable();
                  })
                  .catch(() => {});
            },
            exit: () => {
              exited = true;
              // 休止で止めたのなら「再開」を出す。そうでなければ、シェルが終わったと知らせる
              void ports.terminal.saved(task, panelId).then((saved) => {
                if (saved?.hibernated && saved.agent) {
                  resumable = { agent: saved.agent, label: label(saved.agent.agent), hibernated: true };
                  term.write('\r\n\x1b[2m[しばらく使用されていなかったため休止しました。上の「続きから再開」で再開できます]\x1b[0m\r\n');
                } else term.write('\r\n\x1b[2m[シェルが終了しました。タブを閉じて開き直してください]\x1b[0m\r\n');
              });
            },
          },
        )
        .then((s) => {
          if (disposed) return s.detach();
          shell?.detach();
          shell = s;
          // 自分で続きを起動したなら、出していた「再開」は core の側でも消す
          if (run) s.clearResumable();
          exited = false;
          ui.terminalBusy.set(panelId, () => s.busy());
          // 動いているシェルに付け直したときは、シェルの大きさがこのタブと違うことがあるので、必ず送る
          s.resize(term.cols, term.rows);
        })
        .catch((e) => (error = e instanceof Error ? e.message : String(e)));
    start(command && ui.freshTerminals.delete(`${taskId}\n${panelId}`) ? command : undefined);
    // 「再開」: シェルが動いていればそこで続きを起動し、休止で止めたのならシェルを開き直して起動する
    resume = async (fork) => {
      const r = resumable;
      if (!r) return;
      let launch;
      try {
        // 再開するエージェント（タスクのエージェントと違うことがある）の上書きで読む
        // パネルのキーは、そのプロファイルのコマンドが再開するエージェントと同じときだけ使う（タブで別のエージェントを手で動かしたこともある）
        const profiles = config.snapshot?.config.agents.profiles;
        const own = agentKey && commandName(terminalCommandOf(profiles?.[agentKey], agentKey)) === r.agent.agent;
        launch = await config.terminalLaunchOf({ ...configContextOf(tasks.byId(taskId)), agent: own ? agentKey : profileKeyOfCommand(r.agent.agent, profiles) });
      } catch (e) {
        error = `設定を読み込めないため再開しません: ${e instanceof Error ? e.message : String(e)}`;
        return;
      }
      if (resumable !== r) return;
      const line = resumeLine(r.agent.agent, r.agent.id, fork, launch.mode, !!tasks.byId(taskId)?.launch?.deferred, launch.mcp);
      if (!line) return;
      resumable = null;
      if (shell && !exited) {
        shell.clearResumable();
        shell.write(`${line}\r`);
      } else {
        // 休止で止めたシェルは開き直す。前の出力は core が新しいシェルの出力の先頭に写して渡すので、画面は消してから受ける
        term.reset();
        start(line);
      }
      host.querySelector<HTMLTextAreaElement>('textarea')?.focus();
    };

    dismiss = () => {
      resumable = null;
      shell?.clearResumable();
    };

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

<div class="a-see-through relative flex h-full flex-col bg-panel p-2">
  <!-- 前回動いていたエージェントの「再開」（アプリを閉じる前・休止する前。押すまでエージェントは動かさない） -->
  {#if resumable}
    <div class="mb-1.5 flex shrink-0 items-center gap-2 rounded-md border border-line bg-raised px-2.5 py-1.5 text-xs" role="status">
      <span class="min-w-0 flex-1 truncate">
        {resumable.hibernated ? `しばらく使用されていなかったため、${resumable.label} を休止しました` : `前回、${resumable.label} が実行中でした`}
      </span>
      <button class="rounded bg-accent px-2 py-0.5 font-semibold text-bg" onclick={() => resume(false)}>続きから再開</button>
      <button class="rounded border border-line px-2 py-0.5" onclick={() => resume(true)} title="同じ会話から分岐した別のセッションとして開始します">分岐して開始</button>
      <button class="rounded p-0.5 text-muted hover:text-fg" aria-label="再開しない" title="再開しない" onclick={() => dismiss()}>
        <svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
      </button>
    </div>
  {/if}
  <div bind:this={host} class="min-h-0 flex-1"></div>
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
