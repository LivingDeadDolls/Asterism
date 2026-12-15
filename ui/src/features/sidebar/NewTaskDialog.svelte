<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import { slugify } from '../../domain/slug';
  import type { RepoRef } from '../../domain/task';

  /** プロジェクトにタスクを作るポップアップ。後ろはぼかして暗くする。Esc か「キャンセル」で閉じる */
  let { repo, onClose }: { repo: RepoRef; onClose: () => void } = $props();
  const { tasks, sessions, config } = useApp();

  let dialog: HTMLDialogElement;
  let title = $state('');
  // svelte-ignore state_referenced_locally
  let agent = $state(config.snapshot?.config.agents.default ?? 'claude');
  const profiles = $derived(Object.entries(config.snapshot?.config.agents.profiles ?? {}).filter(([, p]) => p.enabled));
  const slug = $derived(slugify(title));

  onMount(() => dialog.showModal());

  function create(e: SubmitEvent) {
    e.preventDefault();
    if (!title.trim()) return;
    sessions.start(tasks.add(repo, title.trim(), agent));
    dialog.close();
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  aria-labelledby="new-task-title"
  class="m-auto w-[min(480px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <form class="flex flex-col gap-4 p-5" onsubmit={create}>
    <h2 id="new-task-title" class="text-sm font-semibold">{repo.name} にタスクを作成</h2>
    <label class="flex flex-col gap-1.5 text-xs">
      <span class="text-muted">タスク名</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        class="rounded-md border border-line bg-bg px-3 py-2 text-sm outline-none focus:border-accent"
        placeholder="例: ログイン後のリダイレクトを直す"
        bind:value={title}
        required
        autofocus
      />
      <span class="text-[11px] text-muted">
        ブランチ: <code class="font-mono">asterism/{slug || 'task-…'}</code>
      </span>
    </label>
    <fieldset class="flex flex-col gap-1.5 text-xs">
      <legend class="mb-1.5 text-muted">エージェント</legend>
      <div class="flex flex-wrap gap-2">
        {#each profiles as [name, p] (name)}
          <label class="flex cursor-pointer items-center gap-1.5 rounded-md border px-2.5 py-1.5 {agent === name ? 'border-accent bg-raised' : 'border-line'}">
            <input type="radio" class="sr-only" name="agent" value={name} bind:group={agent} />
            <ProviderLogo provider={p.provider} size={14} />{p.label || name}
          </label>
        {/each}
      </div>
    </fieldset>
    <div class="flex justify-end gap-2">
      <button type="button" class="rounded-md border border-line px-3 py-1.5 text-xs" onclick={() => dialog.close()}>キャンセル</button>
      <button type="submit" class="rounded-md bg-accent px-3 py-1.5 text-xs font-semibold text-bg disabled:opacity-50" disabled={!title.trim()}>作成</button>
    </div>
  </form>
</dialog>
