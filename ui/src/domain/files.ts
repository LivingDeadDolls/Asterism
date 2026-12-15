/** worktree のファイルツリーの 1 項目。 */
export interface FileNode {
  name: string;
  path: string;
  children?: FileNode[];
}
