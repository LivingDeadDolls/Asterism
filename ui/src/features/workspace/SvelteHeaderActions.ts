import type { DockviewGroupPanel, IGroupHeaderProps, IHeaderActionsRenderer } from 'dockview-core';
import TabActions from './TabActions.svelte';
import { SvelteMount } from './svelte-mount';

/** タブの並びの右端（+ と ⌄）。 */
export class SvelteHeaderActions implements IHeaderActionsRenderer {
  private readonly host;

  constructor(
    private readonly group: DockviewGroupPanel,
    context: Map<unknown, unknown>,
  ) {
    this.host = new SvelteMount(TabActions, context, 'flex h-full items-center pr-1');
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
