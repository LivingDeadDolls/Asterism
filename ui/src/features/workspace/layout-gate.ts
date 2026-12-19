/**
 * タブを足す操作（新しいターミナル・ユーザーコマンド・起動項目など）を、作業画面がそのタスクの配置を出し終えるまで後回しにする。
 * タスクを切り替えた直後は、切り替え先の設定を読み終えるまで配置を出さず（layout-switch.ts）、表示中の設定（config.snapshot）も前のタスクのまま。
 * その間に開くと、前のタスクのプロファイルでシェルを起動し、出したあとの配置で消えるか重なる
 */
export class LayoutGate {
  private shown: string | null = null;
  private waiting: { task: string; runs: (() => unknown)[] } | null = null;

  /** 配置を出したタスク（外したら null）。そのタスクの後回しの操作があれば、頼まれた順に流す（配置を出し終えてから） */
  show(task: string | null) {
    this.shown = task;
    if (!task) return;
    const w = this.waiting;
    this.waiting = null;
    if (w?.task !== task) return;
    let chain: Promise<unknown> = Promise.resolve();
    for (const run of w.runs) chain = chain.then(run).catch((e) => console.error('後回しにしたタブの操作が失敗しました', e));
  }

  /**
   * そのタスクの配置が出ていれば `now` を今流す（戻り値を返す）。まだなら出したときに `later`（省略すると `now`）を流す。ほかのタスクの配置を出したら捨てる。
   * 設定から作ったコマンド（ユーザーコマンド・起動項目）は `later` でコマンドを呼び直す（前のタスクの設定で登録した定義のまま流さない）
   */
  run(task: string, now: () => unknown, later: () => unknown = now): unknown {
    if (this.shown === task) return now();
    if (this.waiting?.task !== task) this.waiting = { task, runs: [] };
    this.waiting.runs.push(later);
  }
}
