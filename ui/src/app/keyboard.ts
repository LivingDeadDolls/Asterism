import type { Keybinding } from '../domain/config/types.gen';
import { eventToKey, isModifierOnly, resolveKey } from '../domain/keybinding';
import type { CommandRegistry } from './commands';

/**
 * 設定のキーバインドで window のキー入力をコマンドに振り分ける。2 段のキーは 1 打目を覚えて続きを待つ。
 * when の文脈は登録簿（commands.currentContext）から取る。戻り値で解除。
 */
export function installKeybindings(bindings: () => Keybinding[], commands: CommandRegistry): () => void {
  let pending: string[] = [];
  const onKey = (e: KeyboardEvent) => {
    if (e.isComposing) return; // IME の変換中は奪わない
    if (e.target instanceof HTMLElement && e.target.dataset.keycapture !== undefined) return; // キーの記録欄
    if (isModifierOnly(e.key)) return;
    const r = resolveKey(bindings(), pending, eventToKey(e), commands.currentContext());
    if (r.kind === 'wait') {
      pending = r.pending;
      e.preventDefault();
      return;
    }
    const waited = pending.length > 0;
    pending = [];
    // 待っていた続きが割り当てに無いキーも、ほかへは流さない（VS Code と同じ）
    if ((r.kind === 'run' && commands.run(r.command, r.args, { checkWhen: true })) || waited) e.preventDefault();
  };
  window.addEventListener('keydown', onKey, true);
  return () => window.removeEventListener('keydown', onKey, true);
}
