import defaults from '../../domain/config/defaults.json';
import schema from '../../domain/config/schema.json';
import type { ConfigSnapshot, ProfileInfo, ResolvedConfig } from '../../domain/config/snapshot';
import type { ConfigPort } from '../../ports/ConfigPort';

/** ブラウザで開いたとき用。既定値を読むだけで保存はできない。 */
export class StaticConfigAdapter implements ConfigPort {
  readonly writable = false;

  async snapshot(): Promise<ConfigSnapshot> {
    return {
      config: structuredClone(defaults) as unknown as ResolvedConfig,
      provenance: {},
      rules: [],
      warnings: [{ layer: null, path: '-', message: 'ブラウザ版のモックです。既定値を表示するだけで、保存はできません（Tauri で起動してください）' }],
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

  async profiles(): Promise<ProfileInfo> {
    return { names: ['default'], current: 'default', active: 'default', repo: null };
  }

  async useProfile(): Promise<void> {
    throw new Error('ブラウザ版では設定プロファイルを切り替えられません');
  }

  async bindProfile(): Promise<void> {
    throw new Error('ブラウザ版では設定プロファイルを関連付けられません');
  }

  async exportProfile(): Promise<string> {
    return '';
  }

  onChange(): () => void {
    return () => {};
  }
}
