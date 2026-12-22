/** OS の機能（URL を既定のブラウザで開く・貼り付けた画像を保存する）。 */
export interface DesktopPort {
  /** http・https の URL を既定のブラウザで開く（ほかのスキームは断る） */
  openUrl(url: string): Promise<void>;
  /** 画像をアプリのフォルダ（ワークツリーの外）に保存して、そのパスを返す。保存できない環境では null */
  saveImage(bytes: ArrayBuffer, mime: string): Promise<string | null>;
}
