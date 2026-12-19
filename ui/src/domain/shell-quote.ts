/** シェル（sh・zsh）の単語 1 つとしてそのまま渡るように囲む。`$( )` やバッククォートも展開されない。 */
export const shellQuote = (s: string) => `'${s.replaceAll("'", "'\\''")}'`;

/**
 * 対話シェルに打ち込んで渡すための囲み方（ターミナルの起動時のコマンド行）。制御文字（タブ・改行など）を含むときは
 * `$'…'` の形にして `\t` `\n` などの文字で書く（打ち込むと、引用符の中でもタブは補完として読まれ、消えるため）。
 * 含まなければ shellQuote と同じ
 */
export function typedShellQuote(s: string): string {
  if (!/[\x00-\x1f\x7f]/.test(s)) return shellQuote(s);
  // `'` は \x27 で書く（\' だと bash 3.2 の履歴展開が引用の終わりと読み、後ろの ! を展開して失敗する）
  const named: Record<string, string> = { '\t': '\\t', '\n': '\\n', '\r': '\\r', '\\': '\\\\', "'": '\\x27' };
  const body = [...s]
    .map((c) => named[c] ?? (/[\x00-\x1f\x7f]/.test(c) ? `\\x${c.charCodeAt(0).toString(16).padStart(2, '0')}` : c))
    .join('');
  return `$'${body}'`;
}
