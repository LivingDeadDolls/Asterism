/** 密結合を CI で止めるための依存ルール。詳細は AGENTS.md。 */
module.exports = {
  forbidden: [
    {
      name: 'tauri-only-in-tauri-adapters',
      comment: '@tauri-apps/*（api と plugin）を使ってよいのは adapters/tauri だけ',
      severity: 'error',
      from: { pathNot: '^src/adapters/tauri/' },
      to: { path: '@tauri-apps/' },
    },
    {
      name: 'domain-is-pure',
      comment: 'domain は他の層に依存しない',
      severity: 'error',
      from: { path: '^src/domain/' },
      to: { path: '^src/(ports|adapters|app|features)/' },
    },
    {
      name: 'components-are-presentational',
      comment: 'components は見た目だけの共有部品。状態や外の世界を知らない',
      severity: 'error',
      from: { path: '^src/components/' },
      to: { path: '^src/(ports|adapters|app|features)/' },
    },
    {
      name: 'ports-depend-only-on-domain',
      severity: 'error',
      from: { path: '^src/ports/' },
      to: { path: '^src/(adapters|app|features)/' },
    },
    {
      name: 'adapters-do-not-know-ui',
      severity: 'error',
      from: { path: '^src/adapters/' },
      to: { path: '^src/(app|features)/' },
    },
    {
      name: 'only-composition-knows-adapters',
      comment: 'adapters を import してよいのは app/composition.ts だけ',
      severity: 'error',
      from: { path: '^src/', pathNot: ['^src/adapters/', '^src/app/composition\\.ts$'] },
      to: { path: '^src/adapters/' },
    },
    {
      name: 'features-do-not-import-each-other',
      comment: '機能どうしは app の store とコマンド経由でつなぐ（workspace と shell は画面の組み立て役なので例外）',
      severity: 'error',
      from: { path: '^src/features/([^/]+)/', pathNot: '^src/features/(workspace|shell)/' },
      to: { path: '^src/features/', pathNot: '^src/features/$1/' },
    },
    {
      name: 'no-circular',
      comment: '自分自身の import（再帰コンポーネント）だけは許す',
      severity: 'error',
      from: { path: '(^src/.+)' },
      to: { circular: true, pathNot: '^$1$' },
    },
  ],
  options: {
    doNotFollow: { path: 'node_modules' },
    tsPreCompilationDeps: true,
    tsConfig: { fileName: 'tsconfig.json' },
    enhancedResolveOptions: { extensions: ['.ts', '.svelte', '.js', '.json'] },
  },
};
