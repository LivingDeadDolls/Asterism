# asterism-adapter-repo-fs

役割: adapter。

## 責務

リポジトリのフォルダを扱う: git かどうか・今のブランチ・git init と空の最初のコミット、アイコンの検出（設定の画像 → GitHub の持ち主のアバターの URL（`git remote get-url`。通信はしない） → リポジトリの中の画像）、ゴミ箱への移動、パスのシンボリックリンクをたどった実体（承認ルールの判定用）。

## 持ってよい依存

- workspace の crate: 今はなし（port を持つ責務の crate ができたら、その crate だけ）
- 外部: `trash`、`base64` など

## 触ってよい範囲

- この crate の中。ゴミ箱への移動は消す前の検査（`check_removable`）を通すこと。データを消す処理を足すときは、確認を取る画面側の流れとセットで考える
