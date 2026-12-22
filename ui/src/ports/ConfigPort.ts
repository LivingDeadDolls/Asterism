import type { ConfigContext, ConfigSnapshot, EditableLayer, ProfileInfo } from '../domain/config/snapshot';

export interface ConfigPort {
  /** false なら読むだけ（ブラウザ版のモック） */
  readonly writable: boolean;
  snapshot(ctx: ConfigContext): Promise<ConfigSnapshot>;
  schema(): Promise<Record<string, unknown>>;
  /**
   * その階層のファイルの 1 キーを書き換える。value が null なら消して下の階層に戻す。
   * version は読んだときのファイルの版（番号で配列の要素を書くとき、今のファイルと違えば書かずにエラー）
   */
  set(layer: EditableLayer, ctx: ConfigContext, key: string[], value: unknown, version?: string): Promise<void>;
  /** その階層のファイルをエディタで開き、パスを返す */
  open(layer: EditableLayer, ctx: ConfigContext): Promise<string | null>;
  /** 設定プロファイル（グローバル階層のファイル。既定は config.toml、ほかは profiles/<名前>.toml） */
  profiles(ctx: ConfigContext): Promise<ProfileInfo>;
  /** 今の設定プロファイルを変える（全ウィンドウが読み直す） */
  useProfile(name: string): Promise<void>;
  /** 文脈のリポジトリに設定プロファイルを結び付ける。null で外す */
  bindProfile(ctx: ConfigContext, name: string | null): Promise<void>;
  /** 設定プロファイルのファイルの中身（TOML） */
  exportProfile(name: string): Promise<string>;
  /** 設定ファイルが外から変わったら呼ぶ。戻り値で購読をやめる */
  onChange(listener: () => void): () => void;
}
