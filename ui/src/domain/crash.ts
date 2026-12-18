/** 画面の捕まえていないエラーのうち、記録するもの（メッセージとスタック）。記録しないものは null。 */
export function crashOf(error: unknown): { message: string; stack: string } | null {
  // window の error で error が無いもの（ResizeObserver の知らせ・読み込めなかったスクリプトなど）は、落ちたのではないので記録しない
  if (error === null || error === undefined) return null;
  if (error instanceof Error) return { message: `${error.name}: ${error.message}`, stack: error.stack ?? '' };
  return { message: String(error), stack: '' };
}

/** 前に知らせたもの（`seen`。最後のファイル名）より新しいクラッシュ。ファイル名が日時で始まるので名前の順で比べる */
export function freshCrashes(names: string[], seen: string): string[] {
  return names.filter((n) => n > seen);
}
