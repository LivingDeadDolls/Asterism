import type { ChangedFile } from './diff.ts';

/** シェルの 1 語として渡すための引用（`'` で囲み、中の `'` は `'\''` にする）。 */
export const shellQuote = (s: string) => `'${s.replaceAll("'", "'\\''")}'`;

/**
 * 設定 `diff.external_tool`（例: `difft {left} {right}`）から、ターミナルで流すコマンドを作る。
 * ターミナルの作業フォルダはタスクのワークツリーなので、パスは作業ツリーからの相対パスのまま渡す。
 * - `{left}`: ベースの側。比べた先のコミット（`from`）の中身をプロセス置換（`<(git show …)`）で渡す。足したファイル・まだ追加していないファイル・コミットの無いブランチは `/dev/null`
 * - `{right}`: 作業ツリーの側。消したファイルは `/dev/null`
 */
export function externalDiffCommand(template: string, file: ChangedFile, from: string | null): string {
  const before = file.kind === 'R' && file.oldPath ? file.oldPath : file.path;
  const added = file.kind === 'A' || file.kind === '?' || !from;
  const left = added ? '/dev/null' : `<(git show ${shellQuote(`${from}:${before}`)})`;
  const right = file.kind === 'D' ? '/dev/null' : shellQuote(file.path);
  return template.replaceAll('{left}', left).replaceAll('{right}', right);
}
