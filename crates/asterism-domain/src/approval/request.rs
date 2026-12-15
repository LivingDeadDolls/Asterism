use serde::{Deserialize, Serialize};

/// ACP の `session/request_permission` から取り出した、判定に使う値。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PermissionRequest {
    pub agent: String,
    pub kind: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub paths: Vec<String>,
}
