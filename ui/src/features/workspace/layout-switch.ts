/**
 * 開くタスクが変わったときに配置をどうするか。新しいタスクの配置は、そのタスクの設定を読み終えてから出す
 * （前のタスクの設定のまま初期配置のターミナルを起動しないように）。読み終えるまでは前のタスクの配置を外しておく
 * （前のタスクの配置に新しいタスクのタブが足されて、前のタスクの配置として保存されないように）。
 * activeFound は開くタスクが一覧にあるか。作った直後は ID だけが先に入り、その間の文脈 {} で読んだ設定はグローバルのものなので、読み終えたとみなさない
 */
export function layoutStep(activeId: string | null, activeFound: boolean, shownTask: string | null, configReady: boolean): 'show' | 'hide' | null {
  if (activeId === shownTask) return null;
  if (activeId && activeFound && configReady) return 'show';
  return shownTask ? 'hide' : null;
}
