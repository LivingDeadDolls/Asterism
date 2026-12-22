<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import { PROVIDER_LOGOS } from '../../components/icons/provider-logos';
  import type { Launcher, LauncherKind } from '../../domain/config/types.gen';
  import { bindingFileIndex, eventToKey, isModifierOnly } from '../../domain/keybinding';
  import { formatEnv, launcherName, parseEnv, programOf } from '../../domain/launcher-form';
  import { moveItem } from '../../domain/reorder';
  import { launcherIcon, launchers, launchKey } from './launch-items';

  /**
   * 起動項目（タブ列の ⌄ の一番上の列）のカスタマイズ（Orca の「+」メニューの Customize と同じ役目）。
   * 並び順（ドラッグか Alt+↑↓）・表示と非表示・ショートカットキー・項目の追加と編集と削除。
   * 書き込む先はグローバルの設定（layout.menus.launchers は丸ごと書き直す。キーは keybindings.bindings に launch.<id>）。
   */
  let { onClose }: { onClose: () => void } = $props();
  const app = useApp();
  const { config, installed } = app;

  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());

  const LAYER = 'global';
  const KINDS: { kind: LauncherKind; label: string }[] = [
    { kind: 'command', label: 'ターミナルでコマンドを実行' },
    { kind: 'terminal', label: 'Terminal' },
    { kind: 'diff', label: 'Diff' },
  ];
  const list = $derived(launchers(app));
  const set = (key: string[], value: unknown) => config.set(LAYER, key, value);
  /** 無視されている項目（不正な値）があるか。丸ごと書き直すとその原文が消えるので、そのあいだは書かない（置き換える配列の要素の警告には階層が付かない） */
  const dropped = $derived(config.snapshot?.warnings.some((w) => (w.layer === null || w.layer === LAYER) && w.path.startsWith('layout.menus.launchers')) ?? false);
  const save = (next: Launcher[]) => !dropped && void set(['layout', 'menus', 'launchers'], next);

  // 並び順
  let dragging = $state<string | null>(null);
  const move = (from: string, to: string) => {
    const byId = (id: string) => list.find((l) => l.id === id)!;
    save(moveItem(list, byId(from), byId(to)));
  };
  function moveByKey(e: KeyboardEvent, i: number) {
    if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return;
    e.preventDefault();
    const to = list[i + (e.key === 'ArrowUp' ? -1 : 1)];
    if (to) move(list[i].id, to.id);
  }

  // ショートカットキー（launch.<id> への割り当て）
  let recording = $state<string | null>(null);
  const fileIndex = (id: string) =>
    config.snapshot ? bindingFileIndex(config.snapshot.config.keybindings.bindings, config.snapshot.provenance, LAYER, `launch.${id}`, config.snapshot.warnings) : null;
  function capture(e: KeyboardEvent, id: string) {
    if (e.isComposing || isModifierOnly(e.key) || e.key === 'Tab') return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Escape') return (recording = null);
    // ⌘・⌃・⌥ のどれかが要る（文字だけのキーを割り当てると、ターミナルで打った文字で起動してしまう）
    if (!e.metaKey && !e.ctrlKey && !e.altKey) return;
    recording = null;
    const i = fileIndex(id);
    void set(['keybindings', 'bindings', i === null ? '+' : String(i)], { key: eventToKey(e), command: `launch.${id}` });
  }
  async function clearKey(id: string) {
    const i = fileIndex(id);
    if (i !== null) await set(['keybindings', 'bindings', String(i)], null);
  }

  // 追加と編集
  type Form = { id: string | null; kind: LauncherKind; label: string; command: string; icon: string; envText: string };
  let form = $state<Form | null>(null);
  const envCheck = $derived(form ? parseEnv(form.envText) : null);
  const canSave = $derived(!dropped && !!form && !!form.label.trim() && (form.kind !== 'command' || !!form.command.trim()) && !envCheck?.errors.length);
  function pickKind(kind: LauncherKind) {
    if (!form) return;
    // 表示名が種類の名前のままなら、選んだ種類の名前に変える
    if (!form.label.trim() || KINDS.some((k) => k.kind !== 'command' && k.label === form!.label)) form.label = kind === 'command' ? '' : KINDS.find((k) => k.kind === kind)!.label;
    form.kind = kind;
  }
  function edit(l: Launcher) {
    form = { id: l.id, kind: l.kind, label: l.label, command: l.command ?? '', icon: l.icon ?? '', envText: formatEnv(l.env) };
  }
  function submit() {
    if (!form || !canSave || !envCheck) return;
    const id = form.id ?? launcherName(form.label, list.map((l) => l.id));
    const prev = list.find((l) => l.id === form!.id);
    const item: Launcher = {
      id,
      kind: form.kind,
      label: form.label.trim(),
      ...(form.kind === 'command' ? { command: form.command.trim() } : {}),
      ...(form.kind === 'command' && form.icon ? { icon: form.icon } : {}),
      ...(form.kind === 'command' && Object.keys(envCheck.env).length ? { env: envCheck.env } : {}),
      ...(prev?.hidden ? { hidden: true } : {}),
    };
    save(prev ? list.map((l) => (l.id === id ? item : l)) : [...list, item]);
    form = null;
  }
  async function remove(l: Launcher) {
    if (dropped) return;
    await clearKey(l.id);
    save(list.filter((x) => x.id !== l.id));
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
  aria-labelledby="launchers-title"
  class="m-auto w-[min(520px,94vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/50 backdrop:backdrop-blur-sm"
>
  <div class="flex flex-col gap-3 p-5 text-xs">
    <h2 id="launchers-title" class="text-sm font-semibold">起動項目のカスタマイズ</h2>
    {#if !config.writable}<p class="text-warn">ブラウザ版では設定を書き込めません。</p>{/if}
    {#if dropped}<p class="text-warn">グローバルの設定の layout.menus.launchers に無視されている項目があるため、並べ替え・表示の切り替え・追加・編集・削除はできません（書き直すとその項目が消えるため）。設定ファイルで直してください。</p>{/if}

    {#if list.length}
      <ul class="flex flex-col rounded-md border border-line" aria-label="起動項目（ドラッグか Alt+↑↓ で並べ替え）">
        {#each list as l, i (l.id)}
          {@const key = launchKey(app, l.id)}
          {@const missing = l.kind === 'command' && !installed.has(programOf(l.command ?? ''))}
          <li
            class="flex items-center gap-2 border-line px-2 py-1.5 {i ? 'border-t' : ''} {dragging && dragging !== l.id ? 'hover:bg-accent/10' : ''}"
            draggable="true"
            ondragstart={(e) => {
              dragging = l.id;
              e.dataTransfer?.setData('text/plain', l.id);
            }}
            ondragend={() => (dragging = null)}
            ondragover={(e) => dragging && e.preventDefault()}
            ondrop={(e) => {
              e.preventDefault();
              if (dragging) move(dragging, l.id);
              dragging = null;
            }}
          >
            <button class="cursor-grab text-muted" aria-label="{l.label} を動かす（Alt+↑↓）" onkeydown={(e) => moveByKey(e, i)}>
              <Icon name="grip" size={14} />
            </button>
            <span class="grid size-5 place-items-center {l.hidden ? 'opacity-40' : ''}">
              {#if l.kind === 'command' && l.icon}<ProviderLogo provider={l.icon} size={15} />{:else}<Icon name={launcherIcon(l)} size={15} />{/if}
            </span>
            <span class="min-w-0 flex-1 truncate {l.hidden ? 'text-muted' : ''}" title={l.kind === 'command' ? l.command : undefined}>
              {l.label}
              {#if missing}<span class="text-muted">（この PC に {programOf(l.command ?? '')} がありません）</span>{/if}
            </span>
            {#if recording === l.id}
              <!-- svelte-ignore a11y_autofocus -->
              <input
                data-keycapture
                autofocus
                readonly
                class="w-48 rounded border border-accent bg-bg px-2 py-0.5 text-center"
                placeholder="⌘・⌃・⌥ と一緒に押す（Esc でやめる）"
                onkeydown={(e) => capture(e, l.id)}
                onblur={() => (recording = null)}
              />
            {:else}
              <button class="rounded border border-line px-2 py-0.5 font-mono {key ? '' : 'text-muted'}" onclick={() => (recording = l.id)} title="ショートカットキーを割り当てる">
                {key ?? 'キーなし'}
              </button>
              {#if fileIndex(l.id) !== null}
                <button class={iconBtn} aria-label="{l.label} のキーを外す" title="キーを外す" onclick={() => clearKey(l.id)}><Icon name="close" size={12} /></button>
              {/if}
            {/if}
            <button
              class={iconBtn}
              aria-label={l.hidden ? `${l.label} を表示する` : `${l.label} を隠す`}
              aria-pressed={!l.hidden}
              title={l.hidden ? '表示する' : '隠す'}
              onclick={() => save(list.map((x) => (x.id === l.id ? { ...x, hidden: !x.hidden } : x)))}
            >
              <Icon name={l.hidden ? 'eye-off' : 'eye'} size={14} />
            </button>
            <button class={iconBtn} aria-label="{l.label} を編集" title="編集" disabled={!!form} onclick={() => edit(l)}><Icon name="edit" size={13} /></button>
            <button class={iconBtn} aria-label="{l.label} を削除" title="削除" onclick={() => remove(l)}><Icon name="trash" size={13} /></button>
          </li>
        {/each}
      </ul>
    {:else if !form}
      <p class="text-muted">まだありません。「項目を追加」から足すと、⌄ の一番上にアイコンで並びます。</p>
    {/if}

    {#if form}
      <form
        class="flex flex-col gap-2 rounded-md border border-line p-3"
        onsubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <div class="font-semibold">{form.id ? '項目を編集' : '項目を追加'}</div>
        <div class="flex flex-col gap-1">
          <span>種類</span>
          <div class="flex flex-wrap gap-1" role="radiogroup" aria-label="種類">
            {#each KINDS as k (k.kind)}
              <button
                type="button"
                role="radio"
                aria-checked={form.kind === k.kind}
                class="flex items-center gap-1.5 rounded border px-2 py-1 {form.kind === k.kind ? 'border-accent bg-accent/10' : 'border-line'}"
                onclick={() => pickKind(k.kind)}
              >
                <Icon name={launcherIcon(k)} size={13} />{k.label}
              </button>
            {/each}
          </div>
        </div>
        <label class="flex flex-col gap-1">表示名<input class={input} bind:value={form.label} placeholder="例: Claude Code" /></label>
        {#if form.kind === 'command'}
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
        {/if}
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
        onclick={() => (form = { id: null, kind: 'command', label: '', command: '', icon: '', envText: '' })}
      >
        <Icon name="plus" size={13} />項目を追加
      </button>
      <!-- svelte-ignore a11y_autofocus -->
      <button class="rounded-md border border-line px-3 py-1.5" onclick={() => dialog.close()} autofocus>閉じる</button>
    </div>
  </div>
</dialog>
