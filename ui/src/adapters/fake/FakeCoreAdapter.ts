import specs from '../../domain/core-commands.json' with { type: 'json' };
import type { CommandArgs, CommandInfo } from '../../domain/command';
import type { Cleanup, CoreEvent, TaskSummary, TaskView } from '../../domain/core-event';
import { moveItem } from '../../domain/reorder.ts';
import { slugify, uniqueSlug } from '../../domain/slug.ts';
import type { CorePort } from '../../ports/CorePort';

/** 偽の作業ツリーのステージ済み（いつも空）の印 */
const FAKE_STAGED_ID = 'empty';

/**
 * ブラウザで開いたとき用の偽の core。Rust の asterism-task と同じ動きをする（並べ替えは moveItem、対応済みは集合）。
 * コマンドの説明は Rust が書き出した core-commands.json を使い、全 ID を実装していることをテストで確かめる。
 */
export class FakeCoreAdapter implements CorePort {
  private tasks: TaskSummary[] = [];
  private done = new Set<string>();
  private meta = new Map<string, Record<string, unknown>>();
  private projects: { name: string; root: string; removed: boolean }[] = [];
  private layouts = new Map<string, unknown>();
  private log = new Map<string, { seq: number; kind: string; entry: unknown }[]>();
  /** ワークツリー（パス → リポジトリとブランチ）とブランチ（`<リポジトリ>#<ブランチ>`）。git は呼ばず、作った・消したことを覚えるだけ */
  private worktrees = new Map<string, { root: string; branch: string }>();
  private branches = new Set<string>();
  private attached = new Map<string, { root: string; path: string; branch: string; base?: string }>();
  /** ターミナル（Rust の asterism-terminal と同じ決まり: 同じタスクとパネルなら付け直すだけで run は流さない）。シェルは動かさず、書いたものを出力として返す */
  private terminals = new Map<string, { task: string; panel: string; out: string }>();
  private nextTerminal = 1;
  /** エージェントとの会話（Rust の asterism-session の Conversations と同じ引数の検査。エージェントは動かさない）。ブラウザ版の画面は使わない */
  private conversations = new Map<string, { sent: string[] }>();
  private listeners = new Set<(e: CoreEvent) => void>();

  async commands(): Promise<CommandInfo[]> {
    return specs as CommandInfo[];
  }

  async run(id: string, args: CommandArgs): Promise<unknown> {
    const events: CoreEvent[] = [];
    // Rust と同じく、プロジェクトの一覧（外したものを除く）が変わったときだけ知らせる
    const visible = () => JSON.stringify(this.projects.filter((p) => !p.removed).map(({ name, root }) => [name, root]));
    const before = visible();
    const result = this.exec(id, args ?? {}, events);
    if (visible() !== before) events.push({ type: 'projectsChanged' });
    events.forEach((e) => this.listeners.forEach((l) => l(e)));
    return result;
  }

