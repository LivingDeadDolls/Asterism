/**
 * `when` 式（VS Code と同じ演算子）。Rust の asterism-command/src/when と同じ規則で、
 * 期待値は crates/asterism-command/tests/when-cases.json を両方のテストが読む。片方だけ直さないこと。
 * キー入力のたびに同期で評価する必要があるので、Rust を呼ばずにここでも持つ。
 */

export type WhenValue = boolean | string | number | null | WhenValue[] | { [k: string]: WhenValue };
export type WhenContext = Record<string, WhenValue | undefined>;

type Op = '==' | '!=' | '>' | '>=' | '<' | '<=';
type Lit = { bool: boolean } | { str: string };
type Expr =
  | { t: 'const'; v: boolean }
  | { t: 'key'; key: string }
  | { t: 'not'; x: Expr }
  | { t: 'and' | 'or'; a: Expr; b: Expr }
  | { t: 'cmp'; key: string; op: Op; value: Lit }
  | { t: 'match'; key: string; re: RegExp }
  | { t: 'in'; key: string; container: string; negated: boolean };

export class WhenSyntaxError extends Error {}

const isKeyChar = (c: string | undefined) => !!c && /[\p{L}\p{N}_.\-:$]/u.test(c);
const COMPARE: [string, Op][] = [
  ['===', '=='],
  ['!==', '!='],
  ['==', '=='],
  ['!=', '!='],
  ['>=', '>='],
  ['<=', '<='],
  ['>', '>'],
  ['<', '<'],
];

/** 読む。優先順位は弱い順に `||` → `&&` → `!` → 比較。 */
export function parseWhen(src: string): Expr {
  const s = [...src];
  let i = 0;
  const err = (m: string) => new WhenSyntaxError(`${i + 1} 文字目: ${m}`);
  const ws = () => {
    while (i < s.length && /\s/.test(s[i])) i++;
  };
  const eat = (tok: string) => {
    ws();
    if (s.slice(i, i + tok.length).join('') === tok) {
      i += tok.length;
      return true;
    }
    return false;
  };
  const eatWord = (w: string) => {
    const save = i;
    if (eat(w) && !isKeyChar(s[i])) return true;
    i = save;
    return false;
  };
  const key = () => {
    ws();
    const start = i;
    while (isKeyChar(s[i])) i++;
    if (i === start) throw err('文脈のキーがありません');
    return s.slice(start, i).join('');
  };
  const value = (): Lit => {
    ws();
    if (s[i] === "'") {
      const end = s.indexOf("'", i + 1);
      if (end === -1) throw err('`\'` が閉じていません');
      const v = s.slice(i + 1, end).join('');
      i = end + 1;
      return { str: v };
    }
    const start = i;
    while (i < s.length) {
      const two = s.slice(i, i + 2).join('');
      if (/\s/.test(s[i]) || s[i] === ')' || two === '&&' || two === '||') break;
      i++;
    }
    if (i === start) throw err('比較の右辺に値がありません');
    const v = s.slice(start, i).join('');
    return v === 'true' ? { bool: true } : v === 'false' ? { bool: false } : { str: v };
  };
  const regex = (): RegExp => {
    ws();
    if (s[i] !== '/') throw err('`=~` の右辺は /正規表現/ の形で指定してください');
    i++;
    let pattern = '';
    for (;;) {
      if (i >= s.length) throw err('正規表現の `/` が閉じていません');
      if (s[i] === '\\' && i + 1 < s.length) {
        pattern += s[i] + s[i + 1];
        i += 2;
      } else if (s[i] === '/') {
        i++;
        break;
      } else pattern += s[i++];
    }
    const start = i;
    while (/[a-zA-Z]/.test(s[i] ?? '')) i++;
    const flags = s.slice(start, i).join('');
    const bad = [...flags].find((c) => !'imsugy'.includes(c));
    if (bad) throw err(`正規表現のフラグ \`${bad}\` は使用できません（使えるのは i・m・s・u）`);
    // 同じフラグを 2 回書いたものは断る（g・y を除いた後の RegExp では気付けず、Rust とも合わせる）
    const dup = [...flags].find((c, n) => flags.indexOf(c) !== n);
    if (dup) throw err(`正規表現のフラグ \`${dup}\` が重複しています`);
    try {
      // g・y は VS Code と同じく無視する
      return new RegExp(pattern, flags.replace(/[gy]/g, ''));
    } catch {
      throw err(`正規表現 /${pattern}/ を解析できません`);
    }
  };
  const primary = (): Expr => {
    if (eat('(')) {
      const e = or();
      if (!eat(')')) throw err('`)` がありません');
      return e;
    }
    const k = key();
    if (k === 'true' || k === 'false') return { t: 'const', v: k === 'true' };
    ws();
    for (const [tok, op] of COMPARE) if (eat(tok)) return { t: 'cmp', key: k, op, value: value() };
    if (eat('=~')) return { t: 'match', key: k, re: regex() };
    if (eatWord('not')) {
      if (!eatWord('in')) throw err('`not` の後には `in` が必要です');
      return { t: 'in', key: k, container: key(), negated: true };
    }
    if (eatWord('in')) return { t: 'in', key: k, container: key(), negated: false };
    return { t: 'key', key: k };
  };
  const unary = (): Expr => {
    ws();
    if (s[i] === '!' && s[i + 1] !== '=') {
      i++;
      return { t: 'not', x: unary() };
    }
    return primary();
  };
  const and = (): Expr => {
    let e = unary();
    while (eat('&&')) e = { t: 'and', a: e, b: unary() };
    return e;
  };
  const or = (): Expr => {
    let e = and();
    while (eat('||')) e = { t: 'or', a: e, b: and() };
    return e;
  };
  const e = or();
  ws();
  if (i < s.length) throw err('式の終わりに余分な文字があります');
  return e;
}

