/** schemars が出力した JSON Schema を、設定画面の部品の種類に読み替える。 */
export type Schema = {
  $ref?: string;
  type?: string | string[];
  description?: string;
  properties?: Record<string, Schema>;
  additionalProperties?: Schema | boolean;
  items?: Schema;
  enum?: unknown[];
  oneOf?: Schema[];
  const?: unknown;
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
  const name = s.$ref.replace('#/$defs/', '');
  return { ...root.$defs?.[name], description: s.description ?? root.$defs?.[name]?.description };
}

const types = (s: Schema) => (Array.isArray(s.type) ? s.type : s.type ? [s.type] : []);

export function nullable(s: Schema): boolean {
  return types(s).includes('null');
}

export function enumOptions(s: Schema): { value: string; label: string }[] | null {
  if (s.enum) return s.enum.map((v) => ({ value: String(v), label: String(v) }));
  // 説明つきの値は { const }、説明なしの値はまとめて { enum: [...] } で出てくる（schemars の出力）
  if (s.oneOf?.length && s.oneOf.every((o) => o.const !== undefined || o.enum)) {
    return s.oneOf.flatMap((o) =>
      o.enum
        ? o.enum.map((v) => ({ value: String(v), label: String(v) }))
        : [{ value: String(o.const), label: o.description ? `${o.const} — ${o.description}` : String(o.const) }],
    );
  }
  return null;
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
