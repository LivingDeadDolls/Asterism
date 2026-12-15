import type { CommandArgs, CommandInfo } from '../domain/command';
import type { CorePort } from '../ports/CorePort';
import type { CommandRegistry } from './commands';

/** 引数 `task` を取るコマンドか（省くと今開いているタスクにする）。 */
export const takesTask = (info: CommandInfo) => !!info.args?.properties?.task;

/**
 * core のコマンドを、中継として画面の登録簿に載せる。実装は core（Rust）の 1 か所だけ。
 * 引数 `task` を省いたら、今開いているタスクを入れて渡す。戻り値で外す。
 */
export async function registerCoreCommands(commands: CommandRegistry, core: CorePort, activeTask: () => string | null): Promise<() => void> {
  const specs = await core.commands();
  const offs = specs.map((spec) =>
    commands.register({
      ...spec,
      run: (args: CommandArgs) => {
        const task = activeTask();
        return core.run(spec.id, takesTask(spec) && args.task === undefined && task ? { ...args, task } : args);
      },
    }),
  );
  return () => offs.forEach((off) => off());
}
