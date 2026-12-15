<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { CommandRegistry } from './app/commands';
  import { createPorts } from './app/composition';
  import { provideApp } from './app/context';
  import { installKeybindings } from './app/keyboard';
  import { ConfigStore } from './app/stores/config.svelte';
  import { SessionStore } from './app/stores/sessions.svelte';
  import { TaskStore } from './app/stores/tasks.svelte';
  import { UiStore } from './app/stores/ui.svelte';
  import { applyAppearance } from './app/theme';
  import { configContextOf } from './domain/task';
  import Shell from './features/shell/Shell.svelte';

  // 組み立て: ports（adapter の選択）→ store → 画面
  const ports = createPorts();
  const config = new ConfigStore(ports.config);
  const tasks = new TaskStore(ports.tasks, ports.projects, ports.repoGit);
  const sessions = new SessionStore(ports, () => config.snapshot?.config.timeline.max_events_in_memory ?? 500);
  const commands = new CommandRegistry();
  const ui = new UiStore();
  provideApp({ ports, config, tasks, sessions, commands, ui });

  let ready = $state(false);

  onMount(() => {
    void (async () => {
      await Promise.all([config.init(), tasks.init()]);
      tasks.list.forEach((t) => sessions.start(t));
      ready = true;
    })();
    commands.registerPrefix('task.focus.', (n) => tasks.focusNth(Number(n)));
    commands.register('settings.open', () => ui.openSettings());
    commands.register('approval.allow', () => tasks.activeId && sessions.resolveOldest(tasks.activeId, true));
    commands.register('approval.deny', () => tasks.activeId && sessions.resolveOldest(tasks.activeId, false));
    return installKeybindings(
      () => config.snapshot?.config.keybindings.bindings ?? [],
      () => ({
        approvalPending: !!(tasks.activeId && sessions.get(tasks.activeId)?.pending),
        terminalFocus: !!document.activeElement?.closest('.xterm'),
      }),
      commands,
    );
  });

  // 開いているタスクが変わったら、その文脈（リポジトリ・タスク階層）で設定を読み直す
  $effect(() => {
    const ctx = configContextOf(tasks.active);
    untrack(() => void config.useContext(ctx)); // useContext は ctx を書き換えるので追跡しない
  });

  $effect(() => {
    if (config.snapshot) applyAppearance(config.snapshot.config.appearance);
  });
</script>

{#if ready}
  <Shell />
{:else}
  <div class="grid h-full place-items-center text-muted">読み込み中…</div>
{/if}
