# asterism-adapter-config-fs

役割: adapter。

## 責務

設定ファイル（TOML）の読み込み、コメントと書式を残した書き戻し（`toml_edit`、一時ファイル + rename）、ディレクトリ単位のファイル監視、初回の雛形の作成。

## 持ってよい依存

- workspace の crate: `asterism-kernel`、`asterism-config`
- 外部: `toml`、`toml_edit`、`notify` など I/O のためのもの

## 触ってよい範囲

- この crate の中。設定のモデルや合成の規則を変えたくなったら、それは `asterism-config` の仕事
- 保存先のパスは `paths.rs` にまとめる。`ASTERISM_HOME` でホームを差し替えられることを壊さない（テストと手での確認が使う）
