/**
 * core のコマンドを送る窓口（K66）。
 * - slow: git・gh を呼ぶもの。待ち行列に入れず、別スレッドの窓口（`core_run_slow`）へ
 * - terminal: ターミナルへの入力など。ターミナルどうしの順だけを守る（対応済みの片付けの git の後ろで、打った文字を待たせない）
 * - main: そのほか。送った順に 1 つずつ（並べ替え・対応済みなど、画面が待たずに続けて送る操作の順を守る）
 */
export type CoreLane = 'slow' | 'terminal' | 'main';

export function laneOf(id: string): CoreLane {
  // terminal.which はログインシェルを起こす（シェルの設定が重いと数秒）ので、ターミナルの列に並べない
  if (['worktree.', 'scm.', 'forge.'].some((p) => id.startsWith(p)) || id === 'terminal.which') return 'slow';
  if (id.startsWith('terminal.')) return 'terminal';
  return 'main';
}
