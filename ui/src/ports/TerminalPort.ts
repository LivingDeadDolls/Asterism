import type { Task } from '../domain/task';
import type { TerminalAgent } from '../domain/terminal-agent';
import type { LaunchRequest, Resumable, SavedTerminal } from '../domain/terminal-saved';

/** ターミナルから画面に届くもの。 */
export interface TerminalSink {
  /**
   * 出力。バイトのまま（UTF-8 の文字の途中で切れていることがある。xterm.js の write がつなぐ）。
   * replay は、付けたときに最初に届く今までの出力（中の問い合わせに xterm.js が答えた分をシェルに送らないため）
   */
  data(chunk: string | Uint8Array, replay?: boolean): void;
  /** 前面のコマンドが変わった（null はシェル自身） */
  status(foreground: string | null): void;
  /** シェルが終わった */
  exit(): void;
  /** 前に動いていたエージェント（アプリを閉じる前・休止する前）。開いたとき・付け直したときに届く。無ければ null */
  resumable?(r: Resumable | null): void;
}

export interface TerminalSession {
  /** 「再開」を出さなくする（再開した・要らないと閉じた） */
  clearResumable(): void;
  write(data: string): void;
  resize(cols: number, rows: number): void;
  /** 画面の部品が消える（タスクの切り替えなど）。受け口を外すだけで、シェルは止めない */
  detach(): void;
  /** シェルの中で何か（エージェントの CLI やコマンド）が動いている途中か。閉じる前の確認に使う */
  busy(): boolean;
}

export interface TerminalOpen {
  /** 画面のタブ（パネル）の ID。タスクとパネルが同じなら、動いているシェルに付け直す */
  panel: string;
  /** terminal.profiles のキー（表示用） */
  profile?: string;
  program: string;
  args: string[];
  /** 新しく起動したときだけ流すコマンド。付け直しでは流さない */
  run?: string;
  /** 足す環境変数（ユーザーコマンドの env）。`ASTERISM_` で始まるものは Asterism が決めるので上書きされない */
  env?: Record<string, string>;
  /** 起動するエージェントのプロファイルのキー。あればシェルに ASTERISM_AGENT で渡す（TUI のフックがこの名前の上書きで判定する） */
  agent?: string;
  cols: number;
  rows: number;
}

/** worktree ごとのシェル（PTY）。シェルの持ち主は core（タスクとパネルごと）。 */
export interface TerminalPort {
  open(task: Task, opts: TerminalOpen, sink: TerminalSink): Promise<TerminalSession>;
  /** タブを明示で閉じた: シェルを止める */
  close(task: Task, panel: string): Promise<void>;
  /** そのタスクのシェルを全部止める（ワークツリーを消す前に） */
  closeTask(task: Task): Promise<void>;
  /** そのタスクとパネルの残した出力（休止したかを見る。無ければ null） */
  saved(task: Task, panel: string): Promise<SavedTerminal | null>;
  /** ターミナルで動いているエージェントの TUI の今の状態（いるものだけ） */
  agents(): Promise<TerminalAgent[]>;
  /** CLI の agent.launch が起動を頼んできたら呼ぶ（メインのウィンドウが受ける）。戻り値で外す */
  onLaunchRequest(on: (r: LaunchRequest) => void): () => void;
  /** エージェントの TUI の状態が変わったら呼ぶ。戻り値で外す */
  watchAgents(on: (a: TerminalAgent) => void): () => void;
}
