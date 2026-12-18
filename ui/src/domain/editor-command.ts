import { typedShellQuote } from './shell-quote.ts';

/**
 * 設定 `editor.command`（例: `code {path}`）から、ターミナルで流すコマンドを作る。
 * `{path}` はファイルの絶対パス（シェルの単語 1 つとして囲む）に置き換え、書かなければ末尾に足す。
 */
export function editorCommand(template: string, path: string): string {
  const quoted = typedShellQuote(path);
  // 1 回の走査で関数で置き換える（差し込んだパスの中の {path} や $ を、もう一度読ませない）
  return template.includes('{path}') ? template.replace(/\{path\}/g, () => quoted) : `${template.trim()} ${quoted}`;
}
