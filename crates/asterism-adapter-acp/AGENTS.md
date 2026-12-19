# asterism-adapter-acp

役割: adapter。

## 責務

ACP（Agent Client Protocol v1）の公式 Rust SDK（`agent-client-protocol`）で、asterism-session の port（`AgentRuntime`）を実装する。

- エージェントは作業フォルダ（タスクのワークツリー）で、自分のプロセスグループで起こす（SDK の `AcpAgent` は作業フォルダを指定できないので、子は自分で起こし、stdin・stdout を `ByteStreams` に渡す）。止めるときはグループに SIGTERM。
- 子の `PATH` は組み立て側が渡す（`AcpRuntime::with_path`。asterism-core がターミナルと同じ探すフォルダを渡す。Finder から起動した .app の PATH には Homebrew の npx・node が無いため）。名前だけの program はこの PATH で探される。プロファイルの env の PATH が勝つ。
- SDK は非同期なので、この adapter の中のスレッドで `futures::executor::block_on` で動かす（tokio は使わない。責務の crate にランタイムを持ち込まない）。
- 受け手の中で返事を待たない（SDK の dispatch loop が止まる）。権限の答えは oneshot で受け取り、`spawn` した中で返す。
- `fs/*` と `terminal/*` の能力は宣言しない（DESIGN §2）。
- 選んだモデルと推論の強さは、セッションを作った返事の `configOptions`（カテゴリ `model`・`thought_level`。カテゴリが無ければ実物のアダプタの ID `model`・`effort`・`reasoning_effort`）に値があるときだけ `session/set_config_option` で当てる（`config.rs`）。無ければ送らずに、会話に理由を出す。推論の強さは、モデルを当てた返事の一覧で判定する（モデルで選択肢が変わる）
- `src/bin/fake-acp-agent.rs` はテストと手での確認に使う偽のエージェント（.app には入れない。入るのは本体と CLI だけ）。

## 持ってよい依存

- workspace の crate: `asterism-session`
- 外部: `agent-client-protocol`（`process`・`stdio`）、`futures`、`blocking`、`libc`（`killpg`）、`serde`、`serde_json`

## 触ってよい範囲

- この crate の中
- 実物のエージェント（Claude Code・Codex など）をテストで起こさない（`npx -y` の取得、利用者のアカウントと課金が伴う）。テストは偽のエージェントで
