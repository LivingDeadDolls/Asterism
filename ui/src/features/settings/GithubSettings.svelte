<script lang="ts">
  import { useApp } from '../../app/context';
  import { GH_COMMANDS, ghStep, missingScopes, NEEDED_SCOPES, type GhAuthStatus } from '../../domain/github-auth';

  /**
   * 設定の「GitHub」: GitHub CLI（gh）があるか・どのアカウントでログインしているかを出し、
   * 入れる・ログインする・権限を足す・ログアウトするコマンドを、開いているタスクの新しいターミナルで流す（入力は利用者がする）。
   * Asterism はトークンを読まない・持たない（PR・Issue・CI は gh の認証で読む）。
   */
  let { close }: { close: () => void } = $props();
  const { ports, commands, tasks } = useApp();

  let status = $state<GhAuthStatus | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(false);
  let copied = $state<string | null>(null);

  async function load() {
    loading = true;
    try {
      status = (await ports.core.run('forge.authStatus', {})) as GhAuthStatus;
      error = null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      loading = false;
    }
  }
  void load();

  const step = $derived(status ? ghStep(status) : null);

  /** 開いているタスクの新しいターミナルで流し、設定を閉じてターミナルを見せる。タスクが無ければコピーするだけ */
  function runInTerminal(command: string) {
    if (!tasks.activeId) {
      void navigator.clipboard.writeText(command);
      copied = command;
      return;
    }
    close();
    void commands.run('terminal.new', { command });
  }
</script>

{#snippet action(label: string, command: string, primary = false)}
  <div class="mt-2 flex items-center gap-2">
    <button class="rounded px-2.5 py-1 text-xs {primary ? 'bg-accent font-semibold text-bg' : 'border border-line'}" onclick={() => runInTerminal(command)}>
      {tasks.activeId ? label : `${label}（コマンドをコピー）`}
    </button>
    <code class="truncate text-[11px] text-muted">{command}</code>
  </div>
{/snippet}

<div class="max-w-2xl text-xs">
  <p class="mb-3 text-muted">
    PR の作成・Issue・CI の表示は GitHub CLI（gh）の認証を使います。Asterism はトークンを読みません。ボタンを押すと、開いているタスクの新しいターミナルでコマンドが動きます（質問にはターミナルで答えます）。終わったら「確かめ直す」を押してください。
  </p>
  <div class="mb-3 flex items-center gap-2">
    <button class="rounded border border-line px-2 py-1" onclick={load} disabled={loading}>{loading ? '確かめています…' : '確かめ直す'}</button>
    {#if status?.version}<span class="text-muted">{status.version}{status.path ? ` · ${status.path}` : ''}</span>{/if}
  </div>
  {#if !tasks.activeId}
    <p class="mb-3 text-warn">タスクを開いていないので、ボタンはコマンドをコピーするだけです。ターミナルに貼り付けて動かしてください。</p>
  {/if}
  {#if copied}<p class="mb-3 text-muted" role="status">コピーしました: <code>{copied}</code></p>{/if}

  {#if error}
    <div class="text-err">確かめられません: {error}</div>
  {:else if status && step}
    {#if step === 'missing'}
      <section class="rounded-md border border-line p-3">
        <h3 class="font-semibold">1. GitHub CLI を入れる</h3>
        <p class="mt-1 text-muted">gh が見つかりません（PATH と /opt/homebrew/bin・/usr/local/bin を探しました）。</p>
        {@render action('Homebrew で入れる', GH_COMMANDS.install, true)}
        <button class="mt-2 text-accent underline" onclick={() => void ports.desktop.openUrl('https://cli.github.com/')}>ほかの入れ方（cli.github.com）</button>
      </section>
    {:else}
      <section class="rounded-md border border-line p-3">
        <h3 class="font-semibold">アカウント</h3>
        {#each status.accounts as a (`${a.host}/${a.login}`)}
          {@const missing = missingScopes(a)}
          <div class="mt-2 flex items-start gap-2 border-t border-line pt-2 first:border-t-0 first:pt-0">
            <span class="mt-0.5 size-2 shrink-0 rounded-full {a.state === 'success' ? 'bg-ok' : 'bg-err'}"></span>
            <div class="min-w-0 flex-1">
              <div><span class="font-semibold">{a.login}</span> <span class="text-muted">@ {a.host}{a.active ? '（使用中）' : ''}</span></div>
              <div class="text-[11px] text-muted">
                {a.state === 'success' ? 'ログイン済み' : `問題があります（${a.state}）`} · git: {a.gitProtocol || '-'} · トークンの置き場所: {a.tokenSource || '-'}
              </div>
              {#if a.scopes}<div class="text-[11px] text-muted">権限: {a.scopes}</div>{/if}
              {#if missing.length}<div class="text-[11px] text-warn">足りない権限: {missing.join('・')}</div>{/if}
            </div>
            <button class="rounded border border-line px-2 py-0.5 text-[11px]" onclick={() => runInTerminal(GH_COMMANDS.logout(a.host, a.login))}>ログアウト</button>
          </div>
        {:else}
          <p class="mt-1 text-muted">ログインしていません。</p>
        {/each}
        {#if step === 'login'}
          {@render action('ブラウザでログイン', GH_COMMANDS.login, true)}
        {:else if step === 'relogin'}
          {@render action('ログインし直す', GH_COMMANDS.login, true)}
          {@render action(`権限（${NEEDED_SCOPES.join('・')}）を足す`, GH_COMMANDS.refresh)}
        {:else}
          <p class="mt-2 text-ok">使えます。</p>
          {@render action('別のアカウントでログイン', GH_COMMANDS.login)}
        {/if}
      </section>
    {/if}
  {:else}
    <div class="text-muted">確かめています…</div>
  {/if}
</div>
