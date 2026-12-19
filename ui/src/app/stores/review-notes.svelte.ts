import { SvelteMap } from 'svelte/reactivity';
import type { TaskView } from '../../domain/core-event';
import type { ReviewNote } from '../../domain/review-notes';
import { readTaskMeta, type Task } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort';

/** このウィンドウで書いたメモ。pending は保存の途中、seen は保存し終えたときのタスクの写し（これが変わったら、一覧を取り直したので core の写しに譲る） */
interface Written {
  notes: ReviewNote[];
  pending: boolean;
  seen?: Task;
}

/**
 * 差分の行に書いたメモ（タスクごと）。core のタスクの付帯情報 `reviewNotes` に保存する（起動し直しても残る）。
 * 書いた分は、一覧を取り直すまでここにも持つ（取り直す前に画面に出すため。PR の写しと同じ）。
 * 保存は 1 件の追加・更新と ID を指定した削除で、そのつど core の最新のメモに当てて書く（ほかのウィンドウが足したメモを消さないように）。
 * shortcut: プロジェクトそのもの（core のタスクではない）のメモは保存しない。別のウィンドウと同時に書くと、読んでから書くまでの間に書かれた分は消える。core に追加・削除のコマンドを足せば無くせる
 */
export class ReviewNotesStore {
  private readonly written = new SvelteMap<string, Written>();
  private readonly core: CorePort;
  private readonly task: (id: string) => Task | undefined;
  /** このウィンドウの保存を 1 つずつ流す（重なると、後の保存が先の保存の前の最新を読んで消す） */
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
    return this.change(taskId, (notes) => (notes.some((n) => n.id === note.id) ? notes.map((n) => (n.id === note.id ? note : n)) : [...notes, note]));
  }

  /** 指定した ID のメモを消す（ほかのウィンドウで足された、ここに無いメモは残す） */
  remove(taskId: string, ids: string[]): Promise<void> {
    const gone = new Set(ids);
    return this.change(taskId, (notes) => notes.filter((n) => !gone.has(n.id)));
  }

  private change(taskId: string, apply: (notes: ReviewNote[]) => ReviewNote[]): Promise<void> {
    this.written.set(taskId, { notes: apply(this.list(taskId)), pending: true });
    if (this.task(taskId)?.kind === 'repo') return Promise.resolve();
    this.inflight.set(taskId, (this.inflight.get(taskId) ?? 0) + 1);
    const run = this.queue.then(() => this.save(taskId, apply));
    this.queue = run.catch(() => {});
    return run;
  }

  /** タスクごとの、終わっていない保存の数 */
  private readonly inflight = new Map<string, number>();

  private async save(taskId: string, apply: (notes: ReviewNote[]) => ReviewNote[]) {
    try {
      const views = (await this.core.run('task.list', {})) as TaskView[];
      const notes = apply(readTaskMeta(views.find((v) => v.id === taskId)?.meta).reviewNotes ?? []);
      this.written.set(taskId, { notes, pending: true });
      await this.core.run('task.setMeta', { task: taskId, key: 'reviewNotes', value: notes.length ? notes : null });
    } finally {
      const left = (this.inflight.get(taskId) ?? 1) - 1;
      this.inflight.set(taskId, left);
      // 保存が全部終わったら、次に一覧を取り直したときに core の写しを出す（失敗したときも、書けなかった分は取り直すまでで消える）
      const w = this.written.get(taskId);
      if (w && !left) this.written.set(taskId, { notes: w.notes, pending: false, seen: this.task(taskId) });
    }
  }
}
