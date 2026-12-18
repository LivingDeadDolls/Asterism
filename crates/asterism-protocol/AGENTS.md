# asterism-protocol

役割: protocol。

## 責務

CLI（と将来のプラグイン）と ADE の間の約束（DESIGN §3.2 の 6）。要求と答えの型、版番号（`message::VERSION`）、ソケットの場所（`<ASTERISM_HOME>/asterism.sock`）、1 行 1 JSON の送り受け（std だけの `server::serve` と `client::call`）。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ。`asterism-core` には依存しない（依存の表が推移的にも禁止している）
- 外部: `serde`、`serde_json`。非同期ランタイムは入れない（接続ごとに std のスレッド）

## 触ってよい範囲

- **線に乗る形を変えたら `VERSION` を上げる。** kernel の `CommandSpec`・`CommandError`・`Event` も線に乗るので、それらの形の変更（項目や列挙の値を消す・名前を変える）も対象。`tests/frames.json` の固定値が落ちたら、それは互換を壊した印
- protocol の誤り（版の不一致・知らない要求・壊れた JSON）は `ProtocolError` で返し、接続は切らない。コマンドの失敗（`CommandFailed`）とは分ける。ただし、改行の無いまま `MAX_LINE`（32MB）を超える行は、次の行の頭が分からないので接続を切る。UTF-8 でない行も、読み取り（`read_line`）の誤りとして接続を切る。上限は受ける側（server）だけで、client は答えの長さを限らない
- protocol 越しのコマンドとイベントの登録（プラグイン）は、まだ作っていない。`Frame` はどちらの側からも要求とイベントを出せる形にしてある
- macOS の Unix ソケットのパスは 103 バイトまで。テストは `CARGO_TARGET_TMPDIR` の下に置く
