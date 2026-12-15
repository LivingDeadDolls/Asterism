import type { GroupPanelPartInitParameters, IContentRenderer } from 'dockview-core';
import type { Component } from 'svelte';
import type { PanelParams } from '../../domain/panel';
import { SvelteMount } from './svelte-mount';

/** タブの中身。 */
export class SveltePanelRenderer implements IContentRenderer {
  private readonly host: SvelteMount<PanelParams & Record<string, unknown>>;

  constructor(component: Component<PanelParams>, context: Map<unknown, unknown>) {
    this.host = new SvelteMount(component as Component<PanelParams & Record<string, unknown>>, context, 'h-full');
  }

  get element() {
    return this.host.element;
  }

  init(parameters: GroupPanelPartInitParameters): void {
    this.host.mount({ ...(parameters.params as PanelParams), panelId: parameters.api.id });
  }

  dispose(): void {
    this.host.dispose();
  }
}
