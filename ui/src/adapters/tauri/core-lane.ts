/**
 * core のコマンドを送る窓口（K66）。
 * - slow: git・gh を呼ぶもの。待ち行列に入れず、別スレッドの窓口（`core_run_slow`）へ
 * - terminal: ターミナルへの入力など。ターミナルどうしの順だけを守る（対応済みの片付けの git の後ろで、打った文字を待たせない）
 * - main: そのほか。送った順に 1 つずつ（並べ替え・対応済みなど、画面が待たずに続けて送る操作の順を守る）
 */
export type CoreLane = 'slow' | 'terminal' | 'main';

export function laneOf(id: string): CoreLane {
  // 待つ・時間のかかるもの（ログインシェルを起こす which・出力やエージェントを待つ wait・画面の起動を待つ launch・ファイルを読む履歴）は
  // ターミナルの列（打った文字）にも 1 本の列にも並べない
  const slow = ['terminal.which', 'terminal.ports', 'terminal.wait', 'agent.wait', 'agent.prompt', 'agent.launch'];
  if (['worktree.', 'scm.', 'forge.', 'agentHistory.'].some((p) => id.startsWith(p)) || slow.includes(id)) return 'slow';
  if (id.startsWith('terminal.')) return 'terminal';
  return 'main';
}
