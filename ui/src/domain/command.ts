/** 引数 1 つの JSON Schema（使うところだけ）。 */
export interface ArgSchema {
  type?: string;
  description?: string;
  enum?: unknown[];
  [k: string]: unknown;
}

/** 引数の JSON Schema（オブジェクト）。 */
export interface ArgsSchema {
  type?: string;
  properties?: Record<string, ArgSchema>;
  required?: string[];
  [k: string]: unknown;
}

/** 引数のスキーマを作る（知らない引数は受け付けない）。 */
export const objectArgs = (properties: Record<string, ArgSchema>, required: string[] = []): ArgsSchema => ({
  type: 'object',
  properties,
  required,
  additionalProperties: false,
});

/** コマンドの説明。Rust の `CommandSpec`（asterism-kernel）と同じ形。 */
export interface CommandInfo {
  /** 名前空間つきの ID。例: `task.markDone` */
  id: string;
  /** パレットに出す名前 */
  title: string;
  args?: ArgsSchema;
  /** 実行できる条件（when 式） */
  when?: string;
  /** パレットに出さない */
  hidden?: boolean;
  /**
   * 引数ごとの、実行時に決まる選べる値（開いているタブ、設定のプロファイルなど）。パレットが値ごとの行を作る。
   * 画面のコマンドだけが持つ（core の説明には載らない）。
   */
  argChoices?: Record<string, () => { value: unknown; title: string; detail?: string }[]>;
}

export type CommandArgs = Record<string, unknown>;

/** 引数のうち、渡していない必須のもの。 */
export function missingArgs(info: CommandInfo, args: CommandArgs): string[] {
  return (info.args?.required ?? []).filter((k) => args[k] === undefined);
}

/**
 * 旧い形の ID（末尾が引数だったもの）を、ID と引数に読み替える。
 * 例: `task.focus.3` → `task.focus` + `{ index: 3 }`。設定ファイルに旧い ID が残っていても動くように。
 */
export function legacyCommand(id: string): { id: string; args: CommandArgs } | null {
  const focus = /^task\.focus\.(\d+)$/.exec(id);
  if (focus) return { id: 'task.focus', args: { index: Number(focus[1]) } };
  const layout = /^layout\.apply\.(.+)$/.exec(id);
  if (layout) return { id: 'layout.apply', args: { name: layout[1] } };
  return null;
}
