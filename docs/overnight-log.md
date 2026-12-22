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

- **K4. コマンドの説明の型（`CommandSpec`）とエラーの型（`CommandError`）を kernel に置いた。**
  - 理由: DESIGN §3.2 の 4（各責務の crate が自分のコマンドを提供し、asterism-command は中身を知らずに受け取る）と 1（責務の crate どうしは依存しない）を両立するには、task などが asterism-command に依存せずにコマンドを差し出す必要がある。§3.1 の kernel は「ID・イベント・エラーの型」で、コマンドの説明は約束の型なのでここに含めた。
  - 責務の crate の差し出し方は `specs() -> Vec<CommandSpec>` と `run(状態, id, 引数の JSON) -> (結果の JSON, イベント)`。登録簿への載せ替えは core が行う。
  - 別の案: asterism-command を「kernel に近い特別な crate」として、責務の crate からの依存を許す（表に役割を 1 つ足す）。
- **K5. `when` 式の、VS Code の文書に書かれていない部分を次のように決めた**（文書で確かめたこと: 演算子の一覧、`!` > `&&` > `||` の優先順位、右辺は文脈から引かない値で、空白を含むなら `'...'`、`=~` のフラグ i・s・m・u と無視する g・y、`in` は配列の要素かオブジェクトのキー）。
  - 比較（`==` `!=` `>` など、`=~`、`in`）は 1 つの項で、`!` より強い。`!a == b` は `!(a == b)`。
  - 右辺の引用符なしの `true` / `false` は真偽値、それ以外は文字列。文脈の数値 1 と右辺の `1` は等しい。
  - キーだけの項は JavaScript の真偽（null・false・0・空文字が偽）。キーがない・型が合わない比較は偽。ただし `!=` と `not in` は真。
  - `>` などは、両辺を数値として読めなければ偽。比較演算子の前後の空白は必須にしていない（VS Code は必須）。
  - 読めない式は、評価では偽（キー割り当てが暴発しないように）、登録時は誤り。
  - `=~` は Rust の `regex` と JS の `RegExp` で書ける範囲が違う（後読み・後方参照は JS だけ）。共有の期待値には両方で書ける式だけを入れた。
  - Rust（`crates/asterism-command/src/when/`）と TS（`ui/src/domain/when.ts`）の 2 つを持つ。キー入力のたびに同期で評価する必要があるため。期待値は `crates/asterism-command/tests/when-cases.json` を両方のテストが読む。
- **K6. 引数の検証は、受け取る crate が型つきの struct に serde で読むこと（`deny_unknown_fields`）にした。** JSON Schema は schemars で出すが、説明（パレット・CLI・プラグイン向け）にだけ使う。
  - 別の案: `jsonschema` crate でスキーマに対して検証する（依存が大きい）。

- **K7. slug は画面が作って `task.add` の `slug` で渡し、重なりの解消だけを core（asterism-task）で行う。** Rust 側の `slugify`（CLI から slug なしで足したときに使う）は NFKC をかけない。
  - 理由: NFKC のために依存（`unicode-normalization`）を足すほどではない。画面からの経路は TS の slugify（NFKC あり）を使うので、差が出るのは CLI で全角英数だけの名前を付けたときだけ（`task` になる）。
  - 渡された slug は英小文字・数字・`-` だけを許す（`/` や `@repo` で ID が衝突しないように）。
  - 別の案: `unicode-normalization` を足して Rust でも NFKC をかける。

- **K8. コマンドの `when` は、キー割り当てとパレットでだけ見る。** ボタン・メニュー・CLI・ほかのコマンドから直接実行するときは見ない（VS Code の `executeCommand` と同じ）。Rust の登録簿も同じにし、`ErrorCode::Disabled` を消した（`enabled(id, ctx)` で問い合わせる）。
  - 理由: 承認カードの「許可」はサイドチャットのセッションにも使うので、今のタスクの `approvalPending` で止められると押せなくなる。CLI は画面の文脈を持たないので、`when: activeTask && taskDone` のような式で CLI からの `task.reopen` が止まってしまう。
  - 別の案: 直接実行でも `when` を見て、ボタン側に専用のコマンドを用意する。
- **K9. P0 で core が持つのは、タスクの並び順と対応済みと ID の一覧だけ。** エージェント・起動の条件・Issue などの付帯情報は画面（TaskStore の `details`）に残した。タスクの出どころは今の fake の adapter で、各ウィンドウが起動時に `task.seed`（知らないものだけを足す）で core に載せる。core のイベントが来たら、各ウィンドウが `task.list` を取り直して丸ごと置き換える。
  - 理由: advisor の助言（PLAN P0 が「対応済み」と並べ替えを core のコマンドにしているので、画面の `doneIds` を正にはできない）。付帯情報とプロジェクトの一覧まで移すのは P1（SQLite）の範囲。
  - CLI で足したタスクは、付帯情報がないので既定のエージェントで組み立てて出す（プロジェクトが一覧にないものは出さない）。画面での確認はしていない。
  - 別の案: P0 では core の状態と画面の状態を別々に持ち、P1 でまとめる。
- **K10. 対応済みにする操作は ID を 2 つに分けた。** core の `task.markDone {task, cleanup}`（片付けは聞かない。パレットには出さない）と、画面の `task.confirmDone {task?}`（片付けの確認を出し、最後に `task.markDone` を呼ぶ）。片付け（偽のワークツリーの削除）は画面側で先に済ませ、失敗したら対応済みにしない（今までの動きを保つ）。
  - 別の案: ID を 1 つにして、core の `TaskMarkedDone` の受け手（P3 の worktree）で片付ける。そのときは確認を出す場所を別に考える必要がある。
- **K11. core のコマンドを画面から呼ぶとき、引数 `task` を省いたら今開いているタスクを入れる**（中継の `app/core-commands.ts`）。パレットも同じ規則で「必須の引数が埋まる」と見なす。CLI では省けない（必須）。
- **K12. `file.open {path, line?}` の既定の開く先は Diff タブ。** そのファイルの差分の位置へ動かし、差分がなければ「差分がありません（エディタはまだないので、ここでは開けません）」と出す。開く先は `app/file-openers.ts` で名前つきで差し替えられる（`use(name)`）。設定の項目はまだ作っていない。
  - 別の案: OS の既定のアプリで開く（`open` コマンド。Rust 側に口が要る）、`editor.command`（PLAN Q3 の A）を設定に足す。
- **K13. 旧い形のコマンド ID（`task.focus.3`、`layout.apply.<名前>`）は、実行時に ID と引数へ読み替える**（`domain/command.ts` の `legacyCommand`）。既定のキー割り当ては新しい形（`task.focus` + `{ index = 3 }`）に変えた。実物の `config.toml` に旧い ID が残っていても動く。
  - 別の案: 設定の読み込み時に警告を出して読み替える（設定画面に出る）。
- **K14. 既定のキー割り当てを足した**: ⌘⇧P（`palette.commands`）、⌘P（`palette.tasks`、`!taskWindow`）、⌘K ⌘S（設定のキーバインド）。⌘1〜⌘9 に `when = "!taskWindow"` を付けた（今までは別ウィンドウでは `task.focus.*` を登録しないことで同じ動きにしていた）。
- **K15. タブの × は今までどおり確認なしで閉じる**（`tab.close {force: true}`）。キー・パレット・タブ一覧から閉じるときは、動いている途中なら確認を出す。
  - 推測: × でも確認を出すほうが一貫するが、動きを変えるので決めてほしい。
- **K16. ブラウザ用の偽の core（`adapters/fake/FakeCoreAdapter.ts`）は、Rust の asterism-task と同じ動きを TS でもう一度書いた。** 画面がロックされている間、画面の確認がブラウザでしかできないため。ずれは、Rust が書き出す `ui/src/domain/core-commands.json` を偽の core のテストが読み、全 ID を実装していること・同じ動き（並べ替え・slug の検査・重なり）をテストで固定して止める。
- **K17. 2 段のキーの 1 打目の後、3 秒で待ちを解く。** マウスを押す・ウィンドウからフォーカスが外れる、でも解く。VS Code は時間では解かないが、日本語入力の 1 打目を奪わないようにするため。

- **K18. ソケットの送り受け（`serve` / `call`）も `asterism-protocol` に置いた。** 要求を core の呼び出しに変える部分だけを ade に置いた。
  - 理由: 「CLI と ADE がつながるのは protocol だけ」（§3.2 の 6）が文字どおり保て、往復のテストを 1 つの crate で書ける。
  - 別の案: `asterism-adapter-socket` のような別の crate にする（protocol は型だけにする）。
- **K19. protocol 越しのコマンドとイベントの登録（プラグイン）は作っていない。** `Frame` をどちらの側からも要求とイベントを出せる形にしただけ。core 側の登録は、外からも中と同じ形（`ID + JSON → JSON` の処理）で載せられるようにしてある（テストあり）。DESIGN §3.7「仕組みはまだ作らない」に合わせた。
- **K20. 画面のコマンド（パレットを開く、タブを閉じるなど）は CLI から呼べない。** CLI が呼べるのは core のコマンドだけ（PLAN P0「core のコマンドは asterism run でも実行できる」）。
  - 別の案: 画面が自分のコマンドを core に外から登録し、core が `core-event` のように画面へ転送して答えを待つ（プラグインの仕組みと同じ形になる）。
- **K21. `asterism commands` はアプリが起動していないと使えない**（core の一覧はアプリの中にあるため）。`config` だけがアプリなしで動く。
  - 別の案: ビルド時に書き出した `core-commands.json` を CLI に埋め込み、アプリなしでも一覧を出す。

- **K23. パレットの行を、実行時に決まる引数の値からも作る（`argChoices`）。** 開いているタブ（`tab.focus`）、設定のターミナルのプロファイル（`terminal.new`）、`layout.presets` の名前（`layout.apply`）。画面のコマンドだけが持ち、core のコマンドの説明（`CommandSpec`）と CLI の `commands --json` には載らない。
  - 別の案: タブを選ぶ専用のパレット（⌘P のような）を足す。

- **K22. CLI のサイドカーは build 専用の設定で入れる**（上のとおり）。`pnpm tauri build` は入口のスクリプトを通るので、そのまま CLI 入りの .app ができる。
  - 別の案 1: 基本の設定に入れ、サイドカーがなければ build.rs がプレースホルダーを置く。推測: tauri-build はサイドカーを triple を外した名前で `target/<profile>/` にコピーするので、CLI 本体（`target/debug/asterism`）を上書きするおそれがある（未確認）。
  - 別の案 2: `bundle.macOS.files` で `Contents/MacOS` に入れる（tauri-build が存在を検査するかは未確認）。
- **K24. 保存の port は asterism-task に置き、SQLite の adapter を core が組み立てる**（`Core::open(パス)`。DESIGN §3.1 の「core は責務の crate と adapter をつなぐ」）。パスは ADE が渡し、core と adapter は環境変数も HOME も読まない（`export-commands` や `cargo test` が実物の `~/.asterism` に DB を作らないように）。
  - 別の案: ADE が adapter を作って core に注入する（core が adapter の crate に依存しない）。
- **K25. DB を開けないときはメモリだけで続け、標準エラーにだけ出す。** 画面への知らせ方（設定の警告と同じ所に出す、など）は決めていない。
- **K26. rusqlite は `bundled` なし（macOS のシステムの SQLite）。** ビルドが軽く、リンクも通った。別の案: `bundled`（SQLite の版を固定できる。ビルドが重くなる）。
- **K27. 保存は毎回一覧を丸ごと書き直す**（`shortcut:` コメントあり）。二重起動で同じ DB を開くと後に書いたほうが勝つ（二重起動を防ぐのはソケットの確認だけ）。
- **K28. タスクの付帯情報（エージェント・起動の条件・Issue）は、core が中身を見ない JSON（`meta`）として asterism-task に保存する。**
  - 理由: worktree・session の責務の crate がまだない（DESIGN §3.6 空の crate は先に作らない）。`launch` などを task の型にすると、他の責務のデータを task に置くことになる。kernel の `TaskSummary`・`Event` は線に乗るので変えず、task の行と `task.list` の値にだけ足した。
  - 別の案: 付帯情報を型にして asterism-task に持たせる / worktree・session の crate ができるまで保存しない。

- **K29. `tauri-specta` は、今は入れないことを推奨する（DESIGN §9-5・PLAN P1 の採否。決定ではない）。** 材料:
  - 事実（crates.io、2026-12-15 に確認）: `tauri-specta` の最新は `2.0.0-rc.30`（2026-12-09、pre-release）で、安定版は `1.0.2`（Tauri v1 用）。`specta` は `2.0.0-rc.29`（2026-12-08）、`specta-typescript` は `0.0.16`。README によると v2 は Tauri v2 向けで、コマンドとイベントの TS の型を出す（`collect_commands!`、`builder.export(...)`、`invoke_handler`、`mount_events`）。`collect_commands!` は Tauri 2.13 以上が要る（今の Asterism は 2.13）。
  - 事実（今のコード）: Tauri コマンドは 16 個、イベントは 3 つ（`config://changed`、`task-window-closed`、`core-event`）。呼び出しは `ui/src/adapters/tauri/` の 10 ファイルに手で書いた `invoke('名前', …)`。線をまたぐ型のうち手で書いているのは `domain/approval.ts`（3）、`domain/config/snapshot.ts`（7）、`domain/core-event.ts`（4）、`domain/command.ts`（4）の約 18 個。設定の型はすでに JSON Schema から生成している。
  - 置き換わる範囲: 上の adapter の `invoke` の文字列と引数、手で書いた約 18 個の型。kernel の `CommandSpec`・`Event`・`CommandError` に `specta::Type` を付けることになり、kernel が rc の crate に依存する。
  - 推奨の理由: まだ rc で、kernel（全 crate が依存する）に rc の依存を入れたくない。IPC の口は小さく、ずれの危ない所には別の検査がある（設定の型はスキーマから生成、core のコマンドは `core-commands.json` と偽の core のテスト、ソケットの形は `frames.json`）。
  - 別の案: (a) 今入れる（rc に固定する）、(b) 入れずに、kernel の型にも `schemars::JsonSchema` を付け、設定と同じ `json-schema-to-typescript` で IPC の型も生成する（依存が増えない）。推奨: 2.0 の安定版が出たら見直す。それまでに型のずれで困ったら (b)。
- **K30. プロジェクトの一覧を core（asterism-task の `project.*`）と DB に持たせた。プロジェクトの変更はイベントを出さない。**
  - 理由: kernel の `Event` は線に乗る型で、足すと protocol の版を上げることになる。今夜は kernel と protocol を変えない範囲にした。
  - そのため、**別のウィンドウや CLI で足した・外したプロジェクトは、開いている画面には再起動まで出ない**（その画面が自分で足した・外したものは出る）。
  - アプリ（Tauri）でだけ core に持たせ、ブラウザは今までどおり localStorage（偽の core はメモリなので、リロードで外したものが戻ってしまうため）。前の作りの localStorage（追加・除外）は、アプリで初めて起動したときに 1 回だけ取り込み、古いキーは消さない。
  - 外したプロジェクトは印を付けて DB に残す（デモの seed で戻ってこないように）。同じフォルダを足し直すと戻る。
  - 別の案: `ProjectAdded` / `ProjectRemoved` のイベントを kernel に足し、protocol の版を 2 に上げる。
  - **更新: 再開後に 085b7e2 で `ProjectsChanged`（中身なし。受け手が一覧を取り直す）を足して、この制限は外した。protocol の版は 2。**
- **K31. 画面のコマンド `project.add` / `project.remove` を `project.addFromFolder` / `project.confirmRemove` に改名した**（core の `project.add {root}` / `project.remove {project}` と ID を分けるため。K10 と同じ分け方）。キー割り当てに旧い ID を書いていたら効かなくなる（旧い ID の読み替えはしていない）。
- **K32. 作業場所ごとのタブの配置（レイアウト）は asterism-task の状態に、中身を見ない JSON として持たせた**（`layout.list` / `layout.save` / `layout.forget`、作業場所の ID ごと。表 `layouts`）。
  - 理由: DESIGN §3.1 にレイアウトの責務の crate がない。配置はタスク（とプロジェクトそのもの）の作業場所ごとで、タスクの状態と同じ保存の口・同じトランザクションに乗せるのがいちばん小さい。各ウィンドウが自分の配置を持つので、イベントは出さない。
  - 画面の `LayoutStatePort` は同期のまま（タスクを切り替えた瞬間に配置を出すため）。アプリでは起動時に全部を読み込み（`init`）、書くのは 0.5 秒まとめる。ブラウザは今までどおり localStorage。前の作りの localStorage の配置は 1 回だけ取り込む。
  - 別の案: `asterism-layout` という責務の crate を作り、自分の port を持たせる。
- **K33. 会話の記録は新しい責務の crate `asterism-session` に、追記だけの行（種類 + 中身を見ない JSON）として持たせた。** 種類は画面が決める: `emit`（エージェントの出力。ACP の `session/update` に当たる）・`user`（発言）・`resolve`（承認への答え）。
  - 承認の履歴は別の表にせず、`kind = resolve` の行（要求・承認ルールの判定・答え・誰が答えたか）として残し、`session.events {session, kind: "resolve"}` で読む。
  - 理由: DESIGN §3.1 の asterism-session（エージェントとの会話）の最初の中身として。エージェントがまだ偽物なので、行の中身を型にしない（P5 で ACP の型にする）。
  - 別の案: 承認の履歴を asterism-approval の表にする（approval は今は I/O のない判定だけ）。
- **K34. 記録のあるセッションは、起動し直したら記録を当て直してタイムラインを作り直し、エージェントは動かし直さない**（ACP の `session/load` に当たる。偽のエージェントの台本を最初から流し直さない）。記録の途中で止まった会話は、続きを動かすエージェントがいないので、終わったものとして見せる。
  - 別の案: 当て直した後に偽のエージェントを続きから動かす（偽物に「続き」の考えがない）。
- **K35. ワークツリーの状態は保存しない。** 今はワークツリーもブランチも偽物（`FakeWorktreeAdapter`）で、本物になる P3 では git から状態を読む（DESIGN §2「worktree」）ので、保存する中身がない。
- **K36. 同じタスクを別ウィンドウで開くと、会話は 2 つのウィンドウで別々のまま。** メインのウィンドウで動いている偽のエージェントの出力は、別ウィンドウには届かない（別ウィンドウは記録があれば当て直すだけ）。本物のエージェント（P5）では、セッションを core に 1 つだけ持たせて全ウィンドウに配る。
  - 推測: 偽物のうちに直すなら、会話の行も core のイベントで配る形になる。
- **K37. 記録を当て直したセッションには、エージェントを「続き」としてつなぐ**（`AgentPort.start` の `resume`。偽のエージェントは台本を流さず、送った発言にだけ答える）。K34 の「エージェントは動かし直さない」だけだと、2 回目の起動から送信に返事がなくなるため。
  - 別の案: 偽物のうちは当て直さない（起動のたびに台本を流し直す。記録は増え続ける）／「会話をやり直す」コマンドを足す。

- **K38. メニューの中身の設定は `layout.menus`（`tab_new`・`task_context`）に、1 行 1 テーブルの配列で置いた。** 行は `command`（`"-"` は区切り線）・`args`・`label`・`icon`・`when`・`expand`。
  - 行の `when` が成り立たない行は出さない。コマンドの `when` が成り立たない行と、登録されていないコマンドの行は押せない形で出す（VS Code の menus の `when` と、コマンドの enablement の分け方）。K8（コマンドの `when` はキーとパレットだけで見る）の例外として、メニューでも「押せるか」に使う。
  - カードの右クリックでは `task` 引数と when 式の文脈をそのカードのタスクに、⌄ では `group` 引数をそのタブ列にする（コマンドがその引数を持つときだけ）。
  - `expand = "<引数名>"` は、その引数の選べる値（パレットと同じ `argChoices` / スキーマの値）ごとの行を横に開くメニューにする。これでプロファイルごとのターミナルを書ける。入れ子の `submenu` は作っていない。そのため「右に分割」「下に分割」は、前の「新しいターミナル ▸」の中から ⌄ の 1 段目に出した。
  - 理由: DESIGN §4 のカテゴリを増やさないため `layout` の下にした。文字列と表を混ぜた配列（`["task.openInNewWindow", "-"]`）にすると、設定画面の配列の欄で編集できないので、行はいつも表にした。
  - 別の案: 新しいカテゴリ `menus` を作る／文字列と表を混ぜた配列にする／`submenu` で入れ子にする。プロジェクトの右クリックメニュー（git の有無で項目が変わる）は、まだ設定にしていない。
- **K39. PLAN §3 の表の残りを次の名前にした。** カードの 2 行目は `appearance.task_card_meta`（`issue`・`branch`・`approval` の並び。空なら 2 行目を出さない）。ターミナルのタブ名は `terminal.tab_title`（既定 `{command}`。`{command}` は起動するコマンド名で、無ければプロファイル名。`{profile}` も使える。空になったら `Terminal`）。サイドバーは `layout.sidebar.width`（既定 260。範囲 180〜480 は固定）と `layout.sidebar.done_collapsed`（既定 true）。右パネルは `layout.right_panel.views`（並びと出すもの。書かなかったビューは出さない）。
  - サイドバーの幅は、ドラッグで変えた幅をその起動のあいだだけ覚える（ダブルクリックで設定の幅に戻る）。保存はしない（今までどおり）。
  - 別の案: タブ名のテンプレートを `terminal.profiles.<名前>.tab_title` に分ける。

- **K40. 設定画面の絞り込みは、検索欄に `@modified`（既定から変えた項目）と `@layer:global|repo|task`（その階層で決めた項目）を書く形にし、文字の検索と組み合わせられるようにした。** 絞り込むのは分類の一覧と、分類の中の最上位の項目（`layout.sidebar` など）。中の項目（`layout.sidebar.width`）だけを出す絞り込みはしていない。承認ルール（`approval.rules`）は来歴を別に持つので `@layer:` では絞れない。
  - 理由: VS Code の設定の検索と同じ書き方（`@modified`）にした。階層別の絞り込みは VS Code に無いので、同じ `@` の形で足した。
  - 別の案: 検索欄の横に「変えたものだけ」「階層」の切り替えを置く。
- **K41. 「既定に戻す」は 2 つ。項目ごとの ↺（前からある。書き込む階層の値を消す）と、分類ごとの「この階層で既定に戻す」（2 回押して確かめる）。** 分類を消すときは、最上位の表（`[terminal]`）の見出しとその上のコメントを残して中身だけ消す（CLI の `asterism config set terminal --unset` も同じ）。下の表（`agents.profiles.<名前>`）は、空でも「ある」意味になるので丸ごと消す。
  - 理由: 表ごと消すと、その表の上に書いたコメント（ファイル先頭のメモなど）も消えた（テストで確かめた事実）。DESIGN §4 の「コメントと書式を残す」に合わせた。
  - 別の案: 全階層から消す「本当に既定に戻す」。
- **K42. 「TOML でコピー」は、全階層を合わせた今の値を、設定ファイルに貼れる形で書く**（分類ごとは設定画面の上のボタン、項目ごとは右の説明欄のボタン）。表は見出し、表の配列は `[[...]]`、それより深いものはインラインテーブル。書き出しは画面の中の小さな関数（`ui/src/domain/toml-text.ts`）で、依存は足していない。
  - 別の案: その階層のファイルに書いてある分だけをコピーする／Rust の `toml` で書き出す Tauri コマンドにする（ブラウザ版で使えない）。

- **K43. キー割り当ての重なりは 3 種類に分けて印を出す。** 「上書きされている」（同じキーと同じ when の後の割り当てに負ける。`-` で外されたものも含む。行を薄くする）、「⚠ 2 段の 1 打目」（`cmd+k` と `cmd+k cmd+s` があると続きを待つほうが勝つので単独では効かない）、「⚠ 同じキー N 件」（when が違う。両方が成り立つかは式から決めきれないので知らせるだけ）。規則はキーを押したときの判定（`resolveKey`）と同じ。
  - `when` の編集は、書き込む階層の行だけその場で（Enter か欄を離れたときに、式が読めれば書く）。ほかの階層（既定値を含む）の行は「上書き」で下の追加欄に写し、書き込む階層に足す（同じキーと when で後に足すと勝つ）。既定値の行をその場で書き換える形（VS Code の「キーバインドの変更」）にはしていない。
  - 別の案: when の重なりを式の中身で判定する（`a` と `!a` は重ならない、など）。

- **K44. ユーザーコマンドは `terminal.commands.<名前>`（`command`・`title`・`profile`・`when`）に書き、画面のコマンド `user.<名前>` として登録する。** 実行すると、開いているタスクで新しいターミナルのタブを開き、コマンド行を流す。パレット・キー割り当て・メニュー（`layout.menus`）から呼べる。階層ごとに名前で合わさる（リポジトリの `.asterism.toml` に書けば、そのリポジトリのタスクだけに出る）。
  - 画面のコマンドなので CLI の `asterism run` からは呼べない（K20 と同じ）。VS Code の tasks の `dependsOn`・問題の読み取り（problemMatcher）・バックグラウンド実行は作っていない。
  - 理由: DESIGN §4 のカテゴリを増やさず、ターミナルで動かすものなので `terminal` の下にした。ID の `user.` は DESIGN §3.7 の名前空間。
  - 別の案: 新しいカテゴリ `commands`／core のコマンドにして CLI からも呼べるようにする（PTY が core に来る P4 の後）。

- **K45. エージェント別の上書きは `agents.profiles.<名前>.overrides` に、設定ファイルと同じ形で書く**（例: `[agents.profiles.codex.overrides.approval] mode = "supervised"`）。4 つの階層を合成した後に、各階層のそのエージェントの上書きを同じ順で重ねる。来歴の階層の名前はそのまま（グローバルに書いた上書きは「グローバル」）。階層の種類は増やしていない。
  - そのため、どの階層の上書きも、上書きの無い値より強い（グローバルに書いた codex の上書きが、リポジトリの `.asterism.toml` の普通の値に勝つ）。VS Code の言語別の設定と同じ順。
  - 上書きの中の `agents`（上書きの中の上書き）と `approval.rules`（ルールは `agent` で絞れる）は警告して捨てる。キー割り当ては上書きできるが、when 式の `agent == codex` でも書ける。
  - 文脈のエージェントは、画面は開いているタスクのエージェント（設定の読み直し・承認の判定の両方）、CLI は `--agent <名前>`。
  - 設定画面は、開いているタスクのエージェントの上書きを重ねた値を出す。書き込む先は上書きでない普通のキーなので、上書きがあると、書いた値が画面に出ないことがある。上書きは設定画面では JSON の 1 行の欄で編集する（中身の型を決めない表なので。TOML ファイルで書くほうが読みやすい）。
  - 別の案: 5 つ目の階層「エージェント」を足す（DESIGN §4 の 4 階層を変える）／`[agent.codex]` のような最上位の表にする。

- **K46. 配色テーマは `<ASTERISM_HOME>/themes/<名前>.toml`（`label`・`mode`・`[colors]`）に置き、`appearance.color_theme` で選ぶ。** 既存の `appearance.theme`（system / dark / light）はそのまま。重ねる順は「組み込みの CSS → テーマの `colors` → `appearance.theme_overrides.<名前>.colors` → `appearance.colors`」。テーマが `mode` を書いていれば、その明暗を `appearance.theme` より優先する（配色がその明暗のために作られているため）。選んだテーマが見つからないときは組み込みの配色のまま。
  - パレットの「配色テーマを選ぶ」（`appearance.colorTheme`）は、グローバルの階層に書く。
  - `themes/` は設定と同じく監視し、ファイルを書き換えると読み直す。ユーザー CSS（`appearance.custom_css`）は拡張子が `.css` のファイルだけ読む（設定に書いたパスの中身を画面に入れるので）。`~/` はホーム、相対パスは ASTERISM_HOME から。監視しているフォルダ（ASTERISM_HOME・`themes/`・`tasks/`・リポジトリ）に置いた CSS だけが、書き換えで読み直される。
  - ファイルアイコンのテーマは、組み込みの 3 つ（`appearance.file_icons` = `colored` / `monochrome` / `none`）から選ぶだけ。ファイルでアイコンのテーマを足す仕組みは作っていない。
  - 事実: `appearance.colors` の説明の例（`--background`）は、画面が使っていない名前だった（画面の変数は `--a-bg`・`--a-panel` など）。説明を実在する名前と一覧に直した。
  - 別の案: テーマを設定ファイルの中に書く（`[appearance.themes.<名前>]`）／VS Code の JSON テーマを読む。

- **K47. 設定プロファイルは、グローバル階層のファイルの差し替えにした。** 既定（`default`）は `config.toml`、ほかは `<ASTERISM_HOME>/profiles/<名前>.toml`。階層は 4 つのまま（変えるのは「グローバル階層のファイルはどれか」の 1 か所）。プロファイルを作るのは、`profiles/` にファイルを置くこと（画面と CLI には「作る」操作を作っていない）。
  - どれを使うかは `<ASTERISM_HOME>/profiles.toml`（`active` と、リポジトリのルートの絶対パスごとの `[repos]`）に書き、adapter-config-fs が読む。強い順に「CLI の `--profile` → リポジトリの結び付け → `active` → default」。ファイルの無いプロファイルは default に戻す。
  - 理由（advisor の制約）: CLI がアプリなしで同じ結果を出すため、DB（SQLite）ではなくファイルにした。リポジトリへの結び付けは `.asterism.toml` に書かない（共有するファイルが個人の選択を決めてしまい、リポジトリ階層がグローバル階層を選ぶ循環にもなる）。
  - `profiles.toml` と `profiles/` は監視しているので、切り替えると全ウィンドウが設定を読み直す（作り。アプリでは確かめていない）。
  - 画面では「設定プロファイル」と呼ぶ（`agents.profiles`・`terminal.profiles` と紛れるため）。コマンドは `configProfile.use`・`configProfile.bindRepo`・`configProfile.export`（TOML をクリップボードへ）。設定画面の見出しに切り替えの欄（プロファイルが 2 つ以上のとき）と、グローバル階層の名前に今のプロファイル。CLI は `asterism config profile list|use|export|bind` と `--profile`。
  - 別の案: プロファイルをグローバルの上に重ねる 5 つ目の階層にする／今のプロファイルを DB（状態）に置く／VS Code のように拡張・キー割り当て・UI 状態までまとめて切り替える。

- **K48. 別ウィンドウの最後の大きさは、core の状態に覚える**（PLAN §3「最後の大きさを覚える（状態として保存）」）。大きさを変えるたびにメモリで覚え、閉じたときに 1 回だけ、タブの配置の保存先（`layout.save`）にキー `@window/task` で書く。次に開く別ウィンドウはその大きさ（200 より小さい値は使わず 1100×760）。
  - 理由: 新しい表と口を作らずに、DB に残る状態の置き場を借りた（コードに `shortcut:` を書いた）。リサイズ中に何度も DB に書かないよう、閉じたときだけ書く。
  - 別の案: 画面の状態（窓の大きさ・サイドバーの幅など）の専用の表と口を作る／tauri-plugin-window-state を入れる（ウィンドウのラベルごとに覚えるので、タスクごとに別のラベルの別ウィンドウには効かない）。

