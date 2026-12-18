import { SvelteMap } from 'svelte/reactivity';
import type { PullRequest } from '../../domain/pr';

/**
 * タスクごとの、今のブランチの PR（カードに出す）。ソース管理の区画で読んだ・作ったときに覚え、タスクの付帯情報 `pr` にも保存する（K63）。
 * カードのためだけに GitHub へ聞きには行かない（ネットワーク）。起動し直した後は、保存した PR（`Task.pr`）を出す。
 */
export class PrStore {
  readonly byTask = new SvelteMap<string, PullRequest | null>();
  private readonly persist: (taskId: string, pr: PullRequest | null) => void;

  constructor(persist: (taskId: string, pr: PullRequest | null) => void = () => {}) {
    this.persist = persist;
  }

  /** このウィンドウで読んだ PR。まだ読んでいなければ、保存した PR（`saved`） */
  get(taskId: string, saved: PullRequest | null = null): PullRequest | null {
    return this.byTask.has(taskId) ? (this.byTask.get(taskId) ?? null) : saved;
  }

  set(taskId: string, pr: PullRequest | null) {
    const changed = JSON.stringify(this.byTask.get(taskId) ?? null) !== JSON.stringify(pr);
    this.byTask.set(taskId, pr);
    if (changed) this.persist(taskId, pr);
  }
}
