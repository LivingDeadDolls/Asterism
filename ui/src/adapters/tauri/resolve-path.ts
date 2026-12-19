import { invoke } from '@tauri-apps/api/core';

/** 設定に書いたパス（`~/.asterism/...`・`~/...`）を絶対パスにする（src-tauri の path_resolve。`~/.asterism` は ASTERISM_HOME）。 */
export const resolvePath = (path: string): Promise<string> => invoke<string>('path_resolve', { path });
