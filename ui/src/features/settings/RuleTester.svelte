<script lang="ts">
  import { useApp } from '../../app/context';
  import { describeReason, type Decision } from '../../domain/approval';
  import { RULE_TOOL_KINDS } from '../../domain/tool-kind';

  const { ports, config } = useApp();

  let agent = $state('claude');
  let kind = $state('execute');
  let command = $state('npm test && curl https://example.com');
  let paths = $state('');
  let result = $state<Decision | null>(null);

  // 設定画面が読んでいる文脈（グローバルの画面ならグローバルまで、プロジェクトの設定ならそのリポジトリまで）のルールで判定する
  async function test() {
    result = await ports.approval.decide(config.ctx, {
      agent,
      kind,
      command: command || undefined,
      paths: paths.split(',').map((p) => p.trim()).filter(Boolean),
    });
  }
  const input = 'rounded-md border border-line bg-bg px-2 py-1 text-xs';
  const label: Record<string, string> = { allow: '許可', deny: '拒否', ask: '確認' };
</script>

<div class="px-4 py-3">
  <p class="mb-2 text-xs text-muted">この画面のルールで、コマンドがどう扱われるかを確認します。</p>
  <div class="flex flex-wrap gap-2">
    <input class="{input} w-24" bind:value={agent} placeholder="エージェント" aria-label="エージェント" />
    <select class={input} bind:value={kind} aria-label="種類">
      {#each RULE_TOOL_KINDS as [k, name] (k)}<option value={k}>{name}</option>{/each}
    </select>
    <input class="{input} min-w-60 flex-1 font-mono" bind:value={command} placeholder="コマンド" aria-label="コマンド" />
    <input class="{input} w-40 font-mono" bind:value={paths} placeholder="パス（カンマ区切り）" aria-label="パス" />
    <button class="rounded-md bg-accent px-3 text-xs font-semibold text-bg" onclick={test}>判定</button>
  </div>
  {#if result}
    <div class="mt-2 text-xs">
      → <b class={result.action === 'allow' ? 'text-ok' : result.action === 'deny' ? 'text-err' : 'text-warn'}>{label[result.action] ?? result.action}</b>
      （{describeReason(result.reason)}）
    </div>
  {/if}
</div>
