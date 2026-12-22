import { SvelteMap } from 'svelte/reactivity';
import type { ReviewNote } from '../../domain/review-notes';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';

/**
 * 差分の行に書いたメモ（タスクごと）。core のタスクの付帯情報 `reviewNotes` に保存する（起動し直しても残る）。
 * task.setMeta は知らせを出さないので、書いた分はここに持つ（PR の写しと同じ）。
 * shortcut: プロジェクトそのもの（core のタスクではない）のメモは保存しない。別ウィンドウには、そのウィンドウで読み直すまで届かない
 */
export class ReviewNotesStore {
  private readonly written = new SvelteMap<string, ReviewNote[]>();
  private readonly core: CorePort;
  private readonly task: (id: string) => Task | undefined;

  constructor(core: CorePort, task: (id: string) => Task | undefined) {
    this.core = core;
    this.task = task;
  }

  list(taskId: string): ReviewNote[] {
    return this.written.get(taskId) ?? this.task(taskId)?.reviewNotes ?? [];
  }

  async set(taskId: string, notes: ReviewNote[]): Promise<void> {
    this.written.set(taskId, notes);
    if (this.task(taskId)?.kind === 'repo') return;
    await this.core.run('task.setMeta', { task: taskId, key: 'reviewNotes', value: notes.length ? notes : null });
  }
}
