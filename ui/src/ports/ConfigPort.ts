import type { ConfigContext, ConfigSnapshot, EditableLayer } from '../domain/config/snapshot';

export interface ConfigPort {
  /** false なら読むだけ（ブラウザ版のモック） */
  readonly writable: boolean;
  snapshot(ctx: ConfigContext): Promise<ConfigSnapshot>;
  schema(): Promise<Record<string, unknown>>;
  /** その階層のファイルの 1 キーを書き換える。value が null なら消して下の階層に戻す */
  set(layer: EditableLayer, ctx: ConfigContext, key: string[], value: unknown): Promise<void>;
  /** その階層のファイルをエディタで開き、パスを返す */
  open(layer: EditableLayer, ctx: ConfigContext): Promise<string | null>;
  /** 設定ファイルが外から変わったら呼ぶ。戻り値で購読をやめる */
  onChange(listener: () => void): () => void;
}
