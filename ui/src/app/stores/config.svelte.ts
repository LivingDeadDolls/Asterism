import { mcpServersFor, type McpServerSpec } from '../../domain/agent-launch';
import type { ConfigContext, ConfigSnapshot, EditableLayer, ProfileInfo } from '../../domain/config/snapshot';
import type { ConfigPort } from '../../ports/ConfigPort';

/** いま開いているタスクの文脈で有効な設定。ファイルが変わったら読み直す。 */
export class ConfigStore {
  snapshot = $state<ConfigSnapshot | null>(null);
  schema = $state<Record<string, unknown> | null>(null);
  ctx = $state<ConfigContext>({});
  error = $state<string | null>(null);
  /** 設定プロファイルの一覧と、この文脈で使っているもの */
  profiles = $state<ProfileInfo | null>(null);

  constructor(private readonly port: ConfigPort) {
    port.onChange(() => void this.reload());
  }

  get writable() {
    return this.port.writable;
  }

  async init() {
    this.schema = await this.port.schema();
    await this.reload();
  }

  /**
   * ターミナルで起動するエージェントの承認モードと、渡す MCP サーバー。表示中の snapshot は使わない（タスクを切り替えた直後の読み直し中や、読み直しに失敗したときは、
   * 前のタスクのもののまま。全許可のタスクの設定で、通常のタスクのエージェントを起動しないように）。読めなければ例外
   */
  async terminalLaunchOf(ctx: ConfigContext): Promise<{ mode: NonNullable<ConfigSnapshot['config']['approval']['mode']>; mcp: McpServerSpec[] }> {
    const config = (await this.port.snapshot(ctx)).config;
    // 渡す MCP サーバーも同じ文脈（起動するエージェント）で選ぶ
    return { mode: config.approval.mode ?? 'supervised', mcp: mcpServersFor(config, ctx.agent ?? '') };
  }

  async useContext(ctx: ConfigContext) {
    this.ctx = ctx;
    await this.reload();
  }

  /** 読み直しの番号。重なった読み直しは、最後に頼んだものの結果だけを使う（タスクを素早く切り替えたとき、前のタスクの設定で上書きしない） */
  private seq = 0;

  /** snapshot を読んだ文脈（JSON）。タスクを切り替えた直後は、読み終えるまで前のタスクの文脈のまま */
  loadedFor = $state<string | null>(null);

  /** 今の snapshot が、この文脈で読んだものか */
  isLoadedFor(ctx: ConfigContext): boolean {
    return this.snapshot !== null && this.loadedFor === JSON.stringify(ctx);
  }

  async reload() {
    const mine = ++this.seq;
    const ctx = this.ctx;
    try {
      const [snapshot, profiles] = await Promise.all([this.port.snapshot(ctx), this.port.profiles(ctx)]);
      if (mine !== this.seq) return;
      this.snapshot = snapshot;
      this.loadedFor = JSON.stringify(ctx);
      this.profiles = profiles;
      this.error = null;
    } catch (e) {
      if (mine === this.seq) this.error = String(e);
    }
  }

  async set(layer: EditableLayer, key: string[], value: unknown) {
    // 番号で配列の要素を書くとき・配列ごと書き戻すときは、読んだときの版を添える（ほかの窓・CLI が先に足した要素を消さないように断られる）
    const version = /^\d+$/.test(key.at(-1) ?? '') || Array.isArray(value) ? this.snapshot?.versions?.[layer] : undefined;
    try {
      await this.port.set(layer, this.ctx, key, value, version);
      await this.reload();
    } catch (e) {
      // 断られたら、今のファイルを読み直して見せる（読み直しは error を消すので、理由はその後に出す）
      await this.reload();
      this.error = String(e);
    }
  }

  /** 設定プロファイルを切り替える・リポジトリに結び付ける（null で外す）。終わったら読み直す */
  async useProfile(name: string) {
    await this.guard(() => this.port.useProfile(name));
  }

  async bindProfile(name: string | null) {
    await this.guard(() => this.port.bindProfile(this.ctx, name));
  }

  exportProfile(name: string) {
    return this.port.exportProfile(name);
  }

  private async guard(op: () => Promise<void>) {
    try {
      await op();
      await this.reload();
    } catch (e) {
      this.error = String(e);
    }
  }

  open(layer: EditableLayer) {
    return this.port.open(layer, this.ctx);
  }
}
