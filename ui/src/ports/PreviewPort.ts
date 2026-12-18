/** Preview タブの中身（アプリでは子 WebView を、そのタブの場所に重ねる）。 */
export interface PreviewPort {
  /** 使えるか（ブラウザ版では使えない） */
  readonly available: boolean;
  /**
   * 出す（無ければ作る）。rect はウィンドウの中の位置と大きさ（CSS ピクセル）。
   * url へ移るのは、前に頼んだ URL から変わったときと、navigate のとき（利用者が「開く」を押した。中で移った後でも戻す）
   */
  show(label: string, url: string, rect: { x: number; y: number; width: number; height: number }, navigate?: boolean): Promise<void>;
  /** 隠す（タブが見えない・ダイアログを開いたとき） */
  hide(label: string): Promise<void>;
  /** 閉じる */
  close(label: string): Promise<void>;
}
