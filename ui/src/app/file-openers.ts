/** 開くファイル。 */
export interface FileTarget {
  /** ワークツリーからの相対パス */
  path: string;
  /** 1 から数えた行 */
  line?: number;
}

export type FileOpener = (target: FileTarget) => void | Promise<void>;

/**
 * `file.open` の開く先。エディタは入れないが、後から足せるように差し替えられる口だけを持つ（DESIGN §2「エディタ」）。
 * 名前つきで登録し、`use` で選んだものを使う。選んだものがなければ、最初に登録されたものを使う。
 */
export class FileOpeners {
  private readonly map = new Map<string, FileOpener>();
  private chosen: string | null = null;

  register(name: string, opener: FileOpener): () => void {
    this.map.set(name, opener);
    return () => {
      if (this.map.get(name) === opener) this.map.delete(name);
    };
  }

  use(name: string) {
    this.chosen = name;
  }

  /** 開けたら true（開く先が 1 つもなければ false）。 */
  async open(target: FileTarget): Promise<boolean> {
    const opener = (this.chosen && this.map.get(this.chosen)) || this.map.values().next().value;
    if (!opener) return false;
    await opener(target);
    return true;
  }
}
