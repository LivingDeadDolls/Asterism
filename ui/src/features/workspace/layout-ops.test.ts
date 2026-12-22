import assert from 'node:assert/strict';
import test from 'node:test';
import type { DockviewApi } from 'dockview-core';
import { showInitial } from './layout-ops.ts';

/** dockview の代わり: 足したタブを並べ、足したタブ・setActive したタブを前に出す（dockview と同じ） */
function fakeDock() {
  const panels: { id: string; api: { setActive: () => void } }[] = [];
  const dock = {
    active: null as string | null,
    panels,
    activeGroup: undefined,
    width: 800,
    height: 600,
    clear: () => void panels.splice(0),
    getPanel: (id: string) => panels.find((p) => p.id === id),
    addPanel: ({ id }: { id: string }) => {
      const p = { id, api: { setActive: () => void (dock.active = id) } };
      panels.push(p);
      dock.active = id;
      return p;
    },
  };
  return dock;
}

const terminalOnly = { main: ['terminal' as const], side: [], direction: 'right' as const, side_ratio: 0.5 };

test('チャットで起動したタスクは、初期配置（既定は Terminal だけ）に無くても Chat タブを前に出す', () => {
  const dock = fakeDock();
  showInitial(dock as unknown as DockviewApi, terminalOnly, 'web-app/a', true);
  assert.deepEqual(dock.panels.map((p) => p.id), ['terminal', 'chat']);
  assert.equal(dock.active, 'chat');
});

test('ターミナルで起動したタスクは初期配置のまま。初期配置が空でもタブを 1 つは開く', () => {
  const dock = fakeDock();
  showInitial(dock as unknown as DockviewApi, terminalOnly, 'web-app/a', false);
  assert.deepEqual(dock.panels.map((p) => p.id), ['terminal']);
  const empty = fakeDock();
  showInitial(empty as unknown as DockviewApi, { ...terminalOnly, main: [] }, 'web-app/a', false);
  assert.deepEqual(empty.panels.map((p) => p.id), ['terminal']);
});
