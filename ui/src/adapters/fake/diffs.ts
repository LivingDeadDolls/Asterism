import type { FileDiff } from '../../domain/diff';

/** モック用の固定の差分。 */
export const CALLBACK_DIFF: FileDiff = {
  path: 'src/auth/callback.ts',
  hunks: [
    {
      header: '@@ -12,7 +12,9 @@ export async function callback(req: Request) {',
      lines: [
        { type: 'ctx', text: '  const session = await createSession(req);' },
        { type: 'del', text: '  const to = req.query.next;' },
        { type: 'add', text: '  const to = safeRedirect(req.query.next, "/");' },
        { type: 'ctx', text: '  return redirect(to);' },
        { type: 'ctx', text: '}' },
        { type: 'add', text: '' },
        { type: 'add', text: 'const safeRedirect = (next: string | undefined, fallback: string) =>' },
        { type: 'add', text: '  next?.startsWith("/") && !next.startsWith("//") ? next : fallback;' },
      ],
    },
  ],
};

export const EXPORT_DIFF: FileDiff = {
  path: 'src/export/csv.ts',
  hunks: [
    {
      header: '@@ -0,0 +1,6 @@',
      lines: [
        { type: 'add', text: 'export function toCsv(rows: Record<string, unknown>[]): string {' },
        { type: 'add', text: '  const head = Object.keys(rows[0] ?? {});' },
        { type: 'add', text: '  const esc = (v: unknown) => `"${String(v ?? "").replaceAll(\'"\', \'""\')}"`;' },
        { type: 'add', text: '  return [head, ...rows.map((r) => head.map((h) => r[h]))].map((l) => l.map(esc).join(",")).join("\\n");' },
        { type: 'add', text: '}' },
      ],
    },
  ],
};

/** 一覧画面に CSV のダウンロードのボタンを足す（CSV エクスポートのタスクの 2 つ目のファイル） */
export const EXPORT_BUTTON_DIFF: FileDiff = {
  path: 'src/pages/list.tsx',
  hunks: [
    {
      header: '@@ -1,8 +1,14 @@ import { fetchRows } from "../api/client";',
      lines: [
        { type: 'ctx', text: 'import { fetchRows } from "../api/client";' },
        { type: 'add', text: 'import { toCsv } from "../export/csv";' },
        { type: 'ctx', text: '' },
        { type: 'ctx', text: 'export async function renderList(root: HTMLElement) {' },
        { type: 'ctx', text: '  const rows = await fetchRows();' },
        { type: 'ctx', text: '  root.replaceChildren(...rows.map(renderRow));' },
        { type: 'add', text: '  const button = document.createElement("button");' },
        { type: 'add', text: '  button.textContent = "CSV でダウンロード";' },
        { type: 'add', text: '  button.onclick = () => download("list.csv", toCsv(rows));' },
        { type: 'add', text: '  root.append(button);' },
        { type: 'ctx', text: '}' },
      ],
    },
  ],
};

export const API_DIFF: FileDiff = {
  path: 'src/api/client.ts',
  hunks: [
    {
      header: '@@ -1,14 +1,8 @@',
      lines: [
        { type: 'del', text: 'export async function getUsers() {' },
        { type: 'del', text: '  const res = await fetch("/api/users");' },
        { type: 'del', text: '  if (!res.ok) throw new Error(res.statusText);' },
        { type: 'del', text: '  return res.json();' },
        { type: 'del', text: '}' },
        { type: 'add', text: 'async function get<T>(path: string): Promise<T> {' },
        { type: 'add', text: '  const res = await fetch(path);' },
        { type: 'add', text: '  if (!res.ok) throw new Error(res.statusText);' },
        { type: 'add', text: '  return res.json();' },
        { type: 'add', text: '}' },
        { type: 'add', text: 'export const getUsers = () => get<User[]>("/api/users");' },
      ],
    },
  ],
};

export const DIFFS_BY_SLUG: Record<string, FileDiff[]> = {
  'fix-login': [CALLBACK_DIFF],
  'add-export': [EXPORT_DIFF, EXPORT_BUTTON_DIFF],
  'refactor-api': [API_DIFF],
};
