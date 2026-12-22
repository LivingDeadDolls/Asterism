import type { ApprovalRule } from './config/types.gen';

export type ChangeKind = 'M' | 'A' | 'D' | 'R' | '?';

export interface FileChange {
  path: string;
  kind: ChangeKind;
  staged: boolean;
}

export interface Commit {
  hash: string;
  subject: string;
}

/** worktree の git の状態。 */
export interface ScmStatus {
  branch: string;
  /** 比べているベース（見つからなければ null。そのときは前後の数を数えない） */
  base: string | null;
  ahead: number;
  behind: number;
  changes: FileChange[];
  commits: Commit[];
  /** 直前のコミットを直せるか（core が決める。無ければ commits があるかで決める） */
  amendable?: boolean;
  /** 衝突しているファイル（changes には入らない） */
  conflicts?: Conflict[];
  /** 衝突で止まっている途中の操作（無ければ null。stash の取り出しの衝突などは操作なしで衝突だけある） */
  operation?: Operation | null;
  /** 途中の操作・競合の印（種類・対象・HEAD・競合の各段。操作なしの stash の競合にもある）。解決・中止・続行のときに渡すと、読んだあとに替わっていれば core が断る */
  operationId?: string | null;
  /** ステージ済みの中身（パス・中身・名前の変更）の印。コミットのときに渡すと、読んだあとに変わっていれば core が断る */
  stagedId?: string;
}

export type Operation = 'merge' | 'rebase' | 'cherry-pick' | 'revert';

/**
 * コミットしてよいか。ステージ済みがあればそれだけ、無ければ全部（git add -A）をコミットする。
 * `fresh`（最新の状態を取れている）でなければ断る: ステージした直後の古い状態のまま「ステージ済みなし → 全部」にしないため。
 */
export function canCommit(o: { status: ScmStatus | null; fresh: boolean; busy: boolean; amend: boolean; message: string }): boolean {
  const s = o.status;
  if (!s || !o.fresh || o.busy) return false;
  // 衝突が残っている間の全部コミットは、衝突の印ごと解決済みにしてしまうので止める（core も断る）
  if (!s.changes.some((c) => c.staged) && s.conflicts?.length) return false;
  // 直せない（分岐元のコミットしか無い）のに amend を選んだまま: 読み直して直せなくなったときにチェックが外せず残らないよう、ここでも止める
  if (o.amend && !(s.amendable ?? s.commits.length > 0)) return false;
  return o.amend || (!!o.message.trim() && s.changes.length > 0);
}

/**
 * コミットのメッセージを作るときに中身を渡さないファイル: 承認ルールの deny のパス（エージェントに読ませないもの）。
 * 作業フォルダからの相対の glob だけ（絶対パス・~ のものは作業ツリーの差分に出ない）。秘密を含みやすいファイルは core がいつも除く
 */
export function messageExcludes(rules: readonly Pick<ApprovalRule, 'action' | 'paths'>[]): string[] {
  const paths = rules.filter((r) => r.action === 'deny').flatMap((r) => r.paths ?? []).flatMap(expandBraces);
  return [...new Set(paths.filter((p) => p.trim() && !p.startsWith('/') && !p.startsWith('~')))];
}

/** 承認ルールの glob の `{a,b}`（選択）を、git の pathspec が読める形に開く（git は `{` を読まず、黙って何も除かない） */
function expandBraces(p: string): string[] {
  const m = /\{([^{}]*)\}/.exec(p);
  if (!m) return [p];
  return m[1].split(',').flatMap((alt) => expandBraces(p.slice(0, m.index) + alt + p.slice(m.index + m[0].length)));
}

/** 衝突しているファイル。ours・theirs はその側に版があるか（その側で消したものは false） */
export interface Conflict {
  path: string;
  ours: boolean;
  theirs: boolean;
}

/** 衝突したファイルをどうするか: こちらの版・あちらの版・今のファイルを解決済みにする */
export type ConflictTake = 'ours' | 'theirs' | 'mark';

/**
 * ours・theirs の呼び名。rebase では ours が取り込み先（上流）、theirs が自分のコミットになる（merge などと逆）
 */
export function sideLabels(op: Operation | null | undefined): { ours: string; theirs: string } {
  return op === 'rebase'
    ? { ours: '取り込み先（ours）', theirs: '自分のコミット（theirs）' }
    : { ours: '現在（ours）', theirs: '入力側（theirs）' };
}

/** 片方の版を選んだときに消えるものの説明（確かめる文に使う）。版が無い側を選ぶとファイルを消す */
export function takeWarning(c: Conflict, take: 'ours' | 'theirs', op: Operation | null | undefined): string {
  const labels = sideLabels(op);
  const [keep, drop] = take === 'ours' ? [labels.ours, labels.theirs] : [labels.theirs, labels.ours];
  const has = take === 'ours' ? c.ours : c.theirs;
  return has
    ? `${c.path} を${keep}の内容にします。${drop}の変更は失われます`
    : `${keep}では ${c.path} が削除されています。ファイルを削除します（${drop}の変更は失われます）`;
}

/** CI の結果（asterism-forge の `Check`。今のコミットの、ワークフローごとの最後の実行）。 */
export interface CiCheck {
  name: string;
  state: 'pending' | 'success' | 'failure' | 'neutral';
  url: string;
}

/** まとめた結果: 1 つでも実行中なら実行中、1 つでも失敗なら失敗、それ以外で成功があれば成功。CI が無ければ null */
export function ciSummary(checks: CiCheck[]): 'pending' | 'success' | 'failure' | null {
  if (checks.some((c) => c.state === 'pending')) return 'pending';
  if (checks.some((c) => c.state === 'failure')) return 'failure';
  return checks.some((c) => c.state === 'success') ? 'success' : null;
}
