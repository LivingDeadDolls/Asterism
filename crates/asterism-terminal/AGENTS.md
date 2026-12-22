# asterism-terminal

役割: responsibility（責務の crate）。

## 責務

ターミナル（PTY）のセッションの持ち主（DESIGN §2「PTY」。DESIGN §3.1 の図には無い責務。仮決め K54）。キーはタスクとパネル。

- `terminals::Terminals`: 開く（同じキーで動いているものがあれば付け直すだけで、`run` は流さない）・書く・大きさ・出力の末尾（上限 `TAIL_BYTES`）・受け口の付け外し（外してもシェルは止めない）・前面のコマンド・止める（タブを明示で閉じたとき、タスクの片付け、アプリの終了だけ）。
- コマンドは `terminal.open`・`write`・`read`・`resize`・`close`・`list`・`which`・`saved`・`clearResumable`・`wait`（呼んだ後の出力を待つ）と `agent.prompt`・`agent.wait`・`agent.targets`（TUI のエージェントに指示を送る・ターンの数で待つ・送り先の候補と送れない理由。`agent.prompt` は `Terminals::write_to_agent` で、前面が起動したエージェント（`terminal.open` の `agent`、または起動した後に最初に前面に出たシェル以外のもの。初めて前面に出たときのプロセス（名前とプロセスグループ。`PtyProcess::foreground_group`）に結び付け、それが前面から去ったら忘れる。`AgentFront`）か claude・codex で、承認待ちかを確かめられる（フックが届いた・OSC 7501 を読んだ）ときだけ書く。承認待ちのとき・画面に承認の画面が出ているとき（`approval_screen`。画面の文字は PTY の port の `PtyProcess::screen`）は書かない。判定は `prompt_refusal` の 1 か所で、`agent.targets` も同じものを使う）（画面と CLI が使う。画面のコマンド `terminal.new` とは別）。`which` はターミナルから起動できるコマンドかを PTY の port（`Pty::which`）に聞く。
- 残す（`saved.rs`、port `SavedStore`）: アプリの終了（`close_all`）と休止（`hibernate_idle`）で、出力の末尾とエージェントのセッション（フックの `session_id`）を残す。次に新しく起動したときに出力の先頭へ写し（`restored_prelude`）、「再開」（`Resumable`）を持つ。タブを明示で閉じた・タスクを片付けたら消す。休止は Idle・セッション ID が分かる・前面がそのエージェントのときだけ（自動で止める唯一の例。仮決め K70）
- サブエージェント（`subagents.rs`）: ターミナルで動く Claude Code のフック（`SubagentStart`・`SubagentStop`・`Agent` / `Task` ツールの `PreToolUse`・`PostToolUse`・`SessionEnd`）から、ターミナルごとの一覧（上限 50）を持ち、`terminal.list` の各行の `subagents` で返す。変わったら `observe_subagents` の口に知らせる（kernel の `Event` には載せない）
- 出力は kernel の `Event` に載せない（全ウィンドウに配られ、protocol の版が上がるため）。ADE が受け口（Tauri の Channel）で付けたウィンドウにだけ送る。

PTY は port（`pty::Pty`）越しに呼ぶ。実装は asterism-adapter-pty。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない（PTY・プロセス・スレッドの読み取りは adapter）

## 触ってよい範囲

- この crate の中。止める操作は明示の呼び出しと休止（`hibernate_idle`）だけにする（受け口が外れた・画面の部品が消えたことで止めない）
- コマンドを足したら `specs` と `run` の両方に足し、`cargo run -p asterism-core --bin export-commands -- ui/src/domain` と偽の core（`ui/src/adapters/fake/FakeCoreAdapter.ts`）も合わせる
