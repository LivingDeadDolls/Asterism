//! コマンドの登録・引数（JSON Schema）・`when` 式。コマンドの中身は知らない（DESIGN §3.2 の 4）。
//! 引数の検証は、受け取る側が型つきの struct に serde で読むことで行う。スキーマは説明として出すだけ。

pub mod id;
pub mod registry;
pub mod when;
