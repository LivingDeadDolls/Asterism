// `pnpm tauri build` の前に、CLI（asterism）を release でビルドし、Tauri のサイドカーの置き場
// （src-tauri/binaries/asterism-<target triple>）へコピーする。Asterism.app の Contents/MacOS に入る。
// 置き場は .gitignore 済み。dev と cargo test は基本の tauri.conf.json だけを使うので、サイドカーは要らない。
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const triple =
  process.env.TAURI_ENV_TARGET_TRIPLE ||
  /^host: (.+)$/m.exec(execFileSync('rustc', ['-vV'], { encoding: 'utf8' }))?.[1];
if (!triple) throw new Error('target triple を決められません（rustc -vV に host がない）');

execFileSync('cargo', ['build', '--release', '-p', 'asterism-cli', '--target', triple], { cwd: root, stdio: 'inherit' });
const dir = `${root}src-tauri/binaries`;
mkdirSync(dir, { recursive: true });
copyFileSync(`${root}target/${triple}/release/asterism`, `${dir}/asterism-${triple}`);
console.log(`サイドカー: src-tauri/binaries/asterism-${triple}`);
