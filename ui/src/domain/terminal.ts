/** core の asterism-terminal から ADE の受け口（Tauri の Channel）で届くもの（src-tauri の TerminalMessage と同じ形）。 */
export type TerminalMessage =
  | { kind: 'data'; bytes: number[] }
  | { kind: 'status'; foreground: string | null }
  | { kind: 'exit' };

/** 受け口を付ける関数。付ける前までの出力の末尾と、外す関数を返す。アプリでは src-tauri の terminal_attach。 */
export type AttachTerminal = (id: string, onMessage: (m: TerminalMessage) => void) => Promise<{ tail: number[]; detach: () => void }>;
