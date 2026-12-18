import type { DesktopPort } from '../../ports/DesktopPort';

/** ブラウザ版: URL は新しいタブで開き、画像は保存できない。 */
export class BrowserDesktopAdapter implements DesktopPort {
  async openUrl(url: string): Promise<void> {
    if (/^https?:\/\//i.test(url)) window.open(url, '_blank', 'noopener');
  }

  async saveImage(): Promise<string | null> {
    return null;
  }
}
