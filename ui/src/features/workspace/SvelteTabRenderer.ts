import type { ITabRenderer, TabPartInitParameters } from 'dockview-core';
import type { PanelParams } from '../../domain/panel';
import PanelTab from './PanelTab.svelte';
import { SvelteMount } from './svelte-mount';

/** タブの見出し（線画アイコン + 名前 + ×）。 */
export class SvelteTabRenderer implements ITabRenderer {
  private readonly host;

  constructor(context: Map<unknown, unknown>) {
    this.host = new SvelteMount(PanelTab, context, 'h-full');
  }

  get element() {
    return this.host.element;
  }

  init(parameters: TabPartInitParameters): void {
    const { kind, taskId, launcher } = parameters.params as PanelParams;
    const api = parameters.api;
    // 開いた後の名前の変化（setTitle）も追う。dockview は既定のタブでしか名前を描き直さないため
    const onTitle = (set: (t: string) => void) => {
      const d = api.onDidTitleChange((e) => set(e.title));
      return () => d.dispose();
    };
    // タブは別のタブ列へ動かせるので、右クリックしたときのタブ列を読む
    this.host.mount({ kind, taskId, launcher, title: parameters.title, panelId: api.id, groupId: () => api.group.id, onTitle });
  }

  dispose(): void {
    this.host.dispose();
  }
}
