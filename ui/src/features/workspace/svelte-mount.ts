import { mount, unmount, type Component } from 'svelte';

/** dockview の部品（タブ・パネル・ヘッダーの操作欄）に Svelte コンポーネントを載せる共通部分。context は親から引き継ぐ。 */
export class SvelteMount<P extends Record<string, unknown>> {
  readonly element = document.createElement('div');
  private instance?: ReturnType<typeof mount>;

  constructor(
    private readonly component: Component<P>,
    private readonly context: Map<unknown, unknown>,
    className = '',
  ) {
    this.element.className = className;
  }

  mount(props: P): void {
    this.instance = mount(this.component, { target: this.element, props, context: this.context });
  }

  dispose(): void {
    if (this.instance) void unmount(this.instance);
  }
}
