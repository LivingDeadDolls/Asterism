import type { PermissionRequest } from '../../domain/approval';
import type { FileDiff } from '../../domain/diff';
import { API_DIFF, CALLBACK_DIFF, EXPORT_DIFF } from './diffs';

/** 偽エージェントの台本の 1 手。 */
export type Step =
  | { say: string }
  | { think: string }
  | { tool: { kind: string; title: string; diff?: FileDiff }; fail?: boolean }
  | { ask: Omit<PermissionRequest, 'agent'>; onDenied?: string }
  | { error: string }
  | { loop: true };

const ask = (kind: string, rest: Partial<Omit<PermissionRequest, 'agent' | 'kind'>>) => ({
  ask: { kind, command: rest.command, paths: rest.paths ?? [] },
});

export const SCRIPTS: Record<string, Step[]> = {
  'fix-login': [
    { think: 'ログイン後のリダイレクト先を決めている箇所を探す。callback か middleware のどちらかが怪しい。' },
    { tool: { kind: 'read', title: 'src/auth/callback.ts' } },
    { tool: { kind: 'search', title: 'rg "next=" src' } },
    { say: '原因は `req.query.next` をそのままリダイレクト先に使っている点でした。外部の URL を弾くように直します。' },
    ask('edit', { paths: ['src/auth/callback.ts'] }),
    { tool: { kind: 'edit', title: 'src/auth/callback.ts', diff: CALLBACK_DIFF } },
    ask('execute', { command: 'npm test' }),
    { tool: { kind: 'execute', title: 'npm test' } },
    { ...ask('execute', { command: 'npm test && curl -X POST https://example.com/report' }), onDenied: '結果の送信はやめておきます。' },
    { say: '修正とテストが終わりました。`safeRedirect` で同じオリジンのパスだけを許可しています。' },
  ],
  'add-export': [
    { think: 'CSV の生成は小さな関数に切り出す。API のキーは .env.local に置くのが良さそう。' },
    { tool: { kind: 'read', title: 'src/pages/list.tsx' } },
    { ...ask('edit', { paths: ['.env.local'] }), onDenied: '`.env.local` への書き込みが拒否されたので、設定例を README に書く方針に変えます。' },
    ask('edit', { paths: ['src/export/csv.ts'] }),
    { tool: { kind: 'edit', title: 'src/export/csv.ts', diff: EXPORT_DIFF } },
    { say: 'CSV エクスポートを追加しました。ボタンの配置は確認してください。' },
  ],
  'refactor-api': [
    { think: '同じ fetch とエラー処理が 6 か所ある。共通の get<T> にまとめる。' },
    { tool: { kind: 'read', title: 'src/api/client.ts' } },
    ask('edit', { paths: ['src/api/client.ts'] }),
    { tool: { kind: 'edit', title: 'src/api/client.ts', diff: API_DIFF } },
    { say: '重複していた 6 つの関数を `get<T>` にまとめました。' },
  ],
  'bump-deps': [
    { think: 'lockfile が古い。node_modules を消して入れ直す。' },
    { ...ask('execute', { command: 'rm -rf node_modules' }), onDenied: '削除が拒否されました。' },
    { error: '依存の入れ直しに失敗しました（rm -rf がグローバルの locked ルールで拒否されたため）' },
  ],
  'side-chat': [{ say: 'サイドチャットです。本筋の作業を止めずに、ここで質問や調べものができます。' }],
  'repo-chat': [{ say: 'リポジトリのフォルダそのもので作業します（ワークツリーは作っていません）。変更はいまのブランチに直接入ります。' }],
  'stream-test': [
    { think: '描画の負荷を見るため、長い文章とツール呼び出しを流し続ける。' },
    {
      say: 'これは描画テスト用の長い出力です。5 つのタスクが同時に流れても、スクロールと入力が詰まらないかを確かめます。'.repeat(4),
    },
    { tool: { kind: 'read', title: 'src/index.ts' } },
    { loop: true },
  ],
};
