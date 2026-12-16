import type { Terminal } from '@xterm/xterm';

/**
 * xterm.js は、見えない間は描画を止める（IntersectionObserver）。dockview がタブを付け直して見えるようになっても、WKWebView では
 * その合図が来ないことがあり、出力が描かれないまま残っていた（大きさが変わるまで）。止めている印を外し、止めている間に預けた
 * 大きさの変更を先に済ませてから、見えている行を描き直す。
 * Orca（MIT、stablyai/orca の terminal-render-pause-release.ts）が同じ問題に当てている直し方にならった。
 * shortcut: xterm.js の内部（`_core._renderService`）に触る。xterm.js を上げたら、この名前がまだあるかを確かめる（無ければ何もしない）
 */
type RenderService = {
  _isPaused?: boolean;
  _needsFullRefresh?: boolean;
  _pausedResizeTask?: { flush?: () => void };
  refreshRows?: (start: number, end: number, sync?: boolean) => void;
};

/** 止まっていれば描き直して true。止まっていない・内部が見つからなければ false（ふつうの描画に任せる）。 */
export function repaintIfPaused(term: Terminal): boolean {
  const service = (term as unknown as { _core?: { _renderService?: RenderService } })._core?._renderService;
  if (!service?.refreshRows || service._isPaused !== true || term.rows < 1) return false;
  service._isPaused = false;
  service._needsFullRefresh = false;
  try {
    service._pausedResizeTask?.flush?.();
    service.refreshRows(0, term.rows - 1, true);
    return true;
  } catch {
    return false;
  }
}
