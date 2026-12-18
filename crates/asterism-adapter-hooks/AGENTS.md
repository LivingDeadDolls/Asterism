# asterism-adapter-hooks

役割: adapter。

## 責務

設定のフック（`hooks.on`。型は asterism-config）を動かす。`run` は作業フォルダ（ワークツリー）で `/bin/sh -c` として、イベントの JSON を環境変数 `ASTERISM_EVENT` で渡す。`webhook` は `curl` でイベントの JSON を POST する（http・https だけ。URL は引数に書かず、0600 の一時の設定ファイル（`curl -K`）で渡す。引数は ps でほかの利用者にも見えるため）。どちらも `timeout_secs` で打ち切る。

どのフックを動かすか（イベント・エージェント名・リポジトリ名の当たり判定）は asterism-config の `Hooks::matching`。いつ動かすか（会話で起きたこと）は asterism-session の `Observer` で、ADE（`src-tauri/src/hooks_observer.rs`）が組み立てる。

## 持ってよい依存

- workspace の crate: `asterism-config`
- 外部: なし（HTTP のクライアントは入れない。`curl` を呼ぶ）

## 触ってよい範囲

- この crate の中
- テストは一時フォルダと、手元の TCP（127.0.0.1）で回す。外のネットワークに出るテストは書かない
