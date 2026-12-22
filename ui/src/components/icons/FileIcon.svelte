<script lang="ts">
  import { fileLook } from '../../domain/file-kind';

  /** エクスプローラーのファイル・フォルダのアイコン（種類ごとに色を変える） */
  let { name, folder = false, open = false, size = 16 }: { name: string; folder?: boolean; open?: boolean; size?: number } = $props();

  const look = $derived(folder ? { kind: 'folder' as const, color: '#7aa2d6' } : fileLook(name));
</script>

<svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke={look.color} stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="file-icon shrink-0">
  {#if look.kind === 'folder'}
    {#if open}
      <path d="M3.5 18V7a2 2 0 0 1 2-2h4l2 2.5h6a2 2 0 0 1 2 2V10" /><path d="M3.5 18 6 11.5a1.5 1.5 0 0 1 1.4-1h13.1a1 1 0 0 1 .9 1.4L19 18a1.5 1.5 0 0 1-1.4 1H5a1.5 1.5 0 0 1-1.5-1z" fill={look.color} fill-opacity="0.25" />
    {:else}
      <path d="M3.5 7a2 2 0 0 1 2-2h4l2 2.5h7a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" fill={look.color} fill-opacity="0.25" />
    {/if}
  {:else if look.kind === 'git'}
    <!-- git のマーク（ひし形の中の分岐） -->
    <path d="M12 2.8 21.2 12 12 21.2 2.8 12z" fill={look.color} fill-opacity="0.2" /><circle cx="10" cy="9" r="1.3" /><circle cx="10" cy="15" r="1.3" /><circle cx="14.5" cy="12" r="1.3" /><path d="M10 10.3v3.4M11.2 9.7l2.2 1.4" />
  {:else if look.kind === 'image'}
    <rect x="3.5" y="4.5" width="17" height="15" rx="2" fill={look.color} fill-opacity="0.15" /><circle cx="9" cy="9.5" r="1.6" /><path d="m4 17.5 5-5 4 4 2.5-2.5 5 4.5" />
  {:else if look.kind === 'code'}
    <path d="m8.5 8-4 4 4 4M15.5 8l4 4-4 4M13.5 6l-3 12" />
  {:else if look.kind === 'data'}
    <path d="M8.5 4.5c-2 0-2.5 1-2.5 2.5v2.5c0 1.5-.8 2.5-2 2.5 1.2 0 2 1 2 2.5V17c0 1.5.5 2.5 2.5 2.5M15.5 4.5c2 0 2.5 1 2.5 2.5v2.5c0 1.5.8 2.5 2 2.5-1.2 0-2 1-2 2.5V17c0 1.5-.5 2.5-2.5 2.5" />
  {:else if look.kind === 'markdown'}
    <rect x="2.5" y="6" width="19" height="12" rx="2" /><path d="M6 15V9l2.5 3L11 9v6M15.5 9v6M13.5 13l2 2 2-2" />
  {:else if look.kind === 'lock'}
    <rect x="5" y="10.5" width="14" height="10" rx="2" /><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5" />
  {:else}
    <!-- 紙（知らない種類も含む） -->
    <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" fill={look.color} fill-opacity="0.12" /><path d="M14 3v5h5M9 13h6M9 16.5h4" />
  {/if}
</svg>
