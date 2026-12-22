import { SvelteMap } from 'svelte/reactivity';
import type { ReviewNote } from '../../domain/review-notes';
import { readTaskMeta, type Task } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort';

/** このウィンドウで書いたメモ。pending は保存の途中、seen は保存し終えたときのタスクの写し（これが変わったら、一覧を取り直したので core の写しに譲る） */
interface Written {
  notes: ReviewNote[];
  pending: boolean;
  seen?: Task;
}

/** core の task.editMetaList に渡す変更（1 件の追加・更新か、中身まで等しいメモの削除） */
type Edit = { put: ReviewNote } | { remove: ReviewNote[] };

const same = (a: ReviewNote, b: ReviewNote) =>
  a.id === b.id && a.path === b.path && a.side === b.side && a.line === b.line && a.excerpt === b.excerpt && a.text === b.text;

/**
 * 差分の行に書いたメモ（タスクごと）。core のタスクの付帯情報 `reviewNotes` に保存する（起動し直しても残る）。
 * 書いた分は、一覧を取り直すまでここにも持つ（取り直す前に画面に出すため。PR の写しと同じ）。
 * 保存は core の task.editMetaList で 1 件ずつ当てる（読んでから書くと、その間にほかのウィンドウが書いた分を消すため）。
 * shortcut: プロジェクトそのもの（core のタスクではない）のメモは保存しない。core にタスクとして載せれば保存できる
 */
export class ReviewNotesStore {
  private readonly written = new SvelteMap<string, Written>();
  private readonly core: CorePort;
  private readonly task: (id: string) => Task | undefined;
  /** このウィンドウの保存を 1 つずつ流す（足した直後の削除が、足すより先に core に届かないように） */
  private queue: Promise<unknown> = Promise.resolve();

  constructor(core: CorePort, task: (id: string) => Task | undefined) {
    this.core = core;
    this.task = task;
  }

  list(taskId: string): ReviewNote[] {
    const w = this.written.get(taskId);
    const task = this.task(taskId);
    // メモが無いタスクの reviewNotes は取り直しても undefined のままなので、タスクの写しそのもので比べる
    if (w && (w.pending || w.seen === task)) return w.notes;
    return task?.reviewNotes ?? [];
  }

  /** 1 件を足す（同じ ID があれば置き換える） */
  put(taskId: string, note: ReviewNote): Promise<void> {
    return this.change(taskId, { put: note }, (notes) => (notes.some((n) => n.id === note.id) ? notes.map((n) => (n.id === note.id ? note : n)) : [...notes, note]));
  }

  /** 渡したメモを消す。中身まで同じものだけ（送っている間に書き換えたメモと、ほかのウィンドウで足されたメモは残す） */
  remove(taskId: string, notes: ReviewNote[]): Promise<void> {
    return this.change(taskId, { remove: notes }, (list) => list.filter((n) => !notes.some((g) => same(g, n))));
  }

  private change(taskId: string, edit: Edit, apply: (notes: ReviewNote[]) => ReviewNote[]): Promise<void> {
    this.written.set(taskId, { notes: apply(this.list(taskId)), pending: true });
    if (this.task(taskId)?.kind === 'repo') return Promise.resolve();
    this.inflight.set(taskId, (this.inflight.get(taskId) ?? 0) + 1);
    const run = this.queue.then(() => this.save(taskId, edit));
    this.queue = run.catch(() => {});
    return run;
  }

  /** タスクごとの、終わっていない保存の数 */
  private readonly inflight = new Map<string, number>();

  private async save(taskId: string, edit: Edit) {
    try {
      const saved = await this.core.run('task.editMetaList', { task: taskId, key: 'reviewNotes', ...edit });
      this.written.set(taskId, { notes: readTaskMeta({ reviewNotes: saved }).reviewNotes ?? [], pending: true });
    } finally {
      const left = (this.inflight.get(taskId) ?? 1) - 1;
      this.inflight.set(taskId, left);
      // 保存が全部終わったら、次に一覧を取り直したときに core の写しを出す（失敗したときも、書けなかった分は取り直すまでで消える）
      const w = this.written.get(taskId);
      if (w && !left) this.written.set(taskId, { notes: w.notes, pending: false, seen: this.task(taskId) });
    }
  }
}
