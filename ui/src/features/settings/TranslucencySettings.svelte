<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { EditableLayer, Layer } from '../../domain/config/snapshot';
  import type { Translucency } from '../../domain/translucency';
  import Switch from '../../components/Switch.svelte';
  import FieldRow from './FieldRow.svelte';
  import { layerOf } from './provenance';
  import type { Schema } from './schema';
  import SettingsSection from './SettingsSection.svelte';

  /**
   * appearance.translucency の欄。汎用の欄（SchemaField）では出せない、スライダーと画像の選択を置く。
   * 背景画像とその調整は、半透明がオンのときだけ使うので、オフのときは薄くして触れないようにする
   */
  let {
    schema,
    value,
    provenance,
    layer,
    disabled,
    commit,
  }: {
    schema: Schema;
    value: Translucency;
    provenance: Record<string, Layer>;
    layer: EditableLayer;
    disabled: boolean;
    commit: (rel: string[], v: unknown) => void;
  } = $props();
  const { ports } = useApp();

  const path = 'appearance.translucency';
  const off = $derived(disabled || !value.enabled);
  let error = $state('');

  /** 1 行分の、名前・説明・↻ */
  const row = (key: keyof Translucency) => {
    const sub = schema.properties?.[key] ?? {};
    return {
      label: sub.title ?? key,
      description: sub.description,
      path: `${path}.${key}`,
      canReset: layerOf(provenance, `${path}.${key}`) === layer,
      onReset: () => commit([key], null),
    };
  };

  // 選んだ画像の小さなプレビュー。名前が変わったら読み直し、前の URL は放す
  let thumb = $state<string | null>(null);
  // 名前は $derived で受ける（設定の読み直しで value が差し替わっても、名前が同じなら読み直さない）
  const image = $derived(value.image);
  $effect(() => {
    const name = image;
    if (!name) return void (thumb = null);
    let url: string | null = null;
    let stale = false;
    void ports.translucency.imageUrl(name).then((u) => {
      if (stale) return u && URL.revokeObjectURL(u);
      thumb = url = u;
    });
    return () => {
      stale = true;
      if (url) URL.revokeObjectURL(url);
    };
  });

  async function pick() {
    error = '';
    try {
      const name = await ports.translucency.pickImage();
      if (name) commit(['image'], name);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  const slider = 'w-full accent-accent disabled:opacity-40';
</script>

<!-- invert: 「透明度」は設定の opacity（濃さ）の逆を見せる（右へ動かすほど透ける）。書く値は小数 2 桁に丸める -->
{#snippet range(key: 'opacity' | 'image_opacity', label: string, isOff: boolean, invert = false)}
  {@const shown = invert ? 1 - value[key] : value[key]}
  <div class="flex w-56 items-center gap-2 text-xs {isOff ? 'opacity-50' : ''}">
    <input type="range" class={slider} min="0" max="1" step="0.05" aria-label={label} disabled={isOff} value={shown}
      onchange={(e) => {
        const v = Number(e.currentTarget.value);
        commit([key], Math.round((invert ? 1 - v : v) * 100) / 100);
      }} />
    <span class="w-10 shrink-0 text-right tabular-nums">{Math.round(shown * 100)}%</span>
  </div>
{/snippet}

<SettingsSection title={schema.title ?? 'translucency'}>
  <FieldRow {...row('enabled')} description={ports.translucency.available ? schema.properties?.enabled?.description : 'ブラウザ版では色だけが変わります'}>
    <Switch checked={value.enabled} {disabled} label={row('enabled').label} onchange={(v) => commit(['enabled'], v)} />
  </FieldRow>
  <FieldRow {...row('opacity')} description="背景を透けさせる度合いです。">{@render range('opacity', row('opacity').label, off, true)}</FieldRow>
  <FieldRow {...row('image')}>
    <div class="flex flex-col items-end">
    <div class="flex items-center gap-2 text-xs {off ? 'opacity-50' : ''}">
      <span class="max-w-40 min-w-0 truncate font-mono text-[11px] text-muted">{value.image || '（なし）'}</span>
      {#if value.image}
        {#if thumb}<img src={thumb} alt="選択した背景画像" class="h-8 w-12 shrink-0 rounded border border-line object-cover" />{/if}
        <!-- 外すときは空の名前を書く（値を消すだけだと、下の階層で選んだ画像が出てくる） -->
        <button class="grid size-6 shrink-0 place-items-center rounded text-muted hover:text-err disabled:pointer-events-none" disabled={off} aria-label="背景画像を削除" title="背景画像を削除"
          onclick={() => commit(['image'], '')}><Icon name="trash" size={14} /></button>
      {/if}
      <button class="rounded-md border border-line px-2 py-1 hover:bg-raised disabled:pointer-events-none" disabled={off || !ports.translucency.available} onclick={pick}>画像を選択…</button>
    </div>
    {#if error}<p class="mt-1 text-[11px] text-err" role="alert">{error}</p>{/if}
    </div>
  </FieldRow>
  <FieldRow {...row('image_opacity')}>{@render range('image_opacity', row('image_opacity').label, off || !value.image)}</FieldRow>
  <FieldRow {...row('image_blur')}>
    <div class="flex w-56 items-center gap-2 text-xs {off || !value.image ? 'opacity-50' : ''}">
      <input type="range" class={slider} min="0" max="40" step="1" aria-label={row('image_blur').label} disabled={off || !value.image} value={value.image_blur}
        onchange={(e) => commit(['image_blur'], Number(e.currentTarget.value))} />
      <span class="w-10 shrink-0 text-right tabular-nums">{value.image_blur}px</span>
    </div>
  </FieldRow>
</SettingsSection>
