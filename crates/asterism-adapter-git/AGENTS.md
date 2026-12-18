# asterism-adapter-git

役割: adapter。

## 責務

`git` コマンドを呼んで、asterism-worktree の port（`Git`）と asterism-scm の port（`ScmGit`。差分・状態・コミット・push。`TreeFiles`。エクスプローラーのファイルの作成・名前の変更）を実装する。ワークツリーを作った直後の準備（`worktree.setup` のコピー・リンク・コマンド）もここ。

- どの操作も、渡されたフォルダが git の作業ツリーの一番上かを先に確かめる（`GitCli::check_top`）。git は親フォルダへ遡るので、確かめないと git でないフォルダから外側の別のリポジトリを書き換えてしまう。
- git は標準入力を閉じ、`GIT_TERMINAL_PROMPT=0` で呼ぶ（push が認証の入力を待って固まらないように）。push は force しない。`GIT_EDITOR=true` も付ける（merge・rebase の `--continue` がエディタを待って固まらないように）。
- asterism-scm の `CommandRunner`（コミットのメッセージを作るコマンド）は `shell`: `/bin/sh -c` で、時間の上限を過ぎたらプロセスグループごと止め、出力は上限まで読む。
- 準備でコピー・リンクしたものは、リポジトリの `info/exclude`（コミットしない手元だけの無視の一覧。ワークツリーで共有）に足す（「全部コミット」で拾わないように。`.gitignore` の `node_modules/` は symlink に当たらない）。
- ファイルの作成・名前の変更は上書きせず、途中のフォルダがリンクなら断る（リンクの先が作業ツリーの外のことがある）。
- 準備のコピー元はリポジトリの中、コピー先・リンク先はワークツリーの中に限る（`..` と絶対パスは受け付けない）。準備が失敗しても、ワークツリーは消さない。

## 持ってよい依存

- workspace の crate: `asterism-kernel`、`asterism-worktree`、`asterism-scm`
- 外部: `globset`、`libc`（時間切れのコマンドをプロセスグループごと止める）。git のライブラリ（libgit2 など）は入れない（`git` コマンドを呼ぶ）

## 触ってよい範囲

- この crate の中
- テストは `tempfile` の一時フォルダの中にリポジトリを作り、`GitCli::isolated()`（利用者の git の設定を読まない）で呼ぶ。Asterism 自身の作業ツリーの中（`target/` を含む）でリポジトリを作らない
