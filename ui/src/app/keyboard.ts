import type { Keybinding } from '../domain/config/types.gen';
import { eventToKey, resolveCommand } from '../domain/keybinding';
import type { CommandRegistry } from './commands';

/** 設定のキーバインドで window のキー入力をコマンドに振り分ける。戻り値で解除。 */
export function installKeybindings(
  bindings: () => Keybinding[],
  whenContext: () => Record<string, boolean>,
  commands: CommandRegistry,
): () => void {
  const onKey = (e: KeyboardEvent) => {
    if (e.isComposing) return; // IME の変換中は奪わない
    if (e.target instanceof HTMLElement && e.target.dataset.keycapture !== undefined) return; // キーの記録欄
    const command = resolveCommand(bindings(), eventToKey(e), whenContext());
    if (command && commands.run(command)) e.preventDefault();
  };
  window.addEventListener('keydown', onKey, true);
  return () => window.removeEventListener('keydown', onKey, true);
}
