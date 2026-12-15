<script lang="ts">
  import Icon from './Icon.svelte';
  import { PROVIDER_LOGOS } from './provider-logos';

  /** プロバイダーのロゴ。知らないプロバイダーは汎用のアイコンにする */
  let { provider, size = 14 }: { provider: string | null | undefined; size?: number } = $props();
  const logo = $derived(provider ? PROVIDER_LOGOS[provider] : undefined);
</script>

{#if logo}
  <svg viewBox="0 0 24 24" width={size} height={size} fill={logo.color} aria-hidden="true" class="shrink-0">
    {#each logo.paths as d, i (i)}<path {d} fill-rule="evenodd" />{/each}
  </svg>
{:else}
  <Icon name="agents" {size} />
{/if}
