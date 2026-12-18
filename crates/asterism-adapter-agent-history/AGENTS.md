# asterism-adapter-agent-history

役割: adapter。

## 責務

エージェントのセッションのファイルを読む（asterism-agent-history の port `History`）。Claude Code は `~/.claude/projects/<作業フォルダの英数字以外を - にしたもの>/<ID>.jsonl`、Codex は `~/.codex/sessions/**/rollout-*.jsonl`（最初の行 `session_meta` の `cwd`・`id`）。

- どちらもエージェントの中の形式なので、知らない行・読めない行は飛ばす。発言の無いセッションは出さない（続きから始められない）
- ファイルには書かない・消さない（`codex delete`・`codex archive` も呼ばない）

## 持ってよい依存

- workspace の crate: `asterism-agent-history`
- 外部: `serde_json`

## 触ってよい範囲

- この crate の中。テストは一時フォルダに作った見本のファイルで行う（利用者のホームを読まない）
