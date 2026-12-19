/** 複数を選ぶ欄（列挙の配列）のチェックボックスの 1 行 */
export type ChoiceRow = { value: string; label: string; on: boolean; first: boolean; last: boolean };

/**
 * 行の並び。順番に意味がある欄（ordered）は、オンの値を保存した順に並べ、その後にオフの値を選択肢の順に並べる。
 * 順番に意味が無い欄は選択肢の順のまま
 */
export function choiceRows(value: string[], options: { value: string; label: string }[], ordered: boolean): ChoiceRow[] {
  const on = [...new Set(value)].filter((v) => options.some((o) => o.value === v));
  const label = (v: string) => options.find((o) => o.value === v)?.label ?? v;
  const row = (v: string) => ({ value: v, label: label(v), on: on.includes(v), first: on[0] === v, last: on.at(-1) === v });
  if (!ordered) return options.map((o) => row(o.value));
  return [...on, ...options.map((o) => o.value).filter((v) => !on.includes(v))].map(row);
}

/** オンにした値は末尾に足し、オフにした値は除く（ほかの値の順は変えない） */
export function toggleChoice(value: string[], v: string, on: boolean): string[] {
  const rest = value.filter((x) => x !== v);
  return on ? [...rest, v] : rest;
}

/** オンの値を 1 つ前（-1）か後（+1）と入れ替える */
export function moveChoice(value: string[], v: string, by: -1 | 1): string[] {
  const i = value.indexOf(v);
  const j = i + by;
  if (i < 0 || j < 0 || j >= value.length) return value;
  const next = [...value];
  [next[i], next[j]] = [next[j], next[i]];
  return next;
}
