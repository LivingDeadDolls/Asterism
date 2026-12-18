/** 新しい版の確かめと入れ替え（GitHub Releases の latest.json と Tauri の updater）。 */
export interface UpdatePort {
  /** 新しい版があるか。`enabled` が false なら、確かめる設定（公開鍵）が無いので確かめていない */
  check(): Promise<{ enabled: boolean; update: { version: string; notes: string | null } | null }>;
  /** 新しい版を落として入れ替え、起動し直す */
  install(): Promise<void>;
}
