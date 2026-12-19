import type { DesktopPort } from '../../ports/DesktopPort';

/** ブラウザ版: URL は新しいタブで開き、画像は保存できず、ファイルは外のアプリで開けない。 */
export class BrowserDesktopAdapter implements DesktopPort {
  async openUrl(url: string): Promise<void> {
    // アプリ（Tauri）と同じく、ほかのスキームは断る
    if (!/^https?:\/\//i.test(url)) throw new Error(`http・https の URL だけを開けます: ${url}`);
    window.open(url, '_blank', 'noopener');
  }

  async saveImage(): Promise<string | null> {
    return null;
  }

  async openPath(): Promise<void> {
    throw new Error('ブラウザ版ではファイルを外部のアプリで開けません');
  }

  // ブラウザ版はファイルに書けないので、開発者ツールのコンソールに出るだけにする
  async reportCrash(): Promise<void> {}

  async crashes(): Promise<string[]> {
    return [];
  }

  async openCrashes(): Promise<void> {}
}
