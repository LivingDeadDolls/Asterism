import type { CorePort } from '../../ports/CorePort';

/** この PC のターミナルから起動できる CLI（core の terminal.which）。⌄ の列に、入っていないエージェントを出さないために使う。 */
export class InstalledCliStore {
  /** 起動できるもの。null はまだ調べていない */
  private found = $state<Set<string> | null>(null);
  private asked = '';
  private readonly core: CorePort;

  constructor(core: CorePort) {
    this.core = core;
  }

  /** 名前の組が前と違うときだけ調べ直す（設定のユーザーコマンドが変わったとき） */
  check(programs: string[]) {
    const names = [...new Set(programs.filter(Boolean))].sort();
    const key = names.join('\n');
    if (key === this.asked) return;
    this.asked = key;
    void this.core
      .run('terminal.which', { commands: names })
      .then((list) => key === this.asked && (this.found = new Set(list as string[])))
      .catch((e) => {
        console.error('CLI が入っているかを調べられません', e);
        this.found = new Set();
      });
  }

  has(program: string): boolean {
    return this.found?.has(program) ?? false;
  }
}
