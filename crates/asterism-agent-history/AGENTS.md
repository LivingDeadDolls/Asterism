# asterism-agent-history

役割: responsibility（責務の crate）。

## 責務

ターミナルで動かしたエージェント（Claude Code・Codex）の過去のセッションの一覧と検索（`agentHistory.list`。作業フォルダで絞り、名前と中身の語で絞り、新しい順）。サブエージェントの発言の記録（`agentHistory.subagentTranscript`。adapter は Claude Code の記録の場所の中の `subagents/agent-*.jsonl` だけを読む）。

セッションの中身はエージェント自身のファイルにあり、写さない。読み方は port（`History`）越しで、実装は asterism-adapter-agent-history。再開・分岐のコマンド行は画面（`ui/src/domain/agent-command-line.ts` の `resumeLine`）が作る。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない

## 触ってよい範囲

- この crate の中。コマンドを足したら `specs` と `run` の両方に足し、`cargo run -p asterism-core --bin export-commands -- ui/src/domain` と偽の core も合わせる
