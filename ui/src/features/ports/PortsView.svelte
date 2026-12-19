<script lang="ts">
  import { useApp } from '../../app/context';

  /**
   * 右パネルの「ポート」: このタスクのターミナルから起動したプロセス（とその子）が待ち受けている TCP のポート。
   * 押すと http://localhost:<ポート> をブラウザで開く。開いている間 5 秒ごとに読み直す。
   */
  let { taskId }: { taskId: string } = $props();
  const { ports } = useApp();

  interface ListeningPort {
    port: number;
    pid: number;
    command: string;
  }

  let list = $state<ListeningPort[] | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    const task = taskId;
    let stale = false;
    const load = async () => {
      try {
        const r = (await ports.core.run('terminal.ports', { task })) as ListeningPort[];
        if (!stale) (list = r), (error = null);
      } catch (e) {
        if (!stale) error = e instanceof Error ? e.message : String(e);
      }
    };
    void load();
    const timer = setInterval(() => void load(), 5000);
    return () => {
      stale = true;
      clearInterval(timer);
    };
  });
</script>

<div class="p-2 text-xs">
  {#if error}
    <div class="text-err">{error}</div>
  {:else if list === null}
    <div class="text-muted">読み込み中…</div>
  {:else if list.length === 0}
    <div class="text-muted">このタスクのターミナルで待ち受けているポートはありません。開発サーバーを起動すると表示されます。</div>
  {:else}
    {#each list as p (`${p.port}-${p.pid}`)}
      <button
        class="flex w-full items-center gap-2 rounded px-1.5 py-1 text-left hover:bg-raised"
        title="http://localhost:{p.port} をブラウザで開く"
        onclick={() => void ports.desktop.openUrl(`http://localhost:${p.port}`)}
      >
        <span class="font-mono font-semibold text-accent">:{p.port}</span>
        <span class="min-w-0 flex-1 truncate">{p.command}</span>
      </button>
    {/each}
  {/if}
</div>
