use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

/// 曜日
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// 定期実行の 1 件: 決めた時刻か間隔で、プロジェクトに新しいタスク（ワークツリー）を作り、エージェントに指示を実行させる。
/// アプリを開いている間だけ動く（閉じていた間の分は実行せず、次に開いたときに受信箱に「実行しなかった」と出す）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    /// 前回いつ実行したかを覚えるための ID（英数字・`-`・`_`）
    #[schemars(regex(pattern = r"^[A-Za-z0-9_-]+$"))]
    #[serde(deserialize_with = "id")]
    pub id: String,
    /// 名前（作るタスクの名前の頭）
    pub name: String,
    /// プロジェクト（リポジトリのフォルダの名前。サイドバーの表示名 `project.name` ではない）
    pub project: String,
    /// エージェント（agents.profiles のキー）
    pub agent: String,
    /// エージェントへの指示
    pub prompt: String,
    /// 毎日この時刻（`HH:MM`、24 時間）に実行する。`interval_minutes` とどちらか
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^([01][0-9]|2[0-3]):[0-5][0-9]$"))]
    pub time: Option<String>,
    /// `time` の曜日（空なら毎日）
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<Weekday>,
    /// この分数ごとに実行する（5 分以上）。`time` とどちらか
    #[serde(default, deserialize_with = "interval", skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 5))]
    pub interval_minutes: Option<u32>,
    /// 止めているときは false
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

// スキーマの制約（pattern・minimum）は補完にしか効かないので、読み込みでも確かめる（1 分ごとに動き続けないように）
fn id<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let s = String::deserialize(d)?;
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(D::Error::custom(format!("id は英数字・-・_ で書いてください: {s:?}")));
    }
    Ok(s)
}

fn interval<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    match Option::<u32>::deserialize(d)? {
        Some(m) if m < 5 => Err(D::Error::custom(format!("interval_minutes は 5 分以上にしてください: {m}"))),
        v => Ok(v),
    }
}

/// 定期実行
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Schedules {
    /// 定期実行の一覧（設定の「定期実行」で足す・止める・今すぐ実行）
    pub list: Vec<Schedule>,
}
