//! リポジトリのフォルダを扱う adapter（git かどうか、アイコンの検出、ゴミ箱への移動、パスの実体）。

pub mod git;
mod github_avatar;
pub mod icon;
pub mod real_path;
pub mod trash;
