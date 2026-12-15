/** フォルダが git で管理されているか。調べられない環境では null（分からない）。 */
export interface RepoGitPort {
  isGit(root: string): Promise<boolean | null>;
}
