export interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/**
 * below-start: 基準の下に、左端をそろえて右下へ。below-end: 基準の下に、右端をそろえて左下へ。
 * left-start / right-start: 基準（親メニューの項目）の左・右に、上端をそろえて開く（サブメニュー用）。
 */
export type Placement = 'below-start' | 'below-end' | 'left-start' | 'right-start';

/** メニューの枠と上の余白の分（py-1 + 枠線）。サブメニューの最初の項目を親の項目の高さにそろえるために引く */
const MENU_INSET = 5;

/**
 * 右に開くサブメニュー（right-start）が boundary の右端からはみ出す分。親メニューをこの分だけ左にずらすと、
 * 親とサブメニューが両方とも内側に収まる（親の左端は boundary の内側で止める）。
 */
export function submenuOverflow(parent: Box, subWidth: number, boundary: Box, gap = 4): number {
  const over = parent.right + subWidth - (boundary.right - gap);
  return Math.max(0, Math.min(over, parent.left - (boundary.left + gap)));
}

/** メニューを置く位置。はみ出すときは boundary（メイン領域など）の内側に押し戻す。 */
export function placeMenu(anchor: Box, size: { width: number; height: number }, placement: Placement, boundary: Box, gap = 4) {
  let left: number;
  let top: number;
  switch (placement) {
    case 'below-start':
      [left, top] = [anchor.left, anchor.bottom + gap];
      break;
    case 'below-end':
      [left, top] = [anchor.right - size.width, anchor.bottom + gap];
      break;
    case 'left-start':
      [left, top] = [anchor.left - size.width, anchor.top - MENU_INSET];
      break;
    case 'right-start':
      [left, top] = [anchor.right, anchor.top - MENU_INSET];
      break;
  }
  const clamp = (v: number, min: number, max: number) => Math.max(min, Math.min(v, max));
  return {
    left: clamp(left, boundary.left + gap, boundary.right - size.width - gap),
    top: clamp(top, boundary.top + gap, boundary.bottom - size.height - gap),
  };
}
