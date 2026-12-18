import { freshCrashes } from '../domain/crash';
import type { DesktopPort } from '../ports/DesktopPort';
import type { InboxStore } from './stores/inbox.svelte';

const KEY = 'asterism.crashSeen';
type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;

/** 起動したとき、前に知らせた後に増えたクラッシュ（crashes/）があれば受信箱に入れる（押すとフォルダを開く） */
export async function noticeNewCrashes(desktop: DesktopPort, inbox: InboxStore, storage: KeyValueStore) {
  const fresh = freshCrashes(await desktop.crashes(), storage.getItem(KEY) ?? '');
  if (!fresh.length) return;
  inbox.add('crash', '', `${fresh.length} 件（${fresh.at(-1)}）`);
  storage.setItem(KEY, fresh.at(-1)!);
}
