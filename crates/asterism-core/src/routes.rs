use asterism_kernel::event::EventKind;

/// イベントの受け手。実在するものだけを書く。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Receiver {
    /// 購読している画面のウィンドウと、protocol 越しの購読者（状態を写す側）
    Subscribers,
    /// asterism-worktree: 対応済みにしたタスクのワークツリーとブランチを、選んだ片付け（`Cleanup`）のとおりに消す
    WorktreeCleanup,
    /// asterism-worktree: 消したタスクとワークツリーの結び付きを忘れる（ワークツリーは消さない）
    WorktreeForget,
    /// asterism-terminal: ワークツリーを片付けるとき、そのタスクのターミナルを止める
    TerminalClose,
    /// asterism-session: ワークツリーを片付けるとき、そのタスクのエージェントとの会話を止める
    AgentStop,
}

/// イベントと受け手の対応表（DESIGN §3.4）。「ある操作をしたら何が起きるか」はここを見れば分かる。
/// match を網羅しているので、イベントを足すと、ここに書くまでコンパイルが通らない。
pub fn receivers(kind: EventKind) -> &'static [Receiver] {
    match kind {
        // シェルとエージェントを止め、片付けてから画面に知らせる（画面が先に消していれば、片付けは何もしない）
        EventKind::TaskMarkedDone => {
            &[Receiver::TerminalClose, Receiver::AgentStop, Receiver::WorktreeCleanup, Receiver::Subscribers]
        }
        EventKind::TaskAdded => &[Receiver::Subscribers],
        EventKind::TaskReopened => &[Receiver::Subscribers],
        // 消したタスクのシェルとエージェントは止め、ワークツリーとの結び付きを忘れる（ワークツリーは消さない）
        EventKind::TaskRemoved => {
            &[Receiver::TerminalClose, Receiver::AgentStop, Receiver::WorktreeForget, Receiver::Subscribers]
        }
        EventKind::TaskOrderChanged => &[Receiver::Subscribers],
        EventKind::TaskMetaChanged => &[Receiver::Subscribers],
        EventKind::ProjectsChanged => &[Receiver::Subscribers],
        EventKind::WorktreeChanged => &[Receiver::Subscribers],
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
                "TaskMarkedDone → [TerminalClose, AgentStop, WorktreeCleanup, Subscribers]",
                "TaskReopened → [Subscribers]",
                "TaskRemoved → [TerminalClose, AgentStop, WorktreeForget, Subscribers]",
                "TaskOrderChanged → [Subscribers]",
                "TaskMetaChanged → [Subscribers]",
                "ProjectsChanged → [Subscribers]",
                "WorktreeChanged → [Subscribers]",
            ]
        );
    }
}
