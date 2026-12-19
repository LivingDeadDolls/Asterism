/** 説明の 1 片。code は `…` で囲んだ部分（等幅で表示する） */
export type Piece = { text: string; code: boolean };

/** `…` で囲んだ部分を等幅の片に分ける。対になっていない最後の ` は文字のまま残す */
export function pieces(text: string): Piece[] {
  const parts = text.split('`');
  if (parts.length % 2 === 0) {
    const tail = parts.pop()!;
    parts[parts.length - 1] += '`' + tail;
  }
  return parts.map((t, i) => ({ text: t, code: i % 2 === 1 })).filter((p) => p.text);
}

/**
 * 説明を、画面にいつも出す 1 行目と「詳しく」で開く残りに分ける。
 * Rust の doc コメントの 1 行目が画面用で、2 行目以降は設定ファイルの書き方などの補足
 */
export function splitDescription(text: string): { summary: string; details: string } {
  const i = text.indexOf('\n');
  return i < 0 ? { summary: text, details: '' } : { summary: text.slice(0, i), details: text.slice(i + 1).trim() };
}
