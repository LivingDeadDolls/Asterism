<script lang="ts">
  import { useApp } from '../../app/context';
  import { describeReason, type Decision } from '../../domain/approval';

  const { ports, config } = useApp();

  let agent = $state('claude');
  let kind = $state('execute');
  let command = $state('npm test && curl https://example.com');
  let paths = $state('');
  let result = $state<Decision | null>(null);

  async function test() {
    result = await ports.approval.decide(config.ctx, {
      agent,
      kind,
      command: command || undefined,
      paths: paths.split(',').map((p) => p.trim()).filter(Boolean),
    });
  }
  const input = 'rounded border border-line bg-bg px-2 py-1 text-xs';
</script>

<div class="mt-3 rounded-md border border-line p-3">
  <div class="mb-2 text-xs font-semibold">ルールを試す（いまのタスクの文脈で評価）</div>
  <div class="flex flex-wrap gap-2">
    <input class="{input} w-20" bind:value={agent} aria-label="agent" />
    <input class="{input} w-20" bind:value={kind} aria-label="kind" />
    <input class="{input} min-w-60 flex-1 font-mono" bind:value={command} placeholder="command" aria-label="command" />
    <input class="{input} w-40 font-mono" bind:value={paths} placeholder="paths（カンマ区切り）" aria-label="paths" />
    <button class="rounded bg-accent px-3 text-xs font-semibold text-bg" onclick={test}>判定</button>
  </div>
  {#if result}
    <div class="mt-2 text-xs">
      → <b class={result.action === 'allow' ? 'text-ok' : result.action === 'deny' ? 'text-err' : 'text-warn'}>{result.action}</b>
      （{describeReason(result.reason)}）
    </div>
  {/if}
</div>
