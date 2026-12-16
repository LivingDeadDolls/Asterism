<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import { PROVIDER_LOGOS } from '../../components/icons/provider-logos';
  import defaults from '../../domain/config/defaults.json';
  import { bindingFileIndex, eventToKey, isModifierOnly } from '../../domain/keybinding';
  import { arrangeRow, reorderRow, toggleHidden } from '../../domain/launch-row';
  import { formatEnv, launcherName, parseEnv } from '../../domain/launcher-form';
  import { launchItems, launchKey, type LaunchItem } from './launch-items';

  /**
   * タブ列の ⌄ の一番上の列のカスタマイズ（Orca の「+」メニューの Customize と同じ役目）。
   * 並び順（ドラッグか Alt+↑↓）・表示と非表示・ショートカットキー・項目（ユーザーコマンド）の追加と編集と削除。
   * 書き込む先はグローバルの設定（layout.menus.tab_new_row・keybindings.bindings・terminal.commands）。
   */
  let { onClose }: { onClose: () => void } = $props();
  const app = useApp();
  const { config } = app;

  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());

  const LAYER = 'global';
  const BUILTIN_NAMES = Object.keys(defaults.terminal.commands);
  const row = $derived(config.snapshot?.config.layout.menus.tab_new_row);
  const items = $derived(launchItems(app));
  const ids = $derived(items.map((i) => i.id));
  const ordered = $derived(arrangeRow(ids, row).map((id) => items.find((i) => i.id === id)!));
  const set = (key: string[], value: unknown) => config.set(LAYER, key, value);

  // 並び順
  let dragging = $state<string | null>(null);
  const move = (from: string, to: string) => void set(['layout', 'menus', 'tab_new_row', 'order'], reorderRow(ids, row, from, to));
  function moveByKey(e: KeyboardEvent, i: number) {
    if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return;
    e.preventDefault();
    const to = ordered[i + (e.key === 'ArrowUp' ? -1 : 1)];
    if (to) move(ordered[i].id, to.id);
  }

  // ショートカットキー
  let recording = $state<string | null>(null);
  const fileIndex = (id: string) =>
    config.snapshot ? bindingFileIndex(config.snapshot.config.keybindings.bindings, config.snapshot.provenance, LAYER, id) : null;
  function capture(e: KeyboardEvent, id: string) {
    if (e.isComposing || isModifierOnly(e.key) || e.key === 'Tab') return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Escape') return (recording = null);
    // ⌘・⌃・⌥ のどれかが要る（文字だけのキーを割り当てると、ターミナルで打った文字で起動してしまう）
    if (!e.metaKey && !e.ctrlKey && !e.altKey) return;
    recording = null;
    const i = fileIndex(id);
    void set(['keybindings', 'bindings', i === null ? '+' : String(i)], { key: eventToKey(e), command: id });
  }
  function clearKey(id: string) {
    const i = fileIndex(id);
    if (i !== null) void set(['keybindings', 'bindings', String(i)], null);
  }

  // 項目の追加と編集（ユーザーコマンド）
  type Form = { name: string | null; title: string; command: string; icon: string; envText: string };
  let form = $state<Form | null>(null);
  const envCheck = $derived(form ? parseEnv(form.envText) : null);
  const canSave = $derived(!!form && !!form.title.trim() && !!form.command.trim() && !envCheck?.errors.length);
  function edit(item: LaunchItem) {
    const d = item.user ? config.snapshot?.config.terminal.commands[item.user] : undefined;
    if (!d || !item.user) return;
    form = { name: item.user, title: d.title ?? item.user, command: d.command, icon: d.icon ?? '', envText: formatEnv(d.env) };
  }
  function save() {
    if (!form || !canSave || !envCheck) return;
    const taken = Object.keys(config.snapshot?.config.terminal.commands ?? {});
    const name = form.name ?? launcherName(form.title, taken);
    // この画面に欄の無いもの（profile・when）は、編集しても残す
    const prev = form.name ? config.snapshot?.config.terminal.commands[form.name] : undefined;
    const value = {
      ...(prev?.profile ? { profile: prev.profile } : {}),
      ...(prev?.when ? { when: prev.when } : {}),
      command: form.command.trim(),
      title: form.title.trim(),
      ...(form.icon ? { icon: form.icon } : {}),
      ...(Object.keys(envCheck.env).length ? { env: envCheck.env } : {}),
    };
    void set(['terminal', 'commands', name], value);
    form = null;
  }
  // 自分で足した項目だけ消せる（初めから入っているものは非表示にする）
  const removable = (item: LaunchItem) => !!item.user && !BUILTIN_NAMES.includes(item.user);
  function remove(item: LaunchItem) {
    if (item.user) void set(['terminal', 'commands', item.user], null);
  }

  const iconBtn = 'grid size-6 place-items-center rounded text-muted hover:bg-raised hover:text-fg disabled:opacity-40';
  const input = 'w-full rounded border border-line bg-bg px-2 py-1 outline-none focus:border-accent';
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => {
    e.stopPropagation();
    if (e.target === dialog) dialog.close();
  }}
  aria-labelledby="launch-row-title"
  class="m-auto w-[min(520px,94vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="launch-row-title" class="text-sm font-semibold">⌄ の一番上の列をカスタマイズ</h2>
    {#if !config.writable}<p class="text-warn">ブラウザ版では設定を書き込めません。</p>{/if}

    <ul class="flex flex-col rounded-md border border-line" aria-label="列の項目（ドラッグか Alt+↑↓ で並べ替え）">
      {#each ordered as item, i (item.id)}
        {@const hidden = row?.hidden?.includes(item.id) ?? false}
        {@const key = launchKey(app, item.id)}
        <li
          class="flex items-center gap-2 border-line px-2 py-1.5 {i ? 'border-t' : ''} {dragging && dragging !== item.id ? 'hover:bg-accent/10' : ''}"
          draggable="true"
          ondragstart={(e) => {
            dragging = item.id;
            e.dataTransfer?.setData('text/plain', item.id);
          }}
          ondragend={() => (dragging = null)}
          ondragover={(e) => dragging && e.preventDefault()}
          ondrop={(e) => {
            e.preventDefault();
            if (dragging) move(dragging, item.id);
            dragging = null;
          }}
        >
          <button class="cursor-grab text-muted" aria-label="{item.label} を動かす（Alt+↑↓）" onkeydown={(e) => moveByKey(e, i)}>
            <Icon name="grip" size={14} />
          </button>
          <span class="grid size-5 place-items-center {hidden ? 'opacity-40' : ''}">
            {#if item.provider}<ProviderLogo provider={item.provider} size={15} />{:else}<Icon name={item.icon} size={15} />{/if}
          </span>
          <span class="min-w-0 flex-1 truncate {hidden ? 'text-muted' : ''}">
            {item.label}
            {#if !item.installed}<span class="text-muted">（この PC にありません）</span>{/if}
          </span>
          {#if recording === item.id}
            <!-- svelte-ignore a11y_autofocus -->
            <input
              data-keycapture
              autofocus
              readonly
              class="w-48 rounded border border-accent bg-bg px-2 py-0.5 text-center"
              placeholder="⌘・⌃・⌥ と一緒に押す（Esc でやめる）"
              onkeydown={(e) => capture(e, item.id)}
              onblur={() => (recording = null)}
            />
          {:else}
            <button class="rounded border border-line px-2 py-0.5 font-mono {key ? '' : 'text-muted'}" onclick={() => (recording = item.id)} title="ショートカットキーを割り当てる">
              {key ?? 'キーなし'}
            </button>
            {#if fileIndex(item.id) !== null}
              <button class={iconBtn} aria-label="{item.label} のキーを外す" title="キーを外す" onclick={() => clearKey(item.id)}><Icon name="close" size={12} /></button>
            {/if}
          {/if}
          <button
            class={iconBtn}
            aria-label={hidden ? `${item.label} を表示する` : `${item.label} を隠す`}
            aria-pressed={!hidden}
            title={hidden ? '表示する' : '隠す'}
            onclick={() => void set(['layout', 'menus', 'tab_new_row', 'hidden'], toggleHidden(row, item.id))}
          >
            <Icon name={hidden ? 'eye-off' : 'eye'} size={14} />
          </button>
          <button class={iconBtn} aria-label="{item.label} を編集" title="編集" disabled={!item.user} onclick={() => edit(item)}><Icon name="edit" size={13} /></button>
          <button class={iconBtn} aria-label="{item.label} を削除" title="削除" disabled={!removable(item)} onclick={() => remove(item)}><Icon name="trash" size={13} /></button>
        </li>
      {/each}
    </ul>

    {#if form}
      <form
        class="flex flex-col gap-2 rounded-md border border-line p-3"
        onsubmit={(e) => {
          e.preventDefault();
          save();
        }}
      >
        <div class="font-semibold">{form.name ? '項目を編集' : '項目を追加'}</div>
        <label class="flex flex-col gap-1">表示名<input class={input} bind:value={form.title} placeholder="例: Claude Code" /></label>
        <label class="flex flex-col gap-1">
          実行するコマンドと引数
          <input class="{input} font-mono" bind:value={form.command} placeholder="例: claude --model sonnet" />
        </label>
        <div class="flex flex-col gap-1">
          <span>アイコン</span>
          <div class="flex gap-1" role="radiogroup" aria-label="アイコン">
            {#each ['', ...Object.keys(PROVIDER_LOGOS)] as p (p)}
              <button
                type="button"
                role="radio"
                aria-checked={form.icon === p}
                aria-label={p || 'ターミナル'}
                title={p || 'ターミナル'}
                class="grid size-8 place-items-center rounded border {form.icon === p ? 'border-accent bg-accent/10' : 'border-line'}"
                onclick={() => form && (form.icon = p)}
              >
                {#if p}<ProviderLogo provider={p} size={16} />{:else}<Icon name="terminal" size={16} />{/if}
              </button>
            {/each}
          </div>
        </div>
        <label class="flex flex-col gap-1">
          追加の環境変数（任意。1 行に 1 つ 名前=値）
          <textarea class="{input} font-mono" rows="3" bind:value={form.envText} placeholder="例: CLAUDE_CONFIG_DIR=~/.claude-work"></textarea>
        </label>
        {#if envCheck?.errors.length}<div class="text-err">{envCheck.errors.join('・')} 行目を読めません（名前=値 の形で書く）</div>{/if}
        <div class="flex justify-end gap-2">
          <button type="button" class="rounded-md border border-line px-3 py-1.5" onclick={() => (form = null)}>やめる</button>
          <button type="submit" class="rounded-md bg-accent px-3 py-1.5 font-semibold text-bg disabled:opacity-40" disabled={!canSave || !config.writable}>保存</button>
        </div>
      </form>
    {/if}

    <div class="flex items-center justify-between gap-2 pt-1">
      <button
        class="flex items-center gap-1 rounded-md border border-line px-3 py-1.5 disabled:opacity-40"
        disabled={!!form || !config.writable}
        onclick={() => (form = { name: null, title: '', command: '', icon: '', envText: '' })}
      >
        <Icon name="plus" size={13} />項目を追加
      </button>
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} autofocus>閉じる</button>
    </div>
  </div>
</dialog>
