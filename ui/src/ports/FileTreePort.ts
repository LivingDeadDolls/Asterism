import type { FileNode } from '../domain/files';
import type { Task } from '../domain/task';

export interface FileTreePort {
  tree(task: Task): Promise<FileNode[]>;
  /** 作業ツリーの一番上の絶対パス。本物の作業ツリーを持たない（見本のタスク・ブラウザ版）なら null */
  root(task: Task): Promise<string | null>;
  /** 空のファイル（`folder` なら空のフォルダ）を作る。`path` は作業ツリーからの相対パス。あれば断る */
  create(task: Task, path: string, folder: boolean): Promise<void>;
  /** 名前を変える（作業ツリーからの相対パス）。移す先にあれば断る */
  rename(task: Task, from: string, to: string): Promise<void>;
}
