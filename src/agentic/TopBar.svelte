<script lang="ts">
  import type { Worktree } from "./types";

  let { projectName, fallbackName, worktree, health }: {
    projectName: string | undefined;
    fallbackName: string;
    worktree: Worktree | undefined;
    health: string;
  } = $props();
</script>

<header class="flex h-16 shrink-0 items-center gap-4 border-b border-border bg-background px-4">
  <div class="min-w-0 flex-1">
    <div class="flex items-center gap-2 text-sm font-medium text-foreground">
      <span>{projectName ?? fallbackName}</span>
      {#if worktree}
        <span class="text-muted-foreground">/</span>
        <span class="truncate text-muted-foreground">{worktree.name}</span>
      {/if}
    </div>
    <div class="mt-1 truncate text-xs text-muted-foreground">{worktree?.path ?? "No worktree selected"}</div>
  </div>

  <div class="hidden min-w-72 rounded-xl border border-border bg-card px-3 py-2 text-sm text-muted-foreground md:block">
    ⌘K Search projects, agents, commands
  </div>

  <div class="hidden items-center gap-2 text-xs text-muted-foreground lg:flex">
    <span class="h-2 w-2 rounded-full bg-success"></span>
    {health}
  </div>
</header>
