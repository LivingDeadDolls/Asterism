import type { Task } from '../../domain/task';
import type { TerminalOpen, TerminalPort, TerminalSession, TerminalSink } from '../../ports/TerminalPort';

/**
 * 入力をそのまま返すだけの偽シェル（ブラウザ版）。日本語 IME の確認用に、確定した 1 行を文字単位で表示する。
 * 本物（アプリ）と同じく、同じタスクとパネルで開き直したら付け直すだけで、run は流さない。
 */
export class EchoTerminalAdapter implements TerminalPort {
  private readonly started = new Set<string>();

  // 偽のシェルではエージェントは動かない
  onLaunchRequest() {
    return () => {};
  }

  async saved() {
    return null;
  }

  async agents() {
    return [];
  }

  watchAgents() {
    return () => {};
  }

  async open(task: Task, opts: TerminalOpen, sink: TerminalSink): Promise<TerminalSession> {
    const where = task.kind === 'repo' ? task.repo.name : `${task.repo.name}/${task.slug}`;
    const prompt = () => sink.data(`\r\n\x1b[36m${where}\x1b[0m $ `);
    const key = `${task.id}\n${opts.panel}`;
    const fresh = !this.started.has(key);
    this.started.add(key);
    let line = '';
    sink.data(`\x1b[2m(mock ${opts.profile ?? opts.program}) 入力をそのまま返す偽シェルです。日本語を入力して Enter で確認できます\x1b[0m`);
    prompt();
    if (fresh && opts.run) sink.data(`${opts.run}\r\n\x1b[2m(mock) コマンドはまだ動かしません\x1b[0m`);
    return {
      write(data: string) {
        for (const ch of data) {
          if (ch === '\r') {
            const chars = [...line].map((c) => `U+${c.codePointAt(0)!.toString(16).toUpperCase()}`).join(' ');
            sink.data(`\r\n受け取った文字列: ${line}\r\n\x1b[2m${chars}\x1b[0m`);
            line = '';
            prompt();
          } else if (ch === '\x7f') {
            if (line) {
              line = [...line].slice(0, -1).join('');
              sink.data('\b \b');
            }
          } else if (ch >= ' ') {
            line += ch;
            sink.data(ch);
          }
        }
      },
      resize() {},
      clearResumable() {},
      detach() {},
      // shortcut: 偽シェルはコマンドを実行しないので、コマンドを流したタブだけを「動いている途中」とみなす
      busy: () => !!opts.run,
    };
  }

  async close(task: Task, panel: string): Promise<void> {
    this.started.delete(`${task.id}\n${panel}`);
  }

  async closeTask(task: Task): Promise<void> {
    for (const key of [...this.started]) if (key.startsWith(`${task.id}\n`)) this.started.delete(key);
  }
}
