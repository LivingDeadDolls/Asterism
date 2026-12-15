import type { DockviewGroupPanel } from 'dockview-core';

/** グループのタブの並びが入りきらず、あふれているか。大きさとタブの増減のたびに測り直す。 */
export class TabsOverflow {
  overflowing = $state(false);
  /** 開いているタブの数（あふれたときにボタンに出す） */
  count = $state(0);
  private readonly resize: ResizeObserver;
  private readonly mutation: MutationObserver;

  constructor(group: DockviewGroupPanel) {
    const measure = () => {
      const tabs = group.element.querySelector<HTMLElement>('.dv-tabs-container');
      this.overflowing = !!tabs && tabs.scrollWidth > tabs.clientWidth + 1;
      this.count = group.panels.length;
    };
    this.resize = new ResizeObserver(measure);
    this.mutation = new MutationObserver(measure);
    queueMicrotask(() => {
      const tabs = group.element.querySelector<HTMLElement>('.dv-tabs-container');
      if (!tabs) return;
      this.resize.observe(tabs);
      this.mutation.observe(tabs, { childList: true, subtree: true });
      measure();
    });
  }

  dispose() {
    this.resize.disconnect();
    this.mutation.disconnect();
  }
}
