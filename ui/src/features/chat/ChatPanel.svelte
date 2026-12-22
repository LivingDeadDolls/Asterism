<script lang="ts">
  import { useApp } from '../../app/context';
  import type { PanelParams } from '../../domain/panel';
  import { withResearchRules } from '../../domain/research';
  import { configContextOf } from '../../domain/task';
  import Composer from './Composer.svelte';
  import Timeline from './Timeline.svelte';

  let { taskId, tab }: PanelParams = $props();
  const { sessions, tasks, ports } = useApp();
  let startError = $state<string | null>(null);

  /** 作成の途中で止まったチャットを始める。調査中なら、編集を止めるルールを書き直してから（作成のときに書けなかったかもしれないため） */
  async function startPreparing() {
    const t = tasks.byId(taskId);
    if (!t?.launch) return;
    const { preparing: _, ...ready } = t.launch;
    try {
      startError = null;
      if (ready.deferred) {
        const ctx = configContextOf(t);
        const snap = await ports.config.snapshot(ctx);
        const own = snap.rules.filter((r) => r.layer === 'task').map((r) => r.rule);
        // 調査のルールを必ず先頭にそろえる（判定は最初に一致したルールを使うので、利用者のルールが前にあると禁止が効かない）。
        // 利用者のほかのルールは順番を変えずに後ろに残す
        const rules = withResearchRules(own);
        if (JSON.stringify(rules) !== JSON.stringify(own)) {
          // 丸ごと書き直すと、無視されているルール（不正な値）の原文が消えるので書かない
          if (snap.warnings.some((w) => w.layer === 'task' && w.path.startsWith('approval.rules')))
            throw new Error('このタスクの設定に無視された承認ルールがあります。設定で修正してから開始してください');
          await ports.config.set('task', ctx, ['approval', 'rules'], rules, snap.versions?.task);
        }
      }
      await tasks.setLaunch(taskId, ready);
    } catch (e) {
      startError = `開始できませんでした: ${e instanceof Error ? e.message : String(e)}`;
    }
  }

  const session = $derived(sessions.get(taskId));
  const task = $derived(tasks.byId(taskId));
</script>

<!-- tabindex: パネルの中の文字などをクリックしても、フォーカスをパネルの中に残す（body に落ちると ⌘⏎ の承認が効かない） -->
<div class="flex h-full flex-col bg-panel outline-none" data-chat tabindex="-1">
  {#if session && task}
    <Timeline {session} {taskId} onVisible={tab?.onVisible} />
    <Composer {task} onSend={(text) => sessions.send(taskId, text)} onCancel={sessions.canCancel(taskId) ? () => sessions.cancel(taskId) : null} />
  {:else if task?.launch?.preparing}
    <!-- 作成の途中で権限を書けなかったタスク。確かめてから利用者が始める（自動では始めない） -->
    <div class="flex flex-col items-start gap-2 p-4 text-xs text-muted">
      <p>承認の設定が完了していないため、このチャットはまだ開始していません。設定の「承認の方法」を確認してから開始してください。</p>
      <button class="rounded border border-line px-2 py-0.5 text-fg" onclick={() => void startPreparing()}>開始</button>
      {#if startError}<p class="text-warn">{startError}</p>{/if}
    </div>
  {:else}
    <div class="p-4 text-muted">セッションがありません</div>
  {/if}
</div>
