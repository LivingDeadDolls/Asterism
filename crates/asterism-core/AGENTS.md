# asterism-core

役割: core（組み立て役）。

## 責務

責務の crate のコマンドを登録簿に載せ、出たイベントを対応表（`routes.rs`）のとおりに配る。設定の承認ルール（asterism-config の型）を判定の型（asterism-approval）に詰め替えて判定する口（`approval::decide`。K3 の案 A）も持つ。今つないでいるのは asterism-task（タスク・プロジェクト・配置）、asterism-session（会話の記録）、asterism-worktree（ワークツリー。git は asterism-adapter-git）、asterism-terminal（ターミナル。PTY は asterism-adapter-pty。出力は Event に載せず、ADE が `Core::terminals()` で受け口を付ける）。受け手は「購読者（画面・protocol）」「ターミナルを止める」「ワークツリーの片付け」（後の 2 つは `TaskMarkedDone`）。受け手の失敗は stderr とコマンドの戻り値（`receiverErrors`）に出す。外（画面・将来のプラグイン）からのコマンドの登録も、中と同じ形で受ける。前の版が入れていたデモのプロジェクトを、コマンドを呼んで一覧から外す口（`legacy_demo::remove_from_projects`）もある。自分ではロジックを持たない。

## 持ってよい依存

- workspace の crate: kernel・責務の crate・adapter（依存の表の uses に書いたもの）
- 外部: `serde_json`。tauri には依存しない（GUI は asterism-ade）

## 触ってよい範囲

- 新しい責務の crate をつなぐときは `core.rs` に登録を足し、その crate のイベントを `routes.rs` の対応表に足す
- 対応表を変えたら `routing_table_is_pinned` のテストを直して、意図した受け手かを確かめる
- 判定や状態の操作を書きたくなったら、それは責務の crate の仕事
