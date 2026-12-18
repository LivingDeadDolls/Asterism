/// `asterism help` の文。
pub const USAGE: &str = "\
asterism — Asterism の CLI

使い方:
  asterism status                         アプリが起動しているか
  asterism commands [--json]              コマンドの一覧（--json は引数の JSON Schema まで）
  asterism run <コマンド ID> [引数]       core のコマンドを実行する
                                          引数は key=value の並びか、JSON のオブジェクト 1 つ
                                          例: asterism run task.markDone task=web-app/fix-login
  asterism hook <エージェント> <イベント>   エージェントの TUI のフックから呼ばれる（stdin をアプリへ渡す）
  asterism config get <キー> [--repo <パス>] [--task <slug>] [--agent <名前>]
  asterism config set <キー> <値> [--layer global|repo|task] [--repo <パス>] [--task <slug>]
  asterism config set <キー> --unset [...]   その階層の値を消す
  asterism config validate [--repo <パス>] [--task <slug>] [--agent <名前>]
  asterism config schema                  設定の JSON Schema
  asterism config profile [list]          設定プロファイルの一覧（今のものに *）
  asterism config profile use <名前>      今の設定プロファイルを変える（default は config.toml）
  asterism config profile export <名前>   設定プロファイルのファイルを標準出力に出す
  asterism config profile bind <名前> --repo <パス>   リポジトリに結び付ける（--unset で外す）
  get・set・validate に --profile <名前> を付けると、その設定プロファイルで読み書きする
  asterism secret set <名前>               標準入力の 1 行を、キーチェーンに書く（設定では keychain:<名前> と書く）
                                          項目はサービス asterism・アカウント <名前>。端末から打つと画面に出ない
  asterism secret exec -- <コマンド> [引数]  環境変数の keychain:<名前> をキーチェーンの値にして起動する（MCP サーバー用）

status・commands・run は起動中のアプリにつなぐ。config・secret はアプリなしで動く。
設定の場所は ASTERISM_HOME（なければ ~/.asterism）。

終了コード: 0 成功 / 1 コマンドの失敗・設定の警告 / 2 使い方の誤り / 3 アプリが起動していない
";