- **K49. ワークツリーの core のコマンドは、リポジトリ・ワークツリーのフォルダ・ブランチを引数で明示して受ける**（`worktree.create`・`status`・`remove`・`deleteBranch`）。タスクの付帯情報は読まない。画面はタスク作成で決めた場所（`launch.location`/`launch.worktreeName`）とブランチ（`launch.branch`）を渡す。
  - 分岐元は「設定 `worktree.base_ref`（既定 `origin/HEAD`）→ 無ければ今の HEAD → コミットが 1 つも無ければ空のブランチ（`git worktree add --orphan`）」。今のデモの `web-app` は `git init` だけでコミットが無いので、空のブランチになる。
  - 「未 push」は「このブランチにしかないコミット（ほかのローカルブランチにもリモートにも無いもの）」で数える。remote の無いリポジトリでも、ブランチを消すと失われるコミットの数になる。マージしてまだ push していないコミットは、マージ先のブランチにあるので数えない。
  - `worktree.block_if_unpushed`（既定 true）のときは、core もそのようなコミットのあるブランチを force でも消さない。画面は「ブランチも消す」を選べなくし、理由を出す。
  - 場所の `~/.asterism` は ASTERISM_HOME に、ほかの `~/` はホームに読み替える（Tauri の `path_resolve`。確認用のホームで動かしたときに実物の `~/.asterism/worktrees` に書かないため）。相対パスは受け付けない。
  - タスク作成では、タスクを足す前にワークツリーを作る（作れなければタスクも作らず、理由をポップアップに出す）。準備（`worktree.setup`）の失敗はコンソールに出すだけ（ワークツリーは残す）。ワークツリーを作った後にタスクを足すのが失敗すると、ワークツリーが残る。
  - 別の案: core がタスクの付帯情報からパスを決める／未 push を upstream（`@{u}`）との差で数える（remote の無いリポジトリでは数えられない）。

- **K50. タスクとワークツリーの対応（リポジトリ・フォルダ・ブランチ）は asterism-worktree が持ち、SQLite に保存する（表の版 6 の `worktrees`）。K35（ワークツリーは保存しない）を改めた。** 状態（変更の有無など）は今までどおり保存せず、git から読む。画面はタスクを足した後に `worktree.attach` で結び付ける。
  - イベントと受け手の対応表に「`TaskMarkedDone` → ワークツリーの片付け → 画面」を足した（DESIGN §3.2 の例のとおり、task は片付けを知らない）。片付けは選んだ `cleanup` に従うが、失われる変更があるものは消さない（コミットしていない変更のあるワークツリーは `git worktree remove` が断る、このブランチにしかないコミットのあるブランチは消さない）。記録が無い・もう消えているものは何もしない（画面は確認を取ってから自分で消し、その後で対応済みにするので、画面からのときは何も残っていない）。
  - 受け手の失敗は黙って捨てない: stderr と、`task.markDone` の戻り値（`{ value, receiverErrors }`）に出す。対応済みにはなる。CLI の終了コードは 0（失敗ではなく、片付けだけができなかった扱い）。
  - kernel の `Event` の形は変えていないので、protocol の版は上げていない。
  - 別の案: タスクの付帯情報（`launch`）から core が場所を決める（付帯情報は中身を見ない JSON という K28 に反する）／片付けの失敗をイベントで画面に知らせる（kernel の `Event` を変えるので protocol の版が上がる）。
- **K51. タスク階層の設定の置き場所（DESIGN §9-1）は `~/.asterism/tasks/<repo>/<task>.toml` のまま（今の作り）。** ワークツリーが本物になっても、ワークツリーの中には置かない（エージェントが書き換えられるため。DESIGN §9-1 の理由のとおり）。決定は DESIGN にあるとおり未決のまま。

- **K52. 情報の区画の画面のコマンドを `worktree.confirmRemove`・`branch.confirmDelete` に改名した**（前は `worktree.remove`・`branch.delete`）。core の `worktree.remove` とぶつかって画面の初期化が止まったため（K31 の `project.confirmRemove` と同じ名前の付け方: 確認を出す画面のコマンドは `confirm…`）。設定のキー割り当てに古い ID を書いていたら、`worktree.remove` は core のコマンド（引数が要る）に当たる。
- **K53. `core_run` は同期（メインスレッドで送った順に動く）のままにし、git を呼ぶ `worktree.*` だけ別スレッドの窓口（`core_run_slow`）に送る**（画面の `TauriCoreAdapter` が ID で分ける）。P3-1 で一度 `core_run` 全体を async にしたが、画面が待たずに続けて送る操作（並べ替え・対応済みなど）の順が保証されなくなるので戻した。事実: 対応済みにしたときのワークツリーの片付け（`TaskMarkedDone` の受け手）は、`task.markDone` を送った同期の `core_run` の中（メインスレッド）で git を呼ぶ。画面から片付けを選んだときは画面が先に消すので、受け手は状態を読むだけ（git を数回）。 → **cd30caf で直した**: `core_run` もメインスレッドで動かさない（別スレッド）にし、画面が続けて送ったコマンドの順は、画面の adapter（`TauriCoreAdapter`）が前のコマンドが終わってから次を送って守る（`serialQueue`、テストあり）。`worktree.*`・`scm.*`・`forge.*` は今までどおり待ち行列に入れない。CLI（ソケット）からのコマンドは前から別スレッド。確かめた: dev で画面の初期化（タスク 22 件・配置・シェル）が通り、JS の誤り・panicked は 0（`k53-smoke.sh`）。画面からの「対応済み → 片付け」の操作は、画面のロックで押していない。
  - 既知の限界: 準備のコマンド（`worktree.setup.commands`）は `sh -c` でアプリの環境のまま動く。Finder から起動した .app は PATH が短く（`/usr/bin:/bin` など）、`pnpm` や `node` が見つからない（`env -i PATH=/usr/bin:/bin` で再現した。`zsh -l` でもこの PC では見つからなかった）。別の案: 起動時に利用者のログインシェル（`$SHELL -ilc env`）から環境を読んで使う（VS Code と同じ）。

- **K54. ターミナルの責務の crate `asterism-terminal` を作り、PTY は adapter `asterism-adapter-pty`（portable-pty 0.9、新しい依存）にした。** DESIGN §3.1 の図に「ターミナル」の責務の crate は無い（`asterism-adapter-pty` だけがある）。adapter は責務の crate の port を実装する決まり（§3.2）なので、port を持つ crate を足した。
  - シェルの持ち主は core（タスクとパネルごと）。同じタスクとパネルで開き直すと、動いているものに付け直すだけ。止めるのは、タブを明示で閉じたとき（`terminal.close`）・タスクの片付け（`TaskMarkedDone` の受け手。ワークツリーを片付ける前に止める）・アプリの終了だけ。
  - 出力は kernel の `Event` に載せず、ADE が受け口（Tauri の Channel）で付けたウィンドウにだけ、バイトのまま送る（UTF-8 の文字の境目は xterm.js の `write` がつなぐ）。付け直したときは、上限 256 KiB の末尾を渡す。
  - 前面のコマンドは ADE が 1 秒ごとに見て、変わったときだけ受け口に知らせる。画面は busy の写しを持つ（閉じる前の確認に使う）。
  - `LANG`・`TERM`・`COLORTERM` は無いときだけ入れる（Finder から起動した .app には `LANG` が無い）。
  - 別の案: 端末を asterism-worktree の中に持たせる（ワークツリーごとのシェルなので）／libc の openpty を直に使う（依存を足さない）。
- **K55. 保存した `command`（ターミナルで起動したエージェントの CLI・ユーザーコマンド）を流すのは、明示の操作でそのパネルを作った 1 回だけ。** パネルの引数（`command`）は配置と一緒に保存されるので、印（`ui.freshTerminals`）はメモリだけに持ち、パネルを足す前に付ける。配置の復元・タスクの切り替え・起動し直しでは流さない。core も同じキーで動いているシェルには流さない。
- **K56. タブを閉じたときだけシェルを止める。** タスクの切り替え・配置の適用（`layout.reset`・`layout.apply`）で外れたタブは「まとめて作り直している途中」（`inBulk`）として止めない（外すだけ）。配置の適用で外れて作り直されなかったタブのシェルは、タスクの片付けかアプリの終了まで動き続ける（`terminal.list` で見える）。
  - 残り: タブ名を前面のコマンドに追従させる（DESIGN §2）はまだ。シェルが終わったときは「タブを閉じて開き直してください」と出すだけ。

- **K57. エージェントとの会話の持ち主は asterism-session の `Conversations`（バックエンドの 1 か所）。ACP は公式 SDK `agent-client-protocol` 5.9.0（v1、新しい依存）を adapter `asterism-adapter-acp` で使う。** SDK はランタイムに縛られない（`futures`）ので、tokio は入れず adapter の中のスレッドで動かす。SDK の `AcpAgent` は作業フォルダを指定できないので、子は自分で（作業フォルダ・プロセスグループで）起こし、stdin・stdout を渡す。
  - 記録の行: `user`（発言）・`agent`（エージェントの発言。ターンか権限の要求の区切りでまとめて 1 行）・`turn`（ターンの終わり）・`acp`（エージェントのセッション ID）・`permission`（人に聞いた要求）・`resolve`（承認の答え。`by: auto` は承認ルール、`by: user` は人）・`error`。起動し直したら `acp` の行の ID で `session/load` する。`session/load` のときにエージェントが流し直す過去の会話は、記録にもうあるので書かない。
  - 権限の判定は ADE が差し込む（設定を読み、asterism-approval で判定）。差し込まれるまでは全部人に聞く。人に聞く要求は答えが来るまで待つ（時間切れで許可しない）。止めると、待っていた要求は取り消しで答える。
  - 別の案: ACP の JSON-RPC を自前で書く（依存を足さない）／tokio で動かす。
  - 事実: SDK を入れると、workspace 全体で `serde_json` の `preserve_order` 機能が有効になり、JSON のキーの順が「書いた順」になった（`core-commands.json` を書き出し直した。CLI の JSON の出力の順も変わる）。
- **K58. 承認ルールの `command` の取り出し方（DESIGN §9-3）は、`rawInput` の `command`（文字列か、文字列の配列を空白でつなぐ）か `cmd` だけを読む。** 読めない execute の要求は、ルールにもモードにも関係なく人に聞く（取り出しに失敗して `rm -rf*` の拒否が黙って外れないように）。実物のエージェントの `rawInput` の形は確かめていない（P5 の「できたら次へ」の実物の確認で見る）。
- **K59. 承認ルールの `paths` の正規化（DESIGN §9-6）は、作業フォルダ（ワークツリー）からの相対パスにする。** 作業フォルダの外のパスと `..` を含むパスは絶対パスのまま残す（相対の glob に一致しないので、allow は効かず、deny と ask は絶対パスで書いたルールにだけ当たる）。

- **K61. 画面のうちバックエンドの会話（本物のエージェント）にするのは、アプリで、タスク作成で「チャット」で作ったタスク（付帯情報に `launch` があり `mode` が `chat`）だけにした（P5-2）。** デモの 5 件（`launch` が無い）・プロジェクトそのもののチャット・サイドチャット・ブラウザ版は偽のエージェントのまま。理由: デモのタスクのワークツリーは無く、起動しただけで本物のエージェント（`npx -y …`、利用者のアカウント）を起こさないため。サイドチャットは別の会話のキー（`side:<タスク>`）と作業フォルダの決め方が要るので後に回した。あわせて、記録に答えの無い承認待ちがあり、バックエンドもその要求を待っていないとき（エージェントを止めた・アプリを起動し直した）は、画面では取り消し（拒否、`by: auto`）として見せる（記録には書かない）。
  - 別の案: すべてのタスクを本物に（デモのタスクで起動のたびにエージェントが動く）／設定でタスクごとに選ぶ／古い承認待ちを「答えられない」という別の状態で見せる。

- **K62. ソース管理（差分・状態・コミット・push）は新しい責務の crate `asterism-scm`、PR と Issue は `asterism-forge` にした（P6）。** どちらも I/O を持たず、git は asterism-adapter-git、GitHub は新しい adapter の asterism-adapter-gh が実装する。asterism-worktree の AGENTS.md の責務は「ワークツリーとブランチの作成・状態・片付け」で、ソース管理はどこにも割り当てられていなかった。
  - 別の案: asterism-worktree に足す（git を呼ぶ所が 1 つで済むが、責務が「作る・片付ける」から広がる）／ PR と Issue も asterism-scm に入れる（git とネットワークのサービスが 1 つの port に混ざる）。
- **K63. GitHub は `gh` コマンドで呼び、Asterism はトークンを持たない（P6）。** 認証は利用者の `gh auth login`。DESIGN §4 の「シークレットはキーチェーン」は、Asterism がトークンを扱わないので当たらない。PR の状態はカードのために GitHub へ聞きに行かず、ソース管理の区画で読んだ・作ったときだけ覚える（このウィンドウのメモリ。起動し直すと消える）。
  - 別の案: GitHub の API を直接呼び、トークンをキーチェーンに置く（K60 のキーチェーンの読み取りが先に要る。gh の無い環境でも動く）／ PR の状態を DB に持たせ、定期的に読み直す。
- **K64. 差分のベースは、ワークツリーを作ったときの分岐元（ref の名前、ref が無ければ作ったときの HEAD のコミット）を記録に覚え（DB の表の版 7）、それと HEAD の分岐点に対して取る（P6）。** 覚えていない（空のブランチ・版 6 までの記録）ときは HEAD、コミットが無ければ空のツリーと比べる。まだ git に追加していないファイルも変更に入れる（エージェントが作ったばかりのファイルはここにしか出ない。インデックスは触らない）。
  - 別の案: 比べるたびに設定 `worktree.base_ref` との分岐点を求める（保存は要らないが、remote の無いリポジトリで HEAD から作ったときにブランチのコミットが差分から消える）。

- **K65. `worktree.setup` がコピー・リンクしたものは、リポジトリの `info/exclude` に足して git に無視させる（P6、075efba）。** 事実: `info/exclude` はワークツリーごとではなくリポジトリで 1 つ（共有）なので、リポジトリ本体のチェックアウトでも、同じ名前の未追加のファイル（例 `.env.local`）が `git status` に出なくなり、ワークツリーを片付けても行は残る。
  - 別の案: `scm.commit` の「全部」で、準備が作ったパス（ワークツリーの記録に覚える）を除いてステージする（本体には影響しないが、記録と受け渡しが増える）。

- **K66. 画面から core に送るコマンドの順は、画面の adapter（`TauriCoreAdapter` の `serialQueue`）が守る（cd30caf。K53 を改めた）。** `core_run` はメインスレッドで動かさなくなったので、前のコマンドが終わってから次を送る。理由: 片付けつきの `task.markDone` などで受け手が git を呼んでも画面が固まらないように、かつ画面が待たずに続けて送る操作（並べ替え・対応済み）の順を変えないため。
  - 事実: 同じウィンドウの中で、片付けつきの `task.markDone` が git を呼んでいる間、そのウィンドウの `terminal.write`・`agent.answer` などは後ろで待つ（画面全体が固まるよりは良いが、既知の限界）。 → 1b582b9 で、`terminal.*` は別の列にした（ターミナルどうしの順は守る）。`agent.answer` などは今も後ろで待つ。ウィンドウをまたいだ順は、前のメインスレッドではなく core のロックで決まる（CLI と同じ扱い）。閉じるときに送るコマンドは無い（別ウィンドウの大きさは Rust の側が保存する）ので、待ち行列に残って消えるものは無い。
  - 別の案: バックエンドの側で 1 本のワーカーに並べる（画面に依存しないが、Tauri のコマンドの返し方が変わる）／ `terminal.*` を別の待ち行列にする（打った文字が片付けの git を待たない）。

- **K67. エクスプローラーのファイル一覧は git で取る（`scm.files` = `git ls-files --cached --others --exclude-standard`、5c0277a と次のコミット）。** 本物にするのは、差分・ソース管理と同じく、ワークツリーを持つタスクだけ（ワークツリーを持たないタスクは見本の一覧。見本の差分と食い違わないように）。理由: ワークツリーは git の作業ツリーで、.gitignore の解釈を git に任せられる。別の案: core にフォルダをたどる adapter を足す（.gitignore の解釈を自前で持つ）。

- **K60. キーチェーンはまだ読まない。** エージェントの環境変数の `keychain:<名前>` は渡さずに飛ばし、飛ばした名前を返す。読むのは adapter で macOS のキーチェーンから（`security` コマンドか Security.framework）。

## 朝に直してほしい文書の箇所（2026-12-16、利用者の許可を受けて DESIGN.md・PLAN.md に入れた）

- DESIGN.md §5「実装は `asterism-domain/src/approval/evaluate.rs` の純粋関数」→ 今は `crates/asterism-approval/src/evaluate.rs`。DESIGN の文面は決定を含むので書き換えていない。
- PLAN.md §1 の表の「Asterism の今」の列が古い: キー割り当て（`args` と 2 段のキーは入った。`task.focus.1`〜`9` は `task.focus` + `{ index }` になった）、`when` 式（VS Code と同じ演算子になった）、コマンドパレット（入った）、CLI（`asterism` が入った）。
- DESIGN.md §8「モック（現状）」: タスクの並び順と対応済みは core（Rust）が持つようになった。CLI の口がある。
- DESIGN.md §3.1 の図に、ターミナルの責務の crate `asterism-terminal`（K54）が無い。P3 で作った `asterism-worktree` と `asterism-adapter-git` は図のとおり。
- DESIGN.md §3.1 の図に、P4〜P6 で足した crate が無い: 責務の `asterism-scm`（ソース管理）・`asterism-forge`（PR と Issue）、adapter の `asterism-adapter-pty`・`asterism-adapter-acp`・`asterism-adapter-gh`（K62・K63）。§3.1 の「Diff」の行（worktree のベースに対する git diff）の「ベース」は、作ったときの分岐元を記録に覚える形にした（K64）。
- DESIGN.md §3.1 の図を今の構成に合わせる案（DESIGN.md は書き換えていない。依存の向きは `crates/asterism-boundaries/boundaries.toml` のとおり。K3 は案 A で例外が無くなった）:

  ```diff
   責務の crate（互いに依存しない。I/O なし。自分の port を trait として持つ）
     asterism-task        タスク・プロジェクト・並び順・対応済み
     asterism-worktree    ワークツリーとブランチの作成・状態・片付け
  +  asterism-scm         ワークツリーのベースに対する差分・状態・コミット・push
  +  asterism-forge       リポジトリのホスト（GitHub）: PR の作成と状態・Issue の一覧
     asterism-session     エージェントとの会話（ACP のセッション）
  +  asterism-terminal    ターミナル（PTY）のセッション: タスクとパネルごと、付け直し、前面のコマンド
     asterism-approval    承認の判定
  -  asterism-config      設定のモデル・階層の合成・検証・JSON Schema
  +  asterism-config      設定のモデル・階層の合成・検証・JSON Schema（承認ルールの型は approval と同じ形を別に持つ。K3 の案 A）
     asterism-command     コマンドの登録・引数・when 式
     ↑
   adapter の crate（責務の crate の port を実装する。外の世界と話すのはここだけ）
  -  asterism-adapter-git / -sqlite / -pty / -acp / -config-fs / -repo-fs …
  +  asterism-adapter-git       git（worktree と scm の port）
  +  asterism-adapter-sqlite    状態の DB（task・session・worktree の記録）
  +  asterism-adapter-pty       PTY（portable-pty）
  +  asterism-adapter-acp       ACP の公式 SDK でエージェントを起動・会話
  +  asterism-adapter-gh        gh コマンド（forge の port。トークンは持たない）
  +  asterism-adapter-hooks     フックの run（sh）と webhook（curl）
  +  asterism-adapter-config-fs 設定ファイルの読み書き・監視・テーマ・プロファイル
  +  asterism-adapter-repo-fs   リポジトリのファイル（エクスプローラー）
     ↑
   asterism-core          組み立て役。責務の crate と adapter をつなぎ、イベントを配る。自分ではロジックを持たない
     ↑
   asterism-protocol      CLI と ADE の間の約束（ソケットでやり取りする要求と応答の型）。core の中身は見せない
     ↑
   asterism-ade（GUI。Tauri。core を中で動かし、ソケットを開く）   asterism-cli（`asterism` コマンド）
  +
  +検査だけの crate: asterism-boundaries（依存の表と cargo metadata を突き合わせる。cargo test で動く）
  ```
- DESIGN.md §3.1 の図の `asterism-adapter-config-fs` などの名前は合っている。`asterism-boundaries`（依存の表の検査）は図にない。
- DESIGN.md §6 の表に無い、P2 で足した設定のキー: `layout.menus`（`tab_new`・`task_context`・`project_context`・`toolbar`）、`layout.sidebar`（`width`・`done_collapsed`）、`layout.right_panel.views`、`appearance.task_card_meta`、`terminal.tab_title`、`terminal.commands`（ユーザーコマンド）、`agents.profiles.<名前>.overrides`（エージェント別の上書き）、`appearance.color_theme`・`theme_overrides`・`file_icons`（テーマ）。DESIGN §6 の表の「テーマ」の行（`custom_css` はスキーマのみ）も古い。DESIGN §4 の階層の表に、グローバル階層のファイルが設定プロファイルで `profiles/<名前>.toml` に替わることと、`profiles.toml`・`themes/` を足すとよい。PLAN §3 の表の「設定にする」の列にキーの名前を足すとよい。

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

### 2 段目: asterism-command・asterism-task・asterism-core

- `asterism-kernel` に `TaskId`、`Event`（TaskAdded / TaskMarkedDone / TaskReopened / TaskOrderChanged）、`Cleanup`、`CommandSpec`、`CommandError` を足した（K4）。
- `asterism-command`: 名前空間つきの ID の検査、登録簿（重複・ID・when の構文を登録時に拒む。`when` が成り立たなければ Disabled）、`when` 式（K5）。
- `asterism-task`: 一覧・並び順・対応済み（メモリ）。コマンド `task.list` / `task.add` / `task.markDone` / `task.reopen` / `task.move` と、画面が手持ちのタスクを載せるための `task.seed`（パレットに出さない。同じものを何度渡しても並び順と対応済みは変わらない）。
- `asterism-core`: 登録簿への載せ替え、イベントと受け手の対応表（`routes.rs`。受け手は今は「購読者」だけ。網羅の match とテストで固定）、外からの登録（core の中と同じ「ID + JSON → JSON」の形）。
- フロントの `when` 評価を `ui/src/domain/when.ts` に置き換えた。今ある割り当て（`approvalPending`、`terminalFocus`）も共有の期待値に入れた。値を import するために tsconfig に `allowImportingTsExtensions`（と `noEmit`）を足した。

### 3 段目: 画面の操作をすべてコマンドにする・2 段のキー・パレット

#### 画面の操作とコマンド ID の表

core のコマンド（Rust の asterism-task が実装し、画面は中継として登録簿に載せる）:

| ID | 中身 | 画面のどこから |
|---|---|---|
| `task.list` | タスクの一覧（hidden ではないが引数なし） | 起動時・イベントのたびに TaskStore が呼ぶ |
| `task.add` | タスクを足す（slug は画面が渡す） | タスク作成のダイアログ |
| `task.markDone` | 対応済みにする（片付けの選択を `cleanup` で受ける） | 対応済みの確認ダイアログ・確認が要らないとき |
| `task.reopen` | 対応済みを取り消す | カードのチェック（対応済みのとき）・右クリックの「元に戻す」 |
| `task.move` | 並べ替え | カードのドラッグ |
| `task.seed` | 手持ちのタスクを載せる（hidden） | 起動時 |

画面のコマンド（TS の登録簿。ID は名前空間つき）:

| ID | 中身 | 画面のどこから |
|---|---|---|
| `settings.open` `{category?}` | 設定を開く | 歯車・「無視した設定」・⌘,・⌘K ⌘S（keybindings）・「ターミナルの設定...」 |
| `settings.openFile` `{layer?}` | 設定ファイル（TOML）を開く | パレット（設定画面の「ファイルを開く」は開いたパスを出すのでダイアログの中のまま） |
| `task.focus` `{index?, task?}` | タスクを開く（別ウィンドウなら前に出す） | カードのクリック・⌘1〜⌘9 |
| `task.new` `{project?}` | タスク作成のダイアログ | プロジェクトの + |
| `task.confirmDone` `{task?}` | 片付けを選んで対応済みにする（確認が要らなければそのまま `task.markDone`） | カードのチェック・右クリック |
| `task.openInNewWindow` `{task?}` | 別ウィンドウで開く | カードの右クリック |
| `project.add` | フォルダを選んで追加（git でなければ確認） | 検索欄の横のフォルダのボタン |
| `project.openWorkspace` `{project?}` | プロジェクトのフォルダそのもので作業する | プロジェクト名 |
| `project.toggleTasks` `{project?, open?}` | タスク一覧の開閉 | ⌄ ボタン・⋯ メニュー |
| `project.toggleDoneTasks` `{project?}` | 「対応済み（件数）」の開閉 | 対応済みの見出し |
| `project.openConfig` `{project?}` | `.asterism.toml` を開く | ⋯ メニュー |
| `project.gitInit` `{project?}` | git init | ⋯ メニュー |
| `project.remove` `{project?}` | 削除の確認ダイアログ | ⋯ メニュー |
| `sidebar.toggle` / `rightPanel.toggle` | サイドバー・右パネルの開閉 | 右上の 2 つのアイコン |
| `rightPanel.show` `{view}` | 右パネルの表示（explorer / scm / sidechat / subagents） | 右パネルの上のアイコン |
| `sidebar.focusSearch` | 検索欄へ | パレット |
| `panel.openChat` / `panel.openDiff` / `panel.openTerminal` `{group?}` | そのタブを開く（あれば前に出す） | ⌘T・⌘⇧D・⌘⇧T・⌄ メニューの Diff |
| `terminal.new` `{group?, profile?, direction?}` | ターミナルをもう 1 つ（分割も） | タブ列の +・⌄ メニュー |
| `tab.close` `{panel?, force?}` | タブを閉じる（動いている途中なら確認） | タブの ×（`force`、今までどおり確認なし）・タブ一覧の × |
| `tab.focus` `{panel}` | タブに切り替える | タブ一覧の行 |
| `layout.reset` / `layout.apply` `{name}` | レイアウト | ⌘⇧L・キー割り当て |
| `approval.allow` / `approval.deny` `{session?, request?}` | 承認待ちに答える | 承認カードのボタン・⌘⏎・⌘⌫ |
| `worktree.remove` / `branch.delete` `{task?}` | ワークツリー・ローカルブランチの削除（確認） | 情報の区画のゴミ箱 |
| `file.open` `{path, line?}` | ファイルを開く（開く先は差し替えられる。既定は Diff タブ） | エクスプローラーのファイル行・ツールカードのファイル名・Diff の見出し |

コマンドにしなかったもの（線引き: 状態を変える操作と、画面を開く・切り替える操作だけをコマンドにする）:

- ダイアログの中のボタン（キャンセル・確定・選択肢）、設定画面の入力欄・ルールとキー割り当ての編集（フォームの中の操作）
- 入力欄そのもの（チャットの送信、検索欄の文字、タスク作成の入力）。送信は入力の中身が要るため
- その場の見た目だけの開閉（情報の区画の開閉、エクスプローラーのフォルダの開閉、設定のカテゴリ）
- サイドバーの幅のドラッグ、プロジェクトのドラッグでの並べ替え（`ui.repoOrder`、保存しない画面の状態）。推測: P1 でプロジェクトの並びを core に持たせるときにコマンドにするのがよい

#### パレット・2 段のキー

- コマンドパレット（⌘⇧P、`palette.commands`）とタスクの切り替え（⌘P、`palette.tasks`）を同じ `components/QuickPick.svelte` で出す。出す行は `domain/palette.ts` の純粋関数で決める: hidden でない・when が成り立つ・必須の引数が埋まる（`task` は今のタスクで埋まる）もの。必須の引数が 1 つで値が決まっている（oneOf / enum）コマンドは値ごとの行にする（例:「右パネルの表示を切り替える: ソース管理」）。割り当てたキーを右端に出す。
- パレットの Enter は、IME の確定（`isComposing`、WebKit の `keyCode 229`）では決めない。
- 2 段のキー（`cmd+k cmd+s` → 設定のキーバインド）。続きを待つほうを優先し、待っている間の 2 打目が割り当てにないキーでも、ほかへは流さない（VS Code と同じ）。

#### 3 段目の画面での確認

- 実物のアプリ（`pnpm tauri dev`）: 起動し、`dev.log` に `panicked` はなかった。cua-driver は `screen_locked` のままで、操作はできなかった。
- ブラウザ（vite + Playwright。偽の core・fake の adapter）で確かめたこと。いずれも期待どおりだった:
  - ⌘2 で 2 番目のタスク（「一覧画面に CSV エクスポートを付けて」）に切り替わる
  - ⌘⏎ で承認待ち（`.env.local` の edit）が消え、次の承認待ち（`src/export/csv.ts`）に進む。承認カードの「許可」ボタンでも消える
  - ⌘K ⌘S で設定が「keybindings キーバインド」のカテゴリで開く
  - カードのチェック → 片付けの 3 択のダイアログ → 「対応済みにする」で「対応済み（1）」ができる（偽の core を通る）
  - プロジェクトの + でタスク作成のダイアログ、⌄ でタスク一覧の開閉
  - エクスプローラーのファイル（favicon.svg）を押す → Diff タブが開き、「差分がありません」の知らせが出る。ツールカードのファイル名（src/auth/callback.ts）を押す → Diff タブのそのファイルの差分へ
  - 右パネルの表示の切り替え、サイドバーの開閉、タブの × で Terminal タブが閉じる
  - ⌘⇧P で 32 行のパレットが開き、割り当てたキー（⌘T、⌘⇧P など）が出る。「右 ソース」で絞って Enter → 右パネルがソース管理になる
  - ⌘P で「依存」と打つと「依存パッケージを最新にして cli-tool ⌘4」の 1 行になり、Enter でそのタスクに切り替わる
- 確かめていないこと: 別ウィンドウ（ブラウザ版では開けない）、カードのドラッグでの並べ替え、Tauri の実物の経路（webview → core_run → core-event）、パレットでの日本語 IME の確定（Chromium では再現しないため）

### 4 段目: asterism-protocol と asterism-cli

