//! フロントから呼ぶ窓口。1 コマンド 1 ファイル。中身は crate に委ねる。

pub mod agent_attach;
pub mod approval_decide;
pub mod config_open;
pub mod config_profile_bind;
pub mod config_profile_export;
pub mod config_profile_use;
pub mod config_profiles;
pub mod config_schema;
pub mod config_set;
pub mod config_snapshot;
pub mod core_commands;
pub mod core_run;
pub mod custom_css_read;
pub mod git_available;
pub mod open_url;
pub mod paste_image_save;
pub mod path_resolve;
pub mod preview;
pub mod project_trash;
pub mod repo_branch;
pub mod repo_git_init;
pub mod repo_icon;
pub mod repo_is_git;
pub mod task_window;
pub mod terminal_attach;
pub mod themes_list;
