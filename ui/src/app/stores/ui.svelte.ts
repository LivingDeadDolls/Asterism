/** 右パネルで切り替える表示。 */
export type RightView = 'explorer' | 'scm' | 'sidechat' | 'subagents';

/** 画面の開閉状態（保存はしない）。 */
export class UiStore {
  leftOpen = $state(true);
  rightOpen = $state(true);
  rightView = $state<RightView>('explorer');
  settingsOpen = $state(false);
}
