import type { PreviewPort } from '../../ports/PreviewPort';

/** ブラウザ版: Preview は使えない（子 WebView はアプリだけ）。 */
export class NoPreviewAdapter implements PreviewPort {
  readonly available = false;

  async show(): Promise<void> {
    throw new Error('Preview はデスクトップアプリでのみ使えます');
  }

  async hide(): Promise<void> {}

  async close(): Promise<void> {}
}
