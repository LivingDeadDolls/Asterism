import type { ApprovalRule, Config } from './types.gen';
import type { Resolved } from './resolved';

export type Layer = 'default' | 'global' | 'repo' | 'task';
export const EDITABLE_LAYERS = ['global', 'repo', 'task'] as const satisfies readonly Layer[];
export type EditableLayer = (typeof EDITABLE_LAYERS)[number];

export type ResolvedConfig = Resolved<Config>;

export interface ScopedRule {
  layer: Layer;
  index: number;
  rule: ApprovalRule;
}

export interface ConfigWarning {
  layer: Layer | null;
  path: string;
  message: string;
}

/** Rust の asterism_config::snapshot::ConfigSnapshot と同じ形。 */
export interface ConfigSnapshot {
  config: ResolvedConfig;
  /** `a.b.c` / `a.b[0]` → その値を決めた階層 */
  provenance: Record<string, Layer>;
  rules: ScopedRule[];
  warnings: ConfigWarning[];
  /** 書き込める階層ごとの、読んだときのファイルの版。番号で配列の要素を書くときに渡す（古い画面から別の要素を書き換えないように） */
  versions?: Partial<Record<Layer, string>>;
}

/** どのリポジトリ・タスクの設定を読むか。 */
export interface ConfigContext {
  repoRoot?: string;
  repoName?: string;
  task?: string;
  /** 開いているタスクのエージェント。あれば agents.profiles.<名前>.overrides を重ねる */
  agent?: string;
}

/** 設定プロファイル（グローバル階層のファイルの切り替え）の一覧と、どれを使っているか。 */
export interface ProfileInfo {
  names: string[];
  /** この文脈で使っているもの */
  current: string;
  /** 今のプロファイル（リポジトリの結び付けを除く） */
  active: string;
  /** この文脈のリポジトリに結び付けたもの */
  repo: string | null;
}
