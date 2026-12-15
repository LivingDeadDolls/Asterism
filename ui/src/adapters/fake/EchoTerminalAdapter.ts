import type { Task } from '../../domain/task';
import type { TerminalOptions, TerminalPort, TerminalSession } from '../../ports/TerminalPort';

/**
 * 入力をそのまま返すだけの偽シェル。日本語 IME の確認用に、確定した 1 行を文字単位で表示する。
 * shortcut: PTY ではない。portable-pty の adapter ができたら差し替える
 */
export class EchoTerminalAdapter implements TerminalPort {
  open(task: Task, onData: (data: string) => void, opts: TerminalOptions = {}): TerminalSession {
    const where = task.kind === 'repo' ? task.repo.name : `${task.repo.name}/${task.slug}`;
    const prompt = () => onData(`\r\n\x1b[36m${where}\x1b[0m $ `);
    let line = '';
    onData(`\x1b[2m(mock ${opts.profile ?? 'shell'}) 入力をそのまま返す偽シェルです。日本語を入力して Enter で確認できます\x1b[0m`);
    prompt();
    if (opts.command) onData(`${opts.command}\r\n\x1b[2m(mock) エージェントの CLI はまだ起動しません\x1b[0m`);
    return {
      write(data: string) {
        for (const ch of data) {
          if (ch === '\r') {
            const chars = [...line].map((c) => `U+${c.codePointAt(0)!.toString(16).toUpperCase()}`).join(' ');
            onData(`\r\n受け取った文字列: ${line}\r\n\x1b[2m${chars}\x1b[0m`);
            line = '';
            prompt();
          } else if (ch === '\x7f') {
            if (line) {
              line = [...line].slice(0, -1).join('');
              onData('\b \b');
            }
          } else if (ch >= ' ') {
            line += ch;
            onData(ch);
          }
        }
      },
      close() {},
      // shortcut: 偽シェルはコマンドを実行しないので、エージェントの CLI を起動したタブだけを「動いている途中」とみなす
      busy: () => !!opts.command,
    };
  }
}
