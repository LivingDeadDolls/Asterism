/// 終了コード。スクリプトやエージェントが見分けられるように分ける。
pub const OK: i32 = 0;
/// コマンドが失敗した・設定に警告がある
pub const FAILED: i32 = 1;
/// 使い方の誤り
pub const USAGE: i32 = 2;
/// アプリ（Asterism.app）が起動していない・つながらない
pub const NOT_RUNNING: i32 = 3;
