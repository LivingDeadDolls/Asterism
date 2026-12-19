import type { CommandArgs } from './command.ts';
import type { Keybinding } from './config/types.gen';
import { evalWhen, type WhenContext } from './when.ts';

/** KeyboardEvent を設定の key 表記（例: `cmd+shift+t`）にする。 */
export function eventToKey(e: Pick<KeyboardEvent, 'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'>): string {
  const mods = [e.metaKey && 'cmd', e.ctrlKey && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift'].filter(Boolean);
  const named: Record<string, string> = { Enter: 'enter', Backspace: 'backspace', Escape: 'escape', ' ': 'space' };
  return [...mods, named[e.key] ?? e.key.toLowerCase()].join('+');
}

/** キーを押した結果。2 段のキー（`cmd+k cmd+s`）の 1 打目なら、続きを待つ。 */
export type KeyResult =
  | { kind: 'run'; command: string; args: CommandArgs }
  | { kind: 'wait'; pending: string[] }
  | { kind: 'none' };

/** 修飾キーだけの押下（2 打目の ⌘ を押した瞬間など）。これでは待ちを切らない。 */
export const isModifierOnly = (key: string) => ['Meta', 'Control', 'Alt', 'Shift', 'CapsLock', 'Fn'].includes(key);

/**
 * 押したキーの列（待っている 1 打目 + 今のキー）から、実行するコマンドを決める。
 * key ごとに、when が成り立つ割り当てのうち後に書かれたものが勝つ。`command = "-"` はその key を外す。
 * `cmd+k` 単独と `cmd+k cmd+s` の両方があるときは、続きを待つほうを優先する（VS Code と同じ）。
 */
export function resolveKey(bindings: Keybinding[], pending: string[], key: string, ctx: WhenContext): KeyResult {
  const seq = [...pending, key].join(' ');
  const winners = new Map<string, Keybinding>();
  for (const b of bindings) if (evalWhen(b.when, ctx)) winners.set(normalizeSeq(b.key), b);
  const live = [...winners.entries()].filter(([, b]) => b.command !== '-');
  if (live.some(([k]) => k.startsWith(`${seq} `))) return { kind: 'wait', pending: [...pending, key] };
  const hit = winners.get(seq);
  return hit && hit.command !== '-' ? { kind: 'run', command: hit.command, args: (hit.args as CommandArgs) ?? {} } : { kind: 'none' };
}

/** `cmd+k  cmd+s` のような余分な空白をそろえる。 */
const normalizeSeq = (key: string) => key.trim().split(/\s+/).join(' ');

/** 設定の key 表記を、メニューに出す記号にする（例: `cmd+shift+p` → `⌘⇧P`、`cmd+k cmd+s` → `⌘K ⌘S`）。 */
export function keyLabel(key: string): string {
  const sym: Record<string, string> = { cmd: '⌘', shift: '⇧', alt: '⌥', ctrl: '⌃', enter: '⏎', backspace: '⌫', escape: '⎋', space: '␣' };
  return key
    .trim()
    .split(/\s+/)
    .map((step) => step.split('+').map((p) => sym[p] ?? p.toUpperCase()).join(''))
    .join(' ');
}
