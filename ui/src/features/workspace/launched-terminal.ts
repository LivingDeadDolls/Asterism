/** terminal.list の行のうち、ここで見るもの */
interface Row {
  task: string;
  panel: string;
  exited: boolean;
}

/**
 * CLI の agent.launch で頼まれたターミナルが core にできるまで、一覧を見直す（起動するのはメインのウィンドウなので、別ウィンドウは頼みを見ただけではタブにできない）。
 * できたら true、上限（core が起動を待つ 20 秒）まで見直してもできなければ false。止まって待つのではなく、間をあけて見直すだけ
 */
export async function terminalAppears(list: () => Promise<Row[]>, task: string, panel: string, tries = 80, everyMs = 250): Promise<boolean> {
  for (let i = 0; i < tries; i++) {
    if ((await list()).some((t) => t.task === task && t.panel === panel && !t.exited)) return true;
    await new Promise((r) => setTimeout(r, everyMs));
  }
  return false;
}
