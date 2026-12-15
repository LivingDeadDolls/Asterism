import { getContext, setContext } from 'svelte';
import type { Layer } from '../../domain/config/snapshot';
import type { Schema } from './schema';

/** 右の説明欄に出す設定項目。 */
export interface InspectedField {
  /** `terminal.font_size` のようなキー */
  path: string;
  schema: Schema;
  value: unknown;
  from?: Layer;
}

/** 説明欄に出す項目を決める。マウスを乗せている項目を優先し、なければ最後に選んだ（クリック・フォーカスした）項目。 */
export class SettingsInspector {
  selected = $state<InspectedField | null>(null);
  hovered = $state<InspectedField | null>(null);
  shown = $derived(this.hovered ?? this.selected);

  reset() {
    this.selected = null;
    this.hovered = null;
  }
}

const KEY = Symbol('settings-inspector');
export const provideInspector = (i: SettingsInspector) => setContext(KEY, i);
export const useInspector = () => getContext<SettingsInspector | undefined>(KEY);
