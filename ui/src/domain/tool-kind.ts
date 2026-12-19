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

/** 承認ルールで選べる種類（switch_mode はルールの対象にしない）。値は設定に書く形、名前は画面だけ */
export const RULE_TOOL_KINDS: [string, string][] = ['read', 'edit', 'delete', 'move', 'search', 'execute', 'think', 'fetch', 'other'].map((k) => [k, TOOL_KIND_LABELS[k]]);

export const toolKindLabel = (kind: string): string => (Object.hasOwn(TOOL_KIND_LABELS, kind) ? TOOL_KIND_LABELS[kind] : kind);
