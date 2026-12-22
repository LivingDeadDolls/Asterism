import type { CommandArgs, CommandInfo } from './command.ts';
import type { Keybinding } from './config/types.gen';
import { evalWhen, type WhenContext } from './when.ts';

/** パレットの 1 行。同じコマンドでも引数ごとに別の行になる（右パネルの表示ごと、など）。 */
export interface PaletteEntry {
  key: string;
  id: string;
  title: string;
  args: CommandArgs;
  /** 割り当てたキー（例: `cmd+shift+p`） */
  keys?: string;
}

/** 選べる値（JSON Schema の oneOf の const、または enum）。 */
function choices(schema: Record<string, unknown> | undefined): { value: unknown; title: string }[] | null {
  const oneOf = schema?.oneOf as { const: unknown; title?: string }[] | undefined;
  if (oneOf?.every((o) => o.const !== undefined)) return oneOf.map((o) => ({ value: o.const, title: o.title ?? String(o.const) }));
  const values = schema?.enum as unknown[] | undefined;
  return values ? values.map((v) => ({ value: v, title: String(v) })) : null;
}

/** 引数の選べる値: 実行時に決まるもの（argChoices）があればそれ、なければスキーマの oneOf / enum。 */
export function argChoices(c: CommandInfo, name: string): { value: unknown; title: string; detail?: string }[] | null {
  return c.argChoices?.[name]?.() ?? choices(c.args?.properties?.[name]);
}

const sameArgs =(a: unknown, b: CommandArgs) => JSON.stringify(a ?? {}) === JSON.stringify(b);

/**
 * パレットに出す行を作る。出すのは「hidden でない・when が成り立つ・必須の引数が埋まる」もの。
 * 引数 `task` は今開いているタスクで埋まる。必須の引数が 1 つで選べる値が決まっているときは、値ごとに行を作る。
 */
export function paletteEntries(
  commands: CommandInfo[],
  ctx: WhenContext,
  opts: { hasActiveTask: boolean; bindings: Keybinding[] },
): PaletteEntry[] {
  const out: PaletteEntry[] = [];
  const keysFor = (id: string, args: CommandArgs) =>
    opts.bindings.findLast((b) => b.command === id && sameArgs(b.args, args) && evalWhen(b.when, ctx))?.key;
  for (const c of commands) {
    if (c.hidden || !evalWhen(c.when, ctx)) continue;
    const props = c.args?.properties ?? {};
    const choicesOf = (name: string) => argChoices(c, name);
    const missing = (c.args?.required ?? []).filter((k) => !(k === 'task' && opts.hasActiveTask));
    if (missing.length === 0) {
      out.push({ key: c.id, id: c.id, title: c.title, args: {}, keys: keysFor(c.id, {}) });
      // 任意の引数で選べる値があるものは、値ごとの行も足す（例: ターミナルを右に分割、プロファイルごとのターミナル）
      for (const name of new Set([...Object.keys(props), ...Object.keys(c.argChoices ?? {})])) {
        for (const o of choicesOf(name) ?? []) {
          const args = { [name]: o.value };
          out.push({ key: `${c.id}:${name}=${String(o.value)}`, id: c.id, title: `${c.title}: ${o.title}`, args, keys: keysFor(c.id, args) });
        }
      }
      continue;
    }
    const options = missing.length === 1 ? choicesOf(missing[0]) : null;
    for (const o of options ?? []) {
      const args = { [missing[0]]: o.value };
      out.push({ key: `${c.id}:${String(o.value)}`, id: c.id, title: `${c.title}: ${o.title}`, args, keys: keysFor(c.id, args) });
    }
  }
  return out.sort((a, b) => a.title.localeCompare(b.title, 'ja'));
}

/** 空白で区切った語が、すべて名前か ID に含まれるもの（大文字小文字は区別しない）。 */
export function matchesQuery(query: string, ...texts: (string | undefined)[]): boolean {
  const hay = texts.filter(Boolean).join(' ').toLowerCase();
  return query
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((w) => hay.includes(w));
}

/** 名前か ID が問い合わせとそのまま同じか（絞り込んだ一覧で先頭に出すため。例: `settings.open` で `settings.openFile` より先に）。 */
export function exactMatch(query: string, ...texts: (string | undefined)[]): boolean {
  const q = query.trim().toLowerCase();
  return !!q && texts.some((t) => t?.toLowerCase() === q);
}
