<script lang="ts">
  let { text, expanded }: { text: string; expanded: boolean } = $props();
</script>

<details class="text-muted" open={expanded}>
  <summary class="cursor-pointer text-xs select-none">思考</summary>
  <div class="mt-1 border-l-2 border-line pl-3 italic whitespace-pre-wrap">{text}</div>
</details>
