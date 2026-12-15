<script lang="ts">
  import type { EditableLayer, ScopedRule } from '../../domain/config/snapshot';
  import type { ApprovalRule } from '../../domain/config/types.gen';
  import LayerBadge from './LayerBadge.svelte';
  import RuleRow from './RuleRow.svelte';
  import RuleTester from './RuleTester.svelte';

  /** index はファイル内の位置（不正で無視された行も数える）。'+' は末尾に追加、null は削除 */
  type SetRule = (index: number | '+', rule: ApprovalRule | null) => void;
  let { rules, layer, disabled, setRule }: { rules: ScopedRule[]; layer: EditableLayer; disabled: boolean; setRule: SetRule } =
    $props();

  // 評価する順に並べる: locked deny → タスク → リポジトリ → グローバル
  const ordered = $derived([
    ...rules.filter((r) => r.rule.locked),
    ...(['task', 'repo', 'global'] as const).flatMap((l) => rules.filter((r) => r.layer === l && !r.rule.locked)),
  ]);
  // 1 件ずつ書き換えるので、他の行のコメントや無視された行はファイルに残る
  const replace = (index: number, rule: ApprovalRule) => setRule(index, rule);
  const remove = (index: number) => setRule(index, null);
  const add = () => setRule('+', { agent: '*', kind: 'execute', action: 'ask' });
</script>

<section class="mt-4">
  <div class="mb-1 flex items-center gap-2">
    <h3 class="font-mono text-xs">approval.rules</h3>
    <span class="text-[11px] text-muted">上から順に評価し、最初に一致したものを使う。編集できるのは選んだ階層（{layer}）の行だけ</span>
  </div>
  <table class="w-full table-fixed text-left">
    <thead class="text-[11px] text-muted">
      <tr><th class="w-20">agent</th><th class="w-24">kind</th><th>command</th><th class="w-40">paths</th><th class="w-20">action</th><th class="w-12">locked</th><th class="w-6"></th></tr>
    </thead>
    <tbody>
      {#each ordered as r (`${r.layer}-${r.index}`)}
        <RuleRow
          rule={r.rule}
          editable={!disabled && r.layer === layer}
          lockable={layer === 'global' && r.layer === 'global'}
          onChange={(next) => replace(r.index, next)}
          onRemove={() => remove(r.index)}
        />
        <tr><td colspan="7" class="pb-1"><LayerBadge layer={r.layer} /> <span class="text-[10px] text-muted">#{r.index + 1}</span></td></tr>
      {/each}
    </tbody>
  </table>
  <button class="mt-2 rounded border border-line px-2 py-1 text-xs" {disabled} onclick={add}>＋ {layer} にルールを追加</button>
  <p class="mt-1 text-[11px] text-muted">allow はシェルの制御記号（&amp;&amp; ; | $( &gt; など）を含むコマンドには一致しません。</p>
  <RuleTester />
</section>
