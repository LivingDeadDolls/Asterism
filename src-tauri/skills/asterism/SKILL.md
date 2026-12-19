---
name: asterism
description: Asterism（エージェントの開発環境のアプリ）のタスク・プロジェクト・ターミナルを、同梱の CLI で操作する。「Asterism のタスクに追加して」「Asterism のタスクを一覧して」「このタスクを対応済みにして」「Asterism のタスクを消して」と言われたとき、ほかのエージェント（Claude Code・Codex）に仕事を割り振って結果を待つとき、ターミナルの出力が止まるまで・特定の文字が出るまで待つとき、または環境変数 ASTERISM=1 のターミナル（Asterism の中）で、今のタスクやプロジェクトを調べたり変えたりするときに使う。
---
<!-- asterism-skill: Asterism が起動時に書き直すファイル。この行を消すと、以後は書き直さない -->

# Asterism を CLI で操作する

## CLI の場所

```
{{CLI}}
```

PATH には入っていないので、いつもこの絶対パスで呼ぶ（以下では `asterism` と書く）。`status`・`commands`・`run` は、起動している Asterism のアプリにつなぐ（アプリが起動していなければ終了コード 3）。

## Asterism のターミナルの中なら

Asterism のターミナルには、次の環境変数が入っている。今のタスクを聞かれたら、まずこれを見る。

| 変数 | 中身 |
|---|---|
| `ASTERISM` | `1`（Asterism のターミナルの中） |
| `ASTERISM_PROJECT` | プロジェクトの名前（例 `web-app`） |
| `ASTERISM_TASK` | タスクの ID（`<プロジェクト>/<slug>`。例 `web-app/fix-login`） |
| `ASTERISM_WORKTREE` | 作業フォルダ（ワークツリーかリポジトリ本体） |

## 呼び方

```
asterism status                          # 起動しているか
asterism commands                        # コマンドの一覧
asterism commands --json                 # 引数の JSON Schema まで
asterism run <コマンド ID> key=value ...  # 値は JSON として読めればその型、読めなければ文字列
asterism run <コマンド ID> '{"key": "value"}'  # JSON のオブジェクト 1 つでもよい
```

数・`true`・`null` に見える値を文字列として渡すときは、JSON の文字列にする（`title='"2024"'`）か、JSON のオブジェクトで渡す。

終了コード: 0 成功 / 1 コマンドの失敗 / 2 使い方の誤り / 3 アプリが起動していない。結果は JSON で標準出力に出る。

## よく使うコマンド

| ID | 引数 | すること |
|---|---|---|
| `task.list` | なし | タスクの一覧（`id`・`project`・`title`・`done`） |
| `task.add` | `project`、`title`、`slug`（省略可。英小文字・数字・`-`） | タスクを追加。ID は `<project>/<slug>`（重なれば番号が付く） |
| `task.markDone` | `task`、`cleanup`（省略可: `none` / `worktree` / `worktreeAndBranch`） | 対応済みにする（クリーンアップを選べる） |
| `task.reopen` | `task` | 未対応に戻す |
| `task.remove` | `task` | 一覧から削除（ワークツリーとブランチは残る） |
| `task.move` | `task`、`to` | 並べ替える（`to` の位置へ） |
| `project.list` | なし | プロジェクトの一覧（`name`・`root`） |
| `project.add` | `root`（絶対パス） | プロジェクトを追加 |
| `terminal.list` | なし | 開いているターミナル（タスク・前面のコマンド・エージェントの状態） |
| `worktree.get` | `task` | タスクのワークツリーの場所・ブランチ |
| `scm.status` | `path`（作業フォルダの絶対パス） | ブランチ・変更・コミット |
| `scm.search` | `path`、`query` | 作業フォルダのファイルの中身から文字列を検索（大文字小文字を区別しない） |
| `terminal.ports` | `task` | そのタスクのターミナルから起動したサーバーが待ち受けているポート |

ほかのコマンドと引数は `asterism commands --json` で確かめる。

## 例

```sh
# 今のプロジェクトにタスクを追加する（Asterism のターミナルの中）
asterism run task.add project="$ASTERISM_PROJECT" title="ログイン画面の文言を直す"

# プロジェクトを指定して追加する（slug も決める）
asterism run task.add project=web-app title="CSV の出力を速くする" slug=faster-csv

# 一覧から、まだ対応済みでないものを見る
asterism run task.list | jq '.[] | select(.done | not) | .id'

# 今のタスクを対応済みにする（ワークツリーとブランチも削除する）
asterism run task.markDone task="$ASTERISM_TASK" cleanup=worktreeAndBranch

# タスクを削除する
asterism run task.remove task=web-app/faster-csv
```

## ほかのエージェントに仕事を割り振る

同じタスクのワークツリーで、別のエージェントの TUI を新しいタブで起動し、指示を送り、ターンが終わるのを待って、出力を読む。権限のモードはそのタスクの設定（承認モード）で決まる（呼ぶ側からは変えられない）。

```sh
# 起動（最初の指示つき）。返す terminal と turn を待つときに使う
asterism run agent.launch task="$ASTERISM_TASK" agent=codex prompt="tests/ の落ちているテストを直して"
# => {"terminal":"t12","panel":"agent-...","turn":0}

# ターンが終わるまで待つ（timeoutMs は必須、1 時間まで）
asterism run agent.wait terminal=t12 afterTurn=0 timeoutMs=1800000
# => {"outcome":"done","turn":1}
#    outcome: done（ターンが終わって入力待ち）/ waiting（承認待ち。message に中身）/ ended（終わった）/ timeout

# 出力の末尾を読む
asterism run terminal.read id=t12 maxBytes=20000

# 続けて指示を送り、また待つ（返った turn を afterTurn に渡す）
asterism run agent.prompt terminal=t12 text="修正の要点を 3 行でまとめて"
# => {"turn":1}
asterism run agent.wait terminal=t12 afterTurn=1 timeoutMs=600000
```

- `waiting` が返ったら、人の承認を待っている。勝手に答えず、利用者に知らせる。
- チャット（ACP）の会話に送るのは `agent.send`（`session`・`text`）で、ターミナルの TUI とは別。

## ターミナルの出力を待つ

```sh
# 呼んだ後の出力に「Compiled」が出るまで（最大 2 分）
asterism run terminal.wait id=t3 pattern=Compiled timeoutMs=120000
# 出力が 3 秒止まるまで
asterism run terminal.wait id=t3 idleMs=3000 timeoutMs=60000
# => {"reason":"pattern"|"idle"|"exited"|"timeout","output":"<待ち始めた後の出力>"}
```

ターミナルの ID は `asterism run terminal.list`（自分のは環境変数 `ASTERISM_TERMINAL`）。

## 注意

- `task.add` で追加したタスクは、サイドバーにすぐ出る。ワークツリーは作らない（作るのは画面のタスク作成）。
- 削除する操作（`task.remove`、`task.markDone` の `cleanup`）は、頼まれたときだけ使う。
