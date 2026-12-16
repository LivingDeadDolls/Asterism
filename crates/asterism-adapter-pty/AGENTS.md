# asterism-adapter-pty

役割: adapter。

## 責務

portable-pty で PTY を開き、asterism-terminal の port（`Pty`）を実装する。出力は読み取りのスレッドがバイトの塊のまま渡し、子の終了は回収のスレッドが知らせる（呼び出し側のスレッドで待たない）。

- `LANG`・`TERM`・`COLORTERM` は、無いときだけ入れる（Finder から起動した .app には `LANG` が無いため）。
- 止めるときは、シェルのプロセスグループと前面のプロセスグループに SIGHUP を送る。
- 前面のコマンドの名前は `ps -o comm=` で読む。
- `saved_store.rs`: ターミナルの残した出力（asterism-terminal の `SavedStore`）を `<ASTERISM_HOME>/terminals/<タスク>/<パネル>.json` に 0600 で置く。
- `which`（`which.rs`）: ログインシェル（`$SHELL -l -i`）の PATH と、CLI のインストーラーがよく置く場所から、起動できるコマンドかを調べる。PATH は初めて調べたときのものを覚える。

## 持ってよい依存

- workspace の crate: `asterism-terminal`
- 外部: `portable-pty`、`libc`（`killpg`）

## 触ってよい範囲

- この crate の中
- テストは `/bin/sh` を一時フォルダで動かす（`HOME` を一時フォルダに、`ENV` を空にして、利用者の rc を読ませない）。止めた後にプロセスがいないことを確かめる
