import type { Terminal } from '@xterm/xterm';

/**
 * WebGL の描画は、ます目の幅を「文字の幅 × 画素の比」の切り捨てで決める（例: Menlo 13px で 15 画素）。幅が奇数だと、
 * 半分・4 分の 1 のブロック文字（▛ ▜ ▐ ▌ など）の境目が 0.5 画素に来て、両側の縁がにじみ、すき間の線に見える。
 * 奇数なら字間を 1 画素足して偶数にする（WebGL では letterSpacing は画素の数として足される）。
 * WebGL を読み込む前に呼ぶ（読み込んだ後に字間を変えると描画が止まった）。
 * shortcut: xterm.js の内部（`_core._charSizeService`）を読み、開いたときに 1 回だけ決める。画素の比が違う画面へ
 * 移したときやフォントの大きさを変えたときは決め直さない。すき間が出たらその時に見直す
 */
export function evenCellWidth(term: Terminal, devicePixelRatio = window.devicePixelRatio): void {
  const width = (term as unknown as { _core?: { _charSizeService?: { width?: number } } })._core?._charSizeService?.width;
  if (!width || term.options.letterSpacing) return;
  if (Math.floor(width * devicePixelRatio) % 2 === 1) term.options.letterSpacing = 1;
}
