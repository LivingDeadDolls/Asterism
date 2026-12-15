import type { DockviewApi, DockviewGroupPanel, IGroupHeaderProps, IHeaderActionsRenderer } from 'dockview-core';
import type { Component } from 'svelte';
import { SvelteMount } from './svelte-mount';

export type HeaderActionProps = { group: DockviewGroupPanel; dock: DockviewApi };

/** タブ列の左端・右端に置く部品（TabActions や、信号機ボタン分の空き）。 */
export class SvelteHeaderActions implements IHeaderActionsRenderer {
  private readonly host;

  constructor(
    private readonly group: DockviewGroupPanel,
    context: Map<unknown, unknown>,
    component: Component<HeaderActionProps>,
    className: string,
  ) {
    this.host = new SvelteMount(component, context, className);
  }

  get element() {
    return this.host.element;
  }

  init(params: IGroupHeaderProps): void {
    this.host.mount({ group: this.group, dock: params.containerApi });
  }

  dispose(): void {
    this.host.dispose();
  }
}
