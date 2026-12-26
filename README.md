# Asterism ✦

軽量な ADE（Agent Development Environment）。git worktree 単位でタスクを隔離し、ACP（Agent Client Protocol）で複数の AI エージェントを並列に動かす。macOS 専用。Tauri v2 + Svelte 5 で作っている。

> **現状はモックです。** 設定の仕組み（TOML の 4 階層、ホットリロード、承認ルールの評価）は本物ですが、エージェント・Diff・ターミナルは偽物の adapter が固定のデータを返します。

設計は [DESIGN.md](DESIGN.md)、作業のルールは [AGENTS.md](AGENTS.md) を参照。

## 起動

[mise](https://mise.jdx.dev/) で Rust・Node・pnpm を揃える。

```sh
mise install
cd ui && pnpm install
pnpm tauri dev        # Tauri で起動（設定は ~/.asterism/ に保存される）
pnpm dev              # ブラウザだけで起動（設定は既定値の表示のみ）
```

初回起動時に `~/.asterism/config.toml` と、デモ用のリポジトリ `~/.asterism/demo/web-app/.asterism.toml` を作る（どちらも、ファイルが既にあれば何もしない）。設定の保存先を変えたいときは、環境変数 `ASTERISM_HOME` を指定する。

## モックで確かめられること

- タブと分割で組むレイアウト。タブをドラッグすると分割できる。配置はタスクごとに覚える。
- 5 つのタスクが並列でストリームを流す（`stream-test` はずっと流れ続ける）。
- 承認ルールの自動判定。例:
  - `npm test` はリポジトリのルールで許可される。
  - `npm test && curl …` は制御記号を含むので確認に回る。
  - `rm -rf` はグローバルの locked ルールで拒否される。
- 設定画面。JSON Schema から自動で組み立てる。各値に「どの階層の値か」を表示し、書き込む階層を選べる。
- 設定ファイルを外のエディタで編集すると、すぐに画面へ反映される。
- ターミナルのタブで、日本語 IME の入力を確かめられる（入力した 1 行を文字単位で表示する偽シェル）。

<!-- Karimei の GitHub プラグインの試し -->
