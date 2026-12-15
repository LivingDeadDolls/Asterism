# asterism-adapter-git

役割: adapter。

## 責務

`git` コマンドを呼んで、asterism-worktree の port（`Git`）を実装する。ワークツリーを作った直後の準備（`worktree.setup` のコピー・リンク・コマンド）もここ。

- どの操作も、渡されたフォルダが git の作業ツリーの一番上かを先に確かめる（`GitCli::check_top`）。git は親フォルダへ遡るので、確かめないと git でないフォルダから外側の別のリポジトリを書き換えてしまう。
- 準備のコピー元はリポジトリの中、コピー先・リンク先はワークツリーの中に限る（`..` と絶対パスは受け付けない）。準備が失敗しても、ワークツリーは消さない。

## 持ってよい依存

- workspace の crate: `asterism-kernel`、`asterism-worktree`
- 外部: `globset`。git のライブラリ（libgit2 など）は入れない（`git` コマンドを呼ぶ）

## 触ってよい範囲

- この crate の中
- テストは `tempfile` の一時フォルダの中にリポジトリを作り、`GitCli::isolated()`（利用者の git の設定を読まない）で呼ぶ。Asterism 自身の作業ツリーの中（`target/` を含む）でリポジトリを作らない
