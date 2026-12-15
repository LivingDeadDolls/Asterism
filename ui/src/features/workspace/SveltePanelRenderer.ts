import type { GroupPanelPartInitParameters, IContentRenderer } from 'dockview-core';
import { mount, unmount, type Component } from 'svelte';
import type { PanelParams } from '../../domain/panel';

/** dockview のパネルの中に Svelte コンポーネントを載せる。context は親から引き継ぐ。 */
export class SveltePanelRenderer implements IContentRenderer {
  readonly element = document.createElement('div');
  private instance?: ReturnType<typeof mount>;

  constructor(
    private readonly component: Component<PanelParams>,
    private readonly context: Map<unknown, unknown>,
  ) {
    this.element.style.height = '100%';
  }

  init(parameters: GroupPanelPartInitParameters): void {
    const props = parameters.params as unknown as PanelParams;
    this.instance = mount(this.component, { target: this.element, props, context: this.context });
  }

  dispose(): void {
    if (this.instance) void unmount(this.instance);
  }
}
