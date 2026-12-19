import { deref, enumOptions, type Schema } from './schema.ts';

/**
 * 設定の一覧（フック・定期実行・メニューの行など）の 1 件の見出し。
 * 名前・表示名・ID があればそれ、なければコマンドの名前、イベントの名前の順に使い、どれも無ければ fallback（「一覧の名前 N」）
 */
export function itemTitle(
  entry: Record<string, unknown>,
  item: Schema,
  root: Schema,
  fallback: string,
  commandTitle: (id: string) => string | undefined,
): string {
  const text = (k: string) => {
    const v = entry[k];
    return typeof v === 'string' && v.trim() ? v : undefined;
  };
  const named = text('name') ?? text('label') ?? text('title') ?? text('id');
  if (named) return named;
  const command = text('command');
  if (command === '-') return '区切り線';
  if (command) return commandTitle(command) || command;
  const event = text('event');
  if (event) return enumOptions(deref(item.properties?.event, root))?.find((o) => o.value === event)?.label ?? event;
  return fallback;
}
