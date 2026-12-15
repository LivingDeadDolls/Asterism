import defaults from '../../domain/config/defaults.json';
import schema from '../../domain/config/schema.json';
import type { ConfigSnapshot, ResolvedConfig } from '../../domain/config/snapshot';
import type { ConfigPort } from '../../ports/ConfigPort';

/** ブラウザで開いたとき用。既定値を読むだけで保存はできない。 */
export class StaticConfigAdapter implements ConfigPort {
  readonly writable = false;

  async snapshot(): Promise<ConfigSnapshot> {
    return {
      config: structuredClone(defaults) as unknown as ResolvedConfig,
      provenance: {},
      rules: [],
      warnings: [{ layer: null, path: '-', message: 'ブラウザ版のモックです。既定値の表示だけで、保存はできません（Tauri で起動してください）' }],
    };
  }

  async schema(): Promise<Record<string, unknown>> {
    return schema;
  }

  async set(): Promise<void> {
    throw new Error('ブラウザ版では保存できません');
  }

  async open(): Promise<string | null> {
    return null;
  }

  onChange(): () => void {
    return () => {};
  }
}
