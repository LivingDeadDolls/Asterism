/**
 * ターミナルに ⌘V で画像を貼り付けたら、画像をファイルに保存して、そのパスを入力する（Claude Code などにスクリーンショットを渡すため）。
 * 文字も入っているクリップボードは、いつもどおり文字として貼る（xterm.js に任せる）。戻り値で外す。
 */
export function installImagePaste(host: HTMLElement, opts: { save: (bytes: ArrayBuffer, mime: string) => Promise<string | null>; type: (text: string) => void }): () => void {
  const onPaste = (e: ClipboardEvent) => {
    const data = e.clipboardData;
    if (!data || data.getData('text/plain')) return;
    const file = [...data.items].find((i) => i.kind === 'file' && i.type.startsWith('image/'))?.getAsFile();
    if (!file) return;
    e.preventDefault();
    e.stopPropagation();
    void file
      .arrayBuffer()
      .then((bytes) => opts.save(bytes, file.type))
      // パスの前後に空白を入れる（続けて打つ文と混ざらないように）
      .then((path) => path && opts.type(` ${path} `))
      .catch((err) => console.error('貼り付けた画像を保存できません', err));
  };
  // xterm.js の入力欄より先に受ける
  host.addEventListener('paste', onPaste, true);
  return () => host.removeEventListener('paste', onPaste, true);
}
