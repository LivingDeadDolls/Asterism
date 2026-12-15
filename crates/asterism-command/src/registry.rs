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

    /// 処理を取り出す。`when` が成り立たなければ Disabled。登録簿のロックを持ったまま処理を呼ばないために分けている。
    pub fn resolve(&self, id: &str, ctx: &when::Context) -> Result<Handler, CommandError> {
        let (spec, handler) = self
            .entries
            .get(id)
            .ok_or_else(|| CommandError::new(ErrorCode::NotFound, format!("コマンド `{id}` は登録されていない")))?;
        if let Some(w) = &spec.when
            && !when::evaluate(w, ctx).unwrap_or(false)
        {
            return Err(CommandError::new(ErrorCode::Disabled, format!("`{id}` は今は実行できない（when: {w}）")));
        }
        Ok(handler.clone())
    }

    /// 取り出して実行する。
    pub fn run(&self, id: &str, args: Value, ctx: &when::Context) -> CommandOutcome {
        self.resolve(id, ctx)?(args)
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
        Arc::new(|args| Ok(args))
    }

    #[test]
    fn runs_registered_commands_with_json_args() {
        let mut r = Registry::default();
        r.register(spec("demo.echo", None), echo()).unwrap();
        assert_eq!(r.run("demo.echo", json!({"n": 1}), &Default::default()), Ok(json!({"n": 1})));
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
    fn unknown_and_disabled_commands_are_errors() {
        let mut r = Registry::default();
        r.register(spec("approval.allow", Some("approvalPending")), echo()).unwrap();
        assert_eq!(r.run("nope.x", json!({}), &Default::default()).unwrap_err().code, ErrorCode::NotFound);
        assert_eq!(r.run("approval.allow", json!({}), &Default::default()).unwrap_err().code, ErrorCode::Disabled);
        let ctx = json!({"approvalPending": true}).as_object().unwrap().clone();
        assert!(r.run("approval.allow", json!({}), &ctx).is_ok());
    }

    #[test]
    fn unregister_removes_the_command() {
        let mut r = Registry::default();
        r.register(spec("demo.echo", None), echo()).unwrap();
        assert!(r.unregister("demo.echo"));
        assert!(r.specs().is_empty());
    }
}
