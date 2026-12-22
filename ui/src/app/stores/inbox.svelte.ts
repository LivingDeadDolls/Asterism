import { pushInbox, type InboxItem } from '../../domain/inbox';

const KEY = 'asterism.inbox';
type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;

/**
 * 受信箱: 承認待ち・作業の完了・失敗・実行しなかった定期実行（自分が対応する必要があるもの）。
 * メインのウィンドウだけが書く（別ウィンドウが同じ置き場所を書き合わないように）。
 * shortcut: 画面の保存（localStorage）に置く。ほかのウィンドウ・CLI から見せるときに core に移す
 */
export class InboxStore {
  items = $state<InboxItem[]>([]);
  unread = $derived(this.items.filter((i) => !i.read).length);
  private readonly storage: KeyValueStore;
  private seq = 0;

  constructor(storage: KeyValueStore) {
    this.storage = storage;
    try {
      const saved = JSON.parse(storage.getItem(KEY) ?? '[]');
      if (Array.isArray(saved)) this.items = saved as InboxItem[];
    } catch {
      // 読めなければ空から
    }
  }

  /** 足す。同じタスクの同じ知らせが未読で残っていれば、時刻だけ新しくする（同じ待ちを何度も入れない） */
  add(kind: InboxItem['kind'], task: string, detail: string, at = Date.now()) {
    const same = this.items.find((i) => !i.read && i.kind === kind && i.task === task && i.detail === detail);
    if (same) this.items = [{ ...same, at }, ...this.items.filter((i) => i !== same)];
    else this.items = pushInbox(this.items, { id: `${at}-${++this.seq}`, kind, task, detail, at, read: false });
    this.save();
  }

  markRead(id: string) {
    this.items = this.items.map((i) => (i.id === id ? { ...i, read: true } : i));
    this.save();
  }

  /** そのタスクの未読を全部既読にする（タスクを開いたとき） */
  markTaskRead(task: string) {
    if (!this.items.some((i) => i.task === task && !i.read)) return;
    this.items = this.items.map((i) => (i.task === task ? { ...i, read: true } : i));
    this.save();
  }

  markAllRead() {
    this.items = this.items.map((i) => ({ ...i, read: true }));
    this.save();
  }

  clear() {
    this.items = [];
    this.save();
  }

  private save() {
    this.storage.setItem(KEY, JSON.stringify(this.items));
  }
}
