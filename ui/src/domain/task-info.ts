/** タスク（またはプロジェクトそのもの）がどこで動いているか。 */
export interface TaskInfo {
  branch: string;
  /** ワークツリーの名前（プロジェクトそのものなら main = リポジトリ本体） */
  worktree: string;
  /** フォルダのパス */
  location: string;
  machine: { name: string; kind: 'local' | 'remote' };
}
