import type { Keybinding } from './config/types.gen';

/** KeyboardEvent を設定の key 表記（例: `cmd+shift+t`）にする。 */
export function eventToKey(e: Pick<KeyboardEvent, 'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'>): string {
  const mods = [e.metaKey && 'cmd', e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift'].filter(Boolean);
  const named: Record<string, string> = { Enter: 'enter', Backspace: 'backspace', Escape: 'escape', ' ': 'space' };
  return [...mods, named[e.key] ?? e.key.toLowerCase()].join('+');
}

/**
 * `when` 式を評価する。書けるのは `a`, `!a`, `a && b`, `a || b` だけ（|| は && より弱い）。
 */
export function evalWhen(expr: string | null | undefined, ctx: Record<string, boolean>): boolean {
  if (!expr?.trim()) return true;
  return expr.split('||').some((term) =>
    term.split('&&').every((atom) => {
      const a = atom.trim();
      return a.startsWith('!') ? !ctx[a.slice(1).trim()] : !!ctx[a];
    }),
  );
}

/** 後に書かれたものが勝つ。`command = "-"` は割り当てを外す。 */
export function resolveCommand(bindings: Keybinding[], key: string, ctx: Record<string, boolean>): string | undefined {
  for (let i = bindings.length - 1; i >= 0; i--) {
    const b = bindings[i];
    if (b.key === key && evalWhen(b.when, ctx)) return b.command === '-' ? undefined : b.command;
  }
  return undefined;
}
