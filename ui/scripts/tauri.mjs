// `pnpm tauri <サブコマンド>` の薄い入口。`build` のときだけ、CLI をサイドカーとして入れる設定
// （src-tauri/tauri.bundle.conf.json）を足す。基本の tauri.conf.json に入れると、サイドカーのない
// checkout で cargo build / test / tauri dev が「resource path ... doesn't exist」で落ちるため。
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const args = process.argv.slice(2);
if (args[0] === 'build' && !args.includes('--config') && !args.includes('-c')) {
  args.push('--config', 'src-tauri/tauri.bundle.conf.json');
}
const r = spawnSync('tauri', args, { cwd: root, stdio: 'inherit', shell: false });
process.exit(r.status ?? 1);
