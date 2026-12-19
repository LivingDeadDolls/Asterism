import type { CorePort } from '../../ports/CorePort';
import type { LayoutStatePort } from '../../ports/LayoutStatePort';

/** 前の作り（LocalStorageLayoutAdapter）のキーの頭。取り込んだ後も消さない。 */
const OLD_PREFIX = 'asterism.layout.';
const IMPORTED = 'asterism.layout.importedToCore';
/**
 * 起動時に開くタブの既定を「何も開かない」にした（2026-12-16）ときに、前の既定（Chat・Diff・Terminal）で自動で保存された配置を、
 * 1 回だけ全部消した印。`@` で始まるキー（別ウィンドウの大きさなど）は消さない。
 */
const CLEARED = '@asterism/layoutsClearedForEmptyDefault';
/** 配置はドラッグやリサイズのたびに変わるので、まとめて書く */
const SAVE_DELAY_MS = 500;

type KeyValueStore = Pick<Storage, 'getItem' | 'setItem' | 'key' | 'length'>;

/**
 * 作業場所ごとのタブの配置を core（asterism-task の layout.*）に保存する。アプリ（Tauri）で使う。
 * 起動時に全部を読み込んでおき、読むのは手元の写しから（port が同期のため）。書くのは少し待ってまとめる。
 * 前の作りで localStorage に置いていた配置は、初めの 1 回だけ取り込む。
 */
// shortcut: 書く前にアプリを閉じると、最後の 0.5 秒の変更は残らない。困ったら閉じる前に書き出す
export class CoreLayoutAdapter implements LayoutStatePort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly storage: KeyValueStore;
  private readonly cache = new Map<string, unknown>();
  private readonly timers = new Map<string, ReturnType<typeof setTimeout>>();

  constructor(core: CorePort, storage: KeyValueStore) {
    this.core = core;
    this.storage = storage;
  }

  async init(): Promise<void> {
    await this.refresh();
    // 別のウィンドウ（タスクを別ウィンドウで開いたもの）が書いた配置を、このウィンドウに戻ったときに読み直す
    // （写しはウィンドウごとなので、読み直さないと古い配置を出し、次の保存でほかのウィンドウの変更を上書きする）
    if (typeof window !== 'undefined') window.addEventListener('focus', () => void this.refresh().catch((e) => console.error('タブの配置を読み直せない', e)));
    if (!this.storage.getItem(IMPORTED)) await this.importOld();
    if (!this.cache.has(CLEARED)) {
      for (const key of [...this.cache.keys()].filter((k) => !k.startsWith('@'))) {
        this.cache.delete(key);
        await this.core.run('layout.forget', { key });
      }
      this.cache.set(CLEARED, { done: true });
      await this.core.run('layout.save', { key: CLEARED, layout: { done: true } });
    }
  }

  /**
   * core から読み直す。まだ書き終えていない（0.5 秒待っている・書いている途中の）配置は、手元のほうが新しいので残す。
   * core に無くなったキー（別のウィンドウで最後のタブを閉じて消した配置）は、手元からも消す
   */
  private async refresh(): Promise<void> {
    const saved = (await this.core.run('layout.list', {})) as Record<string, unknown>;
    for (const k of [...this.cache.keys()]) if (!Object.hasOwn(saved, k) && !this.timers.has(k)) this.cache.delete(k);
    for (const [k, v] of Object.entries(saved)) if (!this.timers.has(k)) this.cache.set(k, v);
  }

  /** 前の作りで localStorage に置いていた配置を取り込む（初めの 1 回だけ） */
  private async importOld(): Promise<void> {
    for (let i = 0; i < this.storage.length; i++) {
      const name = this.storage.key(i);
      if (!name?.startsWith(OLD_PREFIX) || name === IMPORTED) continue;
      const key = name.slice(OLD_PREFIX.length);
      if (this.cache.has(key)) continue;
      try {
        const layout = JSON.parse(this.storage.getItem(name) ?? 'null');
        if (layout && typeof layout === 'object' && !Array.isArray(layout)) {
          this.cache.set(key, layout);
          await this.core.run('layout.save', { key, layout });
        }
      } catch {
        // 読めない古い配置は取り込まない（初期配置になるだけ）
      }
    }
    this.storage.setItem(IMPORTED, '1');
  }

  load(taskId: string): unknown | null {
    return this.cache.get(taskId) ?? null;
  }

  save(taskId: string, layout: unknown): void {
    this.cache.set(taskId, layout);
    this.later(taskId, () => this.core.run('layout.save', { key: taskId, layout }));
  }

  forget(taskId: string): void {
    this.cache.delete(taskId);
    this.later(taskId, () => this.core.run('layout.forget', { key: taskId }));
  }

  private later(key: string, write: () => Promise<unknown>) {
    clearTimeout(this.timers.get(key));
    const timer = setTimeout(() => {
      // 書き終えるまで待っている扱いのまま（書いている途中に読み直すと、まだ core に無い新しい配置を消すため）
      void write()
        .catch((e) => console.error('タブの配置を保存できない', e))
        .finally(() => this.timers.get(key) === timer && this.timers.delete(key));
    }, SAVE_DELAY_MS);
    this.timers.set(key, timer);
  }
}
