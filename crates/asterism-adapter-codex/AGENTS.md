# asterism-adapter-codex

役割: adapter。

## 責務

Codex の CLI に、Asterism が起動の引数（`-c hooks.SessionStart=…`）で渡すフックの信頼の印（`-c hooks.state=…` の値）を出させる。ハッシュの数え方を Codex の中の作りからまねず、使い捨ての CODEX_HOME（Asterism のホームの下の `codex-probe/`）で `codex app-server` を起動し、`hooks/list` の `currentHash` を受け取る。

- 利用者の `~/.codex`（config.toml・hooks.json）は読まず、書き換えない。`codex --version` も使い捨ての CODEX_HOME で呼ぶ（Codex はそれだけでも CODEX_HOME に書く）
- 出せたハッシュは、Codex の版（`codex --version`）とフックの定義ごとに `<ホーム>/codex-hook-trust.json` に覚える。出せなかったこと（古い・失敗・時間切れ）は覚えない
- Codex の出力はコマンド行に入るので、キーとハッシュの形を確かめてから使う（覚えたものを読むときも）
- 出せなければ `None`。起動は止めない（利用者が Codex で 1 回確認する）

呼ぶのは ADE（`src-tauri/src/commands/codex_hook_trust.rs`）。フックの定義は画面（`ui/src/domain/agent-command-line.ts` の `CODEX_HOOKS`）が渡す（定義を 1 か所に保つため）。

## 持ってよい依存

- workspace の crate: なし
- 外部: `serde_json`

## 触ってよい範囲

- この crate の中
- テストは一時フォルダと、偽の `codex`（シェルスクリプト）で回す。実物の Codex を呼ぶテストは書かない
