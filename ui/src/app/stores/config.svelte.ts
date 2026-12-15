import type { ConfigContext, ConfigSnapshot, EditableLayer } from '../../domain/config/snapshot';
import type { ConfigPort } from '../../ports/ConfigPort';

/** いま開いているタスクの文脈で有効な設定。ファイルが変わったら読み直す。 */
export class ConfigStore {
  snapshot = $state<ConfigSnapshot | null>(null);
  schema = $state<Record<string, unknown> | null>(null);
  ctx = $state<ConfigContext>({});
  error = $state<string | null>(null);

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

  async useContext(ctx: ConfigContext) {
    this.ctx = ctx;
    await this.reload();
  }

  async reload() {
    try {
      this.snapshot = await this.port.snapshot(this.ctx);
      this.error = null;
    } catch (e) {
      this.error = String(e);
    }
  }

  async set(layer: EditableLayer, key: string[], value: unknown) {
    try {
      await this.port.set(layer, this.ctx, key, value);
      await this.reload();
    } catch (e) {
      this.error = String(e);
    }
  }

  open(layer: EditableLayer) {
    return this.port.open(layer, this.ctx);
  }
}
