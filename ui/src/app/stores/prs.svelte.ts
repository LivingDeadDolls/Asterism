import { SvelteMap } from 'svelte/reactivity';
import type { PullRequest } from '../../domain/pr';

/**
 * タスクごとの、今のブランチの PR（カードに出す）。ソース管理の区画で読んだ・作ったときに覚える。
 * shortcut: カードのためだけに GitHub へ聞きに行かない（ネットワーク）。覚えるのはこのウィンドウのメモリだけ。
 * 起動し直しても出したいときは、タスクの付帯情報か DB に持たせる。
 */
export class PrStore {
  readonly byTask = new SvelteMap<string, PullRequest | null>();

  get(taskId: string): PullRequest | null {
    return this.byTask.get(taskId) ?? null;
  }

  set(taskId: string, pr: PullRequest | null) {
    this.byTask.set(taskId, pr);
  }
}
