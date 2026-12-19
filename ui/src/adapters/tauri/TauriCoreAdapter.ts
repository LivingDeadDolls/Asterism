import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { CommandArgs, CommandInfo } from '../../domain/command';
import type { CoreEvent } from '../../domain/core-event';
import type { CorePort } from '../../ports/CorePort';

/** アプリの中で動く core（src-tauri の core_commands / core_run と、全ウィンドウに配られる core-event）。 */
export class TauriCoreAdapter implements CorePort {
  commands(): Promise<CommandInfo[]> {
    return invoke('core_commands');
  }

  async run(id: string, args: CommandArgs): Promise<unknown> {
    try {
      // git・gh を呼ぶ worktree.*・scm.*・forge.* は時間がかかるので、メインスレッドで待たない窓口に送る（ほかは送った順に動く窓口）
      return await invoke(['worktree.', 'scm.', 'forge.'].some((p) => id.startsWith(p)) ? 'core_run_slow' : 'core_run', { id, args });
    } catch (e) {
      // Rust の CommandError（{ code, message }）を Error にする
      throw new Error((e as { message?: string })?.message ?? String(e));
    }
  }

  onEvent(listener: (e: CoreEvent) => void): () => void {
    const off = listen<CoreEvent>('core-event', (e) => listener(e.payload));
    return () => void off.then((f) => f());
  }
}
