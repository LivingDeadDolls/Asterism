# asterism-adapter-gh

役割: adapter。

## 責務

`gh` コマンド（GitHub CLI）を呼んで、asterism-forge の port（`Forge`）を実装する。認証は利用者の `gh auth login` を使い、Asterism はトークンを持たない（設定にもキーチェーンにも書かない）。

- gh は標準入力を閉じ、`GH_PROMPT_DISABLED=1` で呼ぶ（対話を待って固まらないように）。
- 渡されたフォルダが git の作業ツリーの一番上（`.git` がある）でなければ、gh を呼ばずに断る（gh は親フォルダへ遡るので、git でないプロジェクトから外側の別のリポジトリを読み書きしないように）。origin の読み取り（`git remote get-url`。Issue の番号から読むリポジトリ）も同じで、一番上でなければ origin は無いものとする。
- 「今のブランチに PR が無い」（`no pull requests found`）は誤りにしない（None）。

## 持ってよい依存

- workspace の crate: `asterism-forge`
- 外部: `serde`、`serde_json`。GitHub の API のクライアントは入れない（`gh` を呼ぶ）

## 触ってよい範囲

- この crate の中
- テストは偽の gh（`src/bin/fake-gh.rs`。決まった出力を返し、受けた引数を記録する）で回す。本物の gh・GitHub を呼ぶテストは書かない（利用者のアカウントで書き込むため）
