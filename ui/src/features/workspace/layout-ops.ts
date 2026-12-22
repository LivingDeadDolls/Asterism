import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
import type { LayoutPreset, PanelKind } from '../../domain/config/types.gen';
import type { Resolved } from '../../domain/config/resolved';
import { PANEL_TITLES, panelTitle, uniqueTitle, type PanelParams } from '../../domain/panel.ts';

/** レイアウトはタスクごとに持つので、1 つ目のタブの ID は種類だけで一意になる。 */
const panelId = (kind: PanelKind) => kind;

/** そのタスクのタブを開く（group を省くと今のグループ）。すでにあれば前に出す。 */
export function openPanel(api: DockviewApi, kind: PanelKind, taskId: string, group?: DockviewGroupPanel) {
  const existing = api.getPanel(panelId(kind));
  if (existing) return existing.api.setActive();
  addPanel(api, panelId(kind), kind, taskId, group);
}

export interface AnotherPanelOptions {
  group?: DockviewGroupPanel;
  /** within（既定）はそのグループのタブとして、right / below はそのグループの横・下に分割して開く */
  direction?: 'within' | 'right' | 'below';
  /** Terminal の起動するもの・コマンド */
  extra?: Pick<PanelParams, 'profile' | 'command' | 'launcher' | 'agent'>;
  /** タブの名前（起動項目の名前など）。省くとテンプレートから付ける。どちらも、ほかのタブと重なれば番号を付ける */
  title?: string;
  /** Terminal のタブ名のテンプレート（設定 terminal.tab_title） */
  titleTemplate?: string;
  /** パネルを足す前に、その ID を受け取る（足したときに中身がすぐマウントされるので、印はその前に付ける） */
  beforeAdd?: (id: string) => void;
}

/** core にあるターミナル（CLI から起動したエージェントなど）を、その ID のままタブにする。すでにあれば何もしない */
export function addExistingTerminal(api: DockviewApi, panelId: string, taskId: string, title: string) {
  if (api.getPanel(panelId)) return;
  api.addPanel({ id: panelId, component: 'terminal', title, params: { kind: 'terminal', taskId } satisfies PanelParams });
}

/** 同じ種類でも、もう 1 つタブを足す（Terminal を複数開くときなど）。足したパネルの ID を返す。 */
export function openAnotherPanel(api: DockviewApi, kind: PanelKind, taskId: string, opts: AnotherPanelOptions = {}): string {
  let n = 1;
  while (api.getPanel(n === 1 ? panelId(kind) : `${kind}-${n}`)) n++;
  const id = n === 1 ? panelId(kind) : `${kind}-${n}`;
  opts.beforeAdd?.(id);
  addPanel(api, id, kind, taskId, opts.group, opts.direction, opts.extra, opts.titleTemplate, opts.title);
  return id;
}

function addPanel(
  api: DockviewApi,
  id: string,
  kind: PanelKind,
  taskId: string,
  group?: DockviewGroupPanel,
  direction: 'within' | 'right' | 'below' = 'within',
  extra: Pick<PanelParams, 'profile' | 'command' | 'launcher'> = {},
  titleTemplate?: string,
  title?: string,
) {
  const params: PanelParams = { kind, taskId, ...extra };
  const taken = api.panels.map((p) => p.title ?? '');
  const ref = group ?? api.activeGroup;
  api.addPanel({
    id,
    component: kind,
    title: title ? uniqueTitle(title, taken) : panelTitle(params, taken, titleTemplate),
    params,
    ...(ref ? { position: { referenceGroup: ref, direction } } : {}),
  });
}

/** 設定の LayoutPreset どおりに並べ直す。 */
export function applyPreset(api: DockviewApi, preset: Resolved<LayoutPreset>, taskId: string) {
  api.clear();
  const add = (kind: PanelKind, position?: Parameters<DockviewApi['addPanel']>[0]['position']) =>
    api.addPanel({ id: panelId(kind), component: kind, title: PANEL_TITLES[kind], params: { kind, taskId }, position });
  // 何も選んでいなければ、何も開かない（タブ列の「+」「⌄」から開く）。主グループが空なら、分割した側を主グループにする
  const [first, ...rest] = preset.main.length ? preset.main : preset.side;
  if (!first) return;
  const main = add(first);
  rest.forEach((k) => add(k, { referencePanel: main, direction: 'within' }));
  const [sideFirst, ...sideRest] = preset.main.length ? preset.side.filter((k) => !preset.main.includes(k)) : [];
  if (sideFirst) {
    const side = add(sideFirst, { referencePanel: main, direction: preset.direction === 'below' ? 'below' : 'right' });
    sideRest.forEach((k) => add(k, { referencePanel: side, direction: 'within' }));
    const ratio = Math.min(0.9, Math.max(0.1, preset.side_ratio));
    if (preset.direction === 'below') side.group.api.setSize({ height: api.height * ratio });
    else side.group.api.setSize({ width: api.width * ratio });
  }
  main.api.setActive();
}

/**
 * 保存した配置が無いタスクの最初の配置（設定 layout.default）。チャットで起動したタスクは、初期配置に無くても Chat タブを前に出す
 * （既定の初期配置は Terminal だけなので、出さないと会話が見えない）
 */
export function showInitial(api: DockviewApi, preset: Resolved<LayoutPreset> | undefined, taskId: string, chat: boolean) {
  if (preset) applyPreset(api, preset, taskId);
  if (chat) openPanel(api, 'chat', taskId);
  // 初期配置を空にしていても、タブが 1 つも無い画面にはしない
  if (!api.panels.length) openPanel(api, 'terminal', taskId);
}

/** 保存したレイアウトにタブが 1 つでもあるか（空の配置は復元しない）。 */
export function hasPanels(layout: unknown): boolean {
  const panels = (layout as { panels?: Record<string, unknown> })?.panels;
  return !!panels && Object.keys(panels).length > 0;
}

/** 保存したレイアウトのパネルが、いまのタスクを指すように直す。 */
export function retarget(layout: unknown, taskId: string): unknown {
  const json = structuredClone(layout) as { panels?: Record<string, { params?: PanelParams }> };
  for (const p of Object.values(json.panels ?? {})) if (p.params) p.params.taskId = taskId;
  return json;
}
