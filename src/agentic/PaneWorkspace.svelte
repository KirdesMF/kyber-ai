<script lang="ts">
  import { PanelsTopLeft } from "@lucide/svelte";
  import type { Project, Worktree } from "./types";

  let {
    activeProject,
    activeWorktree
  }: {
    activeProject?: Project;
    activeWorktree?: Worktree;
  } = $props();
</script>

<div class="flex min-w-0 flex-1 flex-col bg-background p-3">
  <div class="grid flex-1 place-items-center rounded-2xl border border-dashed border-border bg-card/40 p-8 text-center">
    <div class="max-w-md">
      <div class="mx-auto grid h-14 w-14 place-items-center rounded-2xl border border-border bg-background text-primary">
        <PanelsTopLeft class="h-6 w-6" />
      </div>
      <h2 class="mt-5 text-xl font-semibold text-foreground">No running panes yet</h2>

      {#if !activeProject}
        <p class="mt-2 text-sm text-muted-foreground">
          Add a project from the left sidebar to start shaping the workspace.
        </p>
      {:else if !activeWorktree}
        <p class="mt-2 text-sm text-muted-foreground">
          Select or create a branch/worktree for {activeProject.name} before launching agent panes.
        </p>
      {:else}
        <p class="mt-2 text-sm text-muted-foreground">
          {activeProject.name} / {activeWorktree.name} is selected. Terminal and agent panes come after project setup feels right.
        </p>
        <div class="mt-4 rounded-xl border border-border bg-background p-3 text-left font-mono text-xs text-muted-foreground">
          <div>root: {activeProject.rootPath}</div>
          <div>worktree: {activeWorktree.path}</div>
          <div>branch: {activeWorktree.branch}</div>
        </div>
      {/if}
    </div>
  </div>
</div>
