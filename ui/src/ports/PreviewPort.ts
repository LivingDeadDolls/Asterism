/** Preview タブの中身（アプリでは子 WebView を、そのタブの場所に重ねる）。 */
export interface PreviewPort {
  /** 使えるか（ブラウザ版では使えない） */
  readonly available: boolean;
  /** 出す（無ければ作る）。rect はウィンドウの中の位置と大きさ（CSS ピクセル） */
  show(label: string, url: string, rect: { x: number; y: number; width: number; height: number }): Promise<void>;
  /** 隠す（タブが見えない・ダイアログを開いたとき） */
  hide(label: string): Promise<void>;
  /** 閉じる */
  close(label: string): Promise<void>;
}