- `asterism-protocol`: 1 行 1 JSON の `Frame`（`kind` が request / response / event、全部に版番号 `v` と `id`）。要求は `hello` / `commands` / `run`。答えは `hello` / `commands` / `ok` / `commandFailed` / `protocolError`。版の不一致・知らない要求・壊れた JSON は `protocolError` で返し、接続は切らない。std だけの `serve` / `call`（接続ごとにスレッド）。固定の JSON（`tests/frames.json`）で形を固定した。
- ソケットは `<ASTERISM_HOME>/asterism.sock`（パーミッション 0600）。開く前にファイルがあればつないでみて、つながれば別の起動とみなして開かない。つながらなければ古いものとして消す。パスが 103 バイトを超えるときは理由を出して開かない。開けなくてもアプリは落とさない（標準エラーに出すだけ）。
- ade: `socket_handler.rs`（要求 → core の呼び出し。ソケットなしの単体テストあり）と `socket.rs`（起動時に開く）。
- `asterism-cli`（バイナリ名 `asterism`）: `status` / `commands [--json]` / `run <ID> [key=value… | JSON]` / `config get・set（--layer、--repo、--task、--unset）・validate・schema`。終了コードは 0 成功 / 1 コマンドの失敗・設定の警告 / 2 使い方の誤り / 3 アプリが起動していない。ビルドしたバイナリを偽のソケットに当てるテストがある。
- 依存の表: cli は `asterism-core`・`asterism-ade`・tauri を推移的にも持たない。protocol も core を持たない。

#### 4 段目の確認（CLI はターミナルから実際に叩いた）

`ASTERISM_HOME` を作業ツリーの `target/ah`（ソケットのパスが上限に収まる短い場所）にして `pnpm tauri dev` で起動し、スクラッチパッドのラッパー（必ずこの `ASTERISM_HOME` を付ける）から `target/debug/asterism` を叩いた。

- 起動前: `asterism status` → 「Asterism が起動していません（ソケット: …/target/ah/asterism.sock）」、終了コード 3。
- 起動後: `status` → 「Asterism は起動しています（protocol 1）」、0。
- `run task.list` → 画面が起動時に `task.seed` で載せた 5 件（web-app の 3 件、cli-tool の 2 件）が返った。**画面がロックされていても webview の JS が動き、webview → `core_run` → core の経路が通っている証拠**になった。
- `run task.markDone task=web-app/refactor-api cleanup=worktree` → 0。続く `task.list` で `"done": true`。
- `run task.add project=web-app title="Fix the CLI path"` → `web-app/fix-the-cli-path` が返る。`run task.move task=web-app/fix-the-cli-path to=web-app/fix-login` → 一覧の先頭に来た。
- `run task.reopen task=web-app/nope` → 「タスク `web-app/nope` がない」、1。`run task.add title=x` → 「引数が正しくない: missing field `project`」、1。
- `commands` → 6 件の表。`commands --json` → 引数の JSON Schema つきの配列。
- `config get terminal.font_size` → 12、`config set terminal.font_size 16` → 書いたファイルのパスを出し、`get` が 16 に。`--unset` で 12 に戻る。`config validate` → 「問題はありません」、0。`config get nope.x` → 1。`config schema` → JSON Schema。
- ソケットのファイルは 0600。`dev.log` に `panicked` なし。
- 事実: アプリを kill するとソケットのファイルは残る（`Drop` が走らない）。次の起動では、つながらない古いファイルとして消して開き直す（テストで確かめた）。
- 確かめられなかったこと: CLI で足した・対応済みにしたタスクが、開いている画面に出るか（画面を見られない。イベントで各ウィンドウが `task.list` を取り直す作りにはしてある）。付帯情報のない（CLI で足した）タスクのカードを押したときに落ちないか。推測: どちらも P1 で状態を core に集めるときに確かめるのがよい。

#### 事実: チェック用スクリプトの不具合（自分の作業の誤り）

- 毎コミット前に回していたスクリプト（スクラッチパッドの check.sh）が、`if (run)` の中で `set -e` を使っていたため、途中のコマンドが落ちても最後の `pnpm build` の結果だけで ALL_OK を出していた。コミット e4881ca の後に気づいて `&&` でつなぐ形に直した。
- 直した後に回すと、`cargo clippy` が 1 件（`asterism-command` のテストの `redundant_closure`、dba0c6a で入れたもの）で落ちた。次のコミットで直した。
- 推測: それ以前のコミット（ba58512〜e4881ca）は、fmt は毎回 `cargo fmt --all` をかけてから回し、`cargo test` / `pnpm check` / `pnpm test` / `pnpm depcruise` も途中で個別に回して通っていたので、落ちていたのは上の clippy 1 件だけと考えている。ただし、各コミットの時点で全部を回し直しては確かめていない。
- 生成物（スキーマ・`core-commands.json`）の差分検査は、index と比べるので、生成し直したものを `git add` してから回す。

### 5 段目: `pnpm tauri build` で CLI 入りの Asterism.app

- 事実: `externalBin` を基本の `tauri.conf.json` に入れると、サイドカーのファイルがない状態で `cargo build -p asterism-ade` が、tauri-build の build script の次のエラーで落ちる（試して元に戻した）:
  ``resource path `binaries/asterism-aarch64-apple-darwin` doesn't exist``
  これだと、クリーンな checkout と CI の `cargo clippy` / `cargo test`、`tauri dev` が落ちる。
- そこで、`externalBin` は build 専用の `src-tauri/tauri.bundle.conf.json` に分け、`ui/scripts/tauri.mjs`（`pnpm tauri` の入口）が `build` のときだけ `--config` で足すようにした。`beforeBuildCommand` で `ui/scripts/prepare-cli-sidecar.mjs` が CLI を release でビルドし、`src-tauri/binaries/asterism-<target triple>`（.gitignore 済み）へコピーする。
- 確かめたこと:
  - `pnpm tauri build` → 終了コード 0。`target/release/bundle/macos/Asterism.app`（18.69 MiB）。
  - `Contents/MacOS/` に `asterism`（3.4 MB、CLI）と `asterism-ade`（14.6 MB、本体）の 2 つ。名前は衝突していない。`Info.plist` の `CFBundleExecutable` は `asterism-ade`。
  - 中の `asterism` の shasum が `target/aarch64-apple-darwin/release/asterism` と一致。`--version` → `asterism 0.1.0（protocol 1）`、`config schema` → JSON Schema。
  - 中の本体を `ASTERISM_HOME=…/target/ah` 付きで直接起動し（`open` は使っていない。環境変数が渡らず実物の `~/.asterism` に書くため）、中の `asterism` で `status` → 起動している、`run task.list` → seed の 5 件。release の画面（webview）とソケットが通っている。
  - `src-tauri/binaries` をよけた状態（クリーンな checkout の再現）でチェック一式が ALL_OK。
  - 入口を変えた後も `pnpm tauri dev` が起動し、CLI の `status` が通る。
  - `git status` にバイナリは入っていない。
- 未実施: PATH へのリンク（Orca のように `/usr/local/bin/asterism` などへ張る）。作業ツリーの外に書くため、今夜はしていない。`/Applications` への配置もしていない。

### P1（途中）: タスクの並び順・対応済み・付帯情報と、プロジェクトの一覧を保存する

P0 の境界（f814fe1 と cbfa994）の後に積んだもの。P1 だけを捨てたいときは cbfa994 まで戻せばよい。

#### やったこと

| コミット | 中身 |
|---|---|
| b5b870a | asterism-task に保存の port（`TaskRepository`）と `PersistentBoard`、`asterism-adapter-sqlite`（tasks 表）、`Core::open(パス)`、ADE が `<ASTERISM_HOME>/state.db` を開く |
| 7dd7a75 | 付帯情報（エージェント・起動の条件・Issue）を `task.add` の `meta` で core に渡し、DB（表の版 2、`tasks.meta`）に保存する。画面で作ったタスクは core から戻った `meta` で組み立てる（K28） |
| eaa3335 | 設定の読み直しを、開いているタスクの文脈が変わったときだけにする（7dd7a75 で、core のイベントのたびに読み直すようになっていた） |
| 0a2c358 | プロジェクトの一覧を core と DB に（表の版 3）。アプリでは `ProjectPort` の裏を core にする（K30・K31） |
| 085b7e2 | プロジェクトの一覧が変わったら `ProjectsChanged` を配り、各ウィンドウが取り直す（K30 を解消。protocol の版を 2 に） |
| f450618 | 作業場所ごとのタブの配置を core と DB に（表の版 4、K32） |
| 38801d0 | 会話の記録を追記だけで保存し、起動し直したら当て直す（asterism-session、表の版 5、K33・K34）。付帯情報の形の検査の直し |

- 保存の流れ: コマンドを TaskBoard の写しに当て、イベントが出た（状態が変わった）ときだけ一覧を丸ごと書き、書けてから入れ替える。書けなければ `Failed` を返し、メモリもイベントも変えない。起動のたびに画面が流す `task.seed` は、知らないタスクがなければ書かない。
- 表: `tasks(id PRIMARY KEY, project, title, position, done)`。版は `PRAGMA user_version`（今は 1）。全体の書き直しは 1 つのトランザクション。新しすぎる版・SQLite でないファイルは、消さず・作り直さずに誤りを返す。
- DB を開けなければ、アプリは落とさずにメモリだけで続ける（標準エラーに出す）。
- 置き場所 `<ASTERISM_HOME>/state.db`: 設定の監視（`watch_config`）は拡張子が `.toml` のファイルだけを見るので、DB とその journal の変化で設定を読み直すことはない（コードで確かめた）。
- kernel・protocol・ui は触っていない（`git diff --stat f814fe1..b5b870a -- ui crates/asterism-kernel crates/asterism-protocol` が空）。

#### 確かめたこと

- テスト: 保存に失敗する保存先で、`Failed` が返り、一覧が変わらず、イベントが出ない。保存 → 開き直しで並びと対応済みが同じ。新しすぎる版の DB は誤りで、ファイルも版も残る。壊れたファイルは誤り（ファイルは残る）。同じパスで 2 回 `Core::open` して `task.list` が同じ、同じ seed をもう一度流しても変わらない。
- 実物のアプリ（`ASTERISM_HOME=target/ah` で `pnpm tauri dev`）を CLI で: `task.markDone web-app/add-export`、`task.move cli-tool/stream-test → web-app/fix-login の位置`、`task.add web-app "Persist me"` → アプリを止めて起動し直す → 起動直後の `task.list` も、画面が seed を流した 4 秒後の `task.list` も、止める前と同じ（並び・対応済み・足したタスク）。`state.db` が `target/ah` にできた。`dev.log` に `panicked` なし、DB の誤りの出力なし。
- release の .app（b60302e の時点で `pnpm tauri build` し直した）でも: 中の本体を `ASTERISM_HOME=…/target/ah` で直接起動し、中の `asterism` で `status` → 起動している、`task.list` → 6 件、止めて起動し直す → 同じ一覧。`otool -L` で本体が `/usr/lib/libsqlite3.dylib` を指している（K26）。
- DB を開けないとき（`state.db` をよけて「これは DB ではない」という文字のファイルを置いた）: 本体の標準エラーに「asterism: タスクの状態を保存できないので、メモリだけで動きます: …/state.db: file is not a database」と出て、アプリは起動し、`task.list` は 5 件（メモリ）。置いたファイルは元のまま。確認の後で DB を戻した。
- `~/.asterism` は今も作業の開始より後に変わったファイルがない（23 時 50 分ごろに `find -newermt` で確認）。

- 付帯情報（7dd7a75）: テストで、`meta` を保存して `task.list` で返す（ないタスクには出さない、オブジェクト以外は誤り）、SQLite で往復する、版 1 の DB を開くと版 2 に移り行が残る。偽の core も同じ動きをテストで固定した。
- 実物（`pnpm tauri dev`、`ASTERISM_HOME=target/ah`）: 前の確認で残っていた版 1 の DB（6 件）で起動 → 版が 2 になり、6 件のまま。CLI で `task.add` に `meta`（`agent: codex`、`launch.model: o9`）を付けて足す → 止めて起動し直す → `task.list` の 7 件目にその `meta` が残っている。`dev.log` に `panicked` なし。
- ブラウザ（偽の core）: タスク作成でエージェントに「Gemini CLI」（既定ではない）を選んで作る → Chat の下のエージェント名が「Gemini CLI」。⌘1 で別のタスクへ行ってカードで戻っても「Gemini CLI」（付帯情報を core の `meta` から組み立て直している）。

- プロジェクト（0a2c358）: テストで、名前の重なりの解消・外したものは seed で戻らず足し直すと戻る・プロジェクトの変更はイベントを出さずに保存され、変わらない seed では書かない・SQLite で往復し版 2 から 3 に移る。偽の core も同じ動き、`CoreProjectAdapter` の localStorage の取り込み（1 回だけ、古いキーは残す）も node のテストで確かめた。
- 実物（`pnpm tauri dev`、`ASTERISM_HOME=target/ah`、CLI）: 版 2 の DB（タスク 7 件）で起動 → 版 3、タスク 7 件のまま。`project.list` → `web-app` `cli-tool`（デモ）。`project.add root=…/target/ah-dummy-project` → 起動し直す → 残っている。`project.remove project=cli-tool` → 起動し直す → 戻らない（DB の `projects` に `cli-tool` が `removed = 1` で残る）。`dev.log` に `panicked` なし。確認の後、`cli-tool` を足し直してダミーを外した。
- ブラウザ: サイドバーにプロジェクト 2 つ・カード 5 枚、パレットに `project.addFromFolder` / `project.confirmRemove` の行、コンソールの誤り 0 件。

- プロジェクトのイベント（085b7e2）: テストで、一覧が変わったときだけ `ProjectsChanged` を出す（何も足さない seed では出さない）。protocol の固定値（`frames.json`）も版 2 に直した。画面で別ウィンドウ・CLI の変更が出ることは確かめていない（ロック中）。
- タブの配置（f450618）: 実物で、起動すると画面が開いたタスクの配置を core に保存し（`layout.list` に `cli-tool/stream-test` と `web-app/fix-login`。推測: 後者は今夜の dev の localStorage から 1 回だけ取り込んだもの）、DB の版が 3 から 4 に移り、起動し直しても同じキーが残る。テストで、書くのは 0.5 秒まとめて 1 回・読むのは手元の写しから・localStorage の取り込みは 1 回だけ。
- 会話の記録（38801d0）: 実物で、起動すると各タスクの会話が記録される（`session.list` に 6 セッション）。止めて起動し直すと、記録の行数が増えない（当て直しで、偽のエージェントを動かし直していない）。承認の履歴: `cli-tool/bump-deps` に、承認ルール（グローバルの locked deny）で `rm -rf node_modules` を自動で拒否した行（`by: auto`、判定の理由つき）が残った。DB の版は 4 から 5。
- このとき見つけて直した不具合: 前の確認で CLI から `launch` の欠けた付帯情報（`prompt` がない）を付けたタスクがあると、起動時のセッションの開始がそのタスクで `TypeError` を出し、後ろのタスク（`web-app/meta-survives`、`cli-tool/fix-login`）のセッションが始まらなかった。core から戻った付帯情報は `readTaskMeta` で形を確かめてから使うようにし、直した後は全部のセッションが始まった。

#### 確かめられなかったこと・P1 の残り

- PLAN P1 の「できたら次へ」の 3 つのうち、満たしたのは「再起動しても並び順・対応済みが残る」の並び順と対応済みだけ。レイアウトは残らない（まだ localStorage）。「2 つのウィンドウで同じタスクの状態が食い違わない」は、並び順と対応済みについては全ウィンドウが core のイベントで取り直す作りだが、画面で確かめていない。「CLI でタスクを足すと、開いている画面に出る」も画面で確かめていない。
- 残り: ワークツリーの状態は保存しない（K35）。会話を別ウィンドウと分け合うこと（K36、P5）。`tauri-specta` の採否は K29（決めてほしい）。
- 画面で確かめていないこと（ロック中）: CLI で足したタスク・プロジェクトが開いている画面に出るか、2 つのウィンドウで状態が食い違わないか、起動し直したときの会話の見た目（当て直したタイムライン）。
- 付帯情報・プロジェクトについて画面で確かめていないこと: アプリで既定でないエージェントのタスクを作って再起動したときのカード、別ウィンドウ・CLI で足したプロジェクトが再起動で出ること、前の作りで localStorage に足していたプロジェクトの取り込み（今夜の dev の localStorage は新しい置き場で空のはずなので、実物では試せていない）。

### P2: 設定の自由度

ユーザーの「止まらないで、と指示したはずですが」（4 時 27 分ごろ）を受けて始めた。コミットは `P2-` で始める。

- **P2-1**: PLAN §3 の表で「設定にする」の項目を設定にした（K38・K39）。カードの 2 行目、ターミナルのタブ名、⌄ とカードの右クリックのメニュー、「対応済み」の初めの開閉、サイドバーの幅の既定、右パネルのビューの並び。
  - テスト: Rust（壊れた行・知らない値だけ捨て、書かなかったメニューは既定のまま）、node（メニューの行の組み立て: when・引数の埋め方・`expand`・区切り線、タブ名のテンプレート）。
  - ブラウザ（Playwright、vite）で確かめた: 既定のままでカードの右クリックが「新しいウィンドウで開く／対応済みにする」、押すと片付けの確認が出る。⌄ が「新しいターミナル ▸（bash・tmux・zsh）／右に分割／下に分割／Diff／ターミナルの設定...」。ブラウザ版の設定は既定値だけなので、Playwright で `defaults.json` の応答を書き換えて起動し、`views = ["sidechat", "scm"]` で右パネルがその 2 つだけ・その順・サイドチャットが選ばれた状態、`width = 320` でサイドバーが 320px、`done_collapsed = false` で対応済みにした直後の区画が開いている、`task_card_meta = ["approval", "issue"]` でブランチの印が消える、`tab_title = "T:{profile}"` で右に分割したタブが `T:zsh`、を確かめた。コンソールの誤りは 0。
  - 確かめていないこと: アプリ（Tauri）で設定ファイルを書き換えたときのホットリロード（画面がロック中）。設定画面で配列の行（メニュー）を編集する操作。

- **P2-2**: 設定画面に、検索での絞り込み（文字・`@modified`・`@layer:`、K40）、分類ごとの「この階層で既定に戻す」（K41）、「TOML でコピー」（K42）を足した。
  - テスト: node（検索語の読み取り、項目の絞り込み、TOML の書き出し）、Rust（分類を消しても見出しとコメントが残り、他の分類はそのまま）。
  - ブラウザで確かめた: 検索 `width` で分類が layout・timeline に絞られ、layout の中は `sidebar`（`width`・`done_collapsed`）だけ出た。`@modified` はブラウザ版では変えた値が無いので「一致する項目はありません」。terminal の「TOML でコピー」でクリップボードに `[terminal]` 以下の TOML、`font_size` を選んで右の欄のボタンで `[terminal]\nfont_size = 12`。
  - CLI で確かめた: 既定値（の一部を変えたもの: 右パネルのビュー、メニューの行、`--background` の色、空白と引用符を含むプロファイル）を全分類 TOML に書き出して `ASTERISM_HOME=target/p2t` の config.toml にし、`asterism config validate` が「問題はありません」、`config get` で値がそのまま読めた。`asterism config set terminal --unset` で `[terminal]` の中だけが消え、先頭のコメントは残り、`terminal.font_size` が既定の 12 に戻った。
  - 確かめていないこと: アプリでの「この階層で既定に戻す」（画面がロック中。CLI で同じ処理を確かめた）。項目ごとの「TOML でコピー」は、項目を一度クリックして選んでからでないと右の欄に出ない（マウスを乗せただけだと、右の欄へ動かすあいだに消える）。

- **P2-3**: キー割り当ての一覧に、検索（キー・コマンド ID と名前・when・args の文字、または「キーで探す」を押してから押したキー）、重なりの印（K43）、書き込む階層の行の when の編集、ほかの階層の行の「上書き」を足した。キーは `⌘⇧P` の記号で出す。
  - テスト: node（重なりの判定。同じキーと when・when 違い・2 段の 1 打目・`-`）。
  - ブラウザで確かめた: ⌘K ⌘S で keybindings の分類が開き「19 / 19 件」。`approval` で 2 件に絞れた。「キーで探す」で ⌘K を押すと `⌘K ⌘S` の 1 件だけになり、設定のポップアップは閉じなかった（記録欄では画面のキー割り当てが効かない）。`defaults.json` の応答に `cmd+k → sidebar.toggle`、`cmd+t`（when 違い・同じ when）を足して開くと、`⌘K` に「⚠ 2 段の 1 打目」（説明に `cmd+k cmd+s → settings.open`）、`⌘T` の 3 件に「上書きされている」（薄く）と「⚠ 同じキー 2 件」が出た。
  - 確かめていないこと: when の編集と「上書き」（ブラウザ版は設定を書けないので、欄とボタンが出ない。アプリは画面がロック中）。書き込みの道（`keybindings.bindings.<位置>` の表の書き換え）は前からの Rust のテストがある。

- **P2-4**: ユーザーコマンド（K44）。
  - テスト: Rust（階層ごとに名前で合わさる、`command` の無いものだけ捨てる、来歴）、node（ID・名前・when の作り方）。
  - ブラウザで確かめた: `defaults.json` の応答に `test`（`pnpm test`、title「テストを流す」）と `deploy`（`when = "taskDone"`）を足して開き、⌘⇧P で「ユーザーコマンド」と打つと `ユーザーコマンド: テストを流す`（`user.test`）の 1 行だけが出た（deploy は開いているタスクが対応済みでないので出ない）。Enter で新しいタブ `pnpm` が開き、偽のシェルに `pnpm test` が流れた。
  - 確かめていないこと: アプリで設定ファイルに書いたときに、再起動なしで登録し直されること（作りは設定の中身が変わったら外して登録し直す）。
  - **事実: 91048ea は `cargo fmt --check` が落ちたままコミットした。** チェックの出力を `| tail` に流し、`&&` が `tail` の終了コードで進んだため（テスト・clippy・画面側のチェックは通っていた。落ちたのは Rust のテストの文字列の折り返しだけ）。履歴は書き換えず、次のコミットで `cargo fmt` を当てた。以後は、チェックが通ったときだけコミットするスクリプトでコミットしている。

- **P2-5**（できたら次への穴埋め）: 設定画面の表の配列（メニューの行など）に「＋ 項目を足す」と「↑ 上へ／↓ 下へ」を足した（前は「追加は TOML ファイルで」だった）。列挙の配列（`views`・`task_card_meta`）の欄に選べる値を出した。プロジェクトの ⋯ メニューも `layout.menus.project_context` にした（when の文脈に `projectTasksOpen`・`projectHasRoot`・`projectIsGit`・`gitAvailable`。前の「設定ファイルを開く」はフォルダの無いプロジェクトでは押せない形で出していたが、今は出さない）。承認ルールとキー割り当ての分類で「既定に戻す」を押したときの確認の文に、その階層のルール・割り当てもすべて消えることを書いた。
  - 書き込みの操作を画面で通した: ブラウザ版の設定の adapter を Playwright で「書けて、`set()` の引数を記録するだけ」のものに差し替え（来歴に `keybindings.bindings[0]` と `terminal.font_size` を global として入れた）、次を確かめた。`cmd+,` の行の when に `!taskWindow &&` と打つと欄に「15 文字目: 文脈のキーがない」が出て書かれず、`!taskWindow` にして Enter で `keybindings.bindings.0` に when 付きの行が書かれた。既定値の行の「上書き」で下の欄に `cmd+shift+p` が写り、追加で `keybindings.bindings.+` に書かれた。terminal の「この階層で既定に戻す」は 1 回目で「もう一度押すと terminal を消します」、2 回目で `["terminal"]` に null。layout の task_context で「＋ 項目を足す」は既定の 4 行 + `{ command: "" }` を、「↓ 下へ」は 1 行目と 2 行目を入れ替えた配列を、`layout.menus.task_context` にまとめて書いた。プロジェクトの ⋯ は「タスク一覧を閉じる／削除...」（git のある、フォルダの無い偽のプロジェクト）。

- **P2-6**: エージェント別の上書き（K45）。
  - テスト: Rust（そのエージェントのときだけ効く、グローバルの上書きがリポジトリの普通の値に勝つ、来歴、使えないキーの警告）。
  - CLI で確かめた（`ASTERISM_HOME=target/p2a`、グローバルに `approval.mode = "full_access"` と codex の上書き `supervised`、上書きの中に `agents.default`）: `asterism config get approval.mode` は `"full_access"`、`--agent claude` も `"full_access"`、`--agent codex` は `"supervised"`。`config validate --agent codex` は `global	agents.profiles.codex.overrides.agents	エージェント別の上書きでは使えないので捨てた` を出して終了コード 1、`--agent` なしは「問題はありません」で 0。
  - 確かめていないこと: アプリで codex のタスクを開いたときの承認の判定（画面がロック中。ブラウザ版の承認は設定を読まない）。

- **P2-7**: 配色テーマ・テーマごとの上書き・ファイルアイコンのテーマ・ユーザー CSS（K46）。
  - テスト: Rust（テーマのファイルを名前の順に読み、壊れたものは飛ばして警告、知らないキーは読まない。ユーザー CSS のパスの決め方と `.css` だけに限ること）、node（重ねる順、テーマの明暗の優先、見つからないテーマ）。
  - ブラウザで確かめた: ブラウザ版の見本のテーマ（`sample-dusk`、`mode = "dark"`）を選んだ設定（`appearance.theme = "light"`、`theme_overrides` で `--a-panel` を赤）で開くと、`data-theme` が `dark`、画面の背景が `rgb(27, 22, 38)`（テーマの `--a-bg`）、パネルが赤になった（スクリーンショットで目でも確かめた）。パレットの「配色テーマを選ぶ」に「見本: 夕暮れ」「組み込みの配色」が出て、後者を選ぶと `appearance.color_theme` に null を書いた。`file_icons` を `monochrome` にするとエクスプローラーのアイコンの線が全部文字の色（1 色）に、`none` で 15 個とも消えた。`custom_css = "user.css"` で、読んだ CSS が `<style id="asterism-custom-css">` として入り、サイドバーの境目が 7px になった。
  - 確かめていないこと: アプリでの `themes/` の読み込みと、ファイルを書き換えたときの読み直し（画面がロック中。読み込みは Rust のテスト、監視はフォルダを足しただけ）。

- **P2-8**: 設定プロファイル（K47）。
  - テスト: Rust（選ぶ順「指定 → リポジトリ → active → default」、名前に使えない文字のファイルは一覧に出さない、無いプロファイルは選べない、消したプロファイルは default に戻る、グローバル階層のファイルがプロファイルのファイルになる）。
  - CLI で確かめた（`ASTERISM_HOME=target/p2p`、`config.toml` は `font_size = 12`、`profiles/work.toml` は 18）: `config profile list` が `* default` と `work` を出した。`config get terminal.font_size` は 12、`config profile use nope` は「プロファイル nope はありません」で終了コード 1、`use work` の後は 18、`--profile default` を付けると 12。`config set terminal.scrollback 777` は `profiles/work.toml` に書いた（`config.toml` には書かない）。`config profile bind default --repo target/p2p-repo` の後、`--repo target/p2p-repo` を付けた `get` は 12、`list --repo` の `*` は default。`export work` は work のファイル（コメントつき）をそのまま出した。`bind --unset` で外れ、`bind work`（`--repo` なし）は使い方の誤りで終了コード 2。
  - ブラウザで確かめた（設定の adapter を、プロファイル work で `--a-bg` と `layout.sidebar.width = 333` を返す偽物に差し替え）: パレットに「設定プロファイルを切り替える: default／work」が出て、work を選ぶと再起動なしで背景が `rgb(9, 8, 7)`、サイドバーが 333px になった。設定画面のグローバル階層の名前が「グローバル（設定プロファイル: work）」、見出しの切り替え欄が work。欄で default に戻すと背景と幅が元に戻った。「開いているリポジトリに設定プロファイルを結び付ける」は開いているタスクのリポジトリ（web-app）で adapter を呼び、「設定プロファイルを TOML でコピー: work」でクリップボードに work の TOML が入った。
  - 確かめていないこと: アプリで切り替えたときに別のウィンドウも読み直すこと（画面がロック中）。

- **P2-9**: ツールバー（`layout.menus.toolbar`）。窓の右上の開閉アイコンの左に、メニューと同じ行の形でボタンを並べる（既定は無し。アイコンがあればアイコン、なければ名前。`expand` の行は押すと横のメニュー。コマンドの when が成り立たないボタンは押せない形）。サイドバー・右パネルの開閉アイコンは設定にしていない（開いているかで形が変わるため）。
  - ブラウザで確かめた: `defaults.json` の応答に「コマンド（palette.commands、アイコン more）／区切り／ターミナル（terminal.new、expand = profile）／許可（approval.allow）」を足すと、右上に「コマンド・ターミナル・許可（押せない）・サイドバー・右パネル」の順に並んだ。「コマンド」でパレットが開き、「ターミナル」で bash・tmux・zsh のメニューが出た。

- **P2-10**: 別ウィンドウの最後の大きさを覚える（K48）。
  - テスト: Rust（保存が無ければ 1100×760、保存した大きさを読む、小さすぎる値は使わない）。
  - 確かめていないこと: アプリで別ウィンドウの大きさを変えて閉じ、次に開いたときの大きさ（画面がロック中）。

- **P2 の締め（アプリでの確認）**: `ASTERISM_HOME=target/p2app` に、配色テーマ `dusk`・壊れたテーマ `broken`（`colours = 1`）・設定プロファイル `work`（テーマ・`file_icons = "monochrome"`・ユーザーコマンド・ツールバー・codex の上書き）を置き、`asterism config profile use work` で選んでから `pnpm tauri dev` で起動した（画面はロック中なので、CLI とログで見た）。
  - `asterism config validate` は「問題はありません」。dev のログの JS の誤り（`Unhandled`／`TypeError`）と `panicked` は 0。
  - 壊れたテーマの警告（`テーマを読めません`。画面がテーマの一覧を読むたびに 1 行出る）が起動後に 3 行。`asterism config profile use default` の後 4 行、`use work` の後 5 行になった。CLI で設定プロファイルを切り替えると、監視が `profiles.toml` の変更を拾い、画面が設定とテーマを読み直したことになる。
  - 配置のキー `web-app/fix-login` が core に保存された（画面の Workspace が動いた）。
  - 確かめていないこと: 画面の見た目（テーマの色、ツールバーのボタン）は、アプリではなくブラウザでだけ確かめた。

### P3: git とワークツリー（本物）

P2 の後、advisor の判断で P3 に進んだ。git の操作は、テストは `tempfile` の一時フォルダ、アプリでの確認はスクラッチパッド（Asterism の作業ツリーの外）の一時リポジトリだけで行う。

