/** GitHub の Issue（タスク作成で選ぶ）。 */
export interface Issue {
  number: number;
  title: string;
  labels: string[];
  author: string;
}
