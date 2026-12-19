/**
 * 開くタスクが変わったときに配置をどうするか。新しいタスクの配置は、そのタスクの設定を読み終えてから出す
 * （前のタスクの設定のまま初期配置のターミナルを起動しないように）。読み終えるまでは前のタスクの配置を外しておく
 * （前のタスクの配置に新しいタスクのタブが足されて、前のタスクの配置として保存されないように）
 */
export function layoutStep(activeId: string | null, shownTask: string | null, configReady: boolean): 'show' | 'hide' | null {
  if (activeId === shownTask) return null;
  if (activeId && configReady) return 'show';
  return shownTask ? 'hide' : null;
}