- **P3-1**（56db452）: 責務の crate `asterism-worktree`（`worktree.create`・`status`・`remove`・`deleteBranch` と git の port）と adapter `asterism-adapter-git`（`git` コマンドを呼ぶ）を作り、core に組み込んだ。依存の表と AGENTS.md も足した。`core_run` は `async` にして、メインスレッドで git を待たないようにした（事実: Tauri 2 の同期のコマンドはメインスレッドで動く）。
  - テスト: Rust（引数の検査、このブランチにしかないコミットがあれば force でも消さない。一時リポジトリで: remote が無いと HEAD から作る、コミットが無いと空のブランチ、変更があると force なしでは消せない、マージしていないブランチは -d で消せない、git でないフォルダ（外側に別のリポジトリがある）は拒否して外側を触らない、準備のコピー・リンク・コマンドと失敗で止まる、リポジトリの外を指す glob は拒否）。偽の core にも `worktree.*` を足した。
  - **事実: 56db452 は、画面の初期化が止まる状態でコミットした。** 画面のコマンドにもともと `worktree.remove`（情報の区画の「ワークツリーを削除…」）があり、core の `worktree.remove` の中継と ID がぶつかって、中継を登録するところで例外になる。アプリで起動したときの dev のログに `[Unhandled error] Error: コマンド worktree.remove はもう登録されている` が出て分かった。チェック一式（型・テスト・依存）では見つからなかった。次のコミットで、画面のコマンドを `worktree.confirmRemove`・`branch.confirmDelete` に改名し、画面のコマンドの ID が core のコマンドの ID と重ならないことを確かめるテスト（`ui/src/app/command-ids.test.ts`）を足した（直す前の状態で落ちることも確かめた）。
  - アプリ（dev、`ASTERISM_HOME=target/p3app`）と CLI で確かめた（リポジトリはスクラッチパッドに作った、コミット 1 つ・remote なし・追跡していない `.env.local` あり）: `asterism run worktree.create`（準備: `.env*` のコピーと `echo ok > setup.txt`）が `base: head`（remote が無いので HEAD から）、`copied: [".env.local"]`、コマンド成功を返し、`git worktree list` に `[asterism/fix]` が出て、ワークツリーに `.env.local` と `setup.txt` があった。同じものをもう一度は「…はもうあります」で終了コード 1。git でないフォルダは「git のリポジトリ（の一番上）ではありません」。ワークツリーで 1 コミットし、追跡していないファイルを足すと `worktree.status` が `uncommitted: 3`（足したファイル・コピーした `.env.local`・`setup.txt`）、`unpushed: 1`。`worktree.remove` は force なしで git の「contains modified or untracked files」で失敗し、force で消えた。`worktree.deleteBranch`（force）は「asterism/fix にしかないコミットが 1 件あるので消しません」で止まり、`blockIfUnpushed: false` で消えた。最後に一時リポジトリのブランチは main だけ。dev のログの JS の誤りと panicked は 0（直した後）。Asterism 自身のリポジトリのブランチは main だけ、ワークツリーは 1 つのまま。
  - 事実: 準備でコピーした `.env.local` などは追跡していないファイルなので、「コミットしていない変更」に数えられる（ワークツリーを消す確認に出る）。

- **P3-2**: 画面のワークツリーをアプリでは core（本物の git）に替えた（ブラウザは今までどおり偽物）。タスク作成でワークツリーを作り、情報の区画と「対応済みにする」の片付けが本物の状態を見て消す（K49）。
  - テスト: Rust（`~/.asterism` を ASTERISM_HOME に読み替える）、node（ワークツリーを持つタスクの判定とパス）。
  - ブラウザで確かめた: Diff の固定データのある fix-login を「対応済みにする」と、選択肢が「片付けない／ワークツリーだけ削除」になり（このブランチにしかないコミットがあるので「ブランチも消す」は出ない）、「ローカルブランチは、このブランチにしかないコミットが 1 件あるので消せません…」の文が出た。「ワークツリーだけ」で対応済みになった。「web-app にタスクを追加」からタスク（P3 の確認タスク）を作れた。
  - 確かめていないこと: アプリの画面からのタスク作成でワークツリーができること、片付けのポップアップから本物が消えること（画面がロック中）。core のコマンドの道は、CLI からアプリで確かめた（P3-1）。

- **P3-3**: 対応済みにしたときのワークツリーの片付けを core の受け手にした（K50）。CLI の `task.markDone cleanup=…` でも本物が片付く。
  - テスト: Rust（片付けの選択と、もう消えているものを触らないこと、このブランチにしかないコミットのあるブランチを残すこと、記録の保存と起動し直し、本物の git で core を通して消えること・変更のあるワークツリーは残って理由が戻ること）、表の版 6 への移行（版 1・2 の DB から）。
  - アプリ（dev、`ASTERISM_HOME=target/p3done`）と CLI で確かめた（リポジトリはスクラッチパッド）: `task.add` → `worktree.create` → `worktree.attach` を 2 つ（clean と、追跡していないファイルを置いた dirty）。アプリを起動し直した後、`worktree.get task=p3/clean` が結び付けた場所を返した。`task.markDone task=p3/clean cleanup=worktreeAndBranch` で clean のワークツリーとブランチが消えた。`task.markDone task=p3/dirty cleanup=worktree` は `receiverErrors: ["p3/dirty のワークツリーを片付けられません: fatal: '…/wts/dirty' contains modified or untracked files, use --force to delete it"]` を返し（終了コード 0）、アプリの stderr にも同じ文が出て、dirty のワークツリーは残った。2 つとも対応済みになった。JS の誤り・panicked は 0。Asterism 自身のリポジトリは main だけ。

- **P3-4**: 情報の区画（ブランチ・ワークツリー・場所）を、アプリでは本物から作るようにした。ワークツリーを持つタスクは場所を絶対パスにし、消えているものに「（削除済み）」を付ける（core の `worktree.status`）。ワークツリーを作らずに動くタスク（デモの固定データ・git なしのプロジェクト）は、リポジトリのフォルダを出す（前の偽物は、デモのタスクにもそれらしいワークツリーの場所を出していた）。
  - 確かめたこと: アプリ（dev）を起動して JS の誤りが 0。区画の見た目は確かめていない（画面がロック中）。

- **P3-5**（advisor の指摘の直し）: アプリのワークツリーと情報の区画の adapter を、型検査しか通っていなかった Tauri 直書きから、`CorePort` とパスを読み替える関数を受け取る形（`adapters/core/`）に移し、偽の core を相手にテストを書いた。状態を読めないとき（フォルダが消えた・場所が相対パス）は失敗させず「無い」を返す（前のままだと「対応済みにする」が止まる）。`core_run` を同期に戻し、`worktree.*` だけ別スレッドの窓口へ（K53）。タスク作成のポップアップに「作っている途中」の状態を足した（二度押しで 2 つ作らない）。もうあるフォルダの判定を責務の crate から adapter へ移した。コミットの無いリポジトリで `--orphan` が失敗したときに「git 2.42 以降が要ります」を添える。情報の区画で、git のプロジェクトのデモのタスクに「なし（git なし）」と出ていたのを「リポジトリ本体で動く」に直した。
  - テスト: node（作る → 結び付ける → 状態 → ワークツリーを消す → ブランチを消す が core に正しい引数で届く、core のエラーの文、「（削除済み）」、読めないときは「無い」）、Rust（もうあるフォルダ）。
  - ブラウザで確かめた（`FakeWorktreeAdapter.ts` を Playwright で差し替え）: 作れないときはポップアップが残り「タスクを作れませんでした: テスト: このブランチはもうあります」が出てタスクは増えない。作成に 1.5 秒かかるとき、押した直後にボタンが押せなくなり、もう一度押しても ⌘↩ を押しても `create` は 1 回・タスクは 1 つだけ。`create` には作る先のリポジトリの設定の `base: "origin/HEAD"` と `setup` が渡り、タスクを足した後に `attach`（`web-app/task`）が 1 回呼ばれた。

### P4: ターミナル（PTY）

- **P4-1**（973faf2）: `asterism-terminal` と `asterism-adapter-pty`（K54）、core の `terminal.open`・`write`・`read`・`resize`・`close`・`list`、タスクの片付けでシェルを止める受け手、ADE の出力の受け口（`terminal_attach`・`terminal_detach`）と前面のコマンドを見るスレッド、終了で全部止める。
  - テスト: Rust（偽の PTY で: 開き直しでは流さない・外しても止めない・外していたあいだの出力も末尾に残る・末尾の上限・文字の途中で割れた日本語・前面のコマンドが変わったときだけ知らせる・閉じると SIGHUP。本物の `/bin/sh` を一時フォルダで（`HOME` を一時フォルダに、`ENV` を空に）: 流したコマンドの出力・日本語・作業フォルダ・前面が `sleep` で busy・閉じた後にシェルがいない・無いフォルダはエラー）。偽の core にも `terminal.*`。
  - アプリ（dev、`ASTERISM_HOME=target/p4app`）と CLI で確かめた（作業フォルダはスクラッチパッド、シェルは `/bin/zsh -f`）: `terminal.open`（`run` に `echo started-$((40+2))`）→ `created: true`、`terminal.read` に `started-42`、`TERM=xterm-256color` と日本語の行。`sleep 30` を書くと `terminal.list` が `foreground: "sleep"`・`busy: true`。同じタスクとパネルで開き直すと `created: false` が返った（流さないことの根拠はこれと Rust のテスト。ログに書いていた「`started` は 1 回しか流れていない」は、`grep -c` が JSON の 1 行を数えていただけで、根拠にならない数え方だったので取り下げる）。`terminal.close` でシェルも `sleep` もいなくなった。もう 1 つ開いて `sleep 31` を流したままアプリを止めると、`sleep 31` もいなくなった（推測: アプリを SIGTERM で止めたので、終了の処理ではなく、PTY が閉じたことでシェルのグループに SIGHUP が届いた）。JS の誤り・panicked は 0。
- **P4-2**: 画面のターミナルを core のシェルにつないだ（ブラウザは偽シェルのまま、同じ決まり）。`TerminalPort` を「開く（動いていれば付け直す）・書く・大きさ・外す・止める」にし、`adapters/core/CoreTerminalAdapter`（作業フォルダはワークツリーがあればそこ、なければリポジトリのフォルダ）。K55・K56。
  - テスト: node（偽の core を相手に: 開き直しでは流さない、末尾と出力をバイトのまま渡す、割れた日本語がつながる、前面のコマンドで busy、外してもシェルは残る、閉じると止まる、作業フォルダ）。
  - ブラウザで確かめた: 「ターミナルで起動」でタスクを作ると、コマンドが 1 回流れた。ほかのタスクに切り替えて戻っても流れ直さなかった。デモのタスクでユーザーコマンド（`make deploy`）を流してから画面を読み込み直すと、「make」のタブは復元され、コマンドは流れ直さなかった。
  - アプリ（dev）で確かめた: 起動後、CLI の `terminal.list` に、画面が開いたシェル（`web-app/fix-login` の `terminal` パネル）が出た（画面 → core → PTY がつながった）。アプリを止めるとそのシェルはいなくなった。JS の誤りは 0。この確認では、既定のプロファイル（`zsh -l`。利用者の rc を読む）が起動した（何も打っていない）。以後は確認用のホームの既定のプロファイルを `/bin/zsh -f` にした。
  - 確かめていないこと: アプリの画面での入力・表示・日本語の IME（画面がロック中。IME は実物でしか確かめられない）、タブの × で閉じたときにシェルが止まること。

- **P4-3**（advisor の指摘の直し）:
  - 付け直したときに busy を失っていた（前面のコマンドは変わったときしか知らせないので、付け直すと「何も動いていない」から始まっていた）。付けたときに今の前面のコマンドを返し、画面の写しの初期値にした。node のテスト「動いている途中のまま開き直すと最初から busy」を足した。
  - タブの × は確認なしで閉じていた（K15）。本物のシェルを止めるようになったので、× も `tab.close` の確認を通す（動いている途中のものだけ聞く）。K15 を改めた。
  - タブ名を前面のコマンドに追従させた（設定 `terminal.tab_title` の `{command}` に前面のコマンド名。何も動いていないときは、最初に付けたときの名前（パネルの引数 `baseTitle` に残す）に戻す）。
  - 付け直した直後に、タブの大きさをシェルに送る（ウィンドウの大きさを変えてから戻ると、vim などの表示が崩れるため）。
  - 出力の道: 本物の PTY で数えると、`seq 1 200000`（約 1.5 MB）が読み取り 11 万 2681 回（平均 13 バイト、最大 1024 バイト）に分かれて届いていた（adapter のコメント「64 KiB にまとまる」は誤りだった）。読み取りのスレッドの後ろに「最初の 1 バイトから 8 ms ためてから渡す（256 KiB たまったらすぐ）」段を入れ、同じ出力が 31 回（平均 48 KB）になった（テストで数を出している）。画面へは生のバイト（Tauri の Channel の `InvokeResponseBody::Raw`、JavaScript では ArrayBuffer）で送り、付け直したときの末尾も同じ Channel で最初に送る（前は数値の配列の JSON で、256 KiB の末尾が 1 MB 近い JSON になっていた）。
  - アプリ（dev）で測った: 画面が開いたターミナルに CLI から `seq 1 300000` を流しているあいだに `task.add` してから、画面がそのタスクのセッションを作るまでが 0.32 秒（流していないときは 0.38 秒）。JS の誤り・panicked は 0。2 回目の測定は、前の確認のセッションが DB に残っていて数字が使えなかった（`seq` が最後まで流れたことはそこで確かめた）。
  - 送れなくなった受け口（閉じたウィンドウ・読み込み直した画面）は、送るのに失敗したら外す。画面から片付けるときは、ワークツリーを消す前にそのタスクのシェルを止める（`terminal.closeTask`）。`terminal.close` はタスクとパネルでも指定できる（開き終わる前に閉じられても止まる）。前面のコマンドの名前は、前面のグループが変わったときだけ `ps` で読む。
  - ワークツリーを持つタスクでワークツリーが消えていたら、ターミナルは開かずにエラーを出す（前はリポジトリ本体で開いていた。隔離が破れるため）。
  - テスト: Rust（付け直したときの前面のコマンド、失敗した受け口を外す、タスクとパネルで閉じる、タスクのシェルを全部止める、まとめて届くこと）、node（busy のまま開き直す、タブ名、作業フォルダのエラー、キーで閉じる、タスクのシェルを止める）。

- **P4-4**: 付け直したときに、末尾より新しい出力が先に画面に着きうる順の入れ替わりを直した（末尾は `attach` の中で、受け口の一覧のロックを持ったまま、その受け口に最初に渡す。ADE が後から送るのをやめた）。シェルが終わった後に読んだ出力は捨てる（誰も引き取らないのでためない）。
  - テスト: Rust（出力を流し続けながら付けても、最初に届くのは末尾で、末尾と付けた後の出力が重なりも抜けもなく届く）。
  - ブラウザで確かめた（偽シェルを Playwright で差し替えて `close` の呼び出しを記録）: ターミナルのタブを別のグループへドラッグして移しても（`[Diff, Terminal]` → `[Chat, Terminal]`）`close` は呼ばれず、× で閉じたときだけ呼ばれた（`web-app/fix-login terminal`）。
  - クリーンな clone で CI の手順（a716c46）: 全部通った（`CI_ALL_OK`。portable-pty と crate が 2 つ増えた後）。

### P5: エージェント（ACP）と承認（途中）

**実物の Claude Code・Codex では一度も動かしていない**（`npx -y` での取得、利用者のアカウントと課金、リポジトリの中身の外部送信が伴うため）。確かめは全部、stdio で ACP v1 を話す偽のエージェント（`crates/asterism-adapter-acp/src/bin/fake-acp-agent.rs`）で行った。P5 の「できたら次へ」（Claude Code と Codex の 2 つで、会話・承認・再起動後の再開）は満たしていない。

- **P5-1**（74e98a9）: バックエンドだけの一切れ（K57〜K59）。asterism-session に port（`agent`）と会話の持ち主（`conversations`）とコマンド（`agent.start`・`send`・`cancel`・`stop`・`pending`・`answer`・`status`）、ACP の adapter（`asterism-adapter-acp`）、asterism-approval に取り出し（`extract`）、ADE が承認ルールの判定を差し込み、終了で全部止める。**画面はまだ偽のエージェント（`FakeAgentAdapter`）のまま**で、アプリを起動しただけでは本物のエージェントは動かない。
  - テスト: Rust（偽の port で: 1 ターンの記録、判定の許可・拒否・人に聞く、判定が無ければ全部聞く、止めると待っていた要求を取り消す、起動し直すと記録の ID で session/load、戻すときに流し直した過去の会話は記録しない。本物の adapter と偽のエージェントで: 発言、権限を人に聞いて答えるまでターンが終わらない、止めて同じ記録で始め直すと同じセッションに戻る。取り出しの期待値の表）。
  - アプリ（dev、`ASTERISM_HOME=target/p5app`。設定は見本のまま: 承認モード `supervised`、グローバルの locked な `rm -rf*` の拒否）と CLI で確かめた: `agent.start` で偽のエージェントを起こし、`hello` → 記録に `acp`・`user`・`agent`（「受け取りました: hello」）・`turn`。`permission`（`rm -rf build`）→ 承認ルールで自動で拒否（`resolve` の `by: auto`・`allow: false`、偽のエージェントに「権限の答え: reject」が届いた）。`permission:npm test` → ルールに当たらず `supervised` なので人に聞く（`agent.pending` に出た）→ `agent.answer` で許可（`by: user`、「権限の答え: allow」）。アプリを止めて起動し直し、同じ `agent.start` → `agent.status` の `agentSession` が前と同じ `fake-session-1`（session/load で戻した）で、`after restart` に答えた。止めた後に偽のエージェントのプロセスはいない。JS の誤り・panicked は 0。
  - 事実: 確かめに使った会話のキー（`web-app/fix-login`）は、画面の偽のエージェントの記録と同じキーだったので、記録に画面の行（`emit`）とバックエンドの行（`agent` など）が混ざった。画面をバックエンドの会話につなぐ次の段で、書き手を 1 つにする（K36 を改める）。
  - 確かめていないこと: 画面からの会話（まだつないでいない）、cancel（偽のエージェントの `slow` で試せる形にしたが CLI ではまだ）、§7 の測定。

- **P5-1 の続き**: `agent.start` にエージェントの環境変数（設定 `agents.profiles.<名前>.env`）を渡せるようにした。`keychain:` で始まる値は読まずに飛ばし、飛ばした名前を `skippedEnv` で返す（K60: キーチェーンはまだ読まない。DESIGN §4 の「実装はバックエンド着手時」の残り）。テスト: Rust。
- **DESIGN §7 の測定**（release の .app、9105fbb の中身。`open` は使わず中の本体を直接起動。`ASTERISM_HOME=target/p5app`。測り方は `p5-measure.sh` と同じ考え）:
  - 起動から CLI の `status` が返るまで（バックエンドが受け付けるまで）: **0.83 秒**。
  - 起動から、画面が作業画面を描いた目安（画面が開いたシェルが `terminal.list` に出る）まで: **1.39 秒**。目標の「起動から操作できるまで 1 秒以内」は、この目安では満たしていない（推測: 画面の初期化（設定・タスク・プロジェクト・配置の読み込みと、チャットの開始）が直列に並んでいる）。
  - 20 秒アイドルの後の RSS: **本体（asterism-ade）118 MB + 起動後にできた WebKit のプロセス 3 個 142 MB = 261 MB**。目標の 150 MB 以下を超えている。WebKit のプロセスは、起動の前後で増えたものを数えた（ほかのアプリの WebKit と取り違えている可能性はある）。
  - 偽のエージェント 5 つ（バックエンドの会話。画面は使わない）に同時に送ってから、5 つのターンが全部終わるまで: 0.05 秒。偽のエージェントはすぐ答えるので、DESIGN §8 の「5 タスクを並列で流しても描画が滑らか」は測れていない（画面がロック中、かつ画面はまだバックエンドの会話につないでいない）。
  - 止めた後に偽のエージェントのプロセスはいない。

- **P5-1 の直し**（advisor の指摘。画面をつなぐ前に）:
  - 発言の行（`user`）を、エージェントに送る前に書く（前は送った後で、速い返事だと `agent`・`turn` が先に記録された）。送れなかったら `error` の行を書く。起動に失敗したときも `error` の行。
  - ターンの途中の送信は断る（「ターンの途中です」）。
  - 回収したプロセスにシグナルを送らない（ACP の adapter と PTY の両方。前は回収の後でも `killpg(pid)` を呼んでいて、終わった会話を始め直したときなどに、使い回された pid のグループ（利用者の別のジョブ）に SIGTERM を送りえた）。ACP の `stop` は 1 度だけ。
  - エージェントの思考（`thought` の行）とツール呼び出し（`tool` の行。始まりと更新）も拾って記録する。`session/load` で戻している途中に流し直されるものは、種類を問わず捨てる。偽のエージェントも思考とツール呼び出しを流す。
  - エージェントの stderr の末尾（4 KiB）を持ち、失敗したときの理由に添える（前は捨てていた）。
  - テスト: Rust（発言の行が先、ターンの途中は断る、思考とツールの記録の順。本物の adapter と偽のエージェントで、思考とツール呼び出しの始まり・更新が記録される）。

- **P5-2a**: 会話の受け口（バックエンド）。ウィンドウごとに 1 本で全セッション分を流す（記録に足した行を seq つきで、まだ行になっていない発言・思考の塊、ターンの状態）。付けたときは、途中のたまりと各会話の状態を最初に渡す（たまりに足すのと配るのを、受け口の一覧のロックの中で行うので、順が入れ替わらない）。送れなくなった受け口は外す。ADE に `agent_attach`・`agent_detach`（Tauri の Channel、JSON）。`agent.status` に付いている受け口の数。画面はまだつないでいない。
  - テスト: Rust（たまりが最初、行は seq つき、状態の変化、外した後は届かない、受け口の数）。

- **P5-2b・P5-2c**（5ff8423・be2aae6・f9ea60b・15dbc71・50b7b2b）: 画面をバックエンドの会話につないだ（K61）。
  - アプリでは、タスク作成のポップアップで「チャット」で作ったタスク（付帯情報に `launch` があり `mode` が `chat`）を、バックエンドの会話（core の `agent.*` → ACP）で動かす。記録の書き手と承認の判定はバックエンドだけで、画面は受け口から届いた行と塊を写すだけ。送信は `agent.send`、承認カードの許可・拒否は `agent.answer`。
  - 開くとき: 受け口を付けてから記録を読み、読み終わってから、読む間に届いたものを当てる（seq で重ねない）。記録が空のときだけ最初の指示を送り、そのときにエージェントを起こす。記録があれば送り直さず、起こさない（次に送ったときに起こし、session/load で戻す）。答えの付いていない古い承認待ち（エージェントが止まっている）は、取り消しとして見せる。
  - 起動するエージェントは設定 `agents.profiles.<タスクのエージェント>` の `command`・`args`・`env`。作業フォルダはターミナルと同じ規則（ワークツリーを持つタスクはそのワークツリー。無ければ起こさずエラーを出す）。
  - `launch` の無いタスク（デモの 5 件）・プロジェクトそのもののチャット・サイドチャット・ブラウザ版は、今までどおり偽のエージェント（`FakeAgentAdapter` と画面の記録）。
  - テスト: node（記録が空なら送って塊を出し、同じ内容の行は重ねない、記録があれば送らない・起こさない、古い承認待ちは取り消し、読む間に届いた行の扱い、設定が無い・送れないときはエラー、core の `agent.start` に渡す引数、作業フォルダが決まらなければ起こさない、プロファイルから起動するエージェントを決める）。Rust（起動し直しても同じ会話の中で要求の番号が重ならない）。
  - アプリ（dev、`ASTERISM_HOME=target/p52app`。設定で `agents.profiles.claude` の `command` を `target/debug/fake-acp-agent`、`args = []` にした）で確かめたこと（`p52-dev.sh` と cua-driver）:
    - CLI で `launch`（`mode: chat`、`prompt: hello`、ワークツリーなし）つきのタスクを足す → 画面が最初の指示を送り、偽のエージェントが起きた（`agent.status` に出て、受け口の数 1）。記録は `user`・`acp`・`thought`・`agent`（「受け取りました: hello」）・`turn`。デモの 5 件は `agent.status` に出ない（バックエンドの会話にならない）。
    - アプリを止めて起動し直す → `agent.status` は空（起こさない）、記録の行の数は前後で同じ 13 行（最初の指示を送り直さない）。止めた後に偽のエージェントのプロセスはいない。
    - **画面のロックが解けていたので、cua-driver で実物のアプリを操作した**（6 時 40 分ごろ。今夜はじめて）。サイドバーの「P5 確認」を押す → 記録から戻したタイムライン（発言・思考・返事・ツール呼び出し・自動の許可・ターン終了）が出た。入力欄に `permission:make deploy` を打って Enter → 承認待ちのカードが出て、サイドバーのカードも「承認待ち」になった → 「拒否」を押す → 「権限の答え: reject」、ツール呼び出しが ✗。アプリを起動し直してから `permission:make release` を送る → カードの「許可」 → 「権限の答え: allow」。記録の `resolve` は `by: user`、要求の番号は 2 → 3（重ならない）。
    - 事実: 1 回目の画面の確認で、2 つの不具合を見つけて直した（50b7b2b）。(1) 人に聞く要求の番号はプロセスの中の連番で、起動し直すと戻るので、前の起動の要求と同じ番号になり、画面のタイムラインで鍵が重なって描画が止まった（dev のログに Svelte の `each_key_duplicate`）。同じ会話の記録にある最後の番号より大きくするようにした。(2) 偽のエージェントのツール呼び出しの id がいつも `call-1` で、前のターンのツールの印が書き換わった（ACP では id はセッションの中で一意。偽のエージェントの誤り）。
    - 実物のエージェントのプロセス（`npx`・`claude-agent-acp`・`codex-acp`）は、確認の前後とも 0。JS の誤り・panicked は、直した後は 0。
  - 確かめていないこと: 実物の Claude Code・Codex（P5 の「できたら次へ」は未達のまま）。画面からの cancel。2 つのウィンドウで同じバックエンドの会話を開いたとき（受け口は全ウィンドウに配る作りだが、見ていない）。

- **P5-2 の直し（advisor の指摘）**（a1d3194）:
  - 答えを待っている権限（`agent.pending`）は、開いた会話のものだけを見る。要求の番号は 50b7b2b から「会話の中で」重ならないだけなので、別の会話の生きた要求と同じ番号の古い要求を、生きたものと取り違えて、許可を別の会話に送りえた。テスト: node。
  - ワークツリーを片付けて対応済みにすると、そのタスクのエージェントとの会話も止める（イベントの対応表の `TaskMarkedDone` に `AgentStop` を、シェルを止めるのと並べて足した。片付けなしの対応済みでは止めない）。アプリ（dev）と CLI で確かめた: 偽のエージェントを起こしたタスクを、片付けなしで対応済み → `agent.status` に残る。片付けありで対応済み → `agent.status` が空、偽のエージェントのプロセスも 0。
  - 事実: タスク作成のポップアップは、ワークツリーを作ってから `task.add` する（`NewTaskDialog.svelte`）。作業フォルダの確認はワークツリーの場所を直接見るので、「一覧にタスクが出た時点でワークツリーがまだ無く、最初の指示が失敗する」順にはならない。
  - 記録だけ（直していない）: ポップアップの「全許可」・モデル・エフォートは、`agent.start` に渡していない（「全許可」はタスクの階層の承認モードに書くので判定には効く。モデルとエフォートはエージェントに伝わらない）。

- **画面の確認（cua-driver、実物のアプリ（dev）、`target/p52app`）の続き**:
  - タスク作成のポップアップ（web-app の ＋）で名前と最初の指示（`permission:make check`）を入れ、「チャットで起動」のボタンを押した（Enter はターミナルで本物の `claude` が動くので押していない）→ `~/.asterism/worktrees/web-app/wt-chat`（確認用のホームの下）にワークツリーができ、偽のエージェントがそのフォルダで起きた（プロセスの作業フォルダを `lsof` で確かめた）。承認待ちのカードが出て、⌘⏎ で許可 → 「権限の答え: allow」。カードのチェック → 「ワークツリーを削除」を選んで「片付けて対応済みにする」→ ワークツリーが消え（`git worktree list` に残らない）、エージェントとシェルが止まり、「対応済み（1）」に入った。
  - ⌘⇧P: パレットが開き、`theme` で絞り込めた（行は「配色テーマを選ぶ: 組み込みの配色」）。⌘P: `bump` で「依存パッケージを最新にして」に切り替わった（直した後）。⌘K ⌘S: 設定のキーバインドが開いた。
  - エクスプローラーのファイル（`index.ts`）を押す → Diff タブが前に出て「ベースとの差分がありません」。
  - カードの右クリック → 「新しいウィンドウで開く」→ そのタスクだけの別ウィンドウ（1100×760）が開き、同じシェルに付け直して前の出力が出た。
  - ターミナル: `sleep 100` を流すとタブ名が `sleep` になり（直した後）、タブの × で「「sleep」を閉じますか？ このターミナルでは何かが動いている途中です」の確認が出た（キャンセルした）。
  - 見つけて直したもの（f563c12・4fc49a4・c079456）: (1) ターミナルのタブの見た目の名前が前面のコマンドに追従していなかった（読み上げの名前と確認のダイアログは追従していた。自前のタブの描画が、開いたときの名前しか見ていなかった）。(2) ⌘P がタスク名（日本語）とリポジトリ名でしか絞り込めなかった（ID（`リポジトリ/slug`）でも絞り込めるようにした）。(3) 別ウィンドウで開くと、ターミナルのタブ名が前に動いていたコマンドの名前（保存された配置の名前）のまま戻らなかった（付け直したとき、何も動いていなくても知らせるようにした）。(4) パレットで `settings.open` と打つと `settings.openFile`（設定ファイルを外のアプリで開く）が先頭に出て、Enter でそれが動いた（名前か ID がそのまま同じものを先頭にした。直した後、`settings.open` → Enter で設定が開くことを確かめた）。
  - 取り下げ: 「macOS の入力予測が最初の Enter を取っていた」は確かめられていない。推測: 英字を打つと入力欄に予測の候補（「Theme」「Bump」）が出ていたので疑った。ただ、⌘⇧P の 2 回は「組み込みの配色」（今の配色と同じなので見た目は変わらない）を実行していただけで、⌘P の失敗は `bump` がタスク名にもリポジトリ名にも当たらなかったことで説明がつく。入力欄の予測は切ったまま（害は無いので戻していない）。
  - 事実: タスク作成の直後、情報の区画のブランチが「asterism/wt-chat（削除済み）」と出る（ワークツリーはある）。推測: デモの web-app はコミットが無いので、ワークツリーのブランチは最初のコミットまで実体が無い（`--orphan`）。
  - 事実: 別ウィンドウで開いたタスクは、元のウィンドウのサイドバーでは「別ウィンドウで開いています」になり、元のウィンドウには出ない。そのため、同じ会話を 2 つのウィンドウで同時に見ることは画面の作りの上で起きない（「2 つのウィンドウで同じ会話」は確かめる対象が無い）。別ウィンドウ側で送る → バックエンドの記録に入り、偽のエージェントが答えた。
  - 情報の区画の「ワークツリーを削除」（対応済みにしない片付け）でも、エージェントが止まることを確かめた（c079456 の後。`agent.status` が空、偽のエージェントのプロセスも 0）。前は `TaskMarkedDone` が出ないので止まらなかった。
  - 事実（確認の誤り）: 別ウィンドウを開いた後、元のウィンドウは別のタスク（デモの「ログイン後の…」）に切り替わっていて、そこに打った `permission:make two` は偽のエージェント（画面の中のモック）に届いていた。2 つのウィンドウの確認としては使えない。
  - 事実: release の確認（`target/ah` で起動）で本物のエージェントは起きていない。`target/ah` の記録にバックエンドの会話の行（`acp`・`agent`・`turn` など）は無く、付帯情報に `mode: chat` を持つ唯一のタスク（`meta-survives`）は launch の項目が欠けているので、画面は launch の無いタスクとして扱う。以後のために、確認用のホーム（`target/` の下の 10 個）の `agents.profiles`（claude・codex・gemini）を全部、偽のエージェントに向けた（scratchpad の `fake-agents-all.sh`、CLI の `config set`）。
  - 締め（P5-2 の後）: クリーンな clone で CI の手順（4fc49a4。その後はログだけ）が全部通った（`CI_ALL_OK`）。release の .app を 93c05b8 で作り直し、中の本体を直接起動して中の CLI で `status`・`task.list`・`project.list` → 止めて起動し直しても同じ（`RELEASE_SAME_AFTER_RESTART`）。中の `asterism` は `target/aarch64-apple-darwin/release/asterism` と同じハッシュ。
  - 確かめられなかったこと: 日本語の入力（IME の変換・確定。cua-driver の文字の送り方では変換を通らない）、カードのドラッグでの並べ替え、設定画面の各欄、⌘K の後の日本語。設定画面は Esc で閉じなかった（推測: 裏から送ったキーが届いていない。閉じるボタンでは閉じた）。ターミナルに文字をまとめて送ると最初の 1 文字しか入らなかった（推測: cua-driver の送り方と xterm.js の組み合わせ。1 文字ずつ間を空けると入った）。

