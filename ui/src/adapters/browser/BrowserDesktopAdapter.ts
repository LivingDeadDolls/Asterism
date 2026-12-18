import type { DesktopPort } from '../../ports/DesktopPort';

/** ブラウザ版: URL は新しいタブで開き、画像は保存できない。 */
export class BrowserDesktopAdapter implements DesktopPort {
  async openUrl(url: string): Promise<void> {
    // アプリ（Tauri）と同じく、ほかのスキームは断る
    if (!/^https?:\/\//i.test(url)) throw new Error(`http・https の URL だけを開けます: ${url}`);
    window.open(url, '_blank', 'noopener');
  }

  async saveImage(): Promise<string | null> {
    return null;
  }
}
