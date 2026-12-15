<script lang="ts">
  import Sidebar from '../sidebar/Sidebar.svelte';
  import Workspace from '../workspace/Workspace.svelte';
</script>

<div class="flex h-full">
  <Sidebar />
  <main class="min-w-0 flex-1">
    <Workspace />
  </main>
</div>
