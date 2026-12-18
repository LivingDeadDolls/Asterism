# asterism-adapter-macos

役割: adapter。

## 責務

macOS の機能を呼ぶ: URL を既定のブラウザで開く（`open`。http・https だけ）、ファイルを既定のアプリで開く・Finder で選んだ状態で出す（`open`・`open -R`。あるものの絶対パスだけ）、ターミナルに貼り付けた画像をファイルに保存する（0600）。
クラッシュ（Rust の panic・画面の捕まえていないエラー）を Asterism のホームの `crashes/` に日時のファイル名で書く・一覧する・Finder で開く（外へは送らない。メッセージは短く切る）。

## 持ってよい依存

- workspace の crate: なし
- 外部: 標準ライブラリだけ（今は）

## 触ってよい範囲

- この crate の中。開く URL・保存する種類の検査はここで行う（画面から来る値は信用しない）