### P6: Diff・ソース管理・Issue（途中）

- **P6-1**（158d984）: 責務の crate `asterism-scm`（K62）。`scm.changes`（ベースからの変更があるファイル。まだ追加していないものを含む）・`scm.diff`（1 ファイル）・`scm.status`（ブランチ・ベースとの前後・ステージ済みと未ステージ・ベースからのコミット）・`scm.commit`（既定は全部）・`scm.push`（今のブランチを `-u` で。force しない）。git の出力（`-z` の名前の一覧・`status --porcelain=v1 -z`・unified diff）を読むのもこの crate。asterism-adapter-git が実装し、git は標準入力を閉じ `GIT_TERMINAL_PROMPT=0` で呼ぶ（push が認証の入力を待って固まらない）。core の `scm.*` は ADE で別スレッド（`core_run_slow`）。
  - テスト: Rust（偽の port で、比べる先の決め方・未追加のファイル・パスが作業ツリーの外に出ない・コミットのメッセージ・リモートの名前。一時フォルダの本物の git で、ブランチのコミット・名前の変更・削除・未追加・バイナリ・空白と日本語のファイル名・行末の空白・main が先に進んだときの分岐点・コミットの無いブランチ（空のツリー）・ステージ済み・ローカルの bare リポジトリへの push・作業ツリーの一番上でないフォルダを断る）。node（偽の core が全 ID を持つ）。
  - アプリ（dev）と CLI で確かめた（`p6-cli.sh`。リポジトリはスクラッチパッドの一時リポジトリ、push 先は同じスクラッチパッドの bare。それ以外のパスを指したらスクリプトが止まる）: 変更（`M a.txt`・`? 新しい ファイル.txt`）、差分、`../repo/a.txt` を断る、コミット、状態（`ahead 1`）、push（bare に届いた）、無いリモートへの push はすぐ失敗（0.05 秒）。Asterism のリポジトリのブランチとワークツリーは増えていない。
- **P6-1c**（83ebd88）: ワークツリーの分岐元を記録に覚える（K64。`worktree.attach` の `base`、DB の表の版 7、HEAD から作ったときは作ったときのコミット）。テスト: Rust（版 6 の DB を開いても動く）、node。
- **P6-2〜P6-3**（cf68cd1・c7dae38）: 画面の差分を「変更のあるファイルの一覧」と「1 ファイルの差分」に分け、ファイルが画面に入ったときに読む（DESIGN §7「表示しているファイルの分だけ計算する」）。読み直す、名前の変更・未追加・バイナリの表示。アプリでは、ワークツリーを持つタスクの Diff とソース管理が本物（core → git）。見本のタスクは偽のまま（K61 と同じ分け方）。
- **P6-4**（4547f1f）: ソース管理の区画から「全部コミット」（⌘Enter）と push、読み直す。見本のタスクは理由を出して断る。
- **P6-5**（dfbc4be）: 設定 `diff.context_lines`・`diff.ignore_whitespace` を git diff に渡す（前はどこでも使われていなかった）。`diff.external_tool`（例 `difft {left} {right}`）は、ファイルごとの「外部ツール」ボタンでタスクのターミナルに流す（`{left}` はベースの側 `<(git show 分岐点:ファイル)`、`{right}` は作業ツリーのファイル。パスはシェルの引用）。テスト: Rust（本物の git で行数と空白の無視）、node（コマンドの組み立て、引用の中の `'`）。
- **P6-6**（6d5101d）: PR と Issue（K63。責務の crate `asterism-forge`、`gh` を呼ぶ `asterism-adapter-gh`）。`forge.prCreate`・`forge.prStatus`・`forge.issues`。ソース管理の区画で PR を読む・作る（タイトルはタスク名、本文は最初の指示と `Closes #N`）、カードに PR（設定 `appearance.task_card_meta` に `pr` を足し、既定にも入れた）、タスク作成の Issue はアプリでは GitHub から読み、読めなければ理由を出す。
  - テスト: Rust（偽の port、偽の gh（`fake-gh`。決まった出力を返し、受けた引数を記録する）で、PR が無い → 作る → 読み直す、Issue のラベルと作者、gh が無いときの案内）。node。
  - アプリ（dev）と CLI で確かめた（`p6-forge.sh`）: 利用者の GitHub のアカウントを使わないよう `GH_CONFIG_DIR` を空のフォルダにして起動し、`forge.prStatus`・`forge.issues`・`forge.prCreate` がどれもすぐ「gh auth login してください」の理由で失敗すること、タイトルが空なら断ること。本物の GitHub には一度も問い合わせていない。
- **タスク作成のポップアップと同じ順で CLI から確かめた**（`p6-cli2.sh`。画面がまたロックされたため）: スクラッチパッドのコミットのあるリポジトリ（`shop`）をプロジェクトに足し、`worktree.create`（分岐元は作ったときの HEAD のコミット）→ `task.add` → `worktree.attach`（`base` 付き）→ `worktree.get` に分岐元が入る。ファイルを書き換えてブランチでコミット → `scm.changes` にブランチのコミット・まだコミットしていない変更・未追加のファイル（`割引 rate.ts`）が全部出る、`scm.diff`、`scm.status`（ahead 1）、`scm.commit`、`scm.push`（bare に 3 つのコミット）。
- **P6 の直し（advisor の指摘）**: gh は git の作業ツリーの一番上（`.git` がある）でなければ呼ばない（8745b84。gh は親フォルダへ遡るので、git でないプロジェクトや、Asterism の作業ツリーの中にある確認用のホームから、外側の別のリポジトリの PR・Issue を読み書きしないように）。PR を作る前に確認のダイアログ（タイトル・本文・下書きを見せて直せる。GitHub に公開されるため）、エージェントのターンが終わったら Diff とソース管理を読み直す（62249e8）。`worktree.setup` がコピー・リンクしたものをリポジトリの `info/exclude` に足す（075efba。事実: `.gitignore` の `node_modules/` は symlink に当たらず、一時リポジトリで `?? node_modules` と出て、「全部コミット」がリンクを拾っていた）。確かめるときのアプリの起動はどれも `GH_CONFIG_DIR` を空のフォルダにした（利用者の GitHub のアカウントを使わない）。
- **ブラウザ版（vite + Playwright、偽の adapter）で確かめた**（画面のロックのため）: 見本のタスク「ログイン後の…」の Diff が、ファイルが画面に入ってから読む作りで 8 行出る（見出しに「変更 +4 −1」）。エクスプローラーで `callback.ts` を開くと Diff のその位置に動く。ソース管理の区画で「全部コミット」「push」は「見本のタスクにはワークツリーが無いので、…できません」と理由を出す。「PR を作る…」で確認のダイアログが開き（タイトルはタスク名、本文は `Closes #142`）、作るを押すと理由を出して閉じない。読み直した後の console の誤りは 0。
- 記録だけ（直していない）: `launch` はあるがワークツリーの無いタスク（git でないプロジェクトで作ったもの）は、ソース管理が偽（`FakeScmAdapter`）に回り、それらしいブランチ名と `origin/main` を出す。カードの項目の既定（`appearance.task_card_meta`）に `pr` を足した（K63 と合わせて決めてほしい）。
- 確かめられなかったこと: 画面での Diff・ソース管理の区画の見た目と操作（画面のロック。7 時 50 分ごろからまた `screen_locked`）、本物の GitHub での PR の作成と Issue の読み取り（利用者のアカウントで書き込むため。P6 の「できたら次へ」の「コミット → PR」の PR の部分は、判断待ちで飛ばした）、外部の diff ツール（difft などは入れていない）。Finder から起動した .app では `gh` が PATH に無いことがある（K53 と同じ）。
- 締め（P6 の後）: クリーンな clone で CI の手順（2c35807）が全部通った（`CI_ALL_OK`）。release の .app を 2c35807 で作り直し、中の本体と CLI で起動・起動し直しを確かめた（`RELEASE_SAME_AFTER_RESTART`）。事実: 版 6 だった `target/ah` の DB は、起動で版 7 になった（`PRAGMA user_version` が 7）。

### P7: MCP の設定（途中）、Preview タブ（まだ）

- **P7-1**（e1fc5db）: MCP サーバーの設定 `mcp.servers.<名前>`（`command`・`args`・`env`・`agents`（渡すエージェント。空なら全部）・`enabled`）。設定画面では「エージェント」のまとまりに入る。画面がチャットを始めるとき、そのエージェントに渡すサーバー（Rust の `Mcp::for_agent` と画面の `mcpServersFor` が同じ規則）を `agent.start` の `mcpServers` で渡し、ACP の `session/new`・`session/load` の `mcpServers`（stdio）にする。`env` の `keychain:` の値は渡さず、飛ばした名前を `サーバー名.変数名` で返す（K60）。
  - テスト: Rust（設定の規則、本物の adapter と偽のエージェントで、セッションを作るときに 2 つのサーバーの名前が届く）、node（渡すサーバーの選び方、core の `agent.start` に渡す引数）。
  - アプリ（dev、`target/p52app`）と CLI で確かめた（`p7-mcp.sh`）: 設定に `web`（全部のエージェント）と `codexonly`（codex だけ）を書き、`claude` のチャットのタスクを最初の指示 `mcp` で足す → 偽のエージェントの返事が「受け取りました: mcp / MCP: web」（`codexonly` は渡っていない）。MCP サーバー自体は起動していない（偽のエージェントは名前を見るだけ）。
  - 確かめていないこと: 本物のエージェントが MCP サーバーを起動して使うこと（P7 の「できたら次へ」の前半。実物のエージェントの判断待ち）。
- **P7-1 の直し**（223c3b8。advisor の指摘）: 起動するエージェントの設定（`agents.profiles`・`mcp.servers`・エージェント別の上書き）を、開いているタスクの設定（設定の store は開いているタスクの文脈で読む）ではなく、起こすタスクの文脈で読むようにした。前は、別のリポジトリのタスクを開いたままチャットのタスクを足すと、開いている方のリポジトリの階層で起動していた。確かめた（`p7-repo.sh`）: shop の `.asterism.toml` に `shoponly` を書き、shop と web-app のチャットのタスクを足す → shop は「MCP: shoponly,web」、web-app は「MCP: web」。
- 記録だけ: MCP は stdio のサーバーだけ（HTTP・SSE は無い）。リポジトリの階層（`.asterism.toml`）にも `mcp.servers` を書けるので、clone したリポジトリが、エージェントに起動させるコマンドを書けることになる（`worktree.setup.commands` と同じ。PLAN §4 Q2 の決定「他人のリポジトリの設定も信頼する」のとおり）。
- **P7-2 Preview タブ**（19205cc。前に「飛ばした」と書いたが、advisor の指摘で試した）: Tauri の `unstable` を入れ、子 WebView をタブの場所に重ねる（`preview_show`・`preview_hide`・`preview_close`）。開けるのは localhost・127.0.0.1 の http・https だけで、Asterism 自身の開発サーバー（1420）は開かない（アプリと同じ出どころになり IPC を呼べてしまうため。Rust のテストあり）。タブが見えない（大きさ 0）・パレットや `dialog[open]` があるときは隠し、大きさの変化で置き直し、タブを閉じたら閉じる。URL は配置と一緒に保存する。ブラウザ版は「アプリでだけ使えます」と出す。パレットに「Preview タブを開く」（`panel.openPreview`）。設定の `PanelKind` に `preview` を足した。
  - 入力なしで確かめた（`p7-preview.sh`。画面のロック中）: 確認用のホームの DB の配置に Preview タブ（`http://127.0.0.1:3999/probe.html`）を書き込んでから起動 → スクラッチパッドの HTTP サーバーのアクセスログに `GET /probe.html`（子 WebView がページを読んだ）、`/report?tauri=present`（ページに `__TAURI_INTERNALS__` はある）、`/report?ipc=err:core_run not allowed. Plugin not found`（**プレビューのページから `core_run` は呼べない**）。JS の誤り・panicked は 0。
  - 締め（P7-2 の後）: クリーンな clone で CI の手順（1b6fd79。`unstable` 入り）が全部通った（`CI_ALL_OK`）。release の .app を作り直し、起動・起動し直しを確かめた（`RELEASE_SAME_AFTER_RESTART`、中の CLI のハッシュが一致）。
  - 締め（K53 の直しの後）: クリーンな clone で CI の手順（3644ac9）が全部通った（`CI_ALL_OK`）。release の .app を作り直し、起動・起動し直しを確かめ（`RELEASE_SAME_AFTER_RESTART`）、§7 を測り直した（「既知の限界」）。
  - Diff の `file.open` の移動（advisor の指摘「上のファイルが後から読み込まれて移動先がずれる」）: ブラウザ版で、見本の CSV エクスポート（2 ファイルにした）を高さ 330 の画面で開き、2 つ目のファイルを開く → 位置は 30・300・800 ミリ秒後とも同じで、ずれなかった（偽の差分はすぐ読めるので、本物の git で読み込みに時間がかかるときは見ていない）。直していない。
  - 確かめられなかったこと: 重ねる位置と大きさ、ダイアログ・パレット・メニューを開いたときに隠れるか、タブの切り替え、別ウィンドウ。事実: 画面のロック中のスクリーンショットは、Preview を開かなくても（`unstable` を外して作り直しても）ウィンドウ全体が暗い無地で写り、見た目を比べられなかった（外した変更は元に戻した）。

### P8: フック・通知（途中）

- **P8-1a・P8-1**（77cf3af・5c76644）: フックを本物にした。当たり判定は asterism-config（`Hooks::matching`・`Notifications::matching`。起きたこと・エージェント名・リポジトリ名の glob。`any` はどれにも当たる）。会話の持ち主（asterism-session）に「起きたこと」（人に聞く権限の要求・ターンの終わり・誤り）を受け取るもの（`Observer`）を差し込めるようにし、ADE（`hooks_observer.rs`）が、その会話を始めたときの文脈（リポジトリ・タスク・エージェント）で設定を読んで、当たったフックを別スレッドで動かす。動かすのは新しい adapter の `asterism-adapter-hooks`: `run` は作業フォルダで `/bin/sh -c`、イベントの JSON（`event`・`session`・`agent`・`repo`・`task`・`cwd`・`detail`）を `ASTERISM_EVENT` で渡す。`webhook` は `curl` で POST（http・https だけ）。どちらも `timeout_secs` で打ち切り、失敗は stderr に出す。DESIGN §2「リポジトリの設定」のとおり、リポジトリの階層のフックもそのまま動く。
  - テスト: Rust（当たり判定、承認ルールで決まった要求は「起きたこと」に入らない・文脈が届く、本物の sh で環境変数・失敗の理由・時間切れで止める、手元の TCP（127.0.0.1）で webhook の POST と Content-Type、http 以外の URL を断る）。
- **P8-2**（803b111）: 通知を本物にした。どれを出すか（当たった規則の通知先を合わせ、音は最初の 1 つ、`mute_when_focused` でアプリのウィンドウが前面なら OS の通知を出さない）は asterism-config の `Notifications::deliveries`（テストあり）。ADE（`notify_observer.rs`）が出す: OS の通知は Tauri の公式プラグイン `tauri-plugin-notification`（依存に足した）、音は `afplay`（macOS のサウンド名かファイルパス。無ければ Glass）、Dock のバッジは承認待ちの数（答えて 0 になったら消す）。
  - アプリ（dev）と CLI で確かめた（`p8-notify.sh`。音と OS の通知は出さず、バッジだけの規則で）: 承認待ちになり、答えて解ける流れで、通知の失敗・JS の誤り・panicked は 0。**バッジの数そのものは読めなかった**（`lsappinfo` は、dev の実行ファイルが .app でないためか画面のロックのためか、bundleID が NULL で StatusLabel を返さない。2 通り試してやめた）。OS の通知と音は、夜中・画面のロック中なので試していない。
- 確認のやり直し（`p8-hooks.sh`、slug を乱数に）: 偽のエージェントのタスクと、起動できないエージェント（`agents.profiles.broken.command = /nonexistent/agent`）のタスクを足す → フックに `error`（起動に失敗）・`turn_finished`・`approval_requested` の 3 行が届いた。
- **P8 の直し**（5f459a2。advisor の指摘）: 時間切れのフックは子のプロセスもプロセスグループごと止める（前は `sh` だけを止め、`sleep 30; true` のような形だと子が残った。テストで確かめた）。起動・送信の失敗も「誤り」としてフックと通知に届く（誤りの行を書くところを 1 つにした。前はエージェントが出した誤りだけ。Finder から起動して `npx` が見つからないとき（K53）も届く）。`approval.notify_on_request` を切ると承認待ちを知らせない（前は設定画面にあるだけで効いていなかった）。通知はエージェントのスレッドで待たず別スレッドで出す（ウィンドウが前面かを聞くとメインスレッドを待つため）。フックと通知の glob はアプリ（ADE）から渡し、asterism-config から asterism-approval への依存（K3）を増やさない。直した後も `p8-hooks.sh` でターンの終わりのフックが動いた。
- **画面からの cancel**（faa0926）: 本物のエージェントとの会話で応答中のとき、入力欄に「止める」を出し、`agent.cancel`（ACP の `session/cancel`）を送る。偽のエージェントの台本（見本のタスク）には出さない。テスト: node（開いた会話だけを止める）。アプリと CLI では、止める前に応答中（running）であることと `agent.cancel` が通ること（終了コード 0）までは確かめたが、**止まって `cancelled` で終わることは確かめられなかった**（偽のエージェントの `slow` は指示を受けてから 3 秒待つが、送るのが早すぎると届く前に打ち消され、遅すぎると終わっている。3 通りのやり方で合わず、やめた。思考の行は、ターンの終わりにまとめて書かれるので、合図に使えなかった）。画面のボタンは押していない（画面のロック）。 → **後で確かめた**（f14fb26）: 偽のエージェントの `slow` の待ちが 1 本の実行器の中で寝ていたため cancel の通知を受け取れていなかった（偽のエージェントの誤り）。直して、本物の adapter で `cancelled` で終わる Rust のテストを足し、アプリ（CLI）でも `stopReason: cancelled` を確かめた。
- 締め（P8 の後）: クリーンな clone で CI の手順（0b0cd63）が全部通った（`CI_ALL_OK`）。その後に release の .app を作り直し、起動・起動し直しを確かめた（`RELEASE_SAME_AFTER_RESTART`、中の CLI のハッシュが一致）。
- バッジは 3644ac9 で、0.7 秒ごとに見張らず、承認の要求・答えの行・会話の状態の変化・バッジを出すと決めたときだけ数え直す形にした（会話の受け口に付くので、`agent.status` の受け口の数に 1 つ入る）。`p8-notify.sh` で承認待ち → 答える流れが固まらないこと（JS の誤り・panicked は 0）を確かめた。
- 記録だけ（前に書いたもの）: バッジのスレッドは 0.7 秒ごとに起きる（DESIGN §7 の軽さには逆向き）→ 3644ac9 で直した。バッジはバックエンドの会話の承認待ちだけを数える（見本のタスクのカードは数えない）。OS の通知と音は試していない。
  - 確認の後、確認用のホーム（`target/` の下の 10 個）の `notifications.enabled` を false にした（既定の規則は「承認待ち → OS の通知」なので、確認でアプリを動かすたびに通知の許可のダイアログが出ないように）。
- アプリ（dev）と CLI で確かめた（`p8-hooks.sh`。P8-1）: 確認用のホームの設定に `event = "any"` のフック（`ASTERISM_EVENT` をスクラッチパッドのファイルに足す）を書き、チャットのタスクを足す → ターンの終わり（`turn_finished`、`stopReason`）と、人に聞く権限の要求（`approval_requested`、要求の中身）の 2 行が書かれた。フックの失敗・JS の誤り・panicked は 0。webhook は外に出るので、アプリでは試していない（テストの 127.0.0.1 だけ）。

### 画面のロックが解けた後の確認（利用者の「画面のロックが解けた」の後）

dev のアプリ（`ASTERISM_HOME=target/p52app`、エージェントは偽の `fake-acp-agent`、`gh` はログインしていない空の設定）を cua-driver で操作し、結果は CLI（`session.events` など）と Dock の AX（`AXStatusLabel`）で確かめた。

- **Diff のタブ**（P6）: ワークツリーのタスク（shop の price fix）で、削除・変更・追加・未追加の 4 種類と、日本語と空白を含むファイル名が出た。
- **ソース管理の区画**（P6）: ブランチ、ベースより ↑2、変更、コミットの一覧が出た。PR の欄は `gh` にログインしていないので誤りの文になり、PR のボタンは押せない（PR の確認のダイアログの見た目は見ていない）。画面からコミット（確認用のリポジトリで 2 回）と push（スクラッチパッドの bare リポジトリへ）ができた。
  - **直したもの**（e44c429）: コミットした後も、Diff のタブに「未追加」の印が残っていた → ソース管理でコミット・push したら Diff のタブも読み直す。直した後、コミットすると Diff が今の状態になった。
- **「止める」のボタン**: 応答中（`slow` を送った直後）に押す → `session.events` の最後が `turn` の `stopReason: "cancelled"`。
  - **直したもの**（084b773）: 承認待ちの間は「止める」が出なかった（`canCancel` が応答中だけを見ていた）。それに、バックエンドの cancel は ACP の `session/cancel` を送るだけで、答えを待っている権限に「取り消し」を返していなかった（ACP の決まりに反し、エージェントが待ち続ける。原文は agent-client-protocol-schema 1.25.0 の `RequestPermissionOutcome::Cancelled` の説明「When a client sends a `session/cancel` notification to cancel an ongoing prompt turn, it MUST respond to all pending `session/request_permission` requests with this `cancelled` outcome.」）。直して、承認待ちでも「止める」を出し、止めたら待っている権限に取り消しを返して `resolve` の行（`allow: false`、`reason: 止めたので取り消し`）を書く。偽のエージェントも、権限を待つ間に cancel が来たら `cancelled` で終える。テスト: Rust（止めた会話の権限だけ取り消す・エージェントは止めない）。画面で、承認待ちのカードが出た状態で「止める」 → カードが消え、「権限の答え: cancelled」、`turn` が `stopReason: "cancelled"`、Dock のバッジが 1 → 無しになった。
  - 既知の限界: 止めて取り消した権限は、タイムラインでは「✕ 拒否」と、人が拒否したときと同じ見た目になる（`resolve` の行の `reason` は「止めたので取り消し」だが、画面は理由を出さない）。
- **Preview タブ**（P7-2）: パレットの「Preview タブを開く」 → URL に `http://127.0.0.1:3999/probe.html`（スクラッチパッドの確かめ用のページ）を入れて Enter → ページがタブの区画にちょうど重なって出た。ページの中の表示は「tauri internals: present / ipc: refused」（プレビューのページから IPC は呼べない）。⌘⇧P のパレットを開くと隠れ、Esc で戻る。Chat のタブに切り替えると隠れる。設定のポップアップ（⌘,）を開くと隠れ、ポップアップの外を押して閉じると戻る。
  - 事実: 1 回目の「設定で隠れる」の確認は無効だった（Preview のタブを AX の press で選び直したとき、タブの × に当たって Preview が閉じていた。後の画面でタブが無かった）。Preview を開き直して、⌘, で確かめ直した。
  - 設定のポップアップは、裏で送った Esc（cua-driver の背景のキー）では閉じなかった。ポップアップは `<dialog>` の `showModal()` で、Esc で閉じるのはブラウザの既定の動き。推測: 背景に送ったキーでは WebKit の既定の「取り消し」が動かない（パレットは JS でキーを受けるので Esc で閉じた）。手で Esc を押して閉じるかは見ていない。
- **Dock のバッジ**（P8-2）: 確認用のホームの設定に、承認待ち → バッジだけの規則を一時的に書いた（確かめた後、元の `notifications.enabled = false` に戻した）。承認待ちのカードが出ると、Dock の `AXStatusLabel` が `1`、「許可」を押すと無し（`missing value`）。上の「止める」でも消えた。OS の通知と音は試していない（バッジだけの規則にした）。
- **エクスプローラー**:
  - **直したもの**（5c0277a）: アプリでも、どのタスクでもエクスプローラーが見本のファイル一覧（`FakeFileTreeAdapter`）だった。core に `scm.files`（`git ls-files --cached --others --exclude-standard`。消したファイルは出さない、.gitignore のものは出さない、名前順）を足し、アプリでは、ワークツリーを持つタスクの本物のファイルを出す（差分・ソース管理と同じ規則。最初はリポジトリ本体で動くタスクも本物にしたが、見本の差分と食い違うので、advisor の指摘で同じ規則に揃えた）。ターンの終わり・コミットの後に読み直す。git のリポジトリでないフォルダは「ファイルの一覧を読めません: …」と出す。ブラウザ版は見本のまま。テスト: Rust（一時リポジトリで、消したもの・.gitignore のものが出ない）、node（パスの並びを入れ子にする）。画面で: price fix のタスク → `price.ts`・`メモ.md`・`メモ2.md`・`割引 rate.ts`（消した `README.md` は出ない。Diff と同じ）、ワークツリーを持たないタスク（P5 確認）→ 見本の一覧。price fix の一覧のファイルを押す → Diff のタブに切り替わる（`file.open`）。CLI の `scm.files` も同じ一覧を返し、`/tmp` では「git のリポジトリ（の一番上）ではありません」で終了コード 1。
  - 仮決め（K67）: ファイルの一覧は git で取る（`scm.files`。asterism-scm に置いた）。本物にするのはワークツリーを持つタスクだけ。別の案: core にフォルダをたどる adapter を足す（.gitignore の解釈を自前で持つことになり重い）。理由: ワークツリーは git の作業ツリー（DESIGN の worktree の決定）。
  - 既知の限界（前からのもの）: リポジトリ本体で動くタスク（ワークツリーを作らないタスク）は、差分・ソース管理・ファイル一覧のどれも見本のまま。本物にするなら 3 つまとめて（`CoreDiffAdapter`・`CoreScmAdapter`・`CoreFileTreeAdapter` の「ワークツリーが無ければ見本」をリポジトリ本体に向ける）。
- **本物の GitHub で PR**（利用者の答え「試しに使うリポジトリを作っていいよ、private で」の後）: 利用者の `gh` のログインで private のリポジトリ `<owner>/asterism-pr-sandbox`（README だけ）を作り、`target/prtest/` に clone して、CLI の `project.add` でプロジェクトに足した。dev は、この確認のときだけ `GH_CONFIG_DIR` を空にせずに起動（`dev-restart-gh.sh`）。画面でやったこと:
  1. タスク作成のダイアログでタスク名「Update readme」→「チャットで起動」（エージェントは偽のもの）→ ワークツリー `asterism/update-readme` ができた（場所は確認用のホームの下。エクスプローラーに本物の `README.md`）
  2. ターミナルのタブで `README.md` に 1 行足す（xterm への入力は、入力欄を AX の press で選んでからでないと届かなかった）
  3. ソース管理: 変更（1）に `README.md` → メッセージを入れて「全部コミット」→「434c9f8 をコミットしました」、`↑1` → 「push」→ GitHub にブランチができた
  4. 「PR を作る…」→ 確認のダイアログ（タイトルはタスク名、本文、下書きのチェック。「タイトルと本文は GitHub に公開されます（gh のログインしているアカウントで作ります）」の文）→ 本文を入れて「PR を作る」
  5. 結果: `gh pr list` で #1（`asterism/update-readme` → `main`、タイトルと本文が入れたとおり、下書きでない、OPEN）。画面のソース管理に「PR #1 を作りました」「PR #1 オープン」と URL、タスクのカードに `#1`。
  - 残したもの: GitHub の `<owner>/asterism-pr-sandbox`（PR #1 は開いたまま）。消すかどうかは利用者が決める（データを消す操作なので、こちらでは消さない）。
- **OS の通知と音**（利用者の答え「おすすめでいい」の後。利用者が起きている間に）: 確認用のホームの設定を一時的に「承認待ち → system・sound（Glass）・badge」「ターンの終わり → system」、`mute_when_focused = false` にした（確かめた後、`notifications.enabled = false` に戻した）。
  - 1 回目の承認待ちで、macOS の通知の許可のバナーが出て、利用者が許可した。その後の通知は届いた（利用者の画面の写しで、通知センターに「Asterism / web-app/p52 が承認を待っています: make notify2 を実行」「web-app/p52 のターンが終わりました」「…make notify を実行」）。
  - 事実: dev の通知は、送り主が「ターミナル」の欄にまとめられ、アイコンもターミナルだった。推測: dev の実行ファイルは .app でないので、起動したターミナルの通知として扱われる。release の .app では Asterism として出るはず（確かめていない）。
  - 音: `afplay /System/Library/Sounds/Glass.aiff` が起動したことは確かめた。聞こえたかは、利用者が音を出せない環境だったので確かめていない。
  - Dock のバッジ: `1` になった（前と同じ）。
- **本物のエージェント（1.1。利用者の答え「おすすめでいい」の後）**: 別の確認用のホーム `target/realagent`（エージェントの設定は既定のまま = `npx -y @agentclientprotocol/claude-agent-acp`）と、使い捨てのリポジトリ `target/realagent-repo` で、タスク作成のダイアログから Claude Code（モデル claude-haiku-5-5）を「チャットで起動」した。最初の指示「README.md の最後に 1 行足して」。
  - 結果: 会話が始まり（`acp` の行に agentSession）、Read → Edit（1 回失敗して再試行）→ 返事 → `turn` が `end_turn`。ワークツリーの `README.md` に 1 行足された。
  - **承認は 1 度も求められなかった**（記録に `permission` の行が無い）。事実: 利用者の Claude Code の設定 `~/.claude/settings.json` が `permissions.defaultMode = "bypassPermissions"`。推測: ACP のアダプターも利用者の設定を読むので、権限を聞かずに進んだ。つまり Asterism の承認ルールは、このとき効いていなかった。
  - 確かめていない: 起動し直した後の `session/load` での再開、Codex。会話は `agent.stop` で止めた。
  - この後、利用者が「チャット表示はプラグインで後々対応、TUI がいい」と方針を変えた（下の「TUI への切り替え」）。
