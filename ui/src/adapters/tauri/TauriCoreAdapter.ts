import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { CommandArgs, CommandInfo } from '../../domain/command';
import type { CoreEvent } from '../../domain/core-event';
import { serialQueue } from '../../domain/serial';
import type { CorePort } from '../../ports/CorePort';

/** 時間のかかるコマンド（git・gh を呼ぶ）。待ち行列に入れず、別の窓口に送る */
const SLOW = ['worktree.', 'scm.', 'forge.'];

/** アプリの中で動く core（src-tauri の core_commands / core_run と、全ウィンドウに配られる core-event）。 */
export class TauriCoreAdapter implements CorePort {
  /**
   * core_run はメインスレッドで待たない（別スレッドで動く）ので、送った順はここで守る:
   * 前のコマンドが終わってから次を送る（画面が待たずに続けて送る並べ替え・対応済みなどの順が変わらないように）
   */
  private readonly inOrder = serialQueue();

  commands(): Promise<CommandInfo[]> {
    return invoke('core_commands');
  }

  async run(id: string, args: CommandArgs): Promise<unknown> {
    try {
      if (SLOW.some((p) => id.startsWith(p))) return await invoke('core_run_slow', { id, args });
      return await this.inOrder(() => invoke('core_run', { id, args }));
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
