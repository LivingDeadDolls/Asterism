import type { GroupPanelPartInitParameters, IContentRenderer } from 'dockview-core';
import type { Component } from 'svelte';
import { uniqueTitle, type PanelParams } from '../../domain/panel';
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
    const api = parameters.api;
    this.host.mount({
      ...(parameters.params as PanelParams),
      panelId: api.id,
      // タブ名を中身から変える（ターミナルが前面のコマンドに追従させる）。最初の名前は引数に残し、配置の保存に乗せる
      tab: {
        title: () => api.title ?? '',
        // 前面のコマンドに追従して付け直しても、ほかのタブと同じ名前にしない（メモの送り先などをタブ名で見分けるため）
        setTitle: (t: string) =>
          api.setTitle(uniqueTitle(t, parameters.containerApi.panels.filter((p) => p.id !== api.id).map((p) => p.title ?? ''))),
        remember: (p: Partial<PanelParams>) => api.updateParameters(p),
        onVisible: (listener: () => void) => {
          const d = api.onDidVisibilityChange((e) => e.isVisible && listener());
          return () => d.dispose();
        },
      },
    });
  }

  dispose(): void {
    this.host.dispose();
  }
}
