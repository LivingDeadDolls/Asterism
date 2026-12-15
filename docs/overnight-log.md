# 夜間作業ログ（PLAN P0）

2026-12-15 の夜から翌朝まで、確認を取らずに PLAN.md の P0 を進めた記録。パスは `~/...` で書く。

## 0. 始める前

- 変更前の main（95e042d）でチェック一式が通ることを確かめた: `cargo fmt --check` / `clippy -D warnings` / `cargo test` / スキーマの再生成で差分なし / `pnpm check` / `pnpm depcruise` / `pnpm test` / `pnpm build`。
- 毎コミット前のチェックは、ユーザー指定のものに CI と同じ「スキーマと TS 型の再生成で差分が出ないこと」と `pnpm build` を足して回す。
- 画面での確認のため、`ASTERISM_HOME` を一時ディレクトリに向けて `pnpm tauri dev` で起動した（実物の `~/.asterism` には触らない）。
  - 事実: ウィンドウは出たが、cua-driver が `screen_locked`（画面がロックされている、またはスクリーンセーバー）を返し、アクセシビリティの木も操作も取れなかった。スクリーンショットは真っ黒な枠だけ。
  - 各段の終わりにもう一度試す。ロックが続く間は、同じフロントをブラウザ（vite の dev サーバー + Playwright）で開いて、フロントの挙動だけを確かめる。この場合、設定は既定値、Tauri の adapter は使われない（DESIGN §8）。

## 仮決め

（決定ではない。朝に決めてほしいもの。各項目に理由と別の案を書く）

- **K1. `src-tauri` のディレクトリは動かさず、crate 名だけ `asterism-ade` にした**（lib 名 `asterism_ade`）。
  - 理由: PLAN は「名前を変える」とだけ書いている。ディレクトリを動かすと tauri CLI の探索・`tauri.conf.json` の相対パス・CI に波及し、動きを変えない 1 段目の範囲を超える。
  - 別の案: `crates/asterism-ade/` に移す（crates/* にそろう）。
- **K2. 依存の表は `crates/asterism-boundaries/boundaries.toml` に置き、検査は同じ crate の `cargo test` にした。**
  - 表は「役割（kernel / responsibility / adapter / core / protocol / ade / cli / tool）ごとの規則」と「crate ごとの uses（直接依存してよい workspace の crate の全部）」の 2 段。uses にない依存、役割の規則に反する依存、推移的に入った禁止の外部 crate（例: 責務の crate に tauri・notify・trash）、表にない crate を落とす。
  - 理由: CI は `cargo test --workspace` をすでに回しているので、別の仕組みを足さずに済む。
  - 別の案: `cargo-deny` の bans、xtask。
- **K3. `asterism-config` → `asterism-approval` の依存を、1 段目だけ名前付きの例外として表に書いた。**
  - 事実: 設定のモデル（`model/approval.rs`）が承認ルールの型を持ち、`rules.rs` が glob の検証を、`snapshot.rs` の `decide` が判定を呼んでいる。そのまま移すと DESIGN §3.2 の 1（責務の crate どうしは依存しない）に反する。
  - 理由: 1 段目は動きを変えない引っ越しに限るため。例外が 1 本だけであることはテストで固定した。
  - 判定（`decide`）を core に移しても、`Config` のモデルが `ApprovalRule` / `ApprovalMode` を型として持ち、JSON Schema の生成にも使うので、依存は残る。今夜は例外のまま残した。**朝に決めてほしい**:
    - 案 A: config に同じ形の型を複製し、core で承認の型に詰め替える（スキーマは変わらない。型が 2 か所になる）
    - 案 B: 承認ルールの部分スキーマを approval が出し、config のスキーマ生成時に core（か export-schema）で合成する（型は 1 か所。スキーマ生成が複雑になる）
    - 案 C: 例外として認める（DESIGN §3.2 の 1 に但し書きを足す）
    - 避けた案: 承認の型を kernel に置く（§3.1「ID・イベント・エラーの型だけ」に合わない）。

## 朝に直してほしい文書の箇所

- DESIGN.md §5「実装は `asterism-domain/src/approval/evaluate.rs` の純粋関数」→ 今は `crates/asterism-approval/src/evaluate.rs`。DESIGN の文面は決定を含むので書き換えていない。

## 段ごとの記録

### 1 段目: crate の引っ越しと境界の検査（動きは変えない）

- `asterism-domain` を分けた: `Layer` → `asterism-kernel`、承認 → `asterism-approval`。`asterism-config-fs` → `asterism-adapter-config-fs`、`asterism-repo-fs` → `asterism-adapter-repo-fs`。`src-tauri` の crate 名 → `asterism-ade`。すべて `git mv` で履歴を残した。
- 依存の表の検査（K2）。検査そのものの単体テスト（責務どうしの依存、uses に書いても役割で禁止、推移的な tauri、表にない crate・使っていない uses）に加え、実物の workspace でも一度赤くなるのを確かめた: `asterism-approval` に `asterism-adapter-repo-fs` を足すと「uses にない依存」と「trash が推移的に入っている」で落ちる（コミットはしていない）。
- crate ごとの AGENTS.md（kernel・approval・config・adapter-config-fs・adapter-repo-fs・boundaries・src-tauri）。ルートの AGENTS.md の Rust の依存の行を、表を見るように書き換えた。
- `cargo metadata` は `--locked` で呼ぶ（`--offline` だとキャッシュの薄い CI で、macOS 以外の依存の manifest が無くて落ちうるため）。
- 画面での確認:
  - 事実: `pnpm tauri dev` で `target/debug/asterism-ade` が起動し、ウィンドウ「Asterism」が出た（list_windows で確認）。
  - 事実: cua-driver は `screen_locked` のまま。`caffeinate -u` で画面を起こしても変わらず、スクリーンセーバーのプロセスも無いので、パスワード付きのロックと判断して解除は試していない。中身の描画と操作は確かめられていない。
  - 事実: 同じフロントをブラウザ（Playwright、vite の dev サーバー）で開き、サイドバーにプロジェクト（web-app、cli-tool）とタスクのカードが出ることを見た。ただしブラウザでは fake / static の adapter しか通らないので、Rust しか触っていない 1 段目の確認にはならない。1 段目の証拠は、起動したことと `cargo test` だけ。
