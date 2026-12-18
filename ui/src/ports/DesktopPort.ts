/** OS の機能（URL を既定のブラウザで開く・貼り付けた画像を保存する・ファイルを既定のアプリや Finder で開く・クラッシュを手元に書く）。 */
export interface DesktopPort {
  /** http・https の URL を既定のブラウザで開く（ほかのスキームは断る） */
  openUrl(url: string): Promise<void>;
  /** 画像をアプリのフォルダ（ワークツリーの外）に保存して、そのパスを返す。保存できない環境では null */
  saveImage(bytes: ArrayBuffer, mime: string): Promise<string | null>;
  /** ファイルを OS の既定のアプリで開く。`reveal` なら Finder で選んだ状態で出す（あるものの絶対パスだけ） */
  openPath(path: string, reveal: boolean): Promise<void>;
  /** 捕まえていないエラーを Asterism のホームの crashes/ に書く（外へは送らない） */
  reportCrash(message: string, stack: string): Promise<void>;
  /** crashes/ のファイル名（古い順。名前は日時で始まる）。書けない環境では空 */
  crashes(): Promise<string[]>;
  /** crashes/ を Finder で開く */
  openCrashes(): Promise<void>;
}
