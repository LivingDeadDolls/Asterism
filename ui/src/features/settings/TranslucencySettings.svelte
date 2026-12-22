<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { EditableLayer, Layer } from '../../domain/config/snapshot';
  import type { Translucency } from '../../domain/translucency';
  import FieldRow from './FieldRow.svelte';
  import { layerOf } from './provenance';
  import type { Schema } from './schema';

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

  /** 1 行分の、階層のバッジ・↺・右の説明欄に渡すもの */
  const row = (key: keyof Translucency) => {
    const from = layerOf(provenance, `${path}.${key}`);
    const sub = schema.properties?.[key] ?? {};
    return {
      label: key,
      description: sub.description,
      from,
      canReset: from === layer,
      onReset: () => commit([key], null),
      info: { path: `${path}.${key}`, schema: sub, value: value[key], from },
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
  <div class="flex items-center gap-2 text-xs {isOff ? 'opacity-50' : ''}">
    <span class="w-16 shrink-0 text-muted">{label}</span>
    <input type="range" class={slider} min="0" max="1" step="0.05" aria-label={label} disabled={isOff} value={shown}
      onchange={(e) => {
        const v = Number(e.currentTarget.value);
        commit([key], Math.round((invert ? 1 - v : v) * 100) / 100);
      }} />
    <span class="w-10 shrink-0 text-right tabular-nums">{Math.round(shown * 100)}%</span>
  </div>
{/snippet}

<fieldset class="mt-2 rounded-md border border-line px-3 pb-1">
  <legend class="px-1 font-mono text-xs text-muted">translucency{schema.description ? ` — ${schema.description}` : ''}</legend>
  <FieldRow {...row('enabled')}>
    <label class="flex items-center gap-2 text-xs">
      <input type="checkbox" class="accent-accent" {disabled} checked={value.enabled} onchange={(e) => commit(['enabled'], e.currentTarget.checked)} />
      ウィンドウを半透明にする{#if !ports.translucency.available}<span class="text-muted">（ブラウザ版では色だけが変わります）</span>{/if}
    </label>
  </FieldRow>
  <FieldRow {...row('opacity')}>{@render range('opacity', '透明度', off, true)}</FieldRow>
  <FieldRow {...row('image')}>
    <div class="flex items-center gap-2 text-xs {off ? 'opacity-50' : ''}">
      <span class="w-16 shrink-0 text-muted">背景画像</span>
      <button class="rounded border border-line px-2 py-1 disabled:pointer-events-none" disabled={off || !ports.translucency.available} onclick={pick}>画像を選ぶ</button>
      <span class="min-w-0 flex-1 truncate font-mono text-[11px] text-muted">{value.image || '（なし）'}</span>
      {#if value.image}
        {#if thumb}<img src={thumb} alt="選んだ背景画像" class="h-8 w-12 shrink-0 rounded border border-line object-cover" />{/if}
        <!-- 外すときは空の名前を書く（値を消すだけだと、下の階層で選んだ画像が出てくる） -->
        <button class="grid size-6 shrink-0 place-items-center rounded text-muted hover:text-err disabled:pointer-events-none" disabled={off} aria-label="背景画像を外す" title="背景画像を外す"
          onclick={() => commit(['image'], '')}><Icon name="trash" size={14} /></button>
      {/if}
    </div>
    {#if error}<p class="mt-1 text-[11px] text-err" role="alert">{error}</p>{/if}
  </FieldRow>
  <FieldRow {...row('image_opacity')}>{@render range('image_opacity', '画像の濃さ', off || !value.image)}</FieldRow>
  <FieldRow {...row('image_blur')}>
    <div class="flex items-center gap-2 text-xs {off || !value.image ? 'opacity-50' : ''}">
      <span class="w-16 shrink-0 text-muted">ぼかし</span>
      <input type="range" class={slider} min="0" max="40" step="1" aria-label="ぼかし" disabled={off || !value.image} value={value.image_blur}
        onchange={(e) => commit(['image_blur'], Number(e.currentTarget.value))} />
      <span class="w-10 shrink-0 text-right tabular-nums">{value.image_blur}px</span>
    </div>
  </FieldRow>
</fieldset>
