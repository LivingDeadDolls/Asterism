import type { CommandArgs } from './command.ts';
import { fileIndexOf } from './config/file-index.ts';
import type { ConfigWarning, Layer } from './config/snapshot';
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

/** 割り当て 1 件の重なり（キー割り当ての一覧に出す）。 */
export interface KeyOverlap {
  /** 同じキー・同じ when の後の割り当てに負けている（その後のものの位置）。`-` で外されたものも含む */
  shadowedBy?: number;
  /** 同じキーで when が違う割り当ての位置（どちらが効くかは、そのときの文脈で決まる） */
  sameKey: number[];
  /** 2 段のキーの 1 打目と同じキーで、続きを待つほうが勝つので単独では効かない（その 2 段のキーの位置） */
  prefixOf: number[];
}

/**
 * 割り当ての重なりを調べる（resolveKey と同じ規則: 同じキーと when なら後が勝つ、2 段のキーの 1 打目は待つほうが勝つ）。
 * when が違うものは、両方が成り立つことがあるかを決めきれないので「同じキー」として知らせるだけにする。
 */
export function keyOverlaps(bindings: Keybinding[]): KeyOverlap[] {
  const keys = bindings.map((b) => normalizeSeq(b.key));
  const whens = bindings.map((b) => b.when?.trim() ?? '');
  const live = (j: number) => bindings[j].command !== '-' && !bindings.some((_, k) => k > j && keys[k] === keys[j] && whens[k] === whens[j]);
  return bindings.map((b, i) => {
    const later = bindings.findIndex((_, k) => k > i && keys[k] === keys[i] && whens[k] === whens[i]);
    const others = (pred: (j: number) => boolean) => bindings.flatMap((_, j) => (j !== i && live(j) && pred(j) ? [j] : []));
    return {
      ...(later >= 0 ? { shadowedBy: later } : {}),
      sameKey: b.command === '-' ? [] : others((j) => keys[j] === keys[i] && whens[j] !== whens[i]),
      prefixOf: b.command === '-' || keys[i].includes(' ') ? [] : others((j) => keys[j].startsWith(`${keys[i]} `)),
    };
  });
}

/** 設定の key 表記を、メニューに出す記号にする（例: `cmd+shift+p` → `⌘⇧P`、`cmd+k cmd+s` → `⌘K ⌘S`）。 */
export function keyLabel(key: string): string {
  const sym: Record<string, string> = { cmd: '⌘', shift: '⇧', alt: '⌥', ctrl: '⌃', enter: '⏎', backspace: '⌫', escape: '⎋', space: '␣' };
  return key
    .trim()
    .split(/\s+/)
    .map((step) => step.split('+').map((p) => sym[p] ?? p.toUpperCase()).join(''))
    .join(' ');
}

/**
 * 書き込む階層（layer）のファイルの中で、command の引数なしの割り当てが何番目か。無ければ null。
 * bindings は全階層を合わせた一覧、provenance はその各行がどの階層から来たか（`keybindings.bindings[i]`）。
 * warnings は解決の警告（捨てた不正な行もファイルには残っているので、位置に数える）。
 */
export function bindingFileIndex(
  bindings: Keybinding[],
  provenance: Record<string, Layer>,
  layer: Layer,
  command: string,
  warnings: ConfigWarning[] = [],
): number | null {
  const i = bindings.findIndex((b, j) => (provenance[`keybindings.bindings[${j}]`] ?? 'default') === layer && b.command === command && !b.args);
  return i < 0 ? null : fileIndexOf('keybindings.bindings', i, provenance, layer, warnings);
}
