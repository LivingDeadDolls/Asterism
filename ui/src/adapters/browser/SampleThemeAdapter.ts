import type { ThemeFile } from '../../domain/theme';
import type { ThemePort } from '../../ports/ThemePort';

/** ブラウザで開いたとき用。見本のテーマを 1 つだけ返す（ファイルは読めない）。 */
export class SampleThemeAdapter implements ThemePort {
  async list(): Promise<ThemeFile[]> {
    return [{ id: 'sample-dusk', label: 'サンプル: 夕暮れ', mode: 'dark', colors: { '--a-bg': '#1b1626', '--a-panel': '#241d33', '--a-raised': '#2f2642', '--a-border': '#3a2f52' } }];
  }

  async customCss(): Promise<string | null> {
    return null;
  }
}
