<script lang="ts">
  import type { EditableLayer, ScopedRule } from '../../domain/config/snapshot';
  import type { ApprovalRule } from '../../domain/config/types.gen';
  import RuleRow from './RuleRow.svelte';
  import RuleTester from './RuleTester.svelte';
  import SettingsSection from './SettingsSection.svelte';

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

<SettingsSection title="ルール">
  <div>
    <p class="px-4 pt-3 text-xs text-muted">
      上から順に評価し、最初に一致したものを使います。{layer === 'repo' ? 'このプロジェクトのルールだけを編集できます（グローバルのルールにはラベルが付きます）。' : ''}
    </p>
    <div class="overflow-x-auto px-2 py-2"><table class="w-full min-w-[560px] text-left text-xs">
      <thead class="text-[11px] text-muted">
        <tr><th class="px-1 py-1 font-normal">エージェント</th><th class="px-1 font-normal">種類</th><th class="w-[36%] px-1 font-normal">コマンド</th><th class="w-[22%] px-1 font-normal">パス</th><th class="px-1 font-normal">動作</th><th class="px-1 text-center font-normal">固定</th><th></th></tr>
      </thead>
      <tbody>
        {#each ordered as r (`${r.layer}-${r.index}`)}
          <RuleRow
            rule={r.rule}
            from={r.layer === layer ? undefined : r.layer}
            editable={!disabled && r.layer === layer}
            lockable={layer === 'global' && r.layer === 'global'}
            onChange={(next) => replace(r.index, next)}
            onRemove={() => remove(r.index)}
          />
        {:else}
          <tr><td colspan="7" class="px-1 py-2 text-muted">ルールはありません（どのコマンドも「承認の方法」に従います）</td></tr>
        {/each}
      </tbody>
    </table></div>
    <div class="flex items-center gap-3 px-4 pb-3">
      <button class="rounded-md border border-line px-2 py-1 text-xs hover:bg-raised disabled:opacity-40" {disabled} onclick={add}>＋ ルールを追加</button>
      <span class="text-[11px] text-muted">「許可」は、シェルの制御記号（&amp;&amp; ; | $( &gt; など）を含むコマンドには一致しません。</span>
    </div>
  </div>
</SettingsSection>
<SettingsSection title="ルールを試す" collapsible>
  <RuleTester />
</SettingsSection>
