import type { TranslucencyPort } from '../../ports/TranslucencyPort';

/** ブラウザ版はウィンドウを透けさせられず、画像もコピーできない（色の切り替えだけが効く）。 */
export class NoTranslucencyAdapter implements TranslucencyPort {
  readonly available = false;

  async setWindowEffect(): Promise<void> {}

  async pickImage(): Promise<string | null> {
    return null;
  }

  async imageUrl(): Promise<string | null> {
    return null;
  }
}
