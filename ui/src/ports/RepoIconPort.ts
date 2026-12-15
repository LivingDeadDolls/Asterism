import type { RepoRef } from '../domain/task';

/** リポジトリのアイコン（data URL）。設定の project.icon が優先、なければ favicon やロゴを自動で探す。 */
export interface RepoIconPort {
  icon(repo: RepoRef): Promise<string | null>;
}
