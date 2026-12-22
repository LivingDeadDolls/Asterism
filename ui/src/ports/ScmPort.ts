import type { NewPullRequest, PullRequest } from '../domain/pr';
import type { CiCheck, ConflictTake, ScmStatus } from '../domain/scm';
import type { Task } from '../domain/task';

export interface ScmPort {
  status(task: Task): Promise<ScmStatus>;
  /**
   * コミットする。all なら、まだ追加していないファイルも含めて全部（false ならステージ済みだけ）。
   * amend なら直前のコミットを直す（メッセージが空なら直前のまま）。stagedId（画面が読んだ status の印）を渡すと、
   * 今のステージ済みと違うとき（ターミナルで git add・git reset・git rm されたとき）はコミットせずに断る。戻り値はコミットのハッシュ
   */
  commit(task: Task, message: string, opts?: { all?: boolean; amend?: boolean; stagedId?: string }): Promise<string>;
  /** ファイル（作業ツリーからの相対パス）をステージする（stage が false ならステージを外す。変更は残す） */
  stage(task: Task, files: string[], stage: boolean): Promise<void>;
  /** 今のコミットの CI の結果（ワークフローごとに最後の実行。push していなければ空。GitHub に聞く） */
  checks(task: Task): Promise<CiCheck[]>;
  /**
   * ステージ済み（無ければ全部）の変更から、コミットのメッセージを作る（コミットはしない）。command は設定 `scm.commit_message.command`、
   * exclude は中身を渡さないファイルの glob。数十秒かかることがある
   */
  commitMessage(task: Task, opts: { command: string; exclude: string[] }): Promise<string>;
  /** 衝突したファイルを片方の版にする（消える変更があるので、呼ぶ前に確かめる）か、今のファイルを解決済みにする */
  resolve(task: Task, file: string, take: ConflictTake, operationId?: string): Promise<void>;
  /** 途中の merge・rebase・cherry-pick・revert を中止する（abort。呼ぶ前に確かめる）か、続ける */
  finishOperation(task: Task, abort: boolean, operationId?: string): Promise<void>;
  /** 今のブランチを origin に push する（追跡するブランチにする。force はしない）。branch を渡すと、今のブランチと違えば断る */
  push(task: Task, branch?: string): Promise<void>;
  /** 今のブランチの PR（無ければ null。GitHub に聞く） */
  pr(task: Task): Promise<PullRequest | null>;
  /** 今のブランチから PR を作る（先に push しておくこと）。branch を渡すと、今のブランチと違えば断る */
  createPr(task: Task, pr: NewPullRequest, branch?: string): Promise<PullRequest>;
}
