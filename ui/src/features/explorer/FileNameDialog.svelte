<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import { baseName, childPath, nameProblem, parentOf } from '../../domain/explorer-path';
  import type { Task } from '../../domain/task';

  /**
   * エクスプローラーの「新しいファイル」「新しいフォルダ」「名前の変更」の名前を入れる（1 つの名前。/ は使えない）。
   * 作る・変えるのは core（作業ツリーの外を指すパスと、あるものの上書きは断る）。済んだらファイルの一覧を読み直す
   */
  let { task, mode, path, onClose }: { task: Task; mode: 'newFile' | 'newFolder' | 'rename'; path: string; onClose: () => void } = $props();
  const { ports, ui } = useApp();
  const TITLE = { newFile: '新しいファイル', newFolder: '新しいフォルダ', rename: '名前の変更' };

  let dialog: HTMLDialogElement;
  let input: HTMLInputElement;
  let name = $state(untrack(() => (mode === 'rename' ? baseName(path) : '')));
  let busy = $state(false);
  let error = $state<string | null>(null);
  const dir = $derived(mode === 'rename' ? parentOf(path) : path);

  onMount(() => {
    dialog.showModal();
    input.focus();
    // 名前の変更は、拡張子の前までを選んでおく（VS Code と同じ）
    const dot = name.lastIndexOf('.');
    input.setSelectionRange(0, dot > 0 ? dot : name.length);
  });

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const n = name.trim();
    error = nameProblem(n);
    if (error) return;
    const target = childPath(dir, n);
    busy = true;
    try {
      if (mode === 'rename') {
        if (target !== path) await ports.files.rename(task, path, target);
      } else await ports.files.create(task, target, mode === 'newFolder');
      ui.scmChanged++;
      dialog.close();
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      busy = false;
    }
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && !busy && dialog.close()}
  aria-labelledby="file-name-title"
  class="m-auto w-[min(420px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <form class="flex flex-col gap-3 p-5 text-xs" onsubmit={submit}>
    <h2 id="file-name-title" class="text-sm font-semibold">{TITLE[mode]}</h2>
    <label class="flex flex-col gap-1">
      <span class="text-muted">{mode === 'rename' ? `${path} の新しい名前` : `${dir || 'ルート'} に作成する名前`}</span>
      <input bind:this={input} bind:value={name} class="rounded-md border border-line bg-raised px-2 py-1.5 font-mono" spellcheck="false" autocomplete="off" />
    </label>
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2">
      <button type="button" class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy}>キャンセル</button>
      <button type="submit" class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg disabled:opacity-50" disabled={busy}>
        {mode === 'rename' ? '変更' : '作成'}
      </button>
    </div>
  </form>
</dialog>