- **TUI への切り替え（利用者の決定）**: 利用者「チャット表示はプラグインで後々対応にしてさ、TUI がいいかも」→ TUI では承認ルールや通知が効かなくなると伝えると「他のツールでは通知が TUI でもある、方法はあるはず」→ 調べた案（A: 端末の合図、B: 起動時に差し込むフック）を出し、利用者が「A と B で進める」を選んだ。
  - DESIGN.md を書き換えた（§2 エージェントとの接続・PTY・アプリを閉じたとき・承認・画面、§9 に 8・9 を足した）。あわせて、利用者が「おすすめでいい」とした文書の直し（3.12: §3.1 の図、§4 のプロファイル、§5 の実装の場所、§6 の表、§8 を今の状態に、PLAN §1 の「Asterism の今」）と、2.5（§7 のメモリの目標を phys_footprint の合計 150MB に読み替え）も入れた。PLAN.md に P9（エージェントを TUI で動かす）を足した。
  - K61（サイドチャットとプロジェクトのチャットをバックエンドに）は止めた（チャットは後でプラグイン）。K60（キーチェーン）は、チャットの起動の環境変数の話なので、TUI の起動で要るかが分かるまで止めた。
- **P9 のスパイク（TUI のエージェント。実物の claude 2.1.348・codex-cli 0.177.4 を、Asterism のターミナルのタブで。target/realagent）**: 記録だけするフック（スクラッチパッドの `spike/hook.sh`・`spike/settings.json`）を `claude --settings <ファイル>` で渡した。利用者の `~/.claude/settings.json` は書き換えていない。分かったこと（事実）:
  - `--settings` で渡したフックは動く（SessionStart・UserPromptSubmit・PostToolUse・PermissionRequest・Notification・Stop・SessionEnd）。`--permission-mode manual` を付けると、利用者の `bypassPermissions` より強く、フックの stdin の `permission_mode` は `default` になった。
  - `PermissionRequest` の stdin: `tool_name`（Edit など）・`tool_input`（`file_path` は絶対パス）・`cwd`・`session_id`・`permission_suggestions` など。フックが何も返さないと TUI の確認が出る。約 6 秒後に `Notification`（`notification_type: permission_prompt`、「Claude needs your permission」）。
  - フックが `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}` を返すと、確認なしで編集された（PostToolUse → Stop）。`deny` を返すと編集されず、Claude はそれを受けて答えて終えた（Stop）。
  - TUI の確認で人が「No」を選んだときは、フックは何も来ない（PermissionDenied も Stop も無し）。端末の題名（OSC 0）の先頭の印は、作業中が `◐` などの回る印、入力待ち・確認待ちが `✳`。確認待ちのときはベル（`\x07`）も出た。`/exit` で `SessionEnd`（`reason: prompt_input_exit`）、`terminal.list` の前面が空に戻る。
  - フックの環境変数に `ASTERISM_HOME` は渡る（確認用のホームを指した）。タスクを示す変数はまだ無い（足す）。
  - Claude は OSC 7501 を問い合わせるだけ（`ESC ] 7501;? BEL`）で、端末が答えないと状態を送らない。
  - Codex は OSC 7501 を自分から送る: `state=blocked:app=codex:kind=permission:id=startup/trust`（初めてのフォルダの信頼）、`state=clear:id=…`、`state=idle:app=codex`、`state=working:app=codex`、`state=blocked:app=codex:kind=permission`（承認待ち）。終わりは ST（`ESC \`）。`-c tui.notification_method=osc9` などで OSC 9「Approval requested: <コマンド>」。人が Esc で断ると `working` → `idle`。`-c notify=[…]` は `agent-turn-complete` の JSON を最後の引数で渡した（題名を作る内部のターンでも来た）。
  - どちらも、初めてのフォルダでは「このフォルダを信頼するか」を聞く（利用者の Claude・Codex の設定に信頼の記録が足される。推測: `~/.claude.json` と `~/.codex/` の下）。確認では信頼した。
  - **見つけた不具合（飛ばした）**: タスクのターミナルのタブで、出力が画面に描かれないことがある（PTY には出ている。右パネルを開け閉めして大きさが変わると、まとめて描かれる）。
    - 再現: dev で、Diff と Terminal が同じグループにあるタスクで、Diff → Terminal とタブを切り替えてから `echo` を打つ（画面の作り直し（HMR）の後によく出た。起動したてでは出ないこともあった）。カーソルは 1 行ずつ下がるが、文字が見えない。
    - 試したこと（3 通り、どれも直らなかったので元に戻した）: (1) ターミナルのタブだけ dockview の `renderer: 'always'`（隠れている間も DOM に残す）→ かえって大きさを変えても描かれなくなった。しかも配置の保存に `renderer` が残り、確認用のホームの 2 つの配置を `layout.forget` で消した。(2) 見えるようになったら 1 フレームだけ位置をずらす（xterm.js の IntersectionObserver を起こすつもり）→ 変わらず。(3) xterm.js の内部の「描画の一時停止を解く口」を直接呼ぶ → 変わらず。
    - 推測: 隠れている間に xterm.js が文字の幅を 0 と測り、大きさが変わるまで測り直さない（カーソルの行は進むのに文字が見えないことと、大きさが変わると直ることから）。次に試すなら、見えるようになったときにフォントの設定を一度変えて戻す（測り直しを起こす）か、タブが見えるまで `term.open` を遅らせる。
- **最初の指示のシェルのクォート**（5611120）: ターミナルで起動するときの最初の指示・モデル・エフォートを、`'…'` で囲む（中の `'` は `'\''`）。前は `JSON.stringify` で、`$( )` やバッククォートがシェルで動いた。テスト（node）を足した。
- **P9 の実装（TUI のエージェント）**: 9f135e2 端末の合図を拾う SignalReader / 43a4f41 ターミナルごとのエージェントの状態（作業中・承認待ち・入力待ち）と `terminal.agentReport` / f58bfba 画面へ（`terminal-agent`）・利用者のフックと通知へ流す、バッジに TUI の承認待ちも数える、ターミナルに設定の文脈 / c269b11 カードに TUI の状態 / 9095b02 Claude のツール呼び出しを判定の要求に / a1ba983 Claude のフック（起動時に `~/.asterism/agent-hooks/claude.json` を書く、CLI の `asterism hook claude <イベント>` → `agent.hook`）/ 353626d エージェントごとの起動の引数（claude: `--settings`・`--permission-mode` を Asterism の承認モードに合わせる、codex: OSC 9 の通知）。
  - **実物で確かめた**（dev、target/realagent、Claude Code 2.1.348・haiku）: タスク作成で「ターミナルで起動」→ claude の TUI がタブに出た → 編集の確認で、`terminal.list` の状態が `waiting`（「Edit README.md」）、サイドバーのカードが「承認待ち」→ TUI で「1. Yes」→ 編集されて状態が `idle`、カードが「完了」。リポジトリの `.asterism.toml` に「README.md の edit は allow」を書いて、もう 1 度頼む → TUI に確認が出ずに「Allowed by PermissionRequest hook」と出て編集された（Asterism の承認ルールが TUI に効いた）。`/exit` で状態が消えた。確かめた後、`.asterism.toml` は消した。
  - 確かめていないこと: TUI の承認待ちの OS の通知とバッジ（確認用のホームは通知を切っている。会話と同じ口に流しているだけ）、Codex の TUI での状態（OSC 7501 の読み取りは Rust のテストだけ）、release の .app でのフック（同梱の CLI の場所）。
- **利用者の 5 つの依頼（2026-12-16 昼）**: e83221e・49068f6 ターミナルに起動元のアプリの環境変数（T3CODE_*・CLAUDE_CODE_*・CLAUDECODE・ORCA_* など）を渡さず、ASTERISM=1・ASTERISM_PROJECT・ASTERISM_TASK・ASTERISM_WORKTREE を入れる / 0afae81 ターミナルの描画（測った事実: WebKit では 'SF Mono' を名前で選べず Menlo になる。Menlo は行の高さ 1.17em に対しブロック文字が 1.02em、ヒラギノの漢字は 1.0em で 2 マス（1.204em）に足りない → @font-face で Menlo の行の高さをブロック文字に合わせ、ヒラギノを 120.4% に。実物の claude のキャラと日本語で確かめた）/ 765d216 起動時に開くタブは既定で何も開かない（layout.default）、情報の区画のブランチとワークツリー / 43affcb ターミナルのタブのアイコンをエージェントのロゴに / e1cab04 task.remove（protocol 3）/ d5da608 タブを切り替えた後に描かれない不具合（Orca の直し方: 一時停止を外し、預けた大きさの変更を済ませて描き直す。前に飛ばした 3 通りは、ResizeObserver が付け直しで呼ばれない・預けた変更を済ませていない、が原因だった（推測））/ 06b9269 エージェント用のスキル（起動時に ~/.claude/skills・~/.codex/skills・~/.agents/skills へ）。
  - 事故: release の .app を確かめるスクリプトの最後の pkill が、利用者が開いていた Asterism.app も止めた。新しい .app で開き直した。スクリプトは自分が起動したものだけを止めるように直した。
- **利用者の 6 つの依頼（2026-12-16 午後）**: 51bbc0e WebGL でブロック文字の中に出た細い線（1 マスの画素の幅が奇数だと半分のブロックの境目が 0.5 画素に来る → 字間を 1 画素足して偶数に）/ 603a3b1 タブを 35px に小さく、デモのプロジェクトとタスクを外す（`asterism-core` の `legacy_demo`。フォルダ `<home>/demo` は消さない）、右パネルの見出しとサイドチャットの説明文を消す、⌄ のサブメニューを右に、分割をタブの右クリック（`layout.menus.tab_context`）へ / d35e0c5 ⌄ の一番上の起動の列 / 次のコミット: サイドチャットの前の記録の説明文を出さない（記録は消さず、当て直すときに最初の発言より前を落とす）、`terminal.which` を待ち行列の外へ、キーの記録は ⌘・⌃・⌥ のどれかを要る形に、編集しても profile・when を残す。
  - **仮決め K68**（⌄ の一番上の列の置き場所）: 起動するもの（Claude Code・Codex・自分で足した項目）は、新しい設定を作らず、今あるユーザーコマンド（`terminal.commands`。コマンド ID `user.<名前>`）に `icon`（プロバイダーのロゴ）と `env` を足したもの。並びと非表示は Orca と同じ形の `layout.menus.tab_new_row = { order, hidden }`（項目はコマンド ID。Terminal は `terminal.new`、Diff は `panel.openDiff`）。ショートカットはふつうのキー割り当て（`keybindings.bindings` に `command = "user.claude"`）。理由: パレット・キー割り当て・メニューがもともとコマンド ID で動くので、項目を足すだけで全部の入口から呼べる。別案: `terminal.launchers` を別に作る（ユーザーコマンドとほぼ同じものが 2 つになる）。カスタマイズの画面はグローバルの設定に書く。初めから入っている Claude Code・Codex・Gemini CLI は消せず、隠すだけ。
  - **仮決め K69**（CLI が入っているか）: core のコマンド `terminal.which`（PTY の adapter がログインシェル `$SHELL -l -i` の PATH と、インストーラーがよく置く場所を見る）。初めて調べたときの PATH を覚えるので、CLI を入れた後に PATH を変えたらアプリの再起動が要る。別案: 毎回シェルを起こす（⌄ を開くたびに数百 ms）。
  - **K68 は利用者の次の依頼で改めた（同じ日の夕方）**: 起動項目は初めは空。「標準の項目」をやめ、どれも編集・削除できる。置き場所は `layout.menus.launchers`（並びの順の配列。1 件は `id`・`kind`（command / terminal / diff）・`label`・`command`・`icon`・`env`・`hidden`）で、それぞれコマンド `launch.<id>` になる（キー割り当てもこの ID）。`terminal.commands` に足した `icon`・`env` と、初めから入れていた claude・codex・gemini は戻した。理由: Terminal・Diff も「編集・削除できる項目」にするには、コマンド行のユーザーコマンドに混ぜるより、起動項目を 1 つの並びで持つほうが素直。CLI が入っていない項目も列に出す（自分で足した項目が、シェルの alias などで見つからないだけで消えないように）。カスタマイズの画面で「この PC に … がありません」と出す。
  - 同じ依頼: ⌄ のメニューはボタンのすぐ下・右端をそろえて出す（サブメニューの分を先に空けるのをやめた。サブメニューがはみ出すときだけ、開いたときに親をずらす）。プロジェクトのアイコンは、設定の画像 → GitHub の持ち主のアバター（origin、フォークなら upstream。名前を変えたフォークは origin）→ リポジトリの中の画像 → 頭文字。プロジェクトの「⋯」に「プロジェクトの設定...」（設定の文脈と書き込む階層をそのリポジトリにして開く）。設定の分類「プロジェクト」に `project.name`（サイドバーに出す名前。新設）・`project.icon` と、worktree の `root`・`name_template`・`branch_template`・`base_ref` を並べた（値の置き場所は worktree のまま）。
  - claude・codex を列から起動するときは、タスクのターミナルと同じくフックと通知の引数を足す（`agentLaunchLine`。状態の表示・通知のため）。`ASTERISM_` で始まる環境変数はユーザーコマンドの `env` から足せない。
- **利用者の 11 の依頼（Orca / para-code との差。2026-12-16 夕方）**: 利用者の答え: 12 自動更新は今は作らない。新しいコマンドには既定のショートカットを付けない（利用者が決める。⌘P はタスクの切り替えのまま。依頼にある ⌘F・⌘V は付ける）。再起動したときの TUI のエージェントは、出力を戻して「再開」ボタン（休止と同じ扱い。DESIGN §9-8 の決定）。定期実行はアプリを開いている間だけ。進める順（依存順、1 つずつコミット）: 10 → 3 → 2 → 1 → 5 → 4 → 7 → 8 → 9 → 11。
  - **仮決め K70**（休止）: 入力待ち（Idle）のまま設定 `terminal.hibernate_after_minutes`（既定 60 分、0 で止めない）使われていない TUI のエージェントを止め、出力とセッションを残して「再開」を出す。止めるのは、セッション ID が分かっていて前面がそのエージェント自身のときだけ（ほかの作業を止めない）。ターミナルを自動で止める唯一の例。理由: 依頼の「しばらく使っていないセッションは止めて、選んだときに再開する」。別案: 既定を 0（止めない）にする。設定はグローバルの値だけを見る。
  - 8 の作り: `terminal.wait`（呼んだ後の出力だけを見る。pattern・idleMs・timeoutMs 必須で 1 時間まで）。`agent.launch`（src-tauri で登録。画面に頼み、画面がタスク作成と同じコマンド行で起動して、そのパネルのターミナルが動き出したら ID を返す。権限のモードはそのタスクの設定。タブはそのタスクを開いているとき・次に開いたときに足す。パネルの ID は `agent-<時刻>-<番号>`）。`agent.wait`（ターンの数で待つ: done・waiting（中身つき）・ended・timeout）。**仮決め K72**: 依頼の `agent.send` はチャット（ACP）の会話の送り口として既にあるので、TUI への送り口は `agent.prompt` にした（別案: `agent.send` を `session` と `terminal` のどちらでも受けるようにする。別の crate のコマンドなので 1 つの ID にまとめられない）。SKILL.md に割り振りの手順を足した。実物の Claude Code で、開いていないタスクへの起動 → done → 続けて指示 → done → 承認待ちで waiting（中身つき）まで確かめた（このとき起動したのは既定のプロファイルなので、Fable 5.2 で 1.08 ドルかかった）。待つ口・起動・履歴は画面の遅い列で送る。あわせて、付けたときに今までの出力が空でも最初に渡す（空のとき次の出力を写し直しと取り違えていた）、戻した出力の後でマウスの報告などを切る、履歴は Claude の大きなファイルを JSON として読む前に文字で絞る。
  - 7 の作り: サイドバーの上のベルに未読の数。ターミナルのエージェントが承認待ちになった・作業から入力待ちになったときに入れる（開いて見ているタスクで窓が前にあるときは入れない。同じ待ちは 1 件にまとめる）。押すとそのタスクへ移って既読、タスクを開くとその分を既読。「すべて既読」「消す」。コマンド `inbox.open`（キーは付けない）。チャットの会話の失敗はまだ入れていない（チャットは後でプラグインにするため）。置き場所は画面の保存（localStorage。仮決め K71: 別ウィンドウ・CLI から見せるときに core へ移す）。
  - 9 の作り: 設定 `schedules.list`（id・name・project・agent・prompt、`time`（HH:MM）と `days` か `interval_minutes`（5 分以上）、enabled）。メインのウィンドウの画面が 30 秒ごとにグローバルの設定を読み、時刻を過ぎて 2 分以内なら、そのプロジェクトに新しいタスク（ワークツリー。名前は「名前（月/日 時:分）」、ブランチとフォルダはタスク作成と同じテンプレート）を作り、そのターミナルでエージェントを起動して指示を渡す（CLI の `agent.launch` と同じ起動）。2 分より遅れていたら（アプリを閉じていた）実行せず、受信箱に「実行しなかった」を 1 件入れる。設定に足したばかりのものは、見つけた時刻から数える。設定の「エージェント > schedules」で一覧・追加・止める（enabled）・削除、その下の「今すぐ実行」。コマンド `schedule.runNow`（キーは付けない）。失敗は受信箱に入れる。
  - **仮決め K73**（定期実行の前回の時刻）: 画面の保存（localStorage `asterism.schedules.lastRun`）に置く。理由: アプリを開いている間だけ動くと決まり、動かすのもメインのウィンドウの画面だけなので。別案: core（DB）に置き、CLI からも見せる。読むのはグローバルの設定だけ（リポジトリの階層に書いた予定は動かない）。
  - 9 の確かめ: dev アプリ（確認用のホーム）で、費用のかからない `echo` をエージェントにした予定を足し、設定の「今すぐ実行」と 5 分ごとの自動実行の両方で、新しいタスク（ワークツリー）が作られ、ターミナルで指示が実行され、タスクを開くとタブ（agent）が出るのを確かめた。「実行しなかった」はテストだけ（アプリを閉じて待つ確認はしていない）。
  - 11 の作り: 全文検索は core の `scm.search`（`git grep -z -n -I -i -F --untracked -e`。.gitignore のものとバイナリを除く。500 行で打ち切り、打ち切ったと返す）と右パネルの「検索」。ポート一覧は core の `terminal.ports`（タスクのターミナルのシェルの子孫が LISTEN している TCP のポート。adapter-pty が `/bin/ps` で親子をたどり `/usr/sbin/lsof -iTCP -sTCP:LISTEN` で調べる。1 回 0.4 秒ほど）と右パネルの「ポート」（開いている間 5 秒ごと、押すと http://localhost:<ポート> をブラウザで開く）。Quick Open はコマンド `palette.files`（作業ツリーのファイルを名前とパスで絞り込み、file.open で開く。パレットは先頭 300 件だけ出す）。
  - **仮決め K74**（差分の無いファイルを開く）: file.open の開く先（Diff タブ）で、差分の無いファイルは中身を読むだけで出す（行番号、頼まれた行を目立たせる）。中身は「空のファイルとの差分」として `scm.diff` で読む（新しいコマンドを足さない）。理由: 全文検索と Quick Open で開くファイルの多くは差分が無く、今までは「開けません」だったため。DESIGN §2 の「エディタは入れない」は守る（書き換えはできない）。別案: 外部のエディタで開く（`open`・`code -g`）を開く先として足す。
  - キー: 新しいコマンド（`palette.files`・`schedule.runNow`・`inbox.open` など）には既定のキーを付けていない（利用者の答え）。右パネルの既定の並びに「検索」「ポート」を足した（`layout.right_panel.views` を書いている人には出ない）。
  - 12（自動更新）は利用者の答えのとおり作っていない。
  - 見直し（a0090f8 の後）: 作るタスクの slug を予定の id から作る（名前は日本語だと slug が空になり、同じ時刻の予定どうしでぶつかるため）。見張りは毎回、前回の時刻を読み直す（「今すぐ実行」が書いた時刻を上書きしないため）。設定の「今すぐ実行」の行に、黙って動かない理由（id が無い・重複・時刻も間隔も無い・プロジェクトが無い・指示が空）を出し、「時刻どおりに動くのはグローバルの階層だけ」と書いた。全文検索は 2 文字から。runSchedule を別のファイル（app/run-schedule.ts）に分けた。設定の「＋ 項目を足す」から 1 件作り、config.toml に正しく書かれるのを確かめた。
  - ウィンドウを隠したとき（⌘H）: 既定のままでは WKWebView が隠れたページのタイマーを止め、予定の時刻を過ぎても実行されず、表示に戻した瞬間に「実行しなかった」になった。Tauri の `backgroundThrottling` を `throttle` にしても同じ。**仮決め K75**: メインのウィンドウを `backgroundThrottling: disabled` にした（隠しても 30 秒ごとに見張りが動き、15:49 に隠したまま実行されたのを確かめた）。理由: 定期実行は「アプリを開いている間」動くと決めたので、隠しただけで止まるのは利用者の期待に合わない。代わりに、隠している間も画面の JS（ターミナルの描画など）が止まらない。別案: 見張りを Rust 側に移す（タスク作成とエージェントの起動が画面側にあるので大きい）。あわせて、見張りの間が 10 分以内なら、タイマーが遅れても「実行しなかった」にせず実行する（眠っていた・閉じていたときだけ「実行しなかった」）。
  - 10 の実物の確かめ: 設定 `worktree.teardown.commands` に印を書くコマンドを入れ、「対応済みにする」→「ワークツリーだけ削除」で、削除の前にコマンドが動き（印のファイルができた）、その後ワークツリーが消えたのを確かめた。
- **利用者の依頼（Orca のような gh CLI のセットアップの導線。設定に GitHub の項目）**: core に `forge.authStatus`（gh の場所・版、`gh auth status --json hosts` のアカウント。トークンは読まない）。設定に「連携 > github」を足し、gh が無ければ「Homebrew で入れる」（`brew install gh`）と cli.github.com、ログインしていなければ「ブラウザでログイン」（`gh auth login --hostname github.com --git-protocol https --web`）、失敗か権限不足なら「ログインし直す」「権限を足す」（`gh auth refresh --scopes repo,read:org`）、アカウントごとの「ログアウト」。ボタンは開いているタスクの新しいターミナルでコマンドを流す（質問には利用者がターミナルで答える。`terminal.new` に `command` 引数を足した）。タスクを開いていなければコマンドをコピーする。
  - **仮決め K76**: github は設定ファイルに値を持たない「画面だけの分類」にした（`UI_CATEGORIES`。書き込む階層・既定に戻すの欄は出さない）。理由: 決める値が無く、gh の認証は gh が持つため。別案: 設定に `github` の節を作り、gh の場所などを書けるようにする。
  - あわせて、gh を PATH に無くても /opt/homebrew/bin・/usr/local/bin から探すようにした（推測: Finder から開いた .app の PATH には Homebrew が無く、今まで PR・Issue・CI が「gh を実行できません」になっていた。release の .app では確かめていない）。
  - 確かめ: dev アプリ（gh の設定を空にした確認用の環境）で、設定の github に版と場所・「ログインしていません」が出て、「ブラウザでログイン」で設定が閉じ、新しいタブで gh auth login が質問まで進むのを見て、Ctrl-C で止めた（ログインはしていない）。ログイン済みの表示は、テスト（偽の gh）だけ。
- **利用者の依頼（タスク作成の取り込み・開いたときの Terminal）**:
  - タスク作成: 見出しを「タスク」に、「新規 / GitHub の Issue から」の切り替えをやめ、入力欄の右に取り込みのアイコン。メニューは取り込み元の一覧（`features/sidebar/import-sources.ts`。今は GitHub だけ）で、gh が無い・ログインしていないときは押せず、理由を行の下とツールチップに出す。GitHub を選ぶと Issue の URL か番号の欄。core の `forge.issue`（番号は git の origin のリポジトリ、URL はそのリポジトリ。`gh issue view --repo HOST/OWNER/REPO`）。PR の URL と、番号が PR のものは断る。見つからない・権限が無いときは gh の理由を出す。クローズ済み・同じ Issue のタスクがある（付帯情報の issues に URL を残して比べる）ときは、取り込む前に選んでもらう。プロジェクトと違うリポジトリの Issue なら知らせる。読み込んだら、タスク・ブランチ名とワークツリー名（slug `issue-<番号>-<タイトル>`、40 文字までの単語の切れ目）・最初の指示（URL と本文）を入れる（手で直せる）。
  - メニュー（`Menu`）は、モーダルのダイアログが開いていればその中に出すようにした（body に出すとダイアログの裏で押せなかった）。トリガーのボタンは type=button（フォームを送らない）。
  - 開いたときのタブ: `layout.default` の既定を Terminal 1 つに。初期配置を空にしていても、開いたときにタブが 1 つも無ければ Terminal を開く。「ターミナルで起動」で作ったタスクは、初期配置の Terminal をエージェントのターミナルに置き換える（空のシェルを残さない）。
  - 確かめ（dev アプリ、Issue は公開リポジトリの読み取りだけ）: ログインしていない gh では GitHub が押せず理由が出る、ログイン済みの gh で開いている Issue を番号で読んで各欄が入る、クローズ済みの確認、PR の URL を断る、同じ Issue のタスク（CLI で足した見本）があるとき「そのタスクを開く」で移り、そのタスクに Terminal が 1 つ開く。違うリポジトリの Issue の知らせは Rust のテストだけ（画面では見ていない）。「ターミナルで起動」で作ったときの置き換えは見ていない（エージェントが動くため）。
- **利用者の依頼（取り込みの見た目・Issue のリポジトリ・調査から始める・最初の指示・エフォート）**:
  - 取り込みのアイコンを「枠の中へ入る矢印」（lucide の log-in の形）に。マウスを乗せると「取り込む」。
  - 取り込んだ後は、タスクの欄の下に札 1 つ（GitHub のアイコン・#番号・×）。札にマウスを乗せると「owner/repo#番号 タイトル」と URL。プロジェクトの設定に `project.issue_repo`（Issue のリポジトリ。`owner/name` か `host/owner/name`）を足し、番号だけならそこから読む（無ければ origin）。そのリポジトリ以外の Issue なら札を黄色にし、「このプロジェクトの Issue のリポジトリではありません」を出す。
  - 「ブランチとワークツリー」: すぐ作る / あとで作る（調査から始める）。あとで作るタスク（`launch.deferred`）はリポジトリ本体で起動し、ファイルを書き換えないようにする: Claude Code は `--permission-mode plan`、Codex は `--sandbox read-only`、どのエージェントにも調査だけをする指示を添え、タスクの階層に承認ルール（edit・delete・move を deny）を書く（チャットと Claude Code のフックはこれで止まる）。差分・検索・エクスプローラーはリポジトリ本体を見る。タスクの右クリックのメニュー（`task.createWorktree`、when `taskDeferred`）と右パネルの「情報」のボタンから「ブランチとワークツリーを作る」ポップアップ（欄はタスク作成と同じ部品 `WorktreeFields`。Issue から作ったタスクなら Issue から作る）。作ると、ワークツリーを作って結び付け、launch を書き換え、承認ルールを消し、ワークツリーでエージェントをターミナルで新しく起動する（同じモデル・エフォート）。
  - **仮決め K77**（会話の引き継ぎ）: 調査の会話の文字（チャットならその会話、ターミナルなら動いている Claude Code・Codex のセッションの記録。新しい `agentHistory.transcript`）の終わりの 4 万文字を、新しいエージェントの最初の指示に入れる。理由: Claude Code の --resume・Codex の resume は作業フォルダに結び付いていて、別のフォルダ（ワークツリー）では続きにできないため。別案: セッションのファイルをワークツリーの側へ写して --resume する（エージェントの中の形式に頼る）。調査で動いていたエージェントは止めない（利用者が閉じる）。調査のエージェントを閉じた後では、ターミナルの会話は取れない（shortcut）。
  - 最初の指示は「最初の指示を追加」で開く。Issue の URL と本文は欄に入れず、起動するときに裏で渡す（`launchPrompt`）。
  - エフォートの「既定」をやめた。初期値は新しい設定 `agents.default_effort`（既定 medium）。権限は承認モードが full_access なら「全許可」、ほかは「通常（確認あり）」。
  - 確かめ（dev アプリ）: アイコンと札、設定の Issue のリポジトリから番号で読む（札は灰色）、別のリポジトリの URL で札が黄色、あとで作るで欄が消える、確認用の echo エージェントで、リポジトリ本体で起動・承認ルールが書かれる・調査の指示が渡る・「情報」のボタンで作ると、ルールが消え、ワークツリーが結び付き、新しいタブで引き継ぎの指示が渡る。本物の Claude Code（haiku）で調査すると plan モードで動き、`agentHistory.transcript` でその会話が取れた（0.01 ドル）。右クリックのメニューに「ブランチとワークツリーを作る...」が出た。本物の会話を引き継いでワークツリーで起動するところは、画面の操作中に別のアプリへの入力がダイアログに入ってしまったため、作らずに閉じた（見ていない）。チャットで調査して引き継ぐ道も見ていない。
- **利用者の依頼（最初の指示の開閉・ブランチ名とワークツリー名の空欄）**: 「最初の指示」は見出し（› / ⌄）を押して開閉し、閉じても入力は残し、入力があれば「入力あり」を出す。「すぐ作る / あとで作る」の切り替えをやめ、ブランチ名・ワークツリー名の欄は空から始めて標準の名前をプレースホルダで出す（空の欄で Tab を押すと入り、欄にとどまる）。両方空なら、ブランチとワークツリーを作らずにリポジトリ本体で調査から始める（場所の欄は薄く入力不可にし「空欄なら…調査から始めます」）。片方だけなら作成ボタンを押せず「両方入れるか、両方空に」と出す。あとから作るポップアップは今までどおり標準の名前を入れておく（`WorktreeFields` の `optional`）。確かめ: ブラウザ版（偽の core）を Playwright で操作した（dev アプリを前に出すと、ほかのアプリの入力を奪うため）。本物のアプリでは見ていない。
- **仮決めの見直し（利用者の依頼「先行例を調べて判断できるものは自分で決める」）**:
  - **K77 を変えた**: Claude Code の公式の説明（worktrees の章）と issue（#48835 など）では、セッションは作業フォルダに結び付くが、同じリポジトリの別のフォルダから --resume できる（2.1.198 から）。実物（2.1.348）で、本体で始めた調査のセッションを、ワークツリーのフォルダから `claude --resume <ID> --fork-session` で続きにでき、会話を覚えたまま作業フォルダはワークツリーになった（-p と、PTY で対話の両方）。そこで、ターミナルの Claude Code の調査は、そのセッションを分岐して続きから起動する（道具の結果まで引き継げる。`forkCommand`・`LaunchRequest.forkFrom`）。Codex とチャットは会話の文字を渡すまま（Codex は分岐して別のフォルダで続ける確かめをしていない）。
  - **K75 はそのまま**: Electron でも、隠したウィンドウのタイマーの間引きで時刻の処理がずれる・止まる報告が多く、時刻で動くアプリは backgroundThrottling を切るのが定番の対処（Super Productivity など）。電池への影響を測った資料は見つからなかった。
  - **K70 はそのまま**: 先行のツール（Claude Squad は手で pause/resume、Claude Code の agent view は眠っても保つ）に、使っていないエージェントを自動で止める例は見つからなかったが、自動の休止は利用者の依頼（1）なので残す。既定の 60 分も変えない。
  - K71〜K74・K76 はそのまま（どれも画面の内側の決め事で、作り直す理由が見つからなかった）。メモリの目標の測り方は、すでに DESIGN §7 で phys_footprint に決まっていた。
  - 確かめ（画面を前に出さず、確認用のホームで release のアプリを `open -g -n` で開いて CLI で操作）: Finder と同じ PATH（/usr/bin:/bin:/usr/sbin:/sbin）でも gh を /opt/homebrew/bin から見つける。CI の結果（cli/cli の浅い clone で forge.checks）がワークフローごとに取れる。休止（待ち時間 1 分）で、使っていない Claude Code（haiku）が止まり、出力とセッション ID が hibernated の印つきで 0600 で残る。再開のバーを押すところと、両方空で作成・ワークツリーを作るまでの画面の流れは見ていない（画面の操作が要るため）。
- 画面での通しの確かめ（利用者が 5 分触らない間に、確認用のホームの release のアプリで）: タスク作成でブランチ名・ワークツリー名を空のまま、確認用の haiku のエージェントで「ターミナルで起動」→ リポジトリ本体で plan モードの調査（承認ルールも書かれた）→「情報」の「ブランチとワークツリーを作る」（欄に標準の名前）→ 作ると、ワークツリーが結び付き、承認ルールが消え、新しいタブの Claude Code が `--resume … --fork-session` で調査の会話を覚えたまま、ワークツリーで動いた（「情報」も asterism/flow-check に）。途中で、「最初の指示」を開いても入力欄にカーソルが入らない不具合を見つけて直した（開いたら focus する）。休止した後の「再開」ボタンは時間が足りず見ていない。
  - 4 の作り: Diff の行に行番号を付け（hunk の見出しから数える）、行の「+」でメモを書く。メモはタスクの付帯情報 `reviewNotes` に残す（起動し直しても残る。プロジェクトそのものの分は残さない）。「エージェントに送る」は、そのタスクのターミナルで動いているエージェントに貼り付け（bracketed paste で 1 つの発言）て送り、無ければチャット、どちらも無ければクリップボードに写す。送ったらメモを消す。画面の下に一言を出す口（`ui.notice`）を足した。実物の Claude（Haiku）に送って、1 つの発言として受け取ったのを確かめた。
  - 5 の作り: ファイルごとにステージ・外す（行の +/−、区画の「すべて」）。「全部コミット」は、ステージ済みがあれば「ステージ済みをコミット」に変わる（ステージ済みだけ）。「直前のコミットを直す（amend）」はメッセージが空なら直前のまま。CI は `gh run list --commit <HEAD>` のワークフローごとの最後の実行をまとめて、ブランチ名の横に「CI 成功・失敗・実行中」（押すとその実行のページ。実行中は 30 秒ごとに読み直す）。この環境の gh はログインしていないので、CI の表示は画面では確かめていない（`gh` の出力の読み取りはテストで確かめた）。
  - 1 の作り: 過去のセッションはエージェント自身のファイル（`~/.claude/projects`・`~/.codex/sessions`）を読むだけ（写さない・消さない）。新しい責務の crate `asterism-agent-history`（`agentHistory.list`。作業フォルダ・語で絞る）と adapter `asterism-adapter-agent-history`。右パネルの「セッション」で一覧・検索、押すと新しいタブで続きから（実行中ならそのタブへ）、「分岐」で別のセッション。発言の無いセッションは出さず、再開のバーも履歴にあるものだけに出す（起動しただけのセッションは Claude が残さないため）。
  - 2 の作り: 残した出力は core のターミナルの出力の先頭に写す（タスクを切り替えて部品を作り直しても見える）。付けたときに最初に届く今までの出力を写す間は、中の問い合わせに xterm.js が答えた分をシェルに送らない（前から、付け直すたびに答えがプロンプトに打たれうる作りだった）。代替画面への切り替えは外して、エージェントの最後の画面を残す。
- 途中で、tauri dev が Rust の編集の途中のビルド失敗で終わった（tauri dev は失敗すると止まる）。確認用のホームを消さずに起こし直した（`dev-restart.sh`）。


## 朝の報告

### まず知ってほしいこと

- **（P8）フックと通知が本物になった（5c76644・803b111）。** 設定 `hooks.on` の `run` は、エージェントの承認待ち・ターンの終わり・誤りのたびに、そのタスクのワークツリーで動く（リポジトリの `.asterism.toml` に書かれたものも）。通知は既定の規則（承認待ち → OS の通知と Dock のバッジ）が効くので、**本物のアプリで最初に承認待ちになったとき、macOS が通知の許可を聞く**。
- **（P6）タスクを作るときの準備（`worktree.setup`）でコピー・リンクしたもの（`.env.local`・`node_modules` など）は、そのリポジトリの `.git/info/exclude` に足す（K65）。** 本体のチェックアウトでも、同じ名前の未追加のファイルが `git status` に出なくなる。
- **（P6）アプリでは、ワークツリーを持つタスクのソース管理の区画から、本物のコミット・push・PR の作成ができる（c7dae38・4547f1f・6d5101d から）。** push はそのリポジトリの origin へ、PR は利用者の `gh auth login` のアカウントで作られる。タスク作成のポップアップで「Issue から」を選ぶと、そのリポジトリの Issue を `gh` で GitHub から読む（ネットワーク）。DB の表の版は 7 になる。

- **（P4）タスク作成のポップアップで Enter（「ターミナルで起動」）を押すと、本物のシェルでエージェントの CLI（既定は `claude …`）が動く。** 「全許可」を選ぶと `--dangerously-skip-permissions` が付く。P4 より前は偽シェルに表示するだけだった。ターミナルのタブで動くので、利用者のアカウントでそのまま実行される。
- **Finder から起動した .app は PATH が短い**（`/usr/bin:/bin` など）。ターミナルのシェルは `zsh -l` なので利用者の設定どおりの PATH になるが、準備のコマンド（`worktree.setup.commands`）と、バックエンドが起こすエージェント（`npx -y …`）からは `pnpm`・`node`・`npx` が見つからないことがある（K53 の既知の限界）。
- **事実（重大）: 05 時 51 分ごろ、実物の `~/.asterism/config.toml` に 1 度書いてしまい、すぐ元に戻した。** P4 の確認用のホームに既定のシェルを設定するコマンドの一部で、`ASTERISM_HOME` を付け忘れて `asterism config set terminal.default_profile plain` を 3 回実行した。書かれたのは末尾の `[terminal]` と `default_profile = "plain"` の 2 行（38 バイト）だけ。
  - 戻し方: 書く前の中身はアプリが最初に置く見本（`seed.rs` の `GLOBAL_SAMPLE`）そのものだったと判断した（見本に `[terminal]` の表は無く、`set_value` は無い表をファイルの末尾に足すので、末尾の 2 行だけが足した分）。足した 2 行だけを外し、残りが見本とバイト単位で同じことを確かめてから書き戻した（474 → 436 バイト）。
  - 残った影響: `config.toml` と `~/.asterism` の更新時刻が今夜の時刻になった。中身は元のまま（推測: 朝より前に利用者がこのファイルを書き換えていたなら、その変更は見本と違うはずなので、戻す前の確認で止まっていた）。そのあいだにアプリは起動していない（`plain` のプロファイルは定義が無いので、起動していても既定の zsh に戻る作り）。
  - 以後は、CLI を必ず `ASTERISM_HOME` が確認用のフォルダ（`target/` かスクラッチパッドの下）を指していないと止まる包みのスクリプトから呼んでいる。
- **再開について**: 0 時 21 分ごろに止まっていたところを、見回りのセッションの依頼で再開し、P1 の残り（プロジェクトのイベント・タブの配置・会話の記録と承認の履歴・後から現れたタスクのチャット）を進めた（コミット 085b7e2〜6f92615）。P2 には進んでいなかった（ユーザーの許可は「P1 に進んでよい」までと判断したため）。その後 4 時 27 分ごろ、ユーザーから「止まらないで、と指示したはずですが」と言われ、この判断は誤りだったので P2 を始めた（下の「P2」の節）。
- **（P2）実物の `~/.asterism` で起動すると、設定の監視が `~/.asterism/themes/` と `~/.asterism/profiles/` の空のフォルダを作る**（監視するフォルダが無ければ作る作りのため）。設定プロファイルを切り替えると `~/.asterism/profiles.toml` ができる。`config.toml` の書き方は変わらない（既定のプロファイルが `config.toml`）。
- **（P5）アプリで、タスク作成のポップアップから「チャット」でタスクを作ると、本物のエージェントが動く（15dbc71 から）。** 設定 `agents.profiles` の既定は `npx -y @agentclientprotocol/claude-agent-acp`（Codex は `…/codex-acp`）なので、そのときに取得と実行が起き、利用者のアカウントで、タスクのワークツリーの中身を読み書きする。最初の指示は作ったときに 1 度だけ送る（アプリを起動し直しても送り直さず、エージェントも起こさない。次に送ったときに起こす）。承認ルールの判定はバックエンドがする（既定の `supervised` では、ルールに当たらないものは画面のカードで人に聞く）。デモの 5 件は偽のエージェントのまま（K61）。
  - **実物のエージェント（Claude Code・Codex）では一度も動かしていない。** 確かめは全部、偽のエージェント（`fake-acp-agent`）で行った。実物の `rawInput` の形が K58 の取り出し方と合うか、session/load で戻るか、は分かっていない。
- **（P4）アプリを起動すると、作業画面のターミナルのタブで、本物のシェル（既定のプロファイル `zsh -l`。利用者の rc を読む）が起動する。** 作業フォルダはタスクのワークツリー（無いタスクはリポジトリのフォルダ）。タスクを切り替えてもシェルは止まらず、止まるのはタブを閉じたとき・タスクを片付けたとき・アプリを終えたとき。タブの × も、何かが動いている途中なら確認が出る（K15 を改めた）。
- **（P3）タスクを作ると、本物の git のワークツリーとブランチができる**（アプリのとき。場所は設定 `worktree.root`、既定は `~/.asterism/worktrees/<repo>/<slug>`、ブランチは `asterism/<slug>`）。デモの `web-app` はコミットが 1 つも無いので、空のブランチ（`--orphan`）になる。「対応済みにする」で片付けを選ぶと本物が消える（失われる変更があるものは、確認を出すか、消さない）。DB の表の版は 6 になる。
- **（P2）設定画面は、実物ではキーバインドの区画が開くこととパレットからの「設定を開く」だけを見た（6 時台）。** P2 の見た目と操作の多くは、ブラウザ版で設定の adapter を Playwright で差し替えて確かめた（「P2」の節）。アプリでは、CLI とログで「画面が設定とテーマを読み直した」ことまでを確かめた。
- **（P1）実物の `~/.asterism` で起動すると、`~/.asterism/state.db` ができ、デモの 5 件が入る。** 以後、タスクの並び順・対応済み・付帯情報、プロジェクトの一覧、作業場所ごとのタブの配置、会話の記録（エージェントの出力・発言・承認への答え）が残る。消したいときは、アプリを止めてから `state.db` を消せば、次の起動でデモの 5 件から始まる。
- **（P1）起動し直すと、会話は記録を当て直して作り直す。** 偽のエージェントの台本は最初から流し直さない（送った発言にだけ答える。ACP の `session/load` に当たる。K34・K37）。そのため、承認カードや長い出力（DESIGN §8 の「5 タスクの並列ストリーミング」の確認）を見たいときは、新しいタスクを作るか、アプリを止めて `state.db` を消す。
- **（P1）再開後の確認の途中で、画面が「読み込み中…」で止まっていた時間がある（事実）。** CLI で `launch` の欠けた付帯情報を付けたタスクを足したため、起動時にチャットを始める処理が `TypeError`（`task.launch?.prompt.trim`）で止まり、画面の初期化が終わっていなかった。そのあいだの確認（meta-check〜session-check。dev のログに `Unhandled` が出ていた）が示すのは core・DB・ソケットと起動処理の前半までで、画面が出たことではない。とくに、前に書いた「画面が開いたタスクの配置を core に保存した」は取り下げる（その 2 つのキーは localStorage の 1 回きりの取り込みで説明がつく）。6f92615 で直し、その後は dev のログの JS の誤り（`Unhandled`/`TypeError`）も合否に入れて、画面が動いたことを CLI から確かめ直した（「締めに確かめたこと」）。
- **画面の localStorage（プロジェクトの追加・隠したもの、レイアウト）の置き場所が、dev では変わった。** WKWebView は実行ファイル名（または bundle の identifier）ごとに `~/Library/WebKit/<名前>/` に保存する（読むだけで確かめた。中は見ていない）。
  - `~/Library/WebKit/asterism-app/`: 今夜より前の dev（実行ファイル名 `asterism-app`）のもの。最後の更新は 12-15 の 14:50 で、今夜は書いていない。
  - `~/Library/WebKit/asterism-ade/`: 1 段目で crate 名（実行ファイル名）を `asterism-ade` にしたので、今夜の `pnpm tauri dev` はここに書いた（22:32 にできた）。
  - `~/Library/WebKit/dev.asterism.app/`: release の .app（bundle の identifier）が書いた（23:31 にできた）。
  - そのため、**今夜より前に dev で足したプロジェクトや、保存したレイアウトは、今の dev では見えない**（`asterism-app` の下に残っていて、消えてはいない）。移したり消したりはしていない。
- **（追記）6 時 40 分ごろ、画面のロックが解けていて、cua-driver で実物のアプリ（dev）を操作できた。** 確かめたのは P5-2 の会話（タスクを開く・送る・承認カードの許可と拒否・起動し直した後のタイムライン）と、下の「朝に最初に実物で見てほしい操作」のうち 1（パレットと ⌘P。IME は除く）・2（⌘K ⌘S。日本語は除く）・3 の一部（タスクの作成、対応済み）・4（別ウィンドウが開くこと）・5（CLI で足したタスクがサイドバーに出て、押すと開く）・6・7・9・10 の一部（`sleep` のタブ名と × の確認）（「P5」の節）。そこで見つけた 4 つを直した。以下はそれより前の記録。
- **実物の画面は、6 時 40 分ごろまで 1 度も操作して確かめられていない。** cua-driver を試したのは、最初のコミット（ba58512、22:32）より前・1 段目の後・2 段目の前（`caffeinate -u` で画面を起こしてから）・3 段目の後・P0 の締めの前（fa042e4、23:40 の前）の 5 回で、すべて `screen_locked`（画面がパスワードでロックされている）を返し、アクセシビリティの木も操作も取れなかった。2・4・5 段目の後には試していない。再開後は、P2 を始めるとき（4 時 27 分の後）と P3 の途中（P3-3 の後）の 2 回試し、どちらも `screen_locked` だった。代わりに、同じフロントをブラウザ（vite + Playwright、fake / 偽の core の adapter）で操作し、実物のアプリの中の経路は CLI から確かめた（webview が起動時に core へタスクを載せ、CLI の `task.list` で返ってくる）。
- **P0 はコミット f814fe1（とその次のログのコミット）まで。** それより後のコミットは `P1-` で始め、記録は「段ごとの記録」の「P1（途中）」に分けた。P1 だけを捨てたいときは、f814fe1 の次のログのコミット（「docs: P0 の境界」）まで戻せばよい。
- 朝に最初に実物で見てほしい操作（ブラウザでは確かめたが、WKWebView の実物ではまだ）:
  1. ⌘⇧P のパレット（一覧・絞り込み・Enter での実行）、⌘P のタスクの切り替え、パレットで日本語入力を確定する Enter で誤って実行されないか
  2. 2 段のキー（⌘K ⌘S で設定のキーバインド）。⌘K の後に日本語を打ち始めても 1 文字目が消えないか（3 秒で待ちを解く）
  3. カードのチェックで対応済み → 「対応済み（1）」、元に戻す、カードのドラッグでの並べ替え、タスクの作成
  4. 別ウィンドウで開く（カードの右クリック）。別ウィンドウ側でも対応済みや並びが同じになるか（core のイベントを全ウィンドウが受ける作り）。閉じて開き直したときの大きさ（P2-10）
  5. CLI（`asterism run task.add project=web-app title=…`）で足したタスクが、開いている画面のサイドバーに出るか。出たカードを押して落ちないか（チャットが始まることは CLI から確かめた）
  6. エクスプローラーのファイル・ツールカードのファイル名を押すと Diff タブが開くか
  7. 起動し直したときのチャットの見た目（当て直したタイムライン）と、送った発言に返事が来るか
  8. （P2）設定画面: 検索欄の `@modified`・`@layer:global`、「この階層で既定に戻す」、「TOML でコピー」、キー割り当ての「キーで探す」・重なりの印・when の編集、メニューの行の「＋ 項目を足す」。⌘⇧P の「配色テーマを選ぶ」と「設定プロファイルを切り替える」で、再起動なしに見た目が変わるか
  9. （P3）タスクを作ると、`~/.asterism/worktrees/web-app/<slug>` にワークツリーができ（デモの web-app はコミットが無いので空のブランチ）、情報の区画にその場所が出るか。「対応済みにする」で片付けを選ぶと消えるか
  10. （P4）ターミナルのタブ: 日本語の入力（IME の確定・変換中の表示）と表示、`vim` などを開いてからタスクを切り替えて戻ったときの表示（大きさ）、`sleep 100` を流したままタブの × を押すと確認が出るか、タブ名が `sleep` に変わって終わると戻るか
  11. （K66）片付けつきで対応済みにしている最中に、ターミナルへ打てるか。続けてドラッグで並べ替えてから対応済みにしても、順が変わらないか

### やったこと（コミット一覧、古い順）

| コミット | 中身 |
|---|---|
| ba58512 | 1 段目: crate を DESIGN §3.1 の形に（kernel・approval・adapter-config-fs・adapter-repo-fs、src-tauri の crate 名を asterism-ade）、依存の表（boundaries.toml）を cargo test で検査、crate ごとの AGENTS.md |
| 2c86bb7 | `cargo metadata --locked`、config → approval の例外を未決として記録 |
| dba0c6a | 2 段目: asterism-command（登録簿・ID の検査・VS Code と同じ演算子の when 式）、asterism-task（一覧・並び順・対応済み、`task.*` コマンド）、asterism-core（登録・イベントと受け手の対応表） |
| 1fb0590 | `task.add` に slug を渡せるように、when の期待値を足す |
| d89a199 | 3 段目: 画面の登録簿を 1 つに、args、2 段のキー、when の文脈（focus・タスクの状態・agent・`config.*`）、キー割り当ての画面で args と when の誤りを出す |
| 81e24f7 | タスクの並び順と対応済みを core の写しに（CorePort、Tauri の core_run / core-event、ブラウザ用の偽の core） |
| e4881ca | 画面の操作をすべてコマンドに（ダイアログは 1 か所の DialogHost）、`file.open` |
| 09ec835 | コマンドパレット（⌘⇧P）とタスクの切り替え（⌘P） |
| b32f2c7 | ログ（3 段目の確認） |
| 9db6e26 | 偽の core に slug の検査、タスク作成の失敗をダイアログに出す、2 段のキーの待ちを解く、仮決め K8〜K17 |
| 33e2c79 | 4 段目: asterism-protocol と asterism-cli |
| 13aaff8 | ログ（4 段目と CLI の確認） |
| bb4d7bb | 5 段目: `pnpm tauri build` で CLI をサイドカーとして .app に入れる |
| 7d7acdf | パレットに、任意の引数の値ごとの行（ターミナルを右・下に分割） |
| fa042e4 | パレットの切り替え（⌘⇧P → ⌘P）で一覧を作り直す、公開範囲を pub(crate) に絞る、AGENTS.md を今のコードに合わせる |
| 52a3d13 | 朝の報告を直す |
| f814fe1 | パレットに、実行時に決まる引数の値ごとの行（タブの切り替え、プロファイル別のターミナル、layout.presets） |
| cbfa994 | ログ（P0 の境界） |
| b5b870a | P1-1: タスクの並び順と対応済みを SQLite に保存する（「段ごとの記録」の「P1（途中）」） |
| b60302e | ログ（P1） |
| 0f63745 | ログ（報告の並びを直す） |
| 7dd7a75 | P1-2: タスクの付帯情報も core と DB に保存する（表の版 2） |
| 3ce6d8c・68a4b29 | ログ（P1-2、K29 tauri-specta の材料） |
| eaa3335 | 設定の読み直しを文脈が変わったときだけに、AGENTS.md、WebKit の保存場所の事実 |
| 0a2c358 | P1-3: プロジェクトの一覧を core と DB に（表の版 3） |
| 085b7e2 | P1-4: プロジェクトのイベント（protocol の版 2） |
| f450618 | P1-5: タブの配置を core と DB に（表の版 4） |
| 38801d0 | P1-6: 会話の記録と承認の履歴（asterism-session、表の版 5） |
| fb525b7 ほか | ログ（P1-4〜P1-6、K32〜K36） |
| 6f92615 | P1-7: 後から現れたタスクにもチャットを始める、起動処理が 1 つの壊れたタスクで止まらないように、当て直した会話にもエージェントをつなぐ（resume）、`session.append` を 1 トランザクションに |
| 7751109 | ログ（P1-3、K30・K31） |
| 57391c3 | テスト: checkout の場所が深くてソケットのパスが長すぎるときは /tmp の下を使う |
| 895565f | ログ（朝の報告を再開後の分で更新） |
| a2cedc7 | P2-1: PLAN §3 の決め打ちを設定に（メニュー・カードの 2 行目・タブ名・サイドバー・右パネル） |
| dae5fb5 | P2-2: 設定画面の絞り込み（`@modified`・`@layer:`）、分類ごとの既定に戻す、TOML でコピー |
| 07eb328 | P2-3: キー割り当ての一覧（検索・重なり・when の編集・上書き） |
| 91048ea | P2-4: ユーザーコマンド（`terminal.commands` → `user.<名前>`）。**fmt の検査が落ちたままコミットした** |
| 3a1c564 | P2-4 の直し（`cargo fmt`） |
| 8504174 | P2-5: 設定画面で配列の行を足す・並べ替える、プロジェクトのメニュー、書き込みの操作をブラウザで確かめた |
| fa121dc | P2-6: エージェント別の上書き（`agents.profiles.<名前>.overrides`、CLI の `--agent`） |
| 6917fdc | P2-7: 配色テーマ・ファイルアイコンのテーマ・ユーザー CSS |
| 90b79e4 | P2-8: 設定プロファイル（`profiles/<名前>.toml`、`profiles.toml`、CLI の `config profile`） |
| b849986 | P2-9: ツールバー（`layout.menus.toolbar`） |
| e5f7bd6 | P2-10: 別ウィンドウの最後の大きさを覚える |
| a298e9c | ログ（P2 の締め） |
| 56db452 | P3-1: asterism-worktree と asterism-adapter-git、`core_run` をメインスレッドから外す。**画面の初期化が止まる状態でコミットした（次で直した）** |
| d4f73d2 | P3-1 の直し: 画面のコマンドの ID が core とぶつかっていたのを改名、ぶつからないことのテスト |
| 29451fc | P3-2: アプリの画面のワークツリーを core（本物の git）に、タスク作成でワークツリーを作る |
| ce405bf | P3-3: タスクとワークツリーの対応を SQLite（表の版 6）に、`TaskMarkedDone` の受け手が片付ける |
| bf8d504 | P3-4: 情報の区画をアプリでは本物のワークツリーの状態から |
| 9228a8b | P3-5: ワークツリーと情報の区画の adapter を CorePort の上に移してテスト、`core_run` を同期に戻し `worktree.*` だけ別スレッド、二度押し防止 |
| d618ea1 | ログ（P2・P3 の締め） |
| 973faf2 | P4-1: asterism-terminal と asterism-adapter-pty（portable-pty）、core の `terminal.*`、ADE の出力の受け口 |
| 67e6b66 | P4-2: 画面のターミナルを core のシェルに（付け直すだけ・command は明示で作った 1 回だけ・タブを閉じたときだけ止める）。実物の `~/.asterism` に 1 度書いて戻した事実 |
| a716c46 | P4-3: busy を失わない・× も確認・タブ名の追従・大きさ・出力を 8 ms まとめて生のバイトで・片付けの前にシェルを止める |
| 3b100b4 | P4-4: 付け直しで末尾を最初に渡す、P4 の締め |
| 74e98a9 | P5-1: 会話の持ち主と ACP の adapter（偽のエージェント）、承認ルールの判定 |
| 9105fbb | ログ（P5-1、K57〜K59） |
| 1a883c4 | P5-1 の続き: エージェントの環境変数（`keychain:` は飛ばす）、DESIGN §7 の測定 |
| 77ccdb4 | P5-1 の直し: 発言の行を先に、ターンの途中は断る、回収したプロセスにシグナルを送らない（ACP と PTY）、思考とツール呼び出しの記録、stderr の末尾 |
| d17b0f0 | P5-2a: 会話の受け口（ウィンドウごとに 1 本、行は seq つき、たまりを最初に）、ADE の `agent_attach` |
| 5ff8423 | P5-2b の準備: `resolve` の行に要求の番号、記録の行をタイムラインに当てる関数（画面の domain） |
| be2aae6 | P5-2b の部品: 画面の `ConversationPort` と adapter、バックエンドの会話を写すクラス（まだ使っていない） |
| f9ea60b | P5-2b: チャットで作ったタスクはバックエンドの会話に写す（会話の口はまだ null） |
| 15dbc71 | P5-2c: アプリで会話の口をつなぐ（**ここから、画面で作ったチャットのタスクは本物のエージェントで動く**） |
| 50b7b2b | P5-2 の直し: 要求の番号を同じ会話の中で重ねない、偽のエージェントのツール呼び出しの id |
| f520624 | ログ（P5-2、K61） |
| a1d3194 | P5-2 の直し: 答えを待つ権限はその会話のものだけ、片付けて対応済みにするとエージェントも止める（`AgentStop`） |
| f563c12 | 画面の確認で見つけた直し: タブ名の追従、パレットの入力予測、⌘P を ID でも絞り込む |
| 4fc49a4 | 付け直したときタブ名を戻す（別ウィンドウ） |
| 93c05b8・67089f6 | ログ（画面の確認、CI と release の締め） |
| c079456 | ワークツリーを消す前にエージェントも止める（対応済み・情報の区画の削除）、パレットでそのまま同じものを先頭に |
| 368281b | ログ（画面の確認の続き） |
| 158d984 | P6-1: asterism-scm（差分・状態・コミット・push）、adapter-git の実装、core の scm.* |
| 83ebd88 | P6-1c: ワークツリーの分岐元を記録に（DB の表の版 7） |
| cf68cd1 | P6-2: 差分をファイルの一覧と 1 ファイルずつに、画面に入ったら読む。Diff と SCM の core の adapter |
| c7dae38 | P6-3: アプリで Diff と SCM を本物に |
| 4547f1f | P6-4: コミットと push を画面から |
| dfbc4be | P6-5: diff の設定（行数・空白・外部ツール） |
| 6d5101d | P6-6: PR と Issue（asterism-forge・asterism-adapter-gh、gh）、カードに PR |
| ffebaa8 | ログ（P6、K62〜K64） |
| 8745b84 | gh はリポジトリの一番上でだけ呼ぶ |
| 62249e8 | PR を作る前に確認、ターン終了で Diff とソース管理を読み直す |
| 075efba | setup がコピー・リンクしたものを info/exclude に |
| 2c35807 | ログ（P6 の直しとブラウザでの確認） |
| e1fc5db | P7-1: MCP サーバーの設定と、セッションを作るときの受け渡し |
| 5cdb246 | ログ（P6 の締め、P7-1） |
| 223c3b8 | P7-1 の直し: 起こすタスクの文脈で設定を読む |
| 89701d4 | ログ（P7-1 の直し、K65、Preview は飛ばした） |
| 77cf3af | P8-1a: フックと通知の当たり判定、会話の「起きたこと」を受け取る口 |
| 5c76644 | P8-1: フックを本物に（asterism-adapter-hooks） |
| 306d1d1 | ログ（P8-1） |
| 803b111 | P8-2: 通知を本物に（OS の通知・音・Dock のバッジ） |
| 915b6be・b4ce805 | ログ（P8-2、次にやること） |
| 5f459a2 | P8 の直し: フックの子のプロセス、起動・送信の失敗も誤りに、notify_on_request、通知は別スレッド、K3 を増やさない |
| 0b0cd63 | ログ（P8 の直し） |
| faa0926 | 画面からエージェントのターンを止める |
| 0b8e44e | ログ |
| f14fb26 | cancel のテスト（偽のエージェントの直し）、フックの時間切れのテストを子の pid で |
| f8d9225 | ログ（朝の報告を今に合わせる） |
| 19205cc | P7-2: Preview タブ（子 WebView、localhost だけ） |
| 1b6fd79 | ログ（P7-2） |
| a025bcb | ログ（P7-2 の後の CI と release） |
| cd30caf | K53 の直し: core_run をメインスレッドで動かさない、順は画面の adapter が守る |
| 5c4e64e | テスト: 2 つのウィンドウで同じ会話、片方で答えた承認（by: user）が両方に届く |
| d1e955c | ログ（K53、DESIGN §3.1 の図の案、K65 と Q2） |
| 3644ac9 | バッジは合図で数え直す（見張らない） |
| 1205de7 | 見本: CSV エクスポートの差分を 2 ファイルに |
| d399140 | ログ（K66 など） |
| 1dd9f39・965071f | ログ（§7 の測り直しとメモリの内訳） |
| 1b582b9 | ターミナルのコマンドは別の列で送る（K66） |
| 3e667f6 | ログ（K66 の続き） |
| e44c429 | 画面の確認で見つけた直し: コミット・push したら Diff のタブも読み直す |
| 084b773 | 画面の確認で見つけた直し: 承認待ちでも「止める」、止めたら待っている権限に取り消しを返す |
| 5c0277a | 画面の確認で見つけた直し: エクスプローラーに本物のファイル（`scm.files`、K67） |
| 3467e45 | ログ（画面のロックが解けた後の確認） |
| 0bf9afa | エクスプローラーの本物はワークツリーを持つタスクだけ（差分・ソース管理と同じ）、ログの確かめ直し |

### 画面と CLI で確かめたこと

- ブラウザ（fake の adapter）: 3 段目の確認（このログの「3 段目の画面での確認」）。⌘2、⌘⏎、⌘K ⌘S、承認カード、対応済みの確認ダイアログと「対応済み（1）」、タスク作成のダイアログ、プロジェクトの開閉、エクスプローラー・ツールカードからの `file.open`、右パネルの切り替え、サイドバーの開閉、タブの ×、パレット（32 行、絞り込み、Enter）、⌘P の絞り込みと切り替え。
- ブラウザ（P0 の締めの前に追加で確かめたこと）: タスク作成のダイアログで名前を入れて ⌘⏎ → カード「Add dark mode toggle（add-dark-mode-toggle）」が足され、そのタスクの Chat が始まる（`task.add` を偽の core に通す経路）。⌘⇧P を開いたまま ⌘P → タスクの一覧に切り替わる（直す前は古いコマンドの一覧が残っていた。fa042e4 で直した）。パレットの「新しいターミナル: 右に分割」→ 新しいグループに zsh のタブ。⌘K ⌘S → 設定のキーバインド。⌘K の後 3.5 秒おいて打った「a」は入力欄に入り、⌘K の直後に打った「b」は入らない（VS Code と同じ）。カードのドラッグ（「API クライアントの重複を整理して」を「ログイン後の…」の上へ）→ 先頭に来る。パレットに「タブに切り替える: Chat / Diff / zsh」「新しいターミナル: bash / tmux / zsh」の行が出て、「タブに切り替える Diff」で Enter → 実行される（f814fe1）。
- CLI（実物のアプリ、`pnpm tauri dev` と release の .app の両方）: 「4 段目の確認」と「5 段目」のとおり。`status`、`run task.list`（seed の 5 件）、`task.markDone` → `done: true`、`task.add`、`task.move`、失敗時の終了コード 1、未起動の終了コード 3、`commands` / `commands --json`、`config get / set / --unset / validate / schema`、ソケットの 0600。

### 締めに確かめたこと

- **クリーンな clone で CI の手順**（`.github/workflows/ci.yml` と同じ: fmt・clippy・test、スキーマと `core-commands.json` の差分、`pnpm install --frozen-lockfile`・test・check・depcruise・build）: 0a2c358 では `asterism-cli` のテストが 2 件落ちた。原因は、スクラッチパッドの深い場所に clone したので、テストのソケットのパスが macOS の上限を超えたこと（146 バイト）。テストが checkout の場所に左右されないよう、長すぎるときは `/tmp` の下を使うようにした（57391c3）。57391c3 では全部通った。推測: GitHub の macOS の runner のパスは短いので、0a2c358 のままでも CI では通った。
- **release の .app を 7751109 で作り直した**（57391c3 はテストだけの変更なので中身は同じ）。中の本体と CLI で: `status`、`task.list`（7 件）・`project.list`（2 件）、止めて起動し直して同じ。DB の版は 3。本体は `/usr/lib/libsqlite3.dylib` を使う。中の `asterism` の shasum は `target/aarch64-apple-darwin/release/asterism` と一致。
- 止め残しのプロセスなし、`~/.asterism` に今夜変わったファイルなし（0 時 13 分ごろ）、ログに実在のパスなし。
- **再開後（6f92615）の確認:**
  - dev（`pnpm tauri dev`、`ASTERISM_HOME=target/ah`）: 2 回の起動とも、dev のログに JS の誤り（`Unhandled`/`TypeError`）も `panicked` もない。配置のないタスク（`web-app/add-export`）を `task.move` で先頭にして起動し直すと、`layout.list` にそのキーが出た（画面の Shell と Workspace が動き、開いたタスクの配置を保存した証拠）。起動中に CLI で `task.add`（台本のある slug）すると、数秒後に `session.list` にそのセッション（`web-app/refactor-api-2`）が出た（core のイベント → 画面 → 一覧 → チャットの開始 → 記録、の全部が通った証拠）。
  - release の .app を 6f92615 で作り直した: `status` → protocol 2、配置のないタスク（`web-app/refactor-api`）を先頭にして起動し直すと配置のキーが出た、起動中に CLI で足したタスク（`web-app/fix-login-2`）にセッションができた、止めて起動し直して `task.list` と `project.list` が同じ、DB の版は 5、中の `asterism` の shasum は `target/aarch64-apple-darwin/release/asterism` と一致。
  - ブラウザ（偽の core）: チャットが流れる、⌘2 → ⌘⏎ で承認待ちが次へ進む、タスク作成でカードとチャットができる、サイドチャットが出る、コンソールの誤りは favicon の 404 だけ。送信に返事が来なかったのは、偽のエージェントが前の承認待ち（`src/export/csv.ts`）で止まっているため（今までと同じ順番待ちの動き）。
  - クリーンな clone での CI の手順（6f92615）: 全部通った（crate が 1 つ増えた後でも）。
  - 止め残しのプロセスなし、`~/.asterism` に今夜変わったファイルなし（1 時 11 分ごろ）。

- **P2・P3 の締め（9228a8b）:**
  - クリーンな clone での CI の手順: 全部通った（`CI_ALL_OK`。crate が 2 つ増えた後）。
  - release の .app を 9228a8b で作り直した（20.46 MiB）。中の CLI の shasum は `target/release/asterism` と一致。既存の `target/ah`（DB の版 5）から起動すると版 6 になった（protocol は 2 のまま）。中の CLI で `task.add` → `worktree.create`（準備のコマンドつき、`base: head`）→ `worktree.attach`、止めて起動し直しても `worktree.get` が結び付けた場所を返した。`task.markDone cleanup=worktreeAndBranch` は、準備のコマンドが置いた追跡していないファイルがあるので `receiverErrors`（「contains modified or untracked files」）で断り、ワークツリーは残った。そのファイルを外して `task.reopen` → もう一度 `task.markDone` でワークツリーとブランチが消えた。panicked は 0、止め残しのプロセスは 0。
  - dev（P2 の設定を書いた `target/p2app`）: 起動時に画面がテーマを読み、CLI で設定プロファイルを切り替えるたびに画面が読み直した（「P2 の締め」）。
  - Asterism 自身のリポジトリは main だけ、ワークツリーは 1 つのまま（git の確認はすべてスクラッチパッドと一時フォルダのリポジトリで行った）。

- **P4 の締め（a716c46）:**
  - release の .app を a716c46 で作り直し、Finder から起動したときに近い短い環境（`env -i HOME=… PATH=/usr/bin:/bin`、`LANG` なし）で中の本体を起動した（`ASTERISM_HOME=target/p4app`、既定のプロファイルは `/bin/zsh -f`）。画面が開いたシェル（`web-app/fix-login` の `terminal` パネル）に CLI から書いて読むと、`LANG=en_US.UTF-8`（無いときの既定が入った）・`TERM=xterm-256color`・日本語の行が出た。`sleep 30` で `terminal.list` の前面が `sleep`・busy。`terminal.close` でそのシェルも `sleep` もいなくなった。CLI で開いたシェル（`cli-1`）は同じキーで開き直すと `created: false`。もう 1 つ開いて `sleep 31` を流したままアプリを止めると、`sleep 31` もいなくなった。JS の誤り・panicked は 0。
  - 事実: 確認のスクリプトは、CLI で開いたシェルの ID を `t1` と決め打ちしていたが、.app では画面が先にシェルを開いていたので、書いた・読んだのは画面が開いたシェル（`t1`）だった（結果として、画面が開いたシェルに `LANG` の既定が入ったことの確かめになった）。

### 確かめられなかったこと

- 実物の画面で見たのは 6 時 40 分〜7 時 50 分ごろだけ（そのあいだに確かめたものは「P5」の節。会話・承認カード・`by: user` の行・タスク作成でワークツリーができる・片付けで消える・CLI で足したタスクがサイドバーに出る・パレット・⌘P・⌘K ⌘S・別ウィンドウ・ターミナルのタブ名と × の確認）。それ以外の時間は画面のロック。
- 利用者の「画面のロックが解けた」の後に、Diff・ソース管理（コミットと push）・「止める」・Preview タブの重なりと隠れ方・Dock のバッジ・エクスプローラーを実物で見た（「画面のロックが解けた後の確認」の節。3 つ直した）。
- 実物の画面でまだ見ていないもの: 音が聞こえるか（afplay が動いたことまで）、release の .app からの OS の通知、片付けの最中にターミナルへ打つこと（下の 11。小さいリポジトリでは片付けがすぐ終わり、待ちを作れない。順の守り方は node のテストだけ）、IME（日本語の変換・確定。ターミナルとパレット。利用者が細かい直しのときに自分で確かめる）、設定のポップアップを手で Esc（同じく利用者が確かめる）、カードのドラッグ、設定画面の各欄（ブラウザ版で確かめた）、2 つのウィンドウでの状態の一致。 2 つのウィンドウ（受け口 2 つ）で同じ会話の行と、片方で答えた承認（`by: user`）が両方に届くことは、Rust のテストで確かめた（5c4e64e。画面では、別ウィンドウで開いたタスクは元のウィンドウに出ない作り）。
- CI は GitHub では 1 度も走っていない（push していないため）。代わりにクリーンな clone で同じ手順を何度か回した（最後は 0b0cd63 で `CI_ALL_OK`）。
- 本物のエージェント（Claude Code・Codex）・本物の GitHub（PR・Issue）・MCP サーバーの起動・キーチェーン（いずれも利用者のアカウントに触るので判断待ち）。
- PATH へのリンク（未実施）。
- 各コミットの時点で、チェック一式を全部回し直したか（「チェック用スクリプトの不具合」のとおり、e4881ca までは最後の `pnpm build` しか合否に効いていなかった。今の HEAD では全部通る）。

### 仮決めの一覧（決めてほしいこと）

詳しくは上の「仮決め」。特に決めてほしいもの:

- **K67 → 済み（e11d3db、利用者の「おすすめでいい」）**: プロジェクトそのもの（リポジトリ本体で作業するタスク）も、差分・ソース管理・ファイル一覧を本物に（HEAD と比べる）。画面で、プロジェクトそのものを開くとエクスプローラーと Diff に本物の未追加のファイルが出た。前の文: （画面の確認の後）エクスプローラーのファイル一覧は git（`scm.files`）で取り、本物にするのはワークツリーを持つタスクだけ（リポジトリ本体で動くタスクは、差分・ソース管理と同じく見本のまま）。
- **K65 → 済み（91d7ef0）**: info/exclude にはワークツリーごとの区画（始まりと終わりの印）で書き、ワークツリーを消すときにその区画だけ消す。テスト（本物の git）: 1 つ目を消しても 2 つ目の分は残り、全部消すと本体で同じ名前のファイルがまた未追加に出る。前の文: （P6）準備がコピー・リンクしたものをリポジトリの `info/exclude`（本体と共有）に足す。リポジトリの階層（`.asterism.toml`）の `mcp.servers` と `worktree.setup.commands` に、clone したリポジトリがコマンドを書けることは、PLAN §4 Q2 の決定「他人のリポジトリの設定も信頼する」（DESIGN §2「リポジトリの設定」、7cfa06c）で決まっているので、問いからは外した（作りもその決定のとおり）。
- **§7 のメモリ**: 目標「アイドル時の RSS 合計 150 MB 以下」は、何も無いページでも約 160〜170 MB になる（推測、「既知の限界」の測定）。RSS 合計のままにするか、phys_footprint（今は約 100 MB）で測るか。
- **K63 → 済み（fc551b8）**: PR をタスクの付帯情報 `pr` に保存（core の `task.setMeta`、DB に残る）。CLI で保存 → アプリを起動し直す → ソース管理を開かずにカードに `#7` が出た（確かめた後、消した）。
- **K62〜K64**（P6）ソース管理と PR・Issue を別の責務の crate に、GitHub は `gh`（トークンを持たない。PR の状態はメモリだけ）、差分のベースを記録に覚える（DB の版 7）。本物の GitHub で PR を作ることは、利用者の許可を受けて private のリポジトリで確かめた（「画面のロックが解けた後の確認」の節）。
- **K61**（P5-2）本物のエージェントで動かすのは、画面で「チャット」で作ったタスクだけ（デモ・プロジェクトのチャット・サイドチャットは偽のまま）。古い承認待ちは画面で取り消しとして見せる。**実物のエージェントで試すかどうか（アカウント・課金）も決めてほしい。**
- **K57〜K60**（P5-1）ACP は公式の Rust SDK を adapter のスレッドで動かす、承認の取り出し方（`command`・`cmd` だけ、読めない execute は人に聞く）、`paths` は作業フォルダからの相対、キーチェーンはまだ読まない。

