/** OS のフォルダ選択ダイアログ。キャンセルや使えない環境では null。 */
export interface FolderPickerPort {
  readonly available: boolean;
  pick(defaultPath?: string): Promise<string | null>;
}
