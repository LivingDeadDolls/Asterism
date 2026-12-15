/** `from` を `to` の位置へ動かした並びを返す（下へ動かすときは `to` の後ろ、上へは前に入る）。 */
export function moveItem<T>(items: T[], from: T, to: T): T[] {
  const i = items.indexOf(from);
  const j = items.indexOf(to);
  if (i === -1 || j === -1 || i === j) return items;
  const next = items.filter((x) => x !== from);
  next.splice(next.indexOf(to) + (i < j ? 1 : 0), 0, from);
  return next;
}
