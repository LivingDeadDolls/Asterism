/**
 * core の asterism-terminal から ADE の受け口（Tauri の Channel）で届くもの。
 * 出力は生のバイト（ArrayBuffer）、前面のコマンドと終了は JSON（src-tauri の terminal_attach）。
 */
export type TerminalMessage = ArrayBuffer | { kind: 'status'; foreground: string | null } | { kind: 'exit' };

/**
 * 受け口を付ける関数。付ける前までの出力の末尾は、同じ受け口に最初に届く。今の前面のコマンドと、外す関数を返す。
 * アプリでは src-tauri の terminal_attach。
 */
export type AttachTerminal = (id: string, onMessage: (m: TerminalMessage) => void) => Promise<{ foreground: string | null; detach: () => void }>;
