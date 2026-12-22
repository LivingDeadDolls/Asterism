import { legacyCommand, type CommandArgs, type CommandInfo } from '../domain/command.ts';
import { evalWhen, type WhenContext } from '../domain/when.ts';

/** 登録するコマンド。説明（CommandInfo）と処理。 */
export interface Command extends CommandInfo {
  run: (args: CommandArgs) => unknown;
}

/**
 * コマンドの登録簿。画面のコマンドも core のコマンド（中継）も、ここ 1 つに載せる。
 * キー割り当て・パレット・ボタン・メニューは、すべてここの `run` を呼ぶ。
 */
export class CommandRegistry {
  private readonly map = new Map<string, Command>();
  private context: () => WhenContext = () => ({});

  /** when 式を評価するときの文脈の作り方。 */
  setContext(context: () => WhenContext) {
    this.context = context;
  }

  currentContext(): WhenContext {
    return this.context();
  }

  /** 戻り値で外す。同じ ID がもうあれば例外（1 つの ID の実装は 1 か所）。 */
  register(cmd: Command): () => void {
    if (this.map.has(cmd.id)) throw new Error(`コマンド ${cmd.id} はもう登録されている`);
    this.map.set(cmd.id, cmd);
    return () => {
      if (this.map.get(cmd.id) === cmd) this.map.delete(cmd.id);
    };
  }

  get(id: string): Command | undefined {
    return this.map.get(id);
  }

  /** ID の順に並べた一覧。 */
  all(): Command[] {
    return [...this.map.values()].sort((a, b) => a.id.localeCompare(b.id));
  }

  /** 今の文脈で実行できるか（コマンドの when）。 */
  enabled(cmd: CommandInfo, ctx: WhenContext = this.context()): boolean {
    return evalWhen(cmd.when, ctx);
  }

  /**
   * 実行する。登録されていなければ false。旧い形の ID（`task.focus.3`）も読み替える。
   * コマンドの when を見るのは `checkWhen` のとき（キー割り当てとパレット）だけ。ボタンやメニューから直接呼ぶときは見ない（VS Code の executeCommand と同じ）。
   */
  run(id: string, args: CommandArgs = {}, { checkWhen = false } = {}): boolean {
    let cmd = this.map.get(id);
    if (!cmd) {
      const legacy = legacyCommand(id);
      if (legacy) {
        cmd = this.map.get(legacy.id);
        args = { ...legacy.args, ...args };
      }
    }
    if (!cmd || (checkWhen && !this.enabled(cmd))) return false;
    const target = cmd;
    void Promise.resolve()
      .then(() => target.run(args))
      .catch((e) => console.error(`コマンド ${target.id} が失敗した`, e));
    return true;
  }
}
