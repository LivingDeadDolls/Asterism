/** OS のフォルダ選択ダイアログ。キャンセルや使えない環境では null。 */
export interface FolderPickerPort {
  readonly available: boolean;
  /** `title` はダイアログの見出し（何のフォルダを選ぶか） */
  pick(title: string, defaultPath?: string): Promise<string | null>;
}
