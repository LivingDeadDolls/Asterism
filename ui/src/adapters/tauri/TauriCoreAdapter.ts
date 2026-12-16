import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { CommandArgs, CommandInfo } from '../../domain/command';
import type { CoreEvent } from '../../domain/core-event';
import { serialQueue } from '../../domain/serial';
import type { CorePort } from '../../ports/CorePort';
import { laneOf } from './core-lane';

/** アプリの中で動く core（src-tauri の core_commands / core_run と、全ウィンドウに配られる core-event）。 */
export class TauriCoreAdapter implements CorePort {
  /**
   * core_run はメインスレッドで待たない（別スレッドで動く）ので、送った順はここで守る（K66）:
   * 前のコマンドが終わってから次を送る。ターミナルは別の列（打った文字が、対応済みの片付けの git を待たないように）
   */
  private readonly lanes = { main: serialQueue(), terminal: serialQueue() };

  commands(): Promise<CommandInfo[]> {
    return invoke('core_commands');
  }

  async run(id: string, args: CommandArgs): Promise<unknown> {
    try {
      const lane = laneOf(id);
      if (lane === 'slow') return await invoke('core_run_slow', { id, args });
      return await this.lanes[lane](() => invoke('core_run', { id, args }));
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
