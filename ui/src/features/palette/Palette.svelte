<script lang="ts">
  import { useApp } from '../../app/context';
  import QuickPick, { type QuickPickItem } from '../../components/QuickPick.svelte';
  import { keyLabel } from '../../domain/keybinding';
  import { paletteEntries } from '../../domain/palette';
  import { filePaths } from '../../domain/file-tree';

  /**
   * コマンドパレット（⌘⇧P）とタスクの切り替え（⌘P）と Quick Open（キーは利用者が決める）。同じ QuickPick で出す。
   * 何を出すかは開いた瞬間の文脈で決める（開くとフォーカスがパレットに移るため）。
   */
  let { mode }: { mode: 'commands' | 'tasks' | 'files' } = $props();
  const { commands, tasks, config, ui, ports } = useApp();

  const ctx = commands.currentContext();
  const bindings = config.snapshot?.config.keybindings.bindings ?? [];

  type Choice = { id: string; args: Record<string, unknown> };
  const choices = new Map<string, Choice>();

  // svelte-ignore state_referenced_locally （開いた瞬間の一覧を出す）
  // タスクの行の detail は ID（リポジトリ/slug）。日本語のタスク名でも、slug の英字で絞り込めるように
  let items = $state<QuickPickItem[]>(
    mode === 'files'
      ? []
      : mode === 'commands'
      ? paletteEntries(commands.all(), ctx, { hasActiveTask: !!tasks.activeId, bindings }).map((e) => {
          choices.set(e.key, { id: e.id, args: e.args });
          return { key: e.key, label: e.title, detail: e.id, hint: e.keys ? keyLabel(e.keys) : undefined };
        })
      : [...tasks.openTasks, ...tasks.list.filter((t) => tasks.isDone(t.id))].map((t, i) => {
          choices.set(t.id, { id: 'task.focus', args: { task: t.id } });
          const done = tasks.isDone(t.id);
          return { key: t.id, label: done ? `${t.title}（対応済み）` : t.title, detail: t.id, hint: !done && i < 9 ? `⌘${i + 1}` : undefined };
        }),
  );
  // Quick Open: 開いているタスクの作業ツリーのファイル（.gitignore のものを除く）を名前とパスで絞り込み、file.open で開く
  // svelte-ignore state_referenced_locally （開いた瞬間の種類で決める）
  if (mode === 'files' && tasks.active)
    void ports.files.tree(tasks.active).then((tree) => {
      items = filePaths(tree).map((path) => {
        choices.set(path, { id: 'file.open', args: { path } });
        return { key: path, label: path.split('/').pop() ?? path, detail: path };
      });
    }, (e) => console.error('ファイルの一覧を読めません', e));

  function pick(key: string) {
    const c = choices.get(key);
    ui.palette = null;
    // パレットを閉じて元の場所にフォーカスが戻ってから実行する
    if (c) queueMicrotask(() => commands.run(c.id, c.args));
  }
</script>

<QuickPick
  {items}
  placeholder={mode === 'commands' ? 'コマンドを検索（名前または ID）' : mode === 'files' ? 'ファイル名で検索' : 'タスクを検索'}
  onPick={pick}
  onClose={() => (ui.palette = null)}
/>
