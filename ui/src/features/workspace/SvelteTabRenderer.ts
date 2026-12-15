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
    const { kind, taskId } = parameters.params as PanelParams;
    this.host.mount({ kind, taskId, title: parameters.title, close: () => parameters.api.close() });
  }

  dispose(): void {
    this.host.dispose();
  }
}
