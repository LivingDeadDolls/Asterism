/** schemars が出力した JSON Schema を、設定画面の部品の種類に読み替える。 */
export type Schema = {
  $ref?: string;
  type?: string | string[];
  /** 設定画面に出す日本語の名前（Rust の `#[schemars(title = …)]`） */
  title?: string;
  description?: string;
  /** プロジェクトの設定（リポジトリの階層）に並べる項目の印（Rust の `#[schemars(extend("x-project" = true))]`） */
  'x-project'?: boolean;
  /** 数値の欄の横に出す単位（Rust の `extend("x-unit" = "px")`） */
  'x-unit'?: string;
  /** 列挙の配列で、選んだ値の順番に意味がある印（Rust の `extend("x-ordered" = true)`） */
  'x-ordered'?: boolean;
  properties?: Record<string, Schema>;
  additionalProperties?: Schema | boolean;
  items?: Schema;
  enum?: unknown[];
  oneOf?: Schema[];
  const?: unknown;
  required?: string[];
  $defs?: Record<string, Schema>;
};

export type FieldKind =
  | 'object'
  | 'object-map'
  | 'string-map'
  | 'object-list'
  | 'string-list'
  | 'enum'
  | 'boolean'
  | 'integer'
  | 'number'
  | 'string'
  /** 型の決まっていない値（キー割り当ての args など）。JSON で書く */
  | 'json'
  | 'unknown';

export function deref(s: Schema | undefined, root: Schema): Schema {
  if (!s?.$ref) return s ?? {};
  const def = root.$defs?.[s.$ref.replace('#/$defs/', '')];
  // 項目の名前・説明・印は、参照する側（プロパティ）に付いている
  return { ...def, title: s.title ?? def?.title, description: s.description ?? def?.description, 'x-project': s['x-project'] };
}

/** 項目の名前。名前の無い項目（マップのキーなど）はキーのまま */
export const titleOf = (raw: Schema | undefined, root: Schema, key: string): string => deref(raw, root).title ?? key;

/** 下の画面の schema（オブジェクトは項目、マップは値の形）。進めないときは null */
export function childSchema(raw: Schema, root: Schema, key: string): Schema | null {
  const s = deref(raw, root);
  const kind = kindOf(raw, root);
  if (kind === 'object') return s.properties?.[key] ?? null;
  if (kind === 'object-map') return s.additionalProperties as Schema;
  return null;
}

/** 下の画面へ進む行の右端に出す、今の値の要約（マップはキー、配列は件数） */
export function summaryOf(kind: FieldKind, value: unknown): string {
  if (kind === 'object-map') return Object.keys((value as object) ?? {}).join('・') || 'なし';
  if (kind === 'object-list') return `${Array.isArray(value) ? value.length : 0} 件`;
  return '';
}

const types = (s: Schema) => (Array.isArray(s.type) ? s.type : s.type ? [s.type] : []);

export function nullable(s: Schema): boolean {
  return types(s).includes('null');
}

export function enumOptions(s: Schema): { value: string; label: string }[] | null {
  if (s.enum) return s.enum.map((v) => ({ value: String(v), label: String(v) }));
  // 説明つきの値は { const }、説明なしの値はまとめて { enum: [...] } で出てくる（schemars の出力）。名前は説明の最初の句（「（」「。」の前）
  if (s.oneOf?.length && s.oneOf.every((o) => o.const !== undefined || o.enum)) {
    return s.oneOf.flatMap((o) =>
      o.enum
        ? o.enum.map((v) => ({ value: String(v), label: String(v) }))
        : [{ value: String(o.const), label: o.description?.split(/[（。]/)[0] || String(o.const) }],
    );
  }
  return null;
}

/**
 * 画面から足す値の初めの形。必須の項目だけを、型に合う空の値で入れる（列挙は最初の値、配列は空、文字は空文字）。
 * 型に合わない値を書くと、解決で要素ごと捨てられて足した行が出ないため
 */
export function blankValue(raw: Schema, root: Schema): unknown {
  const s = deref(raw, root);
  const options = enumOptions(s);
  if (options) return options[0]?.value ?? '';
  if (s.properties) return Object.fromEntries((s.required ?? []).map((k) => [k, blankValue(s.properties?.[k] ?? {}, root)]));
  const t = types(s).filter((x) => x !== 'null');
  if (t.includes('array')) return [];
  if (t.includes('object')) return {};
  if (t.includes('boolean')) return false;
  if (t.includes('integer') || t.includes('number')) return 0;
  return '';
}

export function kindOf(raw: Schema, root: Schema): FieldKind {
  const s = deref(raw, root);
  if (enumOptions(s)) return 'enum';
  if (s.properties) return 'object';
  const t = types(s).filter((x) => x !== 'null');
  if (t.includes('object') && typeof s.additionalProperties === 'object') {
    return kindOf(s.additionalProperties, root) === 'string' ? 'string-map' : 'object-map';
  }
  // 中身の型を決めない表（エージェント別の上書きなど）は JSON で書く
  if (t.includes('object') && s.additionalProperties === true) return 'json';
  if (t.includes('array')) return kindOf(s.items ?? {}, root) === 'object' ? 'object-list' : 'string-list';
  for (const k of ['boolean', 'integer', 'number', 'string'] as const) if (t.includes(k)) return k;
  if (!t.length && !s.$ref && !s.oneOf) return 'json';
  return 'unknown';
}
