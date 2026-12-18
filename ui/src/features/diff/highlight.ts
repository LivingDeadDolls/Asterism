import { highlightHunks, languageOf } from '../../domain/diff-highlight';
import type { FileDiff } from '../../domain/diff';

/** highlight.js は別のチャンクにして、色を付ける差分を初めて表示したときに読み込む（最初の画面を重くしない） */
let loading: Promise<typeof import('./hljs')> | null = null;

/**
 * 差分の行ごとの色付きの HTML（hunk ごと、行の並び）。言語が分からない・バイナリ・大きすぎる・読み込めないときは null（色なしで出す）
 */
export async function highlightDiff(diff: FileDiff, path: string): Promise<string[][] | null> {
  const lang = languageOf(path);
  if (!lang || diff.binary || !diff.hunks.length) return null;
  try {
    const { highlight } = await (loading ??= import('./hljs'));
    return highlightHunks(diff.hunks, (code) => highlight(code, lang));
  } catch {
    return null;
  }
}
