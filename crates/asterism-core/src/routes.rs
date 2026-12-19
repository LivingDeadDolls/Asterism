use asterism_kernel::event::EventKind;

/// イベントの受け手。実在するものだけを書く（ワークツリーの片付けなどは、その crate ができたときに足す）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Receiver {
    /// 購読している画面のウィンドウと、protocol 越しの購読者（状態を写す側）
    Subscribers,
}

/// イベントと受け手の対応表（DESIGN §3.4）。「ある操作をしたら何が起きるか」はここを見れば分かる。
/// match を網羅しているので、イベントを足すと、ここに書くまでコンパイルが通らない。
pub fn receivers(kind: EventKind) -> &'static [Receiver] {
    match kind {
        // P3 で worktree の片付け（`Cleanup` に従う）を足す
        EventKind::TaskMarkedDone => &[Receiver::Subscribers],
        EventKind::TaskAdded => &[Receiver::Subscribers],
        EventKind::TaskReopened => &[Receiver::Subscribers],
        EventKind::TaskOrderChanged => &[Receiver::Subscribers],
        EventKind::ProjectsChanged => &[Receiver::Subscribers],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 対応表を文字にして固定する。受け手を変えたら、ここも直して意図を確かめる。
    #[test]
    fn routing_table_is_pinned() {
        let table: Vec<String> = EventKind::ALL.iter().map(|k| format!("{k:?} → {:?}", receivers(*k))).collect();
        assert_eq!(
            table,
            [
                "TaskAdded → [Subscribers]",
                "TaskMarkedDone → [Subscribers]",
                "TaskReopened → [Subscribers]",
                "TaskOrderChanged → [Subscribers]",
                "ProjectsChanged → [Subscribers]",
            ]
        );
    }
}
