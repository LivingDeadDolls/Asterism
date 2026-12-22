/** シェル（sh・zsh）の単語 1 つとしてそのまま渡るように囲む。`$( )` やバッククォートも展開されない。 */
export const shellQuote = (s: string) => `'${s.replaceAll("'", "'\\''")}'`;
