/** Timeline のスクロール領域のうち、位置を決めるのに使うところ。 */
export type ScrollBox = Pick<HTMLElement, 'scrollTop' | 'scrollHeight' | 'clientHeight' | 'isConnected'>;

/**
 * Chat のタイムラインのスクロール位置を覚える。一番下にいる間は新しい発言に追従し、上を読んでいる間は動かさない。
 * dockview は裏に回したタブの中身を DOM から外す（onlyWhenVisible）。外れた要素は位置を失い、表に戻すと一番上になるので、
 * 表に戻ったときに、一番下にいたなら一番下へ、上を読んでいたならその位置へ戻す。
 */
export class TimelineScroll {
  /** 一番下にいる（新しい発言に追従する） */
  stick = true;
  private top = 0;

  scrolled(el: ScrollBox) {
    // 外れている間・付け直した直後（高さ 0）は位置を 0 と読むので覚えない
    if (!el.isConnected || el.clientHeight === 0) return;
    this.stick = el.scrollHeight - el.scrollTop - el.clientHeight < 40;
    this.top = el.scrollTop;
  }

  /** 表に戻ったとき */
  restore(el: ScrollBox) {
    if (!el.isConnected) return;
    el.scrollTop = this.stick ? el.scrollHeight : this.top;
  }
}
