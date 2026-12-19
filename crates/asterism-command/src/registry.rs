use std::{collections::BTreeMap, sync::Arc};

use asterism_kernel::{
    command::{CommandOutcome, CommandSpec},
    error::{CommandError, ErrorCode},
};
use serde_json::Value;

use crate::{id::is_valid_id, when};

/// コマンドの処理。引数は JSON、結果も JSON（protocol 越しの登録も同じ形で載せる。DESIGN §3.7）。
pub type Handler = Arc<dyn Fn(Value) -> CommandOutcome + Send + Sync>;

/// コマンドの登録簿。中身（何をするか）は知らず、ID・説明・処理の対応だけを持つ。
#[derive(Default)]
pub struct Registry {
    entries: BTreeMap<String, (CommandSpec, Handler)>,
}

/// 登録できなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterError {
    InvalidId(String),
    Duplicate(String),
    InvalidWhen { id: String, error: String },
}

impl std::fmt::Display for RegisterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId(id) => write!(f, "コマンド ID `{id}` に名前空間がない（`<名前空間>.<名前>` で書く）"),
            Self::Duplicate(id) => write!(f, "コマンド ID `{id}` はもう登録されている"),
            Self::InvalidWhen { id, error } => write!(f, "`{id}` の when 式を読めない: {error}"),
        }
    }
}

impl Registry {
    pub fn register(&mut self, spec: CommandSpec, handler: Handler) -> Result<(), RegisterError> {
        if !is_valid_id(&spec.id) {
            return Err(RegisterError::InvalidId(spec.id));
        }
        if self.entries.contains_key(&spec.id) {
            return Err(RegisterError::Duplicate(spec.id));
        }
        if let Some(w) = &spec.when {
            when::validate(w).map_err(|e| RegisterError::InvalidWhen { id: spec.id.clone(), error: e.to_string() })?;
        }
        self.entries.insert(spec.id.clone(), (spec, handler));
        Ok(())
    }

    /// 登録を外す（外から登録したものが切れたときなど）。あったら true。
    pub fn unregister(&mut self, id: &str) -> bool {
        self.entries.remove(id).is_some()
    }

    /// ID の順に並べた説明の一覧。
    pub fn specs(&self) -> Vec<CommandSpec> {
        self.entries.values().map(|(s, _)| s.clone()).collect()
    }

    /// 処理を取り出す。登録簿のロックを持ったまま処理を呼ばないために分けている。
    /// コマンドの `when` はここでは見ない。見るのはキー割り当てとパレット（`enabled`）だけで、
    /// CLI・ボタン・ほかのコマンドから直接呼ぶときは見ない（VS Code の executeCommand と同じ）。
    pub fn resolve(&self, id: &str) -> Result<Handler, CommandError> {
        let (_, handler) = self
            .entries
            .get(id)
            .ok_or_else(|| CommandError::new(ErrorCode::NotFound, format!("コマンド `{id}` は登録されていません")))?;
        Ok(handler.clone())
    }

    /// 取り出して実行する。
    pub fn run(&self, id: &str, args: Value) -> CommandOutcome {
        self.resolve(id)?(args)
    }

    /// 今の文脈で `when` が成り立つか（パレットに出す・キーで実行するかの判断）。登録されていなければ false。
    pub fn enabled(&self, id: &str, ctx: &when::Context) -> bool {
        self.entries
            .get(id)
            .is_some_and(|(spec, _)| spec.when.as_deref().is_none_or(|w| when::evaluate(w, ctx).unwrap_or(false)))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn spec(id: &str, when: Option<&str>) -> CommandSpec {
        CommandSpec {
            id: id.into(),
            title: id.into(),
            args: json!({"type": "object"}),
            when: when.map(Into::into),
            hidden: false,
        }
    }

    fn echo() -> Handler {
        Arc::new(Ok)
    }

    #[test]
    fn runs_registered_commands_with_json_args() {
        let mut r = Registry::default();
        r.register(spec("demo.echo", None), echo()).unwrap();
        assert_eq!(r.run("demo.echo", json!({"n": 1})), Ok(json!({"n": 1})));
    }

    #[test]
    fn rejects_bad_ids_duplicates_and_broken_when() {
        let mut r = Registry::default();
        assert_eq!(r.register(spec("echo", None), echo()), Err(RegisterError::InvalidId("echo".into())));
        r.register(spec("demo.echo", None), echo()).unwrap();
        assert_eq!(r.register(spec("demo.echo", None), echo()), Err(RegisterError::Duplicate("demo.echo".into())));
        assert!(matches!(r.register(spec("demo.x", Some("a &&")), echo()), Err(RegisterError::InvalidWhen { .. })));
    }

    #[test]
    fn unknown_commands_are_errors_and_when_only_gates_enabled() {
        let mut r = Registry::default();
        r.register(spec("approval.allow", Some("approvalPending")), echo()).unwrap();
        assert_eq!(r.run("nope.x", json!({})).unwrap_err().code, ErrorCode::NotFound);
        assert!(!r.enabled("approval.allow", &Default::default()));
        let ctx = json!({"approvalPending": true}).as_object().unwrap().clone();
        assert!(r.enabled("approval.allow", &ctx));
        // 直接の実行では when を見ない
        assert!(r.run("approval.allow", json!({})).is_ok());
        assert!(!r.enabled("nope.x", &ctx));
    }

    #[test]
    fn unregister_removes_the_command() {
        let mut r = Registry::default();
        r.register(spec("demo.echo", None), echo()).unwrap();
        assert!(r.unregister("demo.echo"));
        assert!(r.specs().is_empty());
    }
}
