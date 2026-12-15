import type { RepoRef } from '../domain/task';

/** サイドバーに並べるプロジェクト（リポジトリ）の一覧。 */
export interface ProjectPort {
  list(): Promise<RepoRef[]>;
  /** フォルダをプロジェクトとして足す。すでにあれば今あるものを返す */
  add(root: string): Promise<RepoRef>;
  /** 一覧から外す（フォルダには触らない） */
  remove(repo: RepoRef): Promise<void>;
}
