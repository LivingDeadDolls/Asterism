# asterism-task

役割: responsibility（責務の crate）。

## 責務

タスクの一覧・並び順・対応済みと、プロジェクトの一覧（DESIGN §3.1）。保存は port（`repository::TaskRepository`、実装は asterism-adapter-sqlite）。`persistent::PersistentBoard` が写しに当てて保存できてから入れ替える。自分のコマンド（`task.*`）を `commands::specs` と `commands::run` で差し出し、変化はイベント（kernel の `Event`）で知らせる。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ。`asterism-command` にも依存しない（組み立ては core）
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない

## 触ってよい範囲

- この crate の中。コマンドを足したら `specs` と `run` の両方に足す（テストが、すべての説明が実行できることを確かめる）
- 片付け（ワークツリーの削除）はこの crate の仕事ではない。`TaskMarkedDone` に `Cleanup` を載せるだけ
- プロジェクト（`project.*`）は、一覧（外したものを除く）が変わったときだけ `ProjectsChanged` を出す。外したものは印を付けて残す（seed で戻らないように）
- 作業場所ごとのタブの配置（`layout.list` / `layout.save` / `layout.forget`）は中身を見ない JSON で持つ。各ウィンドウが自分の配置を持つので、イベントは出さない
- 保存は「前後の状態（`State`：タスク・プロジェクト・配置・消したタスクの ID）が違うときだけ」。消したタスクの ID は新しいタスクに使い回さない（設定・配置・会話が ID に結び付く）
- 画面の付帯情報（エージェント・起動の条件・Issue）は `meta`（JSON のオブジェクト）として、中身を見ずに保存して `task.list` で返す。中身の型を持たない（worktree・session の責務の crate ができたら、そちらに移す）。例外は `task.editMetaList` で、配列の要素を `id` で突き合わせ、中身が等しい要素を消す（複数のウィンドウが同じ配列を読んで書くと、片方の分が消えるため。画面のレビューのメモ）
- 画面は自分で作った slug（NFKC をかけたもの、`issue-N` など）を `task.add` の `slug` で渡し、重なりの解消だけをここで行う。引数の無いときの `slugify` は TS とほぼ同じだが NFKC をかけない（全角英数だけの名前は `task` になる。docs/overnight-log.md の K7）
