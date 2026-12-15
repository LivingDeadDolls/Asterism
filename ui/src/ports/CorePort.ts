import type { CommandArgs, CommandInfo } from '../domain/command';
import type { CoreEvent } from '../domain/core-event';

/** 状態の持ち主（Rust の asterism-core）への口。コマンドを実行し、イベントを受け取る。 */
export interface CorePort {
  /** core に登録されているコマンドの説明 */
  commands(): Promise<CommandInfo[]>;
  /** 実行する。失敗したら、理由の文を持つ Error で reject する */
  run(id: string, args: CommandArgs): Promise<unknown>;
  /** イベントを受け取る。戻り値でやめる */
  onEvent(listener: (e: CoreEvent) => void): () => void;
}
