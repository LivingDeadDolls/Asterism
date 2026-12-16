import type { IconName } from '../../components/icons/Icon.svelte';
import { ghUnavailable, type GhAuthStatus } from '../../domain/github-auth';
import type { Ports } from '../../ports';

/** タスク作成の「取り込み」のメニューの 1 行。取り込み元を足すとき（Jira など）はここに足し、NewTaskDialog に入力欄を足す */
export interface ImportSource {
  id: 'github';
  label: string;
  icon: IconName;
  /** 使えない理由（使えるなら null） */
  unavailable(ports: Ports): Promise<string | null>;
}

export const IMPORT_SOURCES: ImportSource[] = [
  {
    id: 'github',
    label: 'GitHub',
    icon: 'git',
    unavailable: async (ports) => ghUnavailable((await ports.core.run('forge.authStatus', {})) as GhAuthStatus),
  },
];
