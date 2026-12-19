/// `asterism help` の文。
pub const USAGE: &str = "\
asterism — Asterism の CLI

使い方:
  asterism status                         アプリの起動状態を表示
  asterism commands [--json]              コマンドの一覧（--json で引数の JSON Schema も表示）
  asterism run <コマンド ID> [引数]       core のコマンドを実行
                                          引数は key=value の並びか、JSON のオブジェクト 1 つ
                                          例: asterism run task.markDone task=web-app/fix-login
  asterism hook <エージェント> <イベント>   エージェントの TUI のフック用（stdin をアプリへ渡す）
  asterism config get <キー> [--repo <パス>] [--task <プロジェクト>/<slug>] [--agent <名前>]
  asterism config set <キー> <値> [--layer global|repo|task] [--repo <パス>] [--task <プロジェクト>/<slug>]
  asterism config set <キー> --unset [...]   その階層の値を削除
  asterism config validate [--repo <パス>] [--task <プロジェクト>/<slug>] [--agent <名前>]
  asterism config schema                  設定の JSON Schema を表示
  asterism config profile [list]          設定プロファイルの一覧（使用中のものに *）
  asterism config profile use <名前>      使用する設定プロファイルを切り替え（default は config.toml）
  asterism config profile export <名前>   設定プロファイルのファイルを標準出力に書き出し
  asterism config profile bind <名前> --repo <パス>   プロジェクトに関連付け（--unset で解除）
  get・set・validate に --profile <名前> を付けると、その設定プロファイルで読み書きします
  asterism secret set <名前>               標準入力の 1 行をキーチェーンに保存（設定では keychain:<名前> と書く）
                                          項目はサービス asterism・アカウント <名前>。端末から入力した文字は表示しない
  asterism secret exec -- <コマンド> [引数]  環境変数の keychain:<名前> をキーチェーンの値に置き換えて起動（MCP サーバー用）

status・commands・run は起動中のアプリに接続します。config・secret はアプリなしで動きます。
設定の場所は ASTERISM_HOME（無ければ ~/.asterism）です。

終了コード: 0 成功 / 1 コマンドの失敗・設定の警告 / 2 使い方の誤り / 3 アプリが起動していない
";
