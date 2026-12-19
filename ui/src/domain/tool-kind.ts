/** ACP のツールの種類（ToolKind）の画面の名前。知らない種類はそのまま出す */
const TOOL_KIND_LABELS: Record<string, string> = {
  read: '読み取り',
  edit: '編集',
  delete: '削除',
  move: '移動',
  search: '検索',
  execute: '実行',
  think: '思考',
  fetch: '取得',
  switch_mode: 'モードの切り替え',
  other: 'その他',
};

export const toolKindLabel = (kind: string): string => (Object.hasOwn(TOOL_KIND_LABELS, kind) ? TOOL_KIND_LABELS[kind] : kind);
