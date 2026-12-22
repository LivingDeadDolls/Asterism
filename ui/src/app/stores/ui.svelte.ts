import { SvelteMap } from 'svelte/reactivity';
import type { ThemeFile } from '../../domain/theme';
import type { RightView } from '../../domain/config/types.gen';
import type { RepoRef } from '../../domain/task';
import { moveItem } from '../../domain/reorder';
import type { DialogRequest } from './dialog-request';

/** 右パネルで切り替える表示（並びと出すものは設定 layout.right_panel.views）。 */
export type { RightView };

/** タスクを開いた直後に、そのタスクのタブとして開くターミナル（「ターミナルで起動」）。 */
export interface PendingTerminal {
  taskId: string;
  command: string;
  /** 起動するエージェントのプロファイルのキー（PanelParams.agent） */
  agent?: string;
  /** 作ったばかりのタスクの初期配置の Terminal（1 枚だけ）を、このターミナルで置き換える（タスク作成だけが頼む。ほかは今あるタブを残す） */
  replaceInitial?: boolean;
}

/** 画面の開閉状態や並び順（保存はしない）。 */
export class UiStore {
  /** 1 つのタスク専用の別ウィンドウか（サイドバーを出さない） */
  taskWindow = false;
  leftOpen = $state(true);
  /** サイドバーの幅の既定（px、設定 layout.sidebar.width）。App が設定から入れる */
  defaultLeftWidth = $state(260);
  /** 境目のドラッグで変えた幅（null なら既定のまま） */
  private draggedWidth = $state<number | null>(null);
  /** ソース管理でコミット・push したら増やす（Diff のタブが読み直す） */
  scmChanged = $state(0);
  rightOpen = $state(true);
  rightView = $state<RightView>('explorer');
  settingsOpen = $state(false);
  /** 開いているパレット（コマンド ⌘⇧P / タスクの切り替え ⌘P） */
  palette = $state<'commands' | 'tasks' | 'files' | null>(null);
  /** 設定を開いたときに最初に出すカテゴリ（null なら前回のまま） */
  settingsCategory = $state<string | null>(null);
  /** プロジェクトの「⋯」から開いたとき、そのプロジェクト（設定の文脈と書き込む階層をそのリポジトリにする） */
  settingsProject = $state<RepoRef | null>(null);
  /** 画面の下に少しの間だけ出す一言（送った・写したなど。読み上げにも届く） */
  notice = $state<string | null>(null);
  /** 受信箱の一覧を開いている */
  inboxOpen = $state(false);
  /** エージェントの一覧を開いている */
  agentsOpen = $state(false);
  /** CLI から起動したエージェントのターミナルが増えた（Workspace がタブを足し直す合図） */
  launchedPanels = $state(0);
  pendingTerminal = $state<PendingTerminal | null>(null);
  /**
   * 明示の操作（ターミナルで起動・ユーザーコマンド）で作ったばかりのターミナルのパネル（`<タスク>\n<パネル>`）。
   * そのパネルの command を流すのは、この印がある最初の 1 回だけ（配置の復元・起動し直しでは流さない）。メモリだけに持つ
   */
  readonly freshTerminals = new Set<string>();
  /** 開いているターミナルのタブ（パネル ID）ごとの「何かが動いている途中か」。タブを閉じる前の確認に使う */
  readonly terminalBusy = new Map<string, () => boolean>();
  /** ターミナルのタブ（パネルの ID）ごとの前面のコマンド（タブのアイコンをエージェントのロゴにする） */
  readonly terminalForeground = new SvelteMap<string, string | null>();
  /** サイドバーでのプロジェクトの並び（リポジトリ名）。ここにないものは後ろに付く */
  repoOrder = $state<string[]>([]);

  /** サイドバーの幅（px）。範囲は 180〜480 で固定 */
  get leftWidth(): number {
    return UiStore.clampWidth(this.draggedWidth ?? this.defaultLeftWidth);
  }

  setLeftWidth(px: number) {
    this.draggedWidth = UiStore.clampWidth(px);
  }

  /** ドラッグで変えた幅をやめ、既定の幅に戻す */
  resetLeftWidth() {
    this.draggedWidth = null;
  }

  static clampWidth(px: number): number {
    return Math.round(Math.min(480, Math.max(180, px)));
  }

  openSettings(category: string | null = null, project: RepoRef | null = null) {
    this.settingsProject = project;
    this.settingsCategory = category;
    this.settingsOpen = true;
  }

  sortRepos<T>(groups: [string, T][]): [string, T][] {
    const rank = (name: string) => {
      const i = this.repoOrder.indexOf(name);
      return i === -1 ? Infinity : i;
    };
    return [...groups].sort((a, b) => rank(a[0]) - rank(b[0]));
  }

  /** ドラッグでの並び替え。`shown` は今の表示順。 */
  moveRepo(shown: string[], from: string, to: string) {
    this.repoOrder = moveItem(shown, from, to);
  }

  /** タスク一覧を閉じているプロジェクト（名前） */
  collapsedRepos = $state<string[]>([]);
  /** 「対応済み」の区画を初めは閉じておくか（設定 layout.sidebar.done_collapsed）。App が設定から入れる */
  doneCollapsedByDefault = $state(true);
  /** 「対応済み」の区画を、初めの状態から開け閉めしたプロジェクト（名前） */
  doneToggledRepos = $state<string[]>([]);

  /** そのプロジェクトの「対応済み」の区画を開いているか */
  doneOpen(repo: string): boolean {
    return this.doneToggledRepos.includes(repo) === this.doneCollapsedByDefault;
  }
  /** 開いている確認・入力のダイアログ（コマンドから開くので、出す場所は画面に 1 か所） */
  dialog = $state<DialogRequest | null>(null);
  /** file.open で Diff タブに出してほしいファイルと、そのタスク（seq は同じファイルを続けて開いたときも反応させるため） */
  revealFile = $state<{ task: string; path: string; line?: number; seq: number } | null>(null);
  /** 読み込んだ配色テーマ（themes/*.toml）。設定が変わるたびに App が読み直す */
  themes = $state<ThemeFile[]>([]);
  /** ワークツリー・ブランチを消したら増やす（情報の区画が読み直す） */
  worktreeEpoch = $state(0);

  /** 名前の一覧に入れる・外す（`on` を省くと入れ替える）。 */
  static toggle(list: string[], name: string, on = !list.includes(name)): string[] {
    return on ? [...new Set([...list, name])] : list.filter((x) => x !== name);
  }
}
