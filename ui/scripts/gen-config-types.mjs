// Rust が出力した JSON Schema から、設定の TypeScript 型を作る。
// 先に `cargo run -p asterism-config --bin export-schema -- ui/src/domain/config` を実行すること。
import { readFile, writeFile } from 'node:fs/promises';
import { compile } from 'json-schema-to-typescript';

const dir = new URL('../src/domain/config/', import.meta.url);
// title は設定画面に出す日本語の名前。json-schema-to-typescript は title を型名に使うので外す（title という名前の設定項目は値がオブジェクトなので残る）
const schema = JSON.parse(await readFile(new URL('schema.json', dir), 'utf8'), (k, v) => (k === 'title' && typeof v === 'string' ? undefined : v));
const ts = await compile(schema, 'Config', {
  bannerComment: '// 自動生成: ui/scripts/gen-config-types.mjs（手で編集しない）',
  additionalProperties: false,
  style: { singleQuote: true },
});
await writeFile(new URL('types.gen.ts', dir), ts);
