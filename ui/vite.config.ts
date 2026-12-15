import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defineConfig, type Plugin } from 'vite';

/**
 * dockview-core の ESM 版は CSS を含まず、CSS ファイルも配布していない（UMD 版の JS に埋め込みのみ）。
 * UMD 版から CSS の文字列を取り出し、`virtual:dockview.css` として読み込めるようにする。
 */
function dockviewCss(): Plugin {
  const id = 'virtual:dockview.css';
  return {
    name: 'asterism:dockview-css',
    resolveId: (source) => (source === id ? id : undefined),
    load(source) {
      if (source !== id) return;
      const umd = readFileSync(fileURLToPath(import.meta.resolve('dockview-core/dist/dockview-core.js')), 'utf8');
      const literal = umd.match(/s\.textContent = ("(?:[^"\\]|\\.)*");/)?.[1];
      if (!literal) throw new Error('dockview-core の UMD 版から CSS を見つけられない（版が変わった可能性）');
      return JSON.parse(literal) as string;
    },
  };
}

// Tauri の devUrl（tauri.conf.json）と同じポート
export default defineConfig({
  plugins: [dockviewCss(), svelte(), tailwindcss()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { target: 'safari17' },
});
