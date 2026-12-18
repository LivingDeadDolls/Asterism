import { WebLinksAddon } from '@xterm/addon-web-links';
import type { IDisposable, Terminal } from '@xterm/xterm';
import { findPathLinks, toWorktreePath } from '../../domain/terminal-links';

/**
 * ターミナルの出力の URL とファイルのパスをクリックで開けるようにする（⌘ を押していなくても開く。xterm.js の既定と同じ）。
 * URL は既定のブラウザで、パスは `file.open`（ワークツリーからの相対パスと行）で開く。戻り値で外す。
 */
export function installLinks(
  term: Terminal,
  opts: { openUrl: (url: string) => void; openFile: (path: string, line?: number) => void; worktree: () => string | null },
): IDisposable {
  term.loadAddon(new WebLinksAddon((_e, uri) => opts.openUrl(uri)));
  return term.registerLinkProvider({
    provideLinks(y, callback) {
      // shortcut: 文字の位置をそのまま列にしている（パスに全角の文字があるとずれる）。ずれが問題になったら列の幅を数える
      const text = term.buffer.active.getLine(y - 1)?.translateToString(true) ?? '';
      const links = findPathLinks(text).flatMap((l) => {
        const path = toWorktreePath(l.path, opts.worktree());
        if (!path) return [];
        return [
          {
            range: { start: { x: l.start + 1, y }, end: { x: l.end, y } },
            text: text.slice(l.start, l.end),
            activate: () => opts.openFile(path, l.line),
          },
        ];
      });
      callback(links.length ? links : undefined);
    },
  });
}
