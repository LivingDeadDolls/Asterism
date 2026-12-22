<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import type { RepoRef } from '../../domain/task';

  /**
   * プロジェクトの削除の確認。「一覧から外す」はフォルダに触らない。
   * 「フォルダごと削除」はフォルダをゴミ箱に移す（消えるパスを見せ、赤いボタンにする）。
   */
  let { repo, onClose }: { repo: RepoRef; onClose: () => void } = $props();
  const { tasks, ports } = useApp();

  let dialog: HTMLDialogElement;
  let busy = $state(false);
  let error = $state<string | null>(null);
  const canTrash = $derived(!!repo.root && ports.trash.available);
  const count = $derived(tasks.tasksOf(repo.name).length);

  onMount(() => dialog.showModal());

  async function run(action: 'unlist' | 'trash') {
    busy = true;
    error = null;
    try {
      if (action === 'trash' && repo.root) await ports.trash.trash(repo.root);
      await tasks.removeRepo(repo);
      dialog.close();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && !busy && dialog.close()}
  aria-labelledby="remove-project-title"
  aria-describedby="remove-project-desc"
  class="m-auto w-[min(460px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-4 p-5 text-xs">
    <h2 id="remove-project-title" class="text-sm font-semibold">「{repo.name}」を削除しますか？</h2>
    <div id="remove-project-desc" class="flex flex-col gap-2 leading-relaxed">
      <!-- 選択肢が 1 つ（フォルダが無い）なら見出しを付けない -->
      <p>{#if repo.root}<b>一覧から削除</b>: {/if}サイドバーの一覧から削除します。フォルダとファイルは残ります。{count ? `このプロジェクトのタスク ${count} 件も一覧から削除されます。` : ''}</p>
      {#if repo.root}
        <p><b class="text-err">フォルダごと削除</b>: 次のフォルダをゴミ箱に移動します（Finder のゴミ箱から元に戻せます）。</p>
        <code class="rounded-md border border-err/40 bg-err/10 px-2.5 py-1.5 font-mono break-all text-err">{repo.root}</code>
      {/if}
    </div>
    {#if error}<p class="text-err" role="alert">{error}</p>{/if}
    <div class="flex justify-end gap-2">
      <!-- 既定のフォーカスは「キャンセル」（Enter で誤って消さないように） -->
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} disabled={busy} autofocus>キャンセル</button>
      <button class="rounded-md border border-line px-3 py-1.5 hover:bg-raised" onclick={() => run('unlist')} disabled={busy}>一覧から削除</button>
      {#if repo.root}
        <button
          class="rounded-md bg-err px-3 py-1.5 font-semibold text-white disabled:opacity-50"
          onclick={() => run('trash')}
          disabled={busy || !canTrash}
          title={canTrash ? '' : 'ブラウザ版では使用できません'}
        >
          フォルダごと削除
        </button>
      {/if}
    </div>
  </div>
</dialog>
