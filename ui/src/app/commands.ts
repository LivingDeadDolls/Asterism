type Handler = (arg: string) => void;

/**
 * コマンド ID（キーバインドの command）と処理の対応表。
 * `task.focus.3` のように末尾が引数になるものは、接頭辞 `task.focus.` で登録する。
 */
export class CommandRegistry {
  private exact = new Map<string, Handler>();
  private prefixed = new Map<string, Handler>();

  register(id: string, handler: () => void): () => void {
    this.exact.set(id, handler);
    return () => this.exact.delete(id);
  }

  registerPrefix(prefix: string, handler: Handler): () => void {
    this.prefixed.set(prefix, handler);
    return () => this.prefixed.delete(prefix);
  }

  /** 実行できたら true。 */
  run(id: string): boolean {
    const exact = this.exact.get(id);
    if (exact) {
      exact('');
      return true;
    }
    for (const [prefix, handler] of this.prefixed) {
      if (id.startsWith(prefix)) {
        handler(id.slice(prefix.length));
        return true;
      }
    }
    return false;
  }
}
