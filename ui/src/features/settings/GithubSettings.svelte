<script lang="ts">
  import { useApp } from '../../app/context';
  import { GH_COMMANDS, ghStep, ghVersionNumber, missingScopes, NEEDED_SCOPES, tokenSourceLabel, type GhAuthStatus } from '../../domain/github-auth';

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
  <button
    class="rounded px-2.5 py-1 text-xs {primary ? 'bg-accent font-semibold text-bg' : 'border border-line hover:bg-raised'}"
    title={command}
    onclick={() => runInTerminal(command)}>{label}</button
  >
{/snippet}

<div class="max-w-2xl text-xs">
  <p class="mb-3 text-muted">PR の作成や Issue・CI の表示に、GitHub CLI（gh）のログイン情報を使います。</p>
  <div class="mb-3 flex items-center gap-2 text-muted">
    {#if status?.version}<span title={status.path ?? undefined}>GitHub CLI {ghVersionNumber(status.version)}</span>{/if}
    <button class="rounded border border-line px-2 py-0.5 hover:bg-raised hover:text-fg" onclick={load} disabled={loading}>{loading ? '確認中…' : '再読み込み'}</button>
  </div>
  {#if copied}<p class="mb-3 text-muted" role="status">コピーしました: <code>{copied}</code></p>{/if}

  {#if error}
    <div class="text-err">確認できません: {error}</div>
  {:else if status && step}
    {#if step === 'missing'}
      <section class="rounded-md border border-line p-3">
        <h3 class="font-semibold">GitHub CLI がインストールされていません</h3>
        <p class="mt-1 text-muted" title="PATH、/opt/homebrew/bin、/usr/local/bin を検索しました">gh が見つかりませんでした。</p>
        <div class="mt-3 flex items-center gap-3">
          {@render action('Homebrew でインストール…', GH_COMMANDS.install, true)}
          <button class="text-accent hover:underline" onclick={() => void ports.desktop.openUrl('https://cli.github.com/')}>ほかのインストール方法</button>
        </div>
      </section>
    {:else}
      <section class="rounded-md border border-line p-3">
        <h3 class="font-semibold">アカウント</h3>
        {#each status.accounts as a (`${a.host}/${a.login}`)}
          {@const missing = missingScopes(a)}
          <div class="mt-2 flex items-start gap-2 border-t border-line pt-2 first:border-t-0 first:pt-0">
            <span class="mt-0.5 size-2 shrink-0 rounded-full {a.state === 'success' ? 'bg-ok' : 'bg-err'}"></span>
            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-1.5">
                <span class="font-semibold">{a.login}</span>
                <span class="text-muted">{a.host}</span>
                {#if a.active}<span class="rounded border border-line px-1 text-[10px] text-muted">使用中</span>{/if}
              </div>
              <div class="mt-0.5 text-[11px] {a.state === 'success' ? 'text-muted' : 'text-err'}" title={a.scopes ? `権限: ${a.scopes}` : undefined}>
                {a.state === 'success' ? 'ログイン済み' : 'ログインし直してください'}
                {#if a.gitProtocol} · Git の通信: {a.gitProtocol.toUpperCase()}{/if}
                · 認証情報の保存先: {tokenSourceLabel(a.tokenSource)}
              </div>
              {#if missing.length}<div class="mt-0.5 text-[11px] text-warn">権限が足りません: {missing.join('、')}</div>{/if}
            </div>
            <button class="rounded border border-line px-2 py-0.5 text-[11px] hover:bg-raised" title={GH_COMMANDS.logout(a.host, a.login)} onclick={() => runInTerminal(GH_COMMANDS.logout(a.host, a.login))}>ログアウト</button>
          </div>
        {:else}
          <p class="mt-1 text-muted">ログインしていません。</p>
        {/each}
        <div class="mt-3 flex flex-wrap items-center gap-2 border-t border-line pt-3">
          {#if step === 'login'}
            {@render action('GitHub にログイン…', GH_COMMANDS.login, true)}
          {:else if step === 'relogin'}
            {@render action('再ログイン…', GH_COMMANDS.login, true)}
            {@render action(`権限を追加（${NEEDED_SCOPES.join('、')}）…`, GH_COMMANDS.refresh)}
          {:else}
            {@render action('別のアカウントでログイン…', GH_COMMANDS.login)}
          {/if}
        </div>
      </section>
      <p class="mt-3 text-[11px] text-muted">
        {tasks.activeId
          ? 'ログイン・ログアウトは、開いているタスクのターミナルで gh を実行します。終わったら「再読み込み」をクリックしてください。'
          : 'タスクを開いていないため、ボタンをクリックするとコマンドをコピーします。ターミナルに貼り付けて実行してください。'}
      </p>
    {/if}
  {:else}
    <div class="text-muted">確認中…</div>
  {/if}
</div>
