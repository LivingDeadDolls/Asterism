use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 曜日
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    /// 月
    Mon,
    /// 火
    Tue,
    /// 水
    Wed,
    /// 木
    Thu,
    /// 金
    Fri,
    /// 土
    Sat,
    /// 日
    Sun,
}

/// 決まった時刻か間隔で、プロジェクトに新しいタスク（ワークツリー）を作成し、エージェントに指示を実行させます。
/// アプリを開いている間だけ動きます（閉じていた間の分は実行せず、次に開いたときに受信箱に表示します）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    /// 前回の実行日時を記録するための ID です（英数字・`-`・`_`）。
    #[schemars(regex(pattern = r"^[A-Za-z0-9_-]+$"))]
    #[schemars(title = "ID")]
    pub id: String,
    /// 作成するタスクの名前の先頭に付けます。
    #[schemars(title = "名前")]
    pub name: String,
    /// プロジェクトのフォルダの名前です。サイドバーの表示名ではありません。
    #[schemars(title = "プロジェクト")]
    pub project: String,
    /// 使用するエージェントです。
    #[schemars(title = "エージェント")]
    pub agent: String,
    #[schemars(title = "指示")]
    pub prompt: String,
    /// 毎日この時刻（HH:MM、24 時間制）に実行します。「間隔」とどちらか一方を指定します。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^([01][0-9]|2[0-3]):[0-5][0-9]$"))]
    #[schemars(title = "時刻")]
    pub time: Option<String>,
    /// 「時刻」で実行する曜日です。すべてオフにすると毎日実行します。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(title = "曜日")]
    pub days: Vec<Weekday>,
    /// この分数ごとに実行します（5 分以上）。「時刻」とどちらか一方を指定します。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 5))]
    #[schemars(title = "間隔")]
    pub interval_minutes: Option<u32>,
    /// オフにすると実行しません。
    #[serde(default = "yes")]
    #[schemars(title = "有効")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

// 読み込みでは行を捨てない（捨てると、設定画面で足した書きかけの行が消えて直せない）。id の文字種と interval_minutes の下限は
// 画面と見張りが「動きません」として扱う（ui/src/domain/schedule-due.ts の scheduleProblem）。
// 時刻の範囲と、時刻と間隔の同時指定は、同じ判定で読み込みでも警告にする（schedule_check.rs）

/// 定期実行
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Schedules {
    /// 決まった時刻か間隔で新しいタスクを作成し、エージェントに指示を実行させます。アプリを開いている間だけ動きます。
    #[schemars(title = "定期実行")]
    pub list: Vec<Schedule>,
}
