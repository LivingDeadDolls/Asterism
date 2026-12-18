import assert from 'node:assert/strict';
import test from 'node:test';
import { toTomlText } from './toml-text.ts';

test('1 つの値は親の見出しとキー', () => {
  assert.equal(toTomlText(['terminal', 'font_size'], 14), '[terminal]\nfont_size = 14\n');
  assert.equal(toTomlText(['appearance', 'colors', '--background'], '#101418'), '[appearance.colors]\n--background = "#101418"\n');
  assert.equal(toTomlText(['agents', 'profiles', 'my agent', 'label'], 'x'), '[agents.profiles."my agent"]\nlabel = "x"\n', '裸で書けないキーは引用する');
  assert.equal(toTomlText(['layout', 'right_panel', 'views'], ['scm', 'explorer']), '[layout.right_panel]\nviews = ["scm", "explorer"]\n');
});

test('表は見出しに、中の表は下に分け、null は書かない', () => {
  assert.equal(
    toTomlText(['layout', 'sidebar'], { width: 320, done_collapsed: false, note: null }),
    '[layout.sidebar]\nwidth = 320\ndone_collapsed = false\n',
  );
  assert.equal(
    toTomlText(['terminal'], { font_size: 12, profiles: { zsh: { command: '/bin/zsh', args: ['-l'] } } }),
    '[terminal]\nfont_size = 12\n\n[terminal.profiles.zsh]\ncommand = "/bin/zsh"\nargs = ["-l"]\n',
  );
});

test('表の配列は [[...]] に、要素の中の表はインラインにする', () => {
  assert.equal(
    toTomlText(['layout', 'menus', 'task_context'], [{ command: 'settings.open', args: { category: 'terminal' } }, { command: '-' }]),
    '[[layout.menus.task_context]]\ncommand = "settings.open"\nargs = { category = "terminal" }\n\n[[layout.menus.task_context]]\ncommand = "-"\n',
  );
});

test('文字列は TOML の基本文字列としてエスケープする', () => {
  assert.equal(toTomlText(['a', 'b'], 'say "hi"\n\\'), '[a]\nb = "say \\"hi\\"\\n\\\\"\n');
});
