# asterism-forge

役割: responsibility（責務の crate）。

## 責務

リポジトリをホストするサービス（GitHub）とのやり取り: PR の作成（`forge.prCreate`）、今のブランチの PR の状態（`forge.prStatus`）、開いている Issue の一覧（`forge.issues`）、今のコミットの CI の結果（`forge.checks`。`gh run list --commit`、ワークフローごとに最後の実行）（PLAN P6）。

サービスは port（`forge::Forge`）越しに呼ぶ。実装は asterism-adapter-gh（`gh` コマンド）。フォルダ（リポジトリかワークツリー）は呼ぶ側が明示で渡す。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない（ネットワーク・プロセスは adapter）

## 触ってよい範囲

- この crate の中。PR を作る操作は、コマンドで明示されたときだけ
- コマンドを足したら `specs` と `run` の両方に足し、`cargo run -p asterism-core --bin export-commands -- ui/src/domain` と偽の core（`ui/src/adapters/fake/FakeCoreAdapter.ts`）も合わせる
