import type { IWatermarkRenderer, WatermarkRendererInitParameters } from 'dockview-core';
import EmptyWorkspace from './EmptyWorkspace.svelte';
import { SvelteMount } from './svelte-mount';

/** タブを全部閉じたときに dockview が出す表示。 */
export class SvelteWatermark implements IWatermarkRenderer {
  private readonly host;

  constructor(context: Map<unknown, unknown>) {
    this.host = new SvelteMount(EmptyWorkspace, context, 'h-full');
  }

  get element() {
    return this.host.element;
  }

  init(params: WatermarkRendererInitParameters): void {
    this.host.mount({ dock: params.containerApi });
  }

  dispose(): void {
    this.host.dispose();
  }
}
