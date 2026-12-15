import type { ScmStatus } from '../domain/scm';
import type { Task } from '../domain/task';

export interface ScmPort {
  status(task: Task): Promise<ScmStatus>;
  /** まだ追加していないファイルも含めて全部コミットする。戻り値はコミットのハッシュ */
  commit(task: Task, message: string): Promise<string>;
  /** 今のブランチを origin に push する（追跡するブランチにする。force はしない） */
  push(task: Task): Promise<void>;
}
