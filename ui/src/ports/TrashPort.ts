/** フォルダ・ファイルをゴミ箱に移す（完全には消さない）。 */
export interface TrashPort {
  readonly available: boolean;
  trash(path: string): Promise<void>;
}
