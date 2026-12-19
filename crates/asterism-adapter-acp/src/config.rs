//! 選んだモデルと推論の強さを、エージェントが出した設定の選択肢（ACP の `configOptions`）に当てる（`session/set_config_option`）。
//! 選択肢に無い値は送らずに、会話に理由を出す（黙って既定で動かさない）。値の読み替え（`xhigh` → `high` など）はしない。

use agent_client_protocol::{
    Agent,
    v1::{
        ConnectionTo,
        schema::{
            SessionConfigKind, SessionConfigOption, SessionConfigOptionCategory, SessionConfigSelect,
            SessionConfigSelectOptions, SetSessionConfigOptionRequest,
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

/// `category` を出さないエージェント向けに、種類ごとに探す ID（実物のアダプタの ID: Claude は `model`・`effort`、Codex は `model`・`reasoning_effort`）
fn known_ids(category: &SessionConfigOptionCategory) -> &'static [&'static str] {
    match category {
        SessionConfigOptionCategory::Model => &["model"],
        SessionConfigOptionCategory::ThoughtLevel => &["effort", "reasoning_effort"],
        _ => &[],
    }
}

fn as_select(o: &SessionConfigOption) -> Option<(&SessionConfigOption, &SessionConfigSelect)> {
    match &o.kind {
        SessionConfigKind::Select(s) => Some((o, s)),
        _ => None,
    }
}

fn plan(options: &[SessionConfigOption], category: &SessionConfigOptionCategory, want: &str) -> Plan {
    // ACP では category は画面のためのもので、正しさに使ってはいけない。category で見つからなければ ID で探す
    let found = options
        .iter()
        .filter(|o| o.category.as_ref() == Some(category))
        .find_map(as_select)
        .or_else(|| options.iter().filter(|o| known_ids(category).contains(&&*o.id.0)).find_map(as_select));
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

/// 当てた返事のあと、次の判定に使う一覧。ACP では返事にすべての設定と今の値が入る（モデルを変えると推論の強さの選択肢が変わる）。
/// 失敗したら値は変わっていないので前の一覧のまま。一覧が空（返さないエージェント。形が崩れていても SDK は空にする）も前の一覧のまま
/// （古い選択肢で送ってしまっても、エージェントが断れば知らせが出る。空で判定すると推論の強さを黙って当てない）。
fn after_set(prev: Vec<SessionConfigOption>, reply: Option<Vec<SessionConfigOption>>) -> Vec<SessionConfigOption> {
    reply.filter(|r| !r.is_empty()).unwrap_or(prev)
}

/// `options` は `session/new`・`session/load` の返事の `configOptions`。モデルを当てたら、その返事の一覧で推論の強さを判定する。
/// 当てられなかったものは `Notice` で知らせる（会話は続ける）。
/// 戻した会話（`loaded`）では知らせない（新しいセッションのときに記録に書いてあり、起動し直すたびに増やさない）。
pub(crate) async fn apply(
    cx: &ConnectionTo<Agent>,
    session: &str,
    mut options: Vec<SessionConfigOption>,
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
        let notice = match plan(&options, &category, want) {
            Plan::Already => None,
            Plan::Set(id, value) => {
                let reply = cx
                    .send_request(SetSessionConfigOptionRequest::new(session.to_string(), id, value.as_str()))
                    .block_task()
                    .await;
                let notice = reply.as_ref().err().map(|e| format!("{label}を {want} にできませんでした: {e}"));
                options = after_set(options, reply.ok().map(|r| r.config_options));
                notice
            }
            other => unapplied(other, label, want),
        };
        if let Some(n) = notice.filter(|_| !loaded) {
            sink(AgentEvent::Notice(n));
        }
    }
}

/// 送らずに済ませた当て方の知らせ。対応の有無は session/new の返事まで分からず、タスクを作るときに選べなくはできないので、知らせる
/// （推論の強さは選ばなくても既定の値が付くため、対応しないエージェントでは新しいセッションのたびに出る）
fn unapplied(plan: Plan, label: &str, want: &str) -> Option<String> {
    match plan {
        Plan::Set(..) | Plan::Already => None,
        Plan::NoOption => {
            Some(format!("このエージェントは{label}を選べません。{want} ではなく、エージェントの既定で動きます"))
        }
        Plan::NotOffered(current, values) => Some(format!(
            "このエージェントでは{label}に {want} を選べません（選べるもの: {}）。{current} のまま動きます",
            values.join(", ")
        )),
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

    #[test]
    fn options_without_a_category_are_found_by_the_ids_real_adapters_use() {
        let bare = |id: &str, current: &str, values: &[&str]| {
            let mut o = select(id, SessionConfigOptionCategory::Model, current, values);
            o.category = None;
            o
        };
        let options = [bare("model", "small", &["small", "large"]), bare("reasoning_effort", "low", &["low", "high"])];
        assert_eq!(
            plan(&options, &SessionConfigOptionCategory::Model, "large"),
            Plan::Set("model".into(), "large".into())
        );
        assert_eq!(
            plan(&options, &SessionConfigOptionCategory::ThoughtLevel, "high"),
            Plan::Set("reasoning_effort".into(), "high".into())
        );
        let claude = [bare("effort", "low", &["low", "max"])];
        assert_eq!(
            plan(&claude, &SessionConfigOptionCategory::ThoughtLevel, "max"),
            Plan::Set("effort".into(), "max".into())
        );
    }

    #[test]
    fn an_effort_the_agent_has_no_option_for_is_noticed() {
        let options = [select("model", SessionConfigOptionCategory::Model, "small", &["small"])];
        let effort = plan(&options, &SessionConfigOptionCategory::ThoughtLevel, "high");
        let notice = unapplied(effort, "推論の強さ", "high").unwrap();
        assert!(notice.contains("推論の強さを選べません") && notice.contains("high"), "{notice}");
        assert_eq!(unapplied(Plan::Already, "推論の強さ", "high"), None);
    }

    #[test]
    fn a_failed_or_empty_reply_keeps_the_previous_options() {
        let before = vec![select("effort", SessionConfigOptionCategory::ThoughtLevel, "low", &["low"])];
        let after = vec![select("effort", SessionConfigOptionCategory::ThoughtLevel, "high", &["high"])];
        assert_eq!(after_set(before.clone(), Some(after.clone())), after, "返事の一覧で判定し直す");
        assert_eq!(after_set(before.clone(), None), before, "失敗したら値は変わっていない");
        assert_eq!(after_set(before.clone(), Some(vec![])), before, "一覧を返さないエージェント");
    }
}
