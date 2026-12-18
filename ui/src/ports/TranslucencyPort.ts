/** ウィンドウの半透明（すりガラス）と背景画像（appearance.translucency）の、OS 側の仕事。 */
export interface TranslucencyPort {
  /** 半透明と背景画像を使える環境か（ブラウザ版は false） */
  readonly available: boolean;
  /** このウィンドウの後ろのすりガラスを付ける・外す */
  setWindowEffect(on: boolean): Promise<void>;
  /** 画像を選び、Asterism のホームの backgrounds/ にコピーして、設定に書く名前を返す。キャンセルなら null。画像でなければ失敗する */
  pickImage(): Promise<string | null>;
  /** backgrounds/ の画像を画面に出す URL（Blob の URL。要らなくなったら URL.revokeObjectURL で放す）。読めなければ null */
  imageUrl(name: string): Promise<string | null>;
}
