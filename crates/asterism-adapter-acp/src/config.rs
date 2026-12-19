//! 選んだモデルと推論の強さを、エージェントが出した設定の選択肢（ACP の `configOptions`）に当てる（`session/set_config_option`）。
//! 選択肢に無い値は送らずに、会話に理由を出す（黙って既定で動かさない）。値の読み替え（`xhigh` → `high` など）はしない。

use agent_client_protocol::{
    Agent,
    v1::{
        ConnectionTo,
        schema::{
            SessionConfigKind, SessionConfigOption, SessionConfigOptionCategory, SessionConfigSelectOptions,
            SetSessionConfigOptionRequest,
        },
    },
};
use asterism_session::agent::{AgentEvent, AgentSink};

/// 1 つの設定の当て方。
#[derive(Debug, PartialEq)]
enum Plan {
    /// 送る（設定の ID と値）
    Set(String, String),
    /// もうその値になっている
    Already,
    /// エージェントがその種類の設定を出していない
    NoOption,
    /// 種類はあるが、選んだ値が選択肢に無い（今の値と、選べる値）
    NotOffered(String, Vec<String>),
}

fn plan(options: &[SessionConfigOption], category: &SessionConfigOptionCategory, want: &str) -> Plan {
    let found = options.iter().filter(|o| o.category.as_ref() == Some(category)).find_map(|o| match &o.kind {
        SessionConfigKind::Select(s) => Some((o, s)),
        _ => None,
    });
    let Some((option, select)) = found else { return Plan::NoOption };
    let values: Vec<String> = match &select.options {
        SessionConfigSelectOptions::Ungrouped(v) => v.iter().map(|c| c.value.0.to_string()).collect(),
        SessionConfigSelectOptions::Grouped(g) => {
            g.iter().flat_map(|g| &g.options).map(|c| c.value.0.to_string()).collect()
        }
        _ => vec![],
    };
    if &*select.current_value.0 == want {
        Plan::Already
    } else if values.iter().any(|v| v == want) {
        Plan::Set(option.id.0.to_string(), want.into())
    } else {
        Plan::NotOffered(select.current_value.0.to_string(), values)
    }
}

/// `options` は `session/new`・`session/load` の返事の `configOptions`。当てられなかったものは `Notice` で知らせる（会話は続ける）。
/// 戻した会話（`loaded`）では知らせない（新しいセッションのときに記録に書いてあり、起動し直すたびに増やさない）。
pub(crate) async fn apply(
    cx: &ConnectionTo<Agent>,
    session: &str,
    options: &[SessionConfigOption],
    model: Option<&str>,
    effort: Option<&str>,
    loaded: bool,
    sink: &AgentSink,
) {
    let wants = [
        (SessionConfigOptionCategory::Model, "モデル", model),
        (SessionConfigOptionCategory::ThoughtLevel, "推論の強さ", effort),
    ];
    for (category, label, want) in wants {
        let Some(want) = want else { continue };
        let notice = match plan(options, &category, want) {
            Plan::Already => None,
            Plan::Set(id, value) => cx
                .send_request(SetSessionConfigOptionRequest::new(session.to_string(), id, value.as_str()))
                .block_task()
                .await
                .err()
                .map(|e| format!("{label}を {want} にできませんでした: {e}")),
            // 推論の強さはタスクを作るときに必ず値が付く（既定は設定の値）ので、設定を出さないエージェントでは黙って任せる
            Plan::NoOption if category == SessionConfigOptionCategory::ThoughtLevel => None,
            Plan::NoOption => {
                Some(format!("このエージェントは{label}を選べません。{want} ではなく、エージェントの既定で動きます"))
            }
            Plan::NotOffered(current, values) => Some(format!(
                "このエージェントでは{label}に {want} を選べません（選べるもの: {}）。{current} のまま動きます",
                values.join(", ")
            )),
        };
        if let Some(n) = notice.filter(|_| !loaded) {
            sink(AgentEvent::Notice(n));
        }
    }
}

#[cfg(test)]
mod tests {
    use agent_client_protocol::v1::schema::SessionConfigSelectOption;

    use super::*;

    fn select(id: &str, category: SessionConfigOptionCategory, current: &str, values: &[&str]) -> SessionConfigOption {
        let options: Vec<_> =
            values.iter().map(|v| SessionConfigSelectOption::new(v.to_string(), v.to_string())).collect();
        SessionConfigOption::select(id.to_string(), id.to_string(), current.to_string(), options).category(category)
    }

    #[test]
    fn only_values_the_agent_offers_are_sent() {
        let options = [
            select("model", SessionConfigOptionCategory::Model, "small", &["small", "large"]),
            select("effort", SessionConfigOptionCategory::ThoughtLevel, "low", &["low", "high"]),
        ];
        let model = SessionConfigOptionCategory::Model;
        assert_eq!(plan(&options, &model, "large"), Plan::Set("model".into(), "large".into()));
        assert_eq!(plan(&options, &model, "small"), Plan::Already);
        assert_eq!(
            plan(&options, &SessionConfigOptionCategory::ThoughtLevel, "xhigh"),
            Plan::NotOffered("low".into(), vec!["low".into(), "high".into()]),
            "読み替えない"
        );
        assert_eq!(plan(&options[1..], &model, "large"), Plan::NoOption);
    }
}
