//! 定期実行の、読み込んでも動かない行の警告（行は捨てない。設定画面で書きかけの行を直せるように）。
//! 判定は画面の scheduleProblem（ui/src/domain/schedule-due.ts）とそろえる。

use crate::{
    model::schedules::Schedule,
    provenance::{Provenance, is_under},
    warning::ConfigWarning,
};

pub(crate) fn schedule_warnings(list: &[Schedule], prov: &Provenance) -> Vec<ConfigWarning> {
    list.iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let message = problem(s)?;
            // 項目（`.time`）まで書く。`schedules.list[i]` の形は、画面が「捨てた要素」として番号を数えるため
            let path = format!("schedules.list[{i}].time");
            let layer = prov.iter().filter(|(k, _)| is_under(k, &path) || is_under(&path, k)).map(|(_, l)| *l).max();
            Some(ConfigWarning { layer, path, message: format!("この定期実行は動きません: {message}") })
        })
        .collect()
}

fn problem(s: &Schedule) -> Option<&'static str> {
    // 画面は空にした欄を消す（null）ので、空の文字列は書いていないものとみなす
    let time = s.time.as_deref().filter(|t| !t.is_empty())?;
    if s.interval_minutes.is_some() {
        return Some("time と interval_minutes はどちらか一方だけを指定してください");
    }
    (!valid_time(time)).then_some("time は 00:00〜23:59 の HH:MM で指定してください")
}

/// `HH:MM`（00:00〜23:59）。スキーマの pattern と同じ
fn valid_time(t: &str) -> bool {
    let Some((h, m)) = t.split_once(':') else { return false };
    let two_digits = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit());
    two_digits(h) && two_digits(m) && h < "24" && m < "60"
}
