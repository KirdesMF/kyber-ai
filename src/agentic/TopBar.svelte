<script lang="ts">
  import type { Workspace } from "./types";

  let { workspace }: { workspace: Workspace } = $props();
</script>

<header class="flex h-16 shrink-0 items-center gap-4 border-b border-border bg-background px-4">
  <div class="min-w-0 flex-1">
    <div class="text-sm font-medium text-foreground">{workspace.name}</div>
    <div class="truncate text-xs text-muted-foreground">{workspace.rootPath}</div>
  </div>
  <div class="hidden w-full max-w-xl items-center gap-3 rounded-xl border border-border bg-card px-3 py-2 text-sm text-muted-foreground md:flex">
    <span class="text-muted-foreground/70">⌘K</span>
    <span>Search panes, send command, or spawn agent…</span>
  </div>
  <div class="flex items-center gap-2 rounded-full border border-success/20 bg-success/10 px-3 py-1 text-xs text-success">
    <span class="h-2 w-2 rounded-full bg-success"></span>
    {workspace.health}
  </div>
</header>
