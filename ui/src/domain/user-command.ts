import type { CommandInfo } from './command.ts';
import type { UserCommand } from './config/types.gen';

/** ユーザーコマンド 1 つ分（設定 terminal.commands の 1 件）を、登録簿に載せる形にしたもの。 */
export interface UserCommandSpec extends CommandInfo {
  /** 設定 terminal.commands のキー */
  name: string;
  /** ターミナルで流すコマンド行 */
  line: string;
  profile?: string;
}

/** ID は `user.<名前>`（DESIGN §3.7 の名前空間）。名前は title が無いときのパレットの名前にも使う。 */
export function userCommandSpecs(defs: Record<string, UserCommand> | undefined): UserCommandSpec[] {
  return Object.entries(defs ?? {})
    .filter(([, d]) => d.command.trim())
    .map(([name, d]) => ({
      id: `user.${name}`,
      name,
      title: `ユーザーコマンド: ${d.title ?? name}`,
      when: ['activeTask', d.when?.trim() && `(${d.when.trim()})`].filter(Boolean).join(' && '),
      line: d.command,
      ...(d.profile ? { profile: d.profile } : {}),
    }));
}
