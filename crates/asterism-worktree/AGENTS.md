# asterism-worktree

役割: responsibility（責務の crate）。

## 責務

ワークツリーとブランチの作成・状態・片付け（DESIGN §3.1）。コマンドは `worktree.create`（作って準備を流す）・`worktree.status`（消すと失われる変更を数える）・`worktree.teardown`（消す前の後片付け。準備と同じ流し方でコマンドだけを流す。無いワークツリーでは流さない）・`worktree.remove`（サブモジュールにしか無いコミットがある・数えられないときは、`dropSubmoduleCommits` のとき以外は force でも消さない）・`worktree.deleteBranch`（このブランチにしかないコミットがあれば、`blockIfUnpushed` のとき force でも消さない。無ければ、マージしていなくても消す）。

タスクとワークツリーの対応（`records`。`worktree.attach` で覚え、`worktree.get` で読む。関連付けが変わったタスクは `run_with_events` が `WorktreeChanged` で返し、core が画面に配る）を持ち、保存は port（`records::RecordStore`、実装は asterism-adapter-sqlite）越し。core から `TaskMarkedDone` を受けて片付ける（`service::Worktrees::cleanup`。失われる変更があるものは消さない）。場所とブランチの持ち主は最後に結び付けたタスクで、`worktree.status`・`remove`・`teardown`・`deleteBranch` は `task` を渡されたら記録と照らし（場所とリポジトリは git の port の `same_place` で実体のパスで比べる。記録は書き換えない）、別のタスクのものなら「無い」と返す・断る（記録の無いタスクは、ほかのタスクの記録が無い場所なら今までどおり扱える）。`worktree.get` も、記録の場所をほかのタスクも記録していれば（記録が外れる前の版の重複）断る（画面の差分・ソース管理・ファイル操作・ターミナルはこの場所を使うため）。

git は port（`git::Git`）越しに呼ぶ。実装は asterism-adapter-git。引数のパス（リポジトリ・ワークツリー）とブランチは呼ぶ側が明示で渡す（タスクの付帯情報は読まない）。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない（git・ファイル・プロセスは adapter）

## 触ってよい範囲

- この crate の中。消す操作（`--force`・`-D`）は、引数で明示されたときだけ使う。例外は、このブランチにしかないコミットが無いと数えたブランチの `-D`（消しても何も失われない）
- コマンドを足したら `specs` と `run` の両方に足し、`cargo run -p asterism-core --bin export-commands -- ui/src/domain` と偽の core（`ui/src/adapters/fake/FakeCoreAdapter.ts`）も合わせる
