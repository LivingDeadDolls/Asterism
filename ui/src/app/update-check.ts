import type { AppContext } from './context';

/**
 * 新しい版を確かめ、あれば入れ替えるかを聞くダイアログを出す。起動時は黙って確かめる（ネットワークが無いこともある）。
 * 手で確かめたとき（manual）は、出す一言（最新です・確かめられません）を返す（出す場所は呼んだ側が決める）
 */
export async function checkForUpdate(app: AppContext, manual: boolean): Promise<string | null> {
  try {
    const r = await app.ports.updates.check();
    if (r.update && (manual || !app.ui.dialog)) app.ui.dialog = { kind: 'update', version: r.update.version, notes: r.update.notes };
    else if (manual) return r.enabled ? 'Asterism は最新バージョンです' : 'このバージョンではアップデートを確認できません（公開鍵が設定されていません）';
  } catch (e) {
    if (manual) return `アップデートを確認できません: ${e}`;
    console.warn('更新を確かめられません', e);
  }
  return null;
}
