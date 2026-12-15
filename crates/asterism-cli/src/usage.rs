/// `asterism help` の文。
pub const USAGE: &str = "\
asterism — Asterism の CLI

使い方:
  asterism status                         アプリが起動しているか
  asterism commands [--json]              コマンドの一覧（--json は引数の JSON Schema まで）
  asterism run <コマンド ID> [引数]       core のコマンドを実行する
                                          引数は key=value の並びか、JSON のオブジェクト 1 つ
                                          例: asterism run task.markDone task=web-app/fix-login
  asterism config get <キー> [--repo <パス>] [--task <slug>] [--agent <名前>]
  asterism config set <キー> <値> [--layer global|repo|task] [--repo <パス>] [--task <slug>]
  asterism config set <キー> --unset [...]   その階層の値を消す
  asterism config validate [--repo <パス>] [--task <slug>] [--agent <名前>]
  asterism config schema                  設定の JSON Schema

status・commands・run は起動中のアプリにつなぐ。config はアプリなしで動く。
設定の場所は ASTERISM_HOME（なければ ~/.asterism）。

終了コード: 0 成功 / 1 コマンドの失敗・設定の警告 / 2 使い方の誤り / 3 アプリが起動していない
";
