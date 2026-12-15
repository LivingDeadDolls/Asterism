/** フォルダの git の状態。調べられない環境では null（分からない）。 */
export interface RepoGitPort {
  isGit(root: string): Promise<boolean | null>;
  /** 今のブランチ名（git でなければ null） */
  branch(root: string): Promise<string | null>;
  /** この PC で git が使えるか（git init できるか） */
  available(): Promise<boolean>;
  /** git init する（コミットはしない） */
  init(root: string): Promise<void>;
}
