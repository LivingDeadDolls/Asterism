# Asterism で作業するエージェントへのルール

設計の全体は [DESIGN.md](DESIGN.md) にある。コードを変更するときは、次のルールを守ること。

## アーキテクチャ

- **密結合を禁止する。** 依存は外側から内側への一方向に限る。
  - Rust: 依存してよい向きは `crates/asterism-boundaries/boundaries.toml`（依存の表）に書き、`cargo test` が `cargo metadata` と突き合わせて検査する。kernel と責務の crate（approval、config など）に I/O（fs、tauri、DB）を入れない。責務の crate どうしは依存しない。
  - crate ごとの責務・依存・触ってよい範囲は、各 crate の AGENTS.md に書く。crate を作ったら表と AGENTS.md を同時に足す。
  - フロント: `features` → `ports` ← `adapters`。`features` と `app` から `adapters` を直接 import するのは禁止で、例外は `app/composition.ts` だけ。`@tauri-apps/*`（api と plugin）を import してよいのは `ui/src/adapters/tauri/` だけ。
- **1 ファイルには 1 つの責務だけを持たせる。** ファイルの数は増えてよい。1 つのファイルに複数の役割が混ざったら分割する。
- `src-tauri`（crate 名は `asterism-ade`）には、組み立て（composition root）と Tauri コマンドの薄い窓口だけを置く。ロジックは crate 側に書く。
- crate の構成は PLAN.md の P0 で DESIGN.md §3 の形（責務ごとの crate、互いに依存しない）に移す。新しく作る crate は、最初から DESIGN.md §3.2 の規則に従う。

## 検証

次がすべて通ること。CI でも同じものを実行している。

```sh
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cd ui && pnpm test && pnpm check && pnpm depcruise
```

## 設定のスキーマを変えたとき

```sh
cargo run -p asterism-config --bin export-schema -- ui/src/domain/config
cd ui && pnpm gen:config-types
```

## core のコマンドを変えたとき

責務の crate（asterism-task など）の `specs()` を変えたら（コマンドを足す・引数を変える・`when` や `hidden` を変える）:

```sh
cargo run -p asterism-core --bin export-commands -- ui/src/domain
cd ui && pnpm test
```

- `ui/src/domain/core-commands.json` は CI が差分を検査する。書き出し直してコミットする
- ブラウザ用の偽の core（`ui/src/adapters/fake/FakeCoreAdapter.ts`）は、この JSON の全 ID を実装していることをテストで確かめている。コマンドを足したら偽の core にも同じ動きを足す
- 線に乗る型（kernel の `CommandSpec`・`CommandError`・`Event`）の形を変えたら、asterism-protocol の `VERSION` を上げる（`crates/asterism-protocol/AGENTS.md`）

## when 式を変えたとき

Rust（`crates/asterism-command/src/when/`）と TS（`ui/src/domain/when.ts`）の両方を直し、共有の期待値 `crates/asterism-command/tests/when-cases.json` に例を足す。キー入力のたびに同期で評価するため、TS にも評価器がある。

## 公開リポジトリとしての注意

実在するユーザーのパス、アカウント名、メールアドレスを、コード・fixture・コミットに入れない。fixture の名前は汎用的なもの（web-app など）にすること。
