import type { Keybinding } from '../domain/config/types.gen';
import { eventToKey, isModifierOnly, resolveKey } from '../domain/keybinding';
import type { CommandRegistry } from './commands';

/** 2 段のキーの 1 打目の後、続きを待つ長さ。過ぎたら待ちを解く（後で打った文字を奪わないように） */
const CHORD_TIMEOUT_MS = 3000;

/**
 * 設定のキーバインドで window のキー入力をコマンドに振り分ける。2 段のキーは 1 打目を覚えて続きを待つ。
 * 待ちは、時間切れ・マウスを押す・ウィンドウからフォーカスが外れる、で解く。
 * when の文脈は登録簿（commands.currentContext）から取る。戻り値で解除。
 */
export function installKeybindings(bindings: () => Keybinding[], commands: CommandRegistry): () => void {
  let pending: string[] = [];
  let timer: ReturnType<typeof setTimeout> | undefined;
  const reset = () => {
    pending = [];
    clearTimeout(timer);
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.isComposing) return; // IME の変換中は奪わない
    if (e.target instanceof HTMLElement && e.target.dataset.keycapture !== undefined) return; // キーの記録欄
    if (isModifierOnly(e.key)) return;
    const r = resolveKey(bindings(), pending, eventToKey(e), commands.currentContext());
    if (r.kind === 'wait') {
      pending = r.pending;
      clearTimeout(timer);
      timer = setTimeout(reset, CHORD_TIMEOUT_MS);
      e.preventDefault();
      return;
    }
    const waited = pending.length > 0;
    reset();
    // 待っていた続きが割り当てに無いキーも、ほかへは流さない（VS Code と同じ）
    if ((r.kind === 'run' && commands.run(r.command, r.args, { checkWhen: true })) || waited) e.preventDefault();
  };
  window.addEventListener('keydown', onKey, true);
  window.addEventListener('mousedown', reset, true);
  window.addEventListener('blur', reset);
  return () => {
    reset();
    window.removeEventListener('keydown', onKey, true);
    window.removeEventListener('mousedown', reset, true);
    window.removeEventListener('blur', reset);
  };
}
