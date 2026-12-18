<script lang="ts" module>
  export const ICON_NAMES = [
    'chat',
    'diff',
    'terminal',
    'files',
    'git',
    'agents',
    'gear',
    'sidebar-left',
    'sidebar-right',
    'plus',
    'chevron-down',
    'more',
    'warning',
    'bot',
    'split-right',
    'split-down',
    'issue',
    'folder',
    'folder-plus',
    'trash',
    'check',
    'undo',
    'close',
    'eye',
    'tree',
    'computer',
    'chevron-right',
    'new-window',
    'edit',
    'eye-off',
    'grip',
    'history',
    'bell',
    'search',
    'plug',
    'import',
    'reset',
    'keyboard',
    'clock',
    'shield',
    'link',
  ] as const;
  export type IconName = (typeof ICON_NAMES)[number];
  /** 設定に書いた名前（文字列）が知っているアイコンなら、その名前 */
  export const iconName = (name: string | undefined): IconName | undefined => (ICON_NAMES as readonly string[]).includes(name ?? "") ? (name as IconName) : undefined;
</script>

<script lang="ts">
  /** UI 全体で使う線画アイコン（24x24、線の太さ 1.6）。 */
  let { name, size = 16 }: { name: IconName; size?: number } = $props();
</script>

<svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="shrink-0">
  {#if name === 'chat'}
    <path d="M20 15a2 2 0 0 1-2 2H8l-4 4V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2z" />
  {:else if name === 'diff'}
    <path d="M12 4v8M8 8h8M8 18h8" /><rect x="3" y="2.5" width="18" height="19" rx="2.5" />
  {:else if name === 'terminal'}
    <rect x="3" y="4.5" width="18" height="15" rx="2.5" /><path d="m7 10 3 2.5L7 15M12.5 15H17" />
  {:else if name === 'files'}
    <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" /><path d="M14 3v5h5" />
  {:else if name === 'git'}
    <circle cx="6" cy="6" r="2.2" /><circle cx="6" cy="18" r="2.2" /><circle cx="18" cy="8" r="2.2" /><path d="M6 8.2v7.6M18 10.2c0 4-6 3-11 6" />
  {:else if name === 'agents'}
    <circle cx="12" cy="7" r="3" /><circle cx="5.5" cy="17" r="2.5" /><circle cx="18.5" cy="17" r="2.5" /><path d="M10.5 9.5 7 15M13.5 9.5 17 15" />
  {:else if name === 'gear'}
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z" />
  {:else if name === 'sidebar-left' || name === 'sidebar-right'}
    <rect x="3" y="4.5" width="18" height="15" rx="2.5" /><path d={name === 'sidebar-left' ? 'M9 4.5v15' : 'M15 4.5v15'} />
  {:else if name === 'new-window'}
    <path d="M13 4.5H6a2.5 2.5 0 0 0-2.5 2.5v11A2.5 2.5 0 0 0 6 20.5h11a2.5 2.5 0 0 0 2.5-2.5v-7M15 3.5h5.5V9M20.5 3.5 12 12" />
  {:else if name === 'plus'}
    <path d="M12 5v14M5 12h14" />
  {:else if name === 'chevron-down'}
    <path d="m6 9 6 6 6-6" />
  {:else if name === 'more'}
    <circle cx="5.5" cy="12" r="1" fill="currentColor" /><circle cx="12" cy="12" r="1" fill="currentColor" /><circle cx="18.5" cy="12" r="1" fill="currentColor" />
  {:else if name === 'bot'}
    <rect x="4" y="8" width="16" height="12" rx="3" /><path d="M12 8V4.5M10.5 4h3M2 13v3M22 13v3" /><circle cx="9" cy="13.5" r="1.2" fill="currentColor" /><circle cx="15" cy="13.5" r="1.2" fill="currentColor" /><path d="M9.5 17h5" />
  {:else if name === 'split-right'}
    <rect x="3" y="4.5" width="18" height="15" rx="2.5" /><path d="M12 4.5v15" />
  {:else if name === 'split-down'}
    <rect x="3" y="4.5" width="18" height="15" rx="2.5" /><path d="M3 12h18" />
  {:else if name === 'issue'}
    <circle cx="12" cy="12" r="8.5" /><circle cx="12" cy="12" r="1.5" fill="currentColor" />
  {:else if name === 'eye'}
    <path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z" /><circle cx="12" cy="12" r="2.8" />
  {:else if name === 'eye-off'}
    <path d="M3 3l18 18M10.6 5.6A9.7 9.7 0 0 1 12 5.5C18 5.5 21.5 12 21.5 12a17 17 0 0 1-3 3.8M6.6 6.6C4 8.3 2.5 12 2.5 12S6 18.5 12 18.5c1.6 0 3-.4 4.2-1M9.9 9.9a2.8 2.8 0 0 0 4.2 4.2" />
  {:else if name === 'edit'}
    <path d="M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16z" /><path d="M13.5 6.5l4 4" />
  {:else if name === 'import'}
    <path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4" /><path d="M10 17l5-5-5-5" /><path d="M15 12H3" />
  {:else if name === 'search'}
    <circle cx="11" cy="11" r="6.5" /><path d="M16 16l4.5 4.5" />
  {:else if name === 'plug'}
    <path d="M9 3v5M15 3v5" /><path d="M6.5 8h11v3a5.5 5.5 0 0 1-11 0z" /><path d="M12 16.5V21" />
  {:else if name === 'bell'}
    <path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z" /><path d="M10 20.5a2 2 0 0 0 4 0" />
  {:else if name === 'history'}
    <path d="M3.5 12a8.5 8.5 0 1 0 2.5-6" /><path d="M3 4v4h4" /><path d="M12 7.5V12l3 2" />
  {:else if name === 'grip'}
    <circle cx="9" cy="6" r=".9" /><circle cx="15" cy="6" r=".9" /><circle cx="9" cy="12" r=".9" /><circle cx="15" cy="12" r=".9" /><circle cx="9" cy="18" r=".9" /><circle cx="15" cy="18" r=".9" />
  {:else if name === 'tree'}
    <path d="M12 21v-5M12 16l-4-3.5M12 16l4-3.5M12 12.5V9" /><path d="M12 3a4.5 4.5 0 0 1 4.3 3.2A4 4 0 0 1 16 14H8a4 4 0 0 1-.3-7.8A4.5 4.5 0 0 1 12 3z" />
  {:else if name === 'computer'}
    <rect x="3" y="4.5" width="18" height="12" rx="2" /><path d="M9 20h6M12 16.5V20" />
  {:else if name === 'close'}
    <path d="M6.5 6.5l11 11M17.5 6.5l-11 11" />
  {:else if name === 'undo'}
    <path d="M9 14 4.5 9.5 9 5" /><path d="M4.5 9.5H15a4.5 4.5 0 0 1 0 9h-3" />
  {:else if name === 'check'}
    <path d="m5 12.5 4.5 4.5L19 7.5" />
  {:else if name === 'trash'}
    <path d="M4 7h16M9.5 7V4.5h5V7M6 7l1 12.5a1.5 1.5 0 0 0 1.5 1.5h7a1.5 1.5 0 0 0 1.5-1.5L18 7M10 11v6M14 11v6" />
  {:else if name === 'folder-plus'}
    <path d="M3.5 7a2 2 0 0 1 2-2h4l2 2.5h7a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" /><path d="M12 10.5v5M9.5 13h5" />
  {:else if name === 'folder'}
    <path d="M3.5 7a2 2 0 0 1 2-2h4l2 2.5h7a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" />
  {:else if name === 'chevron-right'}
    <path d="m9 6 6 6-6 6" />
  {:else if name === 'warning'}
    <path d="M10.3 4.2 2.6 17.5A2 2 0 0 0 4.3 20.5h15.4a2 2 0 0 0 1.7-3L13.7 4.2a2 2 0 0 0-3.4 0z" /><path d="M12 9.5v4M12 17h.01" />
  {:else if name === 'reset'}
    <path d="M20 12a8 8 0 1 1-2.6-5.9" /><path d="M20 4v4.5h-4.5" />
  {:else if name === 'keyboard'}
    <rect x="2.5" y="6" width="19" height="12" rx="2" /><path d="M6.5 10h.01M10 10h.01M14 10h.01M17.5 10h.01M8 14h8" />
  {:else if name === 'clock'}
    <circle cx="12" cy="12" r="8.5" /><path d="M12 7.5V12l3 2" />
  {:else if name === 'shield'}
    <path d="M12 3 4.5 6v5.5c0 4.5 3.2 8 7.5 9.5 4.3-1.5 7.5-5 7.5-9.5V6z" /><path d="m9 12 2 2 4-4" />
  {:else if name === 'link'}
    <path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1" /><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1" />
  {/if}
</svg>