- **K3** → **利用者が案 A に決めた。済み（c58fe06）**: 承認ルールの型を設定の側（`asterism-config` の `model/approval.rs`）にも同じ形で持ち、判定の型への詰め替えと判定は `asterism-core` の `approval::decide`。依存の表の例外は無くなった。2 つの型のスキーマが同じことは `asterism-core` の `tests/approval.rs` で固定。glob が書けるかの検証は config が `globset` で行う（`config validate` の警告はそのまま）。確かめたこと: スキーマと画面の型の生成物に差分なし、CLI の `config validate` が書けない glob を警告して終了コード 1、設定画面の「ルールを試す」で ask（制御記号を含むコマンド）・deny（グローバルの locked の 1 番）・allow（repo の 1 番）、エージェントの要求も locked のルールで自動で拒否（`by: auto`）。
- **K4** コマンドの説明の型を kernel に置いた（責務の crate が asterism-command に依存せずにコマンドを差し出すため）。
- **K8** コマンドの `when` はキーとパレットでだけ見る（直接実行・CLI では見ない）。
- **K9** P0 で core が持つのは並び順・対応済み・ID の一覧だけ（付帯情報は画面）。出どころは画面の `task.seed`。
- **K10** `task.markDone`（core）と `task.confirmDone`（画面、片付けの確認）の 2 つの ID。
- **K12** `file.open` の既定の開く先を Diff タブにした。
- **K15** タブの × は確認なしのまま（キー・パレット・タブ一覧からは確認あり）。→ P4-3 で改めた: 本物のシェルを止めるので、× も動いている途中のものは確認する。
- **K18〜K21** protocol の置き場、protocol 越しの登録は未実装、画面のコマンドは CLI から呼べない、`commands` はアプリが要る。
- **K22** CLI のサイドカーを build 専用の設定と `pnpm tauri` の入口スクリプトで入れる。
- **K23** パレットの行を、実行時に決まる引数の値（開いているタブ・プロファイル・レイアウト）からも作る。
- **K29** `tauri-specta` は今は入れない（rc のため）ことを推奨。材料あり。
- **K24〜K28**（P1）保存の port と組み立て、DB を開けないときはメモリで続ける、rusqlite は `bundled` なし、毎回丸ごと書く、付帯情報は中身を見ない JSON で保存。
- **K38・K39**（P2）メニューの中身は `layout.menus` に 1 行 1 テーブルで（行の when で出すか、コマンドの when で押せるか）、PLAN §3 の残りの設定の名前。
- **K40〜K42**（P2）設定の検索は `@modified`・`@layer:` を検索欄に書く形、分類ごとの「既定に戻す」は見出しとコメントを残して中身だけ消す、「TOML でコピー」は全階層を合わせた今の値。
- **K43**（P2）キーの重なりは 3 種類（上書きされている・2 段の 1 打目・when 違いの同じキー）。when の編集は書き込む階層の行だけ、ほかは「上書き」で写して足す。
- **K44**（P2）ユーザーコマンドは `terminal.commands.<名前>` に書き、画面のコマンド `user.<名前>`（新しいターミナルのタブで流す）。
- **K45**（P2）エージェント別の上書きは `agents.profiles.<名前>.overrides`。4 階層の後ろに同じ順で重ねる（どの階層の上書きも普通の値より強い）。
- **K46**（P2）配色テーマは `themes/<名前>.toml` を `appearance.color_theme` で選ぶ（テーマの明暗が `appearance.theme` より強い）。ファイルアイコンは組み込みの 3 つから。
- **K47**（P2）設定プロファイルはグローバル階層のファイルの差し替え（`profiles/<名前>.toml`）。選択は `profiles.toml`（`active` とリポジトリごと）。`.asterism.toml` には書かない。
- **K48**（P2）別ウィンドウの最後の大きさは、タブの配置の保存先にキー `@window/task` で（閉じたときに 1 回だけ書く）。
- **K49**（P3）ワークツリーのコマンドはパスとブランチを明示で受ける。分岐元は base_ref → HEAD → 空のブランチ。未 push は「このブランチにしかないコミット」。`~/.asterism` は ASTERISM_HOME。
- **K50・K51**（P3）タスクとワークツリーの対応は asterism-worktree が SQLite（版 6）に持ち、`TaskMarkedDone` の受け手が片付ける（失われる変更があれば消さず、戻り値と stderr に理由）。K35 を改めた。タスク階層の設定の置き場所は今のまま。
- **K52・K53**（P3）情報の区画のコマンドを `confirmRemove`・`confirmDelete` に改名。`core_run` は同期のまま、`worktree.*` だけ別スレッドの窓口。準備のコマンドは .app では PATH が短い（既知の限界）。
- **K57〜K59**（P5）会話の持ち主はバックエンドの 1 か所・ACP は公式 SDK（tokio なし）、`command` は `rawInput` の `command`/`cmd` だけ読み読めない execute は人に聞く、`paths` はワークツリーからの相対。
- **K54〜K56**（P4）ターミナルの責務の crate を足した（DESIGN の図に無い）、保存した command は明示で作った 1 回だけ流す、タブを閉じたときだけシェルを止める。
- **K37**（P1）起動し直した会話には、偽のエージェントを「続き」として（台本を流さずに）つなぐ。
- **K32〜K36**（P1。K35 は P3 の K50 で改めた）レイアウトは task の状態に JSON で、会話は asterism-session の追記だけの記録（承認の履歴は resolve の行）、起動し直したら当て直してエージェントは動かし直さない、ワークツリーは保存しない、会話は別ウィンドウと分け合わない。
- **K30・K31**（P1）プロジェクトを core に持たせた（イベントは 085b7e2 で足した）。画面のコマンドを `project.addFromFolder` / `project.confirmRemove` に改名。
- そのほか K1・K2・K5〜K7・K11・K13・K14・K16・K17。

