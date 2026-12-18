import type { RepoRef } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { ProjectPort } from '../../ports/ProjectPort';
import type { RepoPort } from '../../ports/RepoPort';

/** 前の作り（LocalStorageProjectAdapter）が使っていたキー。取り込んだ後も消さない。 */
const ADDED = 'asterism.projects';
const HIDDEN = 'asterism.projects.hidden';
/** 取り込み済みの印 */
const IMPORTED = 'asterism.projects.importedToCore';

type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;

/**
 * プロジェクトの一覧を core（asterism-task の project.*）に持たせる。アプリ（Tauri）で使う。
 * 最初から入っているもの（builtin。今のアプリでは空）は起動のたびに project.seed で載せる（外したものは戻らない）。
 * 前の作りで localStorage に置いていた追加・除外は、初めの 1 回だけ core に取り込む。
 */
export class CoreProjectAdapter implements ProjectPort {
  private ready: Promise<void> | null = null;
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly builtin: RepoPort;
  private readonly storage: KeyValueStore;

  constructor(core: CorePort, builtin: RepoPort, storage: KeyValueStore) {
    this.core = core;
    this.builtin = builtin;
    this.storage = storage;
  }

  private prepare(): Promise<void> {
    this.ready ??= (async () => {
      const builtin = await this.builtin.list();
      await this.core.run('project.seed', { projects: builtin.filter((r) => r.root).map(({ name, root }) => ({ name, root })) });
      if (this.storage.getItem(IMPORTED)) return;
      // 追加したもの: 名前はタスクの ID の前半なので、そのままの名前で載せる
      const added = read<RepoRef[]>(this.storage, ADDED, []).filter((r) => r.root);
      await this.core.run('project.seed', { projects: added.map(({ name, root }) => ({ name, root })) });
      // 隠したもの（キーは root か名前）
      const current = (await this.core.run('project.list', {})) as RepoRef[];
      for (const key of read<string[]>(this.storage, HIDDEN, [])) {
        const p = current.find((r) => r.root === key || r.name === key);
        if (p) await this.core.run('project.remove', { project: p.name });
      }
      this.storage.setItem(IMPORTED, '1');
    })().catch((e) => {
      // 失敗を覚えない（覚えると、読み込み直すまで一覧・追加・削除が全部失敗する）。seed と取り込みは何度流しても同じ
      this.ready = null;
      throw e;
    });
    return this.ready;
  }

  async list(): Promise<RepoRef[]> {
    await this.prepare();
    return (await this.core.run('project.list', {})) as RepoRef[];
  }

  async add(root: string): Promise<RepoRef> {
    await this.prepare();
    return (await this.core.run('project.add', { root })) as RepoRef;
  }

  async remove(repo: RepoRef): Promise<void> {
    await this.prepare();
    await this.core.run('project.remove', { project: repo.name });
  }
}

function read<T>(storage: KeyValueStore, key: string, fallback: T): T {
  try {
    return (JSON.parse(storage.getItem(key) ?? 'null') as T) ?? fallback;
  } catch {
    return fallback;
  }
}
