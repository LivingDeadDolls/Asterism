import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';

/**
 * グループが配置全体の左上・右上の角にあるか。配置が変わるたびに測り直す。
 * 左上のグループのタブ列には信号機ボタン分の空きを、右上のグループのタブ列にはパネルの開閉アイコンを出すのに使う。
 */
export class GroupCorner {
  topLeft = $state(false);
  topRight = $state(false);
  private readonly off: { dispose(): void };

  constructor(
    private readonly group: DockviewGroupPanel,
    dock: DockviewApi,
  ) {
    this.off = dock.onDidLayoutChange(() => this.measure());
    queueMicrotask(() => this.measure());
  }

  private measure() {
    const root = this.group.element.closest('.dv-dockview');
    if (!root) return;
    const r = root.getBoundingClientRect();
    const g = this.group.element.getBoundingClientRect();
    const near = (a: number, b: number) => Math.abs(a - b) < 2;
    this.topLeft = near(g.top, r.top) && near(g.left, r.left);
    this.topRight = near(g.top, r.top) && near(g.right, r.right);
  }

  dispose() {
    this.off.dispose();
  }
}