  onEvent(listener: (e: CoreEvent) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private conversation(session: unknown): { sent: string[] } {
    const c = this.conversations.get(String(session));
    if (!c) throw new Error(`会話 ${String(session)} は開始されていません`);
    return c;
  }

  private terminal(id: unknown): { task: string; panel: string; out: string } {
    const t = this.terminals.get(String(id));
    if (!t) throw new Error(`ターミナル ${String(id)} が見つかりません`);
    return t;
  }

  private find(id: unknown): TaskSummary {
    const t = this.tasks.find((x) => x.id === id);
    if (!t) throw new Error(`タスク \`${String(id)}\` が見つかりません`);
    return t;
  }

  private exec(id: string, a: CommandArgs, events: CoreEvent[]): unknown {
    switch (id) {
      case 'task.list':
        return this.tasks.map((t): TaskView => ({ ...t, done: this.done.has(t.id), ...(this.meta.has(t.id) ? { meta: this.meta.get(t.id) } : {}) }));
      case 'task.seed':
        for (const t of a.tasks as TaskSummary[]) {
          if (this.tasks.some((x) => x.id === t.id)) continue;
          this.tasks.push(t);
          events.push({ type: 'taskAdded', task: t });
        }
        return null;
      case 'task.add': {
        // Rust（asterism-task）と同じ検査: slug は英小文字・数字・- だけ
        if (a.slug !== undefined && !/^[a-z0-9-]+$/.test(String(a.slug))) throw new Error(`slug \`${String(a.slug)}\` には英小文字・数字・- だけを使ってください`);
        const project = String(a.project);
        // Rust と同じく、無い（外した）プロジェクトには作らない。ブラウザ版はプロジェクトを localStorage に持ち、偽の core に
        // 載せない（一覧が空のまま）ので、一覧を持っているときだけ確かめる
        if (this.projects.length && !this.projects.some((p) => p.name === project && !p.removed)) throw new Error(`プロジェクト \`${project}\` が見つかりません`);
        const taken = this.tasks.filter((t) => t.id.startsWith(`${project}/`)).map((t) => t.id.slice(project.length + 1));
        // Rust の slugify は NFKC をかけないので、小文字にした後の ASCII でない文字（全角英数字を含む）は区切りにする
        const base = (a.slug as string | undefined) || slugify(String(a.title).toLowerCase().replace(/[^\x00-\x7f]/g, '-')) || 'task';
        if (a.meta !== undefined && (typeof a.meta !== 'object' || a.meta === null || Array.isArray(a.meta))) throw new Error('meta にはオブジェクトを指定してください');
        const task = { id: `${project}/${uniqueSlug(base, taken)}`, project, title: String(a.title) };
        if (a.meta) this.meta.set(task.id, a.meta as Record<string, unknown>);
        this.tasks.push(task);
        events.push({ type: 'taskAdded', task });
        return task;
      }
      case 'task.setMeta': {
        this.find(a.task);
        const m = { ...(this.meta.get(String(a.task)) ?? {}) };
        if (a.value === undefined || a.value === null) delete m[String(a.key)];
        else m[String(a.key)] = a.value;
        if (Object.keys(m).length) this.meta.set(String(a.task), m);
        else this.meta.delete(String(a.task));
        events.push({ type: 'taskMetaChanged', task: String(a.task) });
        return null;
      }
      case 'task.editMetaList': {
        // Rust と同じく、中身まで等しい要素を消し、put を同じ id の要素と置き換える（無ければ末尾）。配列でない値は空として扱う
        this.find(a.task);
        const put = a.put as Record<string, unknown> | undefined;
        if (put !== undefined && typeof put?.id !== 'string') throw new Error('put には文字列の id を付けてください');
        const current = this.meta.get(String(a.task))?.[String(a.key)];
        const equal = (x: unknown, y: unknown) => JSON.stringify(sortKeys(x)) === JSON.stringify(sortKeys(y));
        const list = (Array.isArray(current) ? current : []).filter((v) => !((a.remove as unknown[] | undefined) ?? []).some((r) => equal(r, v)));
        const at = put ? list.findIndex((v) => (v as { id?: unknown })?.id === put.id) : -1;
        if (put && at >= 0) list[at] = put;
        else if (put) list.push(put);
        this.exec('task.setMeta', { task: a.task, key: a.key, value: list.length ? list : null }, events);
        return list;
      }
      case 'task.markDone': {
        // 本物と同じく末尾へ移す（一覧の順が対応済みにした順になる）
        const task = this.find(a.task);
        this.tasks = [...this.tasks.filter((t) => t !== task), task];
        this.done.add(task.id);
        events.push({ type: 'taskMarkedDone', task: task.id, cleanup: (a.cleanup as Cleanup) ?? 'none' });
        return null;
      }
      case 'task.remove': {
        this.find(a.task);
        const id = String(a.task);
        this.tasks = this.tasks.filter((t) => t.id !== id);
        this.done.delete(id);
        this.meta.delete(id);
        this.attached.delete(id); // Rust と同じく、タスクを消したら関連付けも忘れる
        events.push({ type: 'taskRemoved', task: id });
        return null;
      }
      case 'task.reopen':
        this.find(a.task);
        this.done.delete(String(a.task));
        events.push({ type: 'taskReopened', task: String(a.task) });
        return null;
      case 'task.move': {
        const from = this.find(a.task);
        const to = this.find(a.to);
        if (from === to) return null;
        this.tasks = moveItem(this.tasks, from, to);
        events.push({ type: 'taskOrderChanged', order: this.tasks.map((t) => t.id) });
        return null;
      }
      // 会話の記録（Rust の asterism-session と同じ。追記だけ、イベントは出さない）
      case 'session.append': {
        const rows = this.log.get(String(a.session)) ?? [];
        for (const r of a.rows as { kind: string; entry: unknown }[]) rows.push({ seq: rows.length + 1, kind: r.kind, entry: r.entry });
        this.log.set(String(a.session), rows);
        return { last: rows.length };
      }
      case 'session.events': {
        const rows = (this.log.get(String(a.session)) ?? []).filter((r) => a.kind === undefined || r.kind === a.kind);
        return rows.slice(-Math.min(Number(a.limit ?? 5000), 5000));
      }
      case 'session.list':
        return [...this.log].sort(([x], [y]) => x.localeCompare(y)).map(([session, rows]) => ({ session, count: rows.length }));
      // タブの配置（Rust の layout_commands と同じ。中身は見ない。イベントは出さない）
      case 'layout.list':
        return Object.fromEntries(this.layouts);
      case 'layout.save':
        if (!a.layout || typeof a.layout !== 'object' || Array.isArray(a.layout)) throw new Error('layout にはオブジェクトを指定してください');
        this.layouts.set(String(a.key), a.layout);
        return null;
      case 'layout.forget':
        this.layouts.delete(String(a.key));
        return null;
      // プロジェクト（Rust の asterism-task の project_commands と同じ規則。イベントは出さない）
      case 'project.list':
        return this.projects.filter((p) => !p.removed).map(({ name, root }) => ({ name, root }));
      case 'project.add': {
        // Rust と同じく、末尾の / を落として比べ、/ そのものは断る
        const root = String(a.root).replace(/\/+$/, '');
        if (!String(a.root).startsWith('/')) throw new Error(`/ 以外の絶対パスで指定してください: ${String(a.root)}`);
        if (!root) throw new Error(`/ 以外の絶対パスで指定してください: ${String(a.root)}`);
        const found = this.projects.find((p) => p.root === root);
        if (found) {
          found.removed = false;
          return { name: found.name, root: found.root };
        }
        const base = root.replace(/\/+$/, '').split('/').pop() || root;
        const name = uniqueSlug(base, this.projects.map((p) => p.name));
        this.projects.push({ name, root, removed: false });
        return { name, root };
      }
      case 'project.remove': {
        const p = this.projects.find((x) => x.name === a.project && !x.removed);
        if (!p) throw new Error(`プロジェクト \`${String(a.project)}\` が見つかりません`);
        p.removed = true;
        return null;
      }
      case 'project.seed': {
        const list = a.projects as { name: string; root: string }[];
        const bad = list.find((p) => !p.name || p.name.includes('/'));
        if (bad) throw new Error(`プロジェクト名に使えません: \`${bad.name}\``);
        for (const p of list) if (!this.projects.some((x) => x.name === p.name)) this.projects.push({ ...p, removed: false });
        return null;
      }
      // ワークツリー（Rust の asterism-worktree と同じ引数の検査。git は呼ばない）
      case 'worktree.create': {
        const [root, path, branch] = [abs(a.repoRoot), abs(a.path), branchName(a.branch)];
        if (path.split('/').includes('..')) throw new Error(`ワークツリーの場所に .. は使えません: ${path}`);
        if (this.worktrees.has(path)) throw new Error(`${path} はすでに存在します`);
        if (this.branches.has(`${root}#${branch}`)) throw new Error(`ブランチ ${branch} はすでに存在します`);
        this.worktrees.set(path, { root, branch });
        this.branches.add(`${root}#${branch}`);
        return { base: { kind: 'head', commit: '0000000' }, setup: { copied: [], linked: [], ran: [], error: null } };
      }
      // ソース管理（Rust の asterism-scm と同じ引数の検査。git は呼ばず、変更の無い作業ツリーとして答える）
      case 'scm.changes':
        abs(a.path);
        return [];
      case 'scm.diff': {
        abs(a.path);
        const file = String(a.file ?? '');
        if (!file || file.startsWith('-') || file.startsWith('/') || file.split('/').some((p) => p === '..' || p === '.' || p === ''))
          throw new Error(`ワークツリーの中の相対パスを指定してください: ${file}`);
        return { path: file, binary: false, hunks: [] };
      }
      case 'scm.status':
        abs(a.path);
        return { branch: null, base: null, ahead: 0, behind: 0, changes: [], conflicts: [], operation: null, commits: [], stagedId: FAKE_STAGED_ID };
      // 衝突の解決（Rust の asterism-scm の conflicts と同じ引数の検査）。変更の無い作業ツリーなので、衝突も途中の操作も無い
      case 'scm.resolve': {
        abs(a.path);
        if (!['ours', 'theirs', 'mark'].includes(String(a.take))) throw new Error('take には ours・theirs・mark のどれかを指定してください');
        throw new Error(`${String(a.file ?? '')} は競合していません`);
      }
      // コミットのメッセージ（Rust の asterism-scm の commit_message と同じ引数の検査）。変更が無いので作れない
      case 'scm.commitMessage':
        abs(a.path);
        if (!String(a.command ?? '').trim()) throw new Error('メッセージを生成するコマンドが空です');
        throw new Error('メッセージを生成する変更がありません');
      case 'scm.abort':
      case 'scm.continue':
        abs(a.path);
        throw new Error('途中の merge・rebase・cherry-pick・revert はありません');
      case 'scm.commit':
        abs(a.path);
        if (!String(a.message ?? '').trim() && a.amend !== true) throw new Error('コミットのメッセージが空です');
        // 偽の作業ツリーのステージ済みは変わらない（Rust と同じく、呼び出し元が見ていた印と違えば断る）
        if (a.stagedId !== undefined && a.stagedId !== FAKE_STAGED_ID)
          throw new Error('ステージ済みのファイルが表示と異なります。最新の状態を確認してから、もう一度コミットしてください');
        throw new Error('コミットする変更がありません');
      case 'scm.stage':
      case 'scm.unstage':
        abs(a.path);
        if (!Array.isArray(a.files) || a.files.some((f) => typeof f !== 'string' || !f || f.startsWith('/') || f.split('/').includes('..')))
          throw new Error('files にはワークツリーからの相対パスの配列を指定してください');
        return null;
      case 'forge.issue':
        abs(a.path);
        if (!String(a.ref ?? '').trim()) throw new Error('Issue の URL か番号を入力してください');
        // GitHub に触らず、番号だけを返す見本
        return { number: 1, title: 'サンプルの Issue', body: '', state: 'open', url: 'https://example.invalid/issues/1', repo: 'example/repo', projectRepo: 'example/repo' };
      // 偽の core には gh が無い
      case 'forge.authStatus':
        return { installed: false, path: null, version: null, accounts: [] };
      case 'forge.checks':
        abs(a.path);
        return [];
      case 'scm.push':
        abs(a.path);
        return null;
      case 'scm.search':
        abs(a.path);
        if (!String(a.query ?? '').trim()) throw new Error('検索する文字列が空です');
        return { matches: [], truncated: false };
      case 'scm.files':
        abs(a.path);
        return [];
      // 偽の core はファイルを持たないので、Rust と同じ検査（作業ツリーの外・.git を断る）だけをする
      case 'scm.create':
      case 'scm.rename': {
        abs(a.path);
        for (const f of id === 'scm.create' ? [a.file] : [a.from, a.to]) {
          const s = String(f ?? '');
          if (!s || s === '-' || s.startsWith('/') || s.split('/').some((p) => p === '..' || p === '.' || p === '' || p.toLowerCase() === '.git'))
            throw new Error(`ワークツリーの中の相対パスを指定してください: ${s}`);
        }
        return null;
      }
      // PR と Issue（Rust の asterism-forge と同じ引数の検査。GitHub には触らず、PR も Issue も無いものとして答える）
      case 'forge.prStatus':
        abs(a.path);
        return null;
      case 'forge.issues':
        abs(a.path);
        return [];
      case 'forge.prCreate':
        abs(a.path);
        if (!String(a.title ?? '').trim()) throw new Error('PR のタイトルが空です');
        throw new Error('偽の core には GitHub が無いため、PR を作成できません');
      case 'agent.start': {
        abs(a.cwd);
        const started = !this.conversations.has(String(a.session));
        if (started) this.conversations.set(String(a.session), { sent: [] });
        return { started };
      }
      case 'agent.send':
        this.conversation(a.session).sent.push(String(a.text));
        return null;
      case 'agent.cancel':
        this.conversation(a.session);
        return null;
      case 'agent.stop':
        this.conversation(a.session);
        this.conversations.delete(String(a.session));
        return null;
      case 'agent.pending':
        return [];
      case 'agent.answer':
        throw new Error(`承認待ち ${String(a.id)} が見つかりません`);
      case 'agent.status':
        return [...this.conversations.keys()].map((session) => ({ session, agentSession: null, running: false, exited: false, listeners: 0 }));
      case 'terminal.open': {
        abs(a.cwd);
        const found = [...this.terminals].find(([, t]) => t.task === a.task && t.panel === a.panel);
        if (found) return { id: found[0], created: false };
        const id = `t${this.nextTerminal++}`;
        this.terminals.set(id, { task: String(a.task), panel: String(a.panel), out: a.run ? `${String(a.run)}\r\n` : '' });
        return { id, created: true };
      }
      case 'terminal.write':
        this.terminal(a.id).out += String(a.data);
        return null;
      case 'terminal.read':
        return this.terminal(a.id).out.slice(-Number(a.maxBytes ?? 4096));
      case 'terminal.resize':
        this.terminal(a.id);
        return null;
      case 'terminal.close':
        if (a.id !== undefined) {
          this.terminal(a.id);
          this.terminals.delete(String(a.id));
        } else if (a.task !== undefined && a.panel !== undefined) {
          for (const [id, t] of this.terminals) if (t.task === a.task && t.panel === a.panel) this.terminals.delete(id);
        } else throw new Error('id か、task と panel のどちらかで指定してください');
        return null;
      case 'terminal.closeTask':
        for (const [id, t] of this.terminals) if (t.task === a.task) this.terminals.delete(id);
        return null;
      // エージェントのフックからの報告（偽の core はエージェントの状態を持たない。Rust と同じ引数の検査だけ）
      case 'terminal.agentReport':
        this.terminal(a.id);
        if (!['prompt', 'permission', 'stop', 'end'].includes(String(a.event))) throw new Error(`不明な報告です: ${String(a.event)}`);
        return null;
      // ブラウザでは、聞かれたコマンドは全部あることにする（列の見た目を確かめられるように）
      // 偽の core は出力を残さない
      // 偽の core はエージェントのセッションのファイルを読まない
      // 偽の core はエージェントのセッションのファイルを読まない
      case 'agentHistory.transcript':
        if (typeof a.cwd !== 'string' || !a.cwd.startsWith('/')) throw new Error(`絶対パスで指定してください: ${String(a.cwd)}`);
        return null;
      case 'agentHistory.subagentTranscript':
        if (typeof a.path !== 'string' || !a.path.startsWith('/')) throw new Error(`絶対パスで指定してください: ${String(a.path)}`);
        return null;
      case 'agentHistory.list':
        if (typeof a.cwd !== 'string' || !a.cwd.startsWith('/')) throw new Error(`絶対パスで指定してください: ${String(a.cwd)}`);
        return [];
      case 'terminal.saved':
        return null;
      // 偽の core は出力もエージェントも動かないので、待つものはすぐ時間切れとして返す
      case 'terminal.wait':
        this.terminal(a.id);
        if (typeof a.timeoutMs !== 'number') throw new Error('timeoutMs を指定してください');
        return { reason: 'timeout', output: '' };
      case 'agent.prompt':
        this.terminal(a.terminal);
        return { turn: 0 };
      // 偽のターミナルではエージェントが動かないので、送り先の候補も無い
      case 'agent.targets':
        if (typeof a.task !== 'string') throw new Error('task には文字列を指定してください');
        return [];
      case 'agent.wait':
        this.terminal(a.terminal);
        if (typeof a.timeoutMs !== 'number') throw new Error('timeoutMs を指定してください');
        return { outcome: 'timeout', turn: 0 };
      case 'terminal.clearResumable':
        this.terminal(a.id);
        return null;
      case 'terminal.which':
        if (!Array.isArray(a.commands)) throw new Error('commands には文字列の配列を指定してください');
        return a.commands;
      // 偽のターミナルはプロセスを持たないので、待ち受けているポートも無い
      case 'terminal.ports':
        if (typeof a.task !== 'string') throw new Error('task には文字列を指定してください');
        return [];
      case 'terminal.list':
        return [...this.terminals].map(([id, t]) => ({ id, task: t.task, panel: t.panel, pid: null, foreground: null, busy: false, exited: false }));
      case 'worktree.attach':
        abs(a.repoRoot);
        abs(a.path);
        this.attached.set(String(a.task), { root: String(a.repoRoot), path: String(a.path), branch: branchName(a.branch), base: a.base === undefined ? undefined : String(a.base) });
        events.push({ type: 'worktreeChanged', task: String(a.task) });
        return null;
      case 'worktree.get': {
        const r = this.attached.get(String(a.task));
        // Rust と同じく、同じ場所をほかのタスクも記録していたら渡さない（偽の core はパスの文字列で比べる）
        if (r && [...this.attached].some(([t, o]) => t !== String(a.task) && o.path === r.path))
          throw new Error(`${r.path} は別のタスクも関連付けているため、使用しません。どちらかのタスクを削除するか、使うタスクで worktree.attach をやり直して関連付けてください`);
        return r ?{ repoRoot: r.root, path: r.path, branch: r.branch, ...(r.base ? { base: r.base } : {}) } : null;
      }
      case 'worktree.status': {
        const [root, branch] = [abs(a.repoRoot), branchName(a.branch)];
        const path = a.path === undefined ? null : abs(a.path);
        return { uncommitted: 0, unpushed: 0, submoduleUnpushed: 0, submoduleUnknown: 0, worktreeExists: !!path && this.worktrees.has(path), branchExists: this.branches.has(`${root}#${branch}`) };
      }
      case 'worktree.teardown':
        if (!Array.isArray(a.commands)) throw new Error('commands には文字列の配列を指定してください');
        abs(a.path);
        return { copied: [], linked: [], ran: [], error: null };
      case 'worktree.remove': {
        const path = abs(a.path);
        if (!this.worktrees.delete(path)) throw new Error(`${path} はワークツリーではありません`);
        return null;
      }
      case 'worktree.deleteBranch': {
        const key = `${abs(a.repoRoot)}#${branchName(a.branch)}`;
        if ([...this.worktrees.values()].some((w) => `${w.root}#${w.branch}` === key)) throw new Error('ワークツリーで使っているブランチは削除できません');
        if (!this.branches.delete(key)) throw new Error(`ブランチ ${String(a.branch)} が見つかりません`);
        return null;
      }
      default:
        throw new Error(`コマンド \`${id}\` は登録されていません`);
    }
  }
}

/** 絶対パスだけを受け付ける（Rust と同じ）。 */
function abs(v: unknown): string {
  const s = String(v ?? '');
  if (!s.startsWith('/')) throw new Error(`絶対パスで指定してください: ${s}`);
  return s;
}

/** ブランチ名の最低限の検査（Rust と同じ）。 */
function branchName(v: unknown): string {
  const s = String(v ?? '');
  if (!s || s.startsWith('-') || /\s/.test(s)) throw new Error(`ブランチ名にできません: ${s}`);
  return s;
}

/** キーの順をそろえた写し（Rust の serde_json の値の比較は、オブジェクトのキーの順を見ない） */
function sortKeys(v: unknown): unknown {
  if (Array.isArray(v)) return v.map(sortKeys);
  if (v === null || typeof v !== 'object') return v;
  return Object.fromEntries(Object.entries(v).sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, x]) => [k, sortKeys(x)]));
}