### 次にやること

- P1 は、PLAN の永続化の項目のうち、プロジェクト・タスク・並び順・対応済み・レイアウト・会話（`session/update` に当たる記録）・承認履歴まで、core と DB に持たせた。ワークツリーは保存しない（K35、P3 で git から読む）。「できたら次へ」の 3 つのうち、再起動で残ることと、CLI で足したタスクが画面に入ることは CLI から確かめた。2 つのウィンドウの一致は、並び・対応済み・プロジェクトは core のイベントで配る作りだが、画面では確かめていない。会話は別ウィンドウと分け合わない（K36）。
- P2（設定の自由度）は、ユーザーの「止まらないで、と指示したはずですが」を受けて始め、PLAN の P2 の項目を一通り入れた（P2-1〜P2-10）。「できたら次へ」の「§3 の表の『設定にする』がすべて設定になり、設定画面から変えられる」は、6 つの項目とも設定になり、設定画面の欄（列挙の配列・表の配列の追加と並べ替え）で変えられることをブラウザで確かめた。「プロファイルを切り替えると、再起動なしで画面に反映される」は、ブラウザ（色と幅が変わる）とアプリ（CLI で切り替えると画面が読み直す）で確かめた。アプリの見た目は確かめていない。
- P3（git とワークツリー）は P3-1〜P3-3 まで進めた。「できたら次へ」の「新しいタスクを作ると本物のワークツリーができ、片付けで消える。一時リポジトリを使ったテストがある」は、テスト（Rust の一時リポジトリ、core を通した片付け）と、アプリに CLI からコマンドを送る確認で満たした。画面からタスクを作ってワークツリーができること・画面の片付けのポップアップから消えることは、画面がロック中で確かめていない。
- P3 の残り: 準備（`worktree.setup`）の失敗は今はコンソールに出すだけ（タスクの通知ができたらそこに出す）。
- P4（ターミナル（PTY））は P4-1〜P4-3 まで進めた。「できたら次へ」の「ターミナルのタブで zsh が動き、閉じる前の確認が本物の『動いている途中か』で出る」は、zsh が動くこと（CLI とアプリ。画面が開いたシェルが `terminal.list` に出る）と、busy が前面のコマンドから来ること（CLI の `terminal.list`、node のテスト）までを確かめた。画面での見た目・入力・確認のポップアップ・日本語 IME は、画面がロック中で確かめていない（DESIGN §8 の IME の確認は実物でしかできない）。
- P4 の残り: シェルが終わったときは「タブを閉じて開き直してください」と出すだけ。配置の適用で外れたタブのシェルは、片付けか終了まで動き続ける（K56）。
- P5（エージェント（ACP）と承認）は P5-2 まで（画面をバックエンドの会話につないだ。偽のエージェントで、画面から送る・承認に答える・起動し直すを確かめた）。**P5 の「できたら次へ」（Claude Code と Codex の 2 つで会話・承認・再起動後の再開）は、実物のエージェントを動かすかどうかの判断（アカウントと課金）を待つため飛ばした**（偽のエージェントでは全部確かめた）。次は: 実物での確認（利用者の判断が要る。アカウントと課金）、サイドチャットとプロジェクトのチャットをバックエンドに（K61）、キーチェーン（K60）、§7 の軽さ。
- P6（Diff・ソース管理・Issue）は P6-6 まで（バックエンド・画面・組み立て。差分・コミット・push は本物の git で、PR と Issue は偽の gh で確かめた）。「できたら次へ」の「タスクを作る → 会話 → Diff → コミット → PR」は、PR の部分（本物の GitHub）が判断待ち、画面での一通りの操作は画面のロックで見ていない。次は: 画面での Diff・ソース管理の確認、PR の状態を起動し直しても出す（K63）、Finder から起動したときの `gh`・`git` の PATH（K53）、P7。
- P7 は MCP の設定と受け渡し（P7-1）と Preview タブ（P7-2）まで。Preview は読み込みと「プレビューのページから IPC を呼べない」ことまで確かめ、重なりの見た目は画面のロックで見ていない。「できたら次へ」の「設定した MCP サーバーをエージェントが使える」は偽のエージェントで受け渡しまで確かめた（本物は判断待ち）。
- P8（フック・通知）は P8-2 まで。フックは本物の sh で確かめた。通知は、OS の通知と音を試していない（バッジの数は、ロックが解けた後に Dock の AX で確かめた）。次は: ~~画面のロックが解けたら Preview タブの重なりと、通知の見た目・バッジ~~（ロックが解けた後に見た。バッジは確かめ、OS の通知と音はまだ）。PLAN は P8 で終わり（その後は PLAN にない）。画面なしで進められる残り: サイドチャットとプロジェクトのチャットをバックエンドに（K61）、PR の状態を起動し直しても出す（K63）。キーチェーン（K60）は利用者のキーチェーンに触るので、判断を待つ。
- P1 の「できたら次へ」のうち、2 つのウィンドウの一致は画面で確かめていないまま。
- P0 の残り:
  - PATH へのリンク（.app の中の `asterism` を `/usr/local/bin` などへ）。
  - protocol 越しのコマンドとイベントの登録（プラグインの土台。K19）。PLAN P0 の項目だが、DESIGN §3.7「仕組みはまだ作らない」に合わせて封筒の形だけにした。
  - 朝の確認（上の 6 つ）で見つかったものの手直し。
- P1 を続ける前に決めてほしいこと: K3・K4・K8・K9、P1 で置いた K24〜K31（とくに K28 の付帯情報を中身を見ない JSON にしたこと、K30 のプロジェクトのイベントを足すか）、K29（tauri-specta）。

### 既知の限界

- DESIGN §7 の軽さ（測り直し。3644ac9 の release の .app、`p5-measure.sh`。通知のプラグイン・`unstable`・コマンドを 1 つずつ送る形（K66）が入った後）: アイドル時の RSS は本体 103 MB + WebKit 137 MB = 241 MB で、**目標の 150 MB 以下に届いていない**。起動からバックエンドが受け付けるまで 0.29 秒、画面が作業画面を描いた目安（画面が開いたシェル）まで 0.64 秒で、目標の 1 秒以内に入った（前の測定は 0.83 秒・1.39 秒・261 MB）。推測: 画面のロック中に測ったので、WebKit が描画を省いて速く・軽く出ている可能性がある。偽のエージェント 5 つに同時に送って全部のターンが終わるまで 0.06 秒。「5 体の並列ストリームで描画が詰まらない」は測れていない。
  - **メモリの内訳を調べた**（見回りの依頼。`mem-breakdown.sh`・`mem-runs.sh`・`mem-floor.sh`。どれも画面のロック中。ロックしていないときとの差は、ロックが解けなかったので測れていない）:
    - release の .app（1dd9f39）を 20 秒置いた RSS は、3 回とも ±1 MB で同じ: 本体 109 MB・WebContent 94〜95 MB・GPU 30 MB・Networking 10〜11 MB、合計 243〜245 MB。
    - macOS がアプリの使用量として数える phys_footprint（アクティビティモニタの「メモリ」）では、本体 32 MB・WebContent 46 MB・GPU 16 MB・Networking 6 MB で、合計は約 100 MB。RSS は、各プロセスが触ったシステムのフレームワーク（共有のページ）をプロセスごとに数えるので、合計すると重なって大きく出る。
    - 本体の malloc で使っている分は約 11 MB で、そのうち Rust などの非オブジェクトは 5.1 MB（`heap`）。本体の RSS の大部分は AppKit・WebKit のページ。WebContent の footprint の大きいものは WebKit Malloc 28 MB（JS と DOM）。画面の JS は 1 ファイル約 1 MB（xterm 約 340 KB など）。
    - 床: 同じ本体（debug）に何も無いページを出すと、本体 125 MB・GPU 18 MB・WebContent 29 MB・Networking 14 MB で、合計 188 MB。推測: release の本体（約 105〜109 MB）に置き換えても、何も無いページで約 160〜170 MB になり、DESIGN §7 の「アイドル時の RSS 合計 150 MB 以下」は、WKWebView を使う作りの床より下にある。画面（JS・DOM）が足している分は、WebContent で約 65 MB、GPU で約 12 MB。
    - 試したこと: 設定の画面を開いたときに読み込む形にした（JS は 40 KB しか減らない）ので、測らずに戻した。「作った画面を同じ方法で出して床と比べる」は、静的なサーバーから画面の JS が読み込まれず（`GET /` だけが約 3 秒ごとに来た）、比べられなかった。やり方を 3 通り変えたので、コードは直さずに止めた。
    - 決めてほしいこと: §7 のメモリの目標を「RSS 合計」のまま（床が目標より上）にするか、phys_footprint の合計で測るか（それなら今の約 100 MB で目標内）。画面の側を軽くするなら、WebContent の 65 MB の内訳（Web Inspector のメモリのタイムライン）を、画面のロックが解けた実物で取るのが次の一手。

- 同じタスクを別ウィンドウで開くと、会話は 2 つのウィンドウで別々（K36）。
- 起動し直した会話は、偽のエージェントの台本を流し直さない（K34・K37）。
- 7dd7a75 より前に画面で作ったタスク（DB に `meta` がないもの）は、再起動すると既定のエージェントで戻る。7dd7a75 からは付帯情報も残る。
- `task.remove` がないので、一覧から外したプロジェクトのタスクは DB に残る。同じ名前のプロジェクトを足し直すと戻ってくる。
- 同じ DB を 2 つのアプリが開くと、後に書いたほうが勝つ（二重起動を防ぐのはソケットの確認だけ）。

### 残したもの

- `target/ah/`（手での確認に使った `ASTERISM_HOME`。デモの設定・タスク・古い `asterism.sock`）。`target/` の下なので git には入らない。消してよい。
- `target/release/bundle/macos/Asterism.app`（5 段目でビルドしたもの）。
- `.git/info/exclude` に `.playwright-mcp/` を足した（Playwright の一時ファイルを git に入れないため）。
- `src-tauri/binaries/`（サイドカー）: 最後の `pnpm tauri build` で作り直したものがある（.gitignore 済み）。
- `target/ah/` の DB は版 6（P3 の release の確認で 5 から上がった。確認で足したタスク `web-app/persist-me`・`web-app/meta-survives`・`cli-tool/fix-login`・`web-app/refactor-api-2`・`web-app/fix-login-2` などと、その会話の記録・配置を含む）。
- `/tmp/asterism-cli-test-<番号>-config` / `-down` / `-up`（2 回分で 8 個）: クリーンな clone でテストを回したときに、テストが作った一時ディレクトリ（作業ツリーの外なので消していない。消してよい）。
- P4・P5 の確認に使った `ASTERISM_HOME`: `target/p4app`・`target/p5app`・`target/p52app`（`target/p52app` の設定は、`claude` のエージェントを偽のエージェントに向けてある）。
- P2・P3 の確認に使った `ASTERISM_HOME`: `target/p2t`・`target/p2a`・`target/p2p`・`target/p2p-repo`・`target/p2app`・`target/p3app`・`target/p3done`（`target/` の下なので git には入らない。消してよい）。
- スクラッチパッドの一時リポジトリ（`gitprobe/`・`p3/`・`p3d/`・`p3r/`。P3 の確認でワークツリーを作って消したもの。`p3d/` には残したワークツリー `wts/dirty` とブランチ `asterism/dirty` がある）。
- スクラッチパッドの `ci-clone/`（3.2 GB、clone とそのビルド）。セッションのスクラッチパッドなので、作業ツリーには入っていない。
- 止め残しのプロセス（`asterism-ade`、`tauri dev`、vite）はない（確認済み）。
- 実物の `~/.asterism`: **05 時 51 分ごろに `config.toml` へ 1 度書いて元に戻した（上の「まず知ってほしいこと」の一番上）。** それ以外は、戻した後に置いた印のファイルより後に変わったものが無いことを、コミットのたびに（`commit.sh`）確かめた。アプリも CLI も、`ASTERISM_HOME` を確認用のフォルダ（`target/` の下）に向けて動かした。ただし画面の localStorage は `ASTERISM_HOME` の外（`~/Library/WebKit/` の下）に書いた。
- 確認用のホーム（`target/` の下の `ah`・`p2*`・`p3*`・`p4app`・`p5app`・`p52app`）の設定を書き換えた: `agents.profiles.{claude,codex,gemini}` を偽のエージェント（`target/debug/fake-acp-agent`）に、`notifications.enabled = false`、`p52app` には `mcp.servers`（`web`・`codexonly`）と `agents.profiles.broken`。`target/` の下なので git には入らない。
- スクラッチパッドの一時リポジトリ: `p6/`（repo・wt・remote.git）、`p6g/`（`shop` と `shop-remote.git`。`shop/.asterism.toml` に `mcp.servers.shoponly` を書いた）、`p6link/`、`gh-empty/`（空の gh の設定）。セッションのスクラッチパッドなので作業ツリーには入らない。`target/p52app/worktrees/` に確認で作ったワークツリー（`shop/price-fix` など）が残っている。
