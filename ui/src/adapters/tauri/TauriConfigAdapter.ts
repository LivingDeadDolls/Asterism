import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { ConfigContext, ConfigSnapshot, EditableLayer, ProfileInfo } from '../../domain/config/snapshot';
import type { ConfigPort } from '../../ports/ConfigPort';

/** src-tauri/src/commands/config_*.rs を呼ぶ。 */
export class TauriConfigAdapter implements ConfigPort {
  readonly writable = true;

  snapshot(ctx: ConfigContext): Promise<ConfigSnapshot> {
    return invoke('config_snapshot', { ctx });
  }

  schema(): Promise<Record<string, unknown>> {
    return invoke('config_schema');
  }

  set(layer: EditableLayer, ctx: ConfigContext, key: string[], value: unknown, version?: string): Promise<void> {
    return invoke('config_set', { layer, ctx, key, value: value ?? null, version: version ?? null });
  }

  open(layer: EditableLayer, ctx: ConfigContext): Promise<string | null> {
    return invoke('config_open', { layer, ctx });
  }

  profiles(ctx: ConfigContext): Promise<ProfileInfo> {
    return invoke('config_profiles', { ctx });
  }

  useProfile(name: string): Promise<void> {
    return invoke('config_profile_use', { name });
  }

  bindProfile(ctx: ConfigContext, name: string | null): Promise<void> {
    return invoke('config_profile_bind', { ctx, name });
  }

  exportProfile(name: string): Promise<string> {
    return invoke('config_profile_export', { name });
  }

  onChange(listener: () => void): () => void {
    const unlisten = listen('config://changed', () => listener());
    return () => void unlisten.then((f) => f());
  }
}
