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

/// 定期実行の 1 件: 決めた時刻か間隔で、プロジェクトに新しいタスク（ワークツリー）を作り、エージェントに指示を実行させる。
/// アプリを開いている間だけ動く（閉じていた間の分は実行せず、次に開いたときに受信箱に「実行しなかった」と出す）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    /// 前回いつ実行したかを覚えるための ID（英数字・`-`・`_`）
    #[schemars(regex(pattern = r"^[A-Za-z0-9_-]+$"))]
    #[schemars(title = "ID")]
    pub id: String,
    /// 名前（作るタスクの名前の頭）
    #[schemars(title = "名前")]
    pub name: String,
    /// プロジェクト（リポジトリのフォルダの名前。サイドバーの表示名 `project.name` ではない）
    #[schemars(title = "プロジェクト")]
    pub project: String,
    /// エージェント（agents.profiles のキー）
    #[schemars(title = "エージェント")]
    pub agent: String,
    /// エージェントへの指示
    #[schemars(title = "指示")]
    pub prompt: String,
    /// 毎日この時刻（`HH:MM`、24 時間）に実行する。`interval_minutes` とどちらか
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^([01][0-9]|2[0-3]):[0-5][0-9]$"))]
    #[schemars(title = "時刻")]
    pub time: Option<String>,
    /// `time` の曜日（空なら毎日）
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(title = "曜日")]
    pub days: Vec<Weekday>,
    /// この分数ごとに実行する（5 分以上）。`time` とどちらか
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 5))]
    #[schemars(title = "間隔（分）")]
    pub interval_minutes: Option<u32>,
    /// 止めているときは false
    #[serde(default = "yes")]
    #[schemars(title = "使う")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

// id の文字種と interval_minutes の下限は、読み込みでは確かめない（捨てると、設定画面で足した書きかけの行が消えて直せない）。
// 画面と見張りが「動きません」として扱う（ui/src/domain/schedule-due.ts の scheduleProblem）

/// 定期実行
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Schedules {
    /// 定期実行の一覧（設定の「定期実行」で足す・止める・今すぐ実行）
    #[schemars(title = "定期実行")]
    pub list: Vec<Schedule>,
}
