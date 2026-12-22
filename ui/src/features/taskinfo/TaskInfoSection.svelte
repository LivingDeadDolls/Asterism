<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon, { type IconName } from '../../components/icons/Icon.svelte';
  import type { TaskInfo } from '../../domain/task-info';
  import type { WorktreeStatus } from '../../domain/worktree-status';

  /**
   * VS Code のアウトラインのような、折りたためる「情報」の区画。開いている作業場所がどこで動いているかを出す。
   * 項目名はアイコンで出し、マウスを乗せると名前が出る。ワークツリーとブランチの行の右端にゴミ箱（削除）を置く。
   * プロジェクト本体（main）ではゴミ箱を押せない状態にする。
   */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks, ui, commands } = useApp();

  let open = $state(true);
  let info = $state<TaskInfo | null>(null);
  let status = $state<WorktreeStatus | null>(null);

  const task = $derived(tasks.byId(taskId));
  const isRepo = $derived(task?.kind === 'repo');
  // git なしのプロジェクトのタスクには、消すワークツリーもブランチもない
  const cleanable = $derived(!!task && !isRepo && task.repo.git !== false);

  async function load() {
    if (!task) return;
    // 場所を決められない（同じ場所をほかのタスクも関連付けている）ときは、前のタスクの情報を残さずに空にする
    info = await ports.taskInfo.info(task).catch((e) => (console.error(e), null));
    status = cleanable ? await ports.worktrees.status(task) : null;
  }
  $effect(() => {
    void ui.worktreeEpoch; // 削除したら読み直す
    void tasks.worktreeEpochs[taskId]; // 関連付け直したら（CLI の worktree.attach でも）読み直す
    void load();
  });

  /** 行の右端のゴミ箱。null は出さない */
  function trash(target: 'worktree' | 'branch'): { label: string; disabled: boolean } | null {
    const label = target === 'worktree' ? 'ワークツリーを削除' : 'ローカルブランチを削除';
    if (isRepo && task?.repo.git !== false) return { label: target === 'worktree' ? 'プロジェクトのフォルダは削除できません' : 'プロジェクトのフォルダのブランチは削除できません', disabled: true };
    if (!status) return null;
    const exists = target === 'worktree' ? status.worktreeExists : status.branchExists;
    return exists ? { label, disabled: false } : null;
  }

  const rows = $derived<{ icon: IconName; name: string; value: string; mono: boolean; rtl?: boolean; target?: 'worktree' | 'branch' }[]>(
    info
      ? [
          { icon: 'git', name: 'ブランチ', value: info.branch, mono: true, target: 'branch' },
          { icon: 'tree', name: 'ワークツリー', value: info.worktree, mono: true, target: 'worktree' },
          { icon: 'folder', name: '場所', value: info.location, mono: true, rtl: true },
          { icon: 'computer', name: 'マシン', value: `${info.machine.name}（${info.machine.kind === 'local' ? 'ローカル' : 'リモート'}）`, mono: false },
        ]
      : [],
  );
</script>

<section class="shrink-0 border-t border-line">
  <button class="flex w-full items-center gap-1 px-2 py-1.5 text-[11px] font-semibold tracking-wide text-muted hover:text-fg" aria-expanded={open} onclick={() => (open = !open)}>
    <span class="transition-transform {open ? 'rotate-90' : ''}"><Icon name="chevron-right" size={12} /></span>
    情報
  </button>
  {#if open && task?.launch?.deferred}
    <!-- 調査から始めたタスク: リポジトリ本体で動いている。調査が終わったらここから作る -->
    <div class="px-3 pb-1.5">
      <button class="flex w-full items-center justify-center gap-1.5 rounded-md border border-line px-2 py-1 text-xs hover:bg-raised" onclick={() => commands.run('task.createWorktree', { task: taskId })}>
        <Icon name="tree" size={13} />ブランチとワークツリーを作成
      </button>
    </div>
  {/if}
  {#if open && info}
    <dl class="flex flex-col gap-1 px-3 pb-2.5 text-xs">
      {#each rows as row (row.name)}
        {@const t = row.target ? trash(row.target) : null}
        <div class="flex h-5 items-center gap-2.5">
          <dt class="shrink-0 text-muted" title={row.name}><Icon name={row.icon} size={14} /><span class="sr-only">{row.name}</span></dt>
          <dd class="min-w-0 flex-1 truncate {row.mono ? 'font-mono' : ''} {row.rtl ? '[direction:rtl] text-left' : ''}" title={row.value}>
            {#if row.rtl}<bdi>{row.value}</bdi>{:else}{row.value}{/if}
          </dd>
          {#if t}
            <!-- 押せないボタンはマウスの出来事を受けないので、説明は外側に付ける -->
            <span class="shrink-0" title={t.label}>
              <button
                class="grid size-5 place-items-center rounded text-muted hover:text-err disabled:pointer-events-none disabled:opacity-35"
                aria-label={t.label}
                disabled={t.disabled}
                onclick={() => row.target && commands.run(row.target === 'worktree' ? 'worktree.confirmRemove' : 'branch.confirmDelete', { task: taskId })}
              >
                <Icon name="trash" size={13} />
              </button>
            </span>
          {/if}
        </div>
      {/each}
    </dl>
  {/if}
</section>