const truthy = (v: WhenValue | undefined) =>
  v === undefined || v === null ? false : typeof v === 'object' ? true : Boolean(v);

/** 文脈の値。継承したもの（constructor・toString など）は無いものとする（Rust の Map と同じ） */
const get = (ctx: WhenContext, key: string) => (Object.hasOwn(ctx, key) ? ctx[key] : undefined);

/**
 * Rust の `str::parse::<f64>` と同じ書き方だけを数として読む（Number は前後の空白・0x・0b も読むため）。
 * 符号・10 進（`1.`・`.5`・指数）・inf・infinity・nan（大文字小文字を問わない）
 */
function parseF64(s: string): number | undefined {
  const m = /^([+-]?)(?:(inf|infinity)|nan|((?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?))$/i.exec(s);
  if (!m) return undefined;
  return m[2] ? (m[1] === '-' ? -Infinity : Infinity) : m[3] ? Number(m[1] + m[3]) : NaN;
}

function equals(v: WhenValue | undefined, lit: Lit): boolean {
  if ('bool' in lit) return v === lit.bool;
  if (typeof v === 'string') return v === lit.str;
  if (typeof v === 'number') return parseF64(lit.str) === v;
  if (typeof v === 'boolean') return String(v) === lit.str;
  return false;
}

const toNumber = (v: WhenValue | undefined) => (typeof v === 'number' ? v : typeof v === 'string' ? parseF64(v) : undefined);

function evalExpr(e: Expr, ctx: WhenContext): boolean {
  switch (e.t) {
    case 'const':
      return e.v;
    case 'key':
      return truthy(get(ctx, e.key));
    case 'not':
      return !evalExpr(e.x, ctx);
    case 'and':
      return evalExpr(e.a, ctx) && evalExpr(e.b, ctx);
    case 'or':
      return evalExpr(e.a, ctx) || evalExpr(e.b, ctx);
    case 'cmp': {
      if (e.op === '==') return equals(get(ctx, e.key), e.value);
      if (e.op === '!=') return !equals(get(ctx, e.key), e.value);
      const a = toNumber(get(ctx, e.key));
      const b = 'str' in e.value ? parseF64(e.value.str) : undefined;
      if (a === undefined || b === undefined) return false;
      return e.op === '>' ? a > b : e.op === '>=' ? a >= b : e.op === '<' ? a < b : a <= b;
    }
    case 'match': {
      const v = get(ctx, e.key);
      return typeof v === 'string' && e.re.test(v);
    }
    case 'in': {
      const item = get(ctx, e.key);
      const box = get(ctx, e.container);
      let found = false;
      if (item !== undefined && item !== null && typeof item !== 'object') {
        if (Array.isArray(box)) found = box.includes(item);
        else if (box && typeof box === 'object') found = Object.hasOwn(box, String(item));
      }
      return found !== e.negated;
    }
  }
}

const cache = new Map<string, Expr | WhenSyntaxError>();

/** 読んで評価する。空の式は常に真。読めない式は偽（キー割り当てが暴発しないように）。 */
export function evalWhen(src: string | null | undefined, ctx: WhenContext): boolean {
  if (!src?.trim()) return true;
  let parsed = cache.get(src);
  if (!parsed) {
    try {
      parsed = parseWhen(src);
    } catch (e) {
      parsed = e instanceof WhenSyntaxError ? e : new WhenSyntaxError(String(e));
    }
    cache.set(src, parsed);
  }
  return parsed instanceof WhenSyntaxError ? false : evalExpr(parsed, ctx);
}

/** 構文の誤りの説明（正しければ null）。設定画面で出す。 */
export function whenError(src: string): string | null {
  if (!src.trim()) return null;
  try {
    parseWhen(src);
    return null;
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
}
