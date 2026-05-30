<script lang="ts">
  import { ChevronDown, Circle, Folder } from "@lucide/svelte";
  import type { FolderNode, Project, Worktree } from "./types";

  let {
    activeProject,
    activeWorktree
  }: {
    activeProject?: Project;
    activeWorktree?: Worktree;
  } = $props();
</script>

{#snippet tree(nodes: FolderNode[], depth = 0)}
  {#each nodes as node (node.id)}
    <div
      class="flex items-center gap-2 rounded-lg px-2 py-1.5 font-mono text-sm text-muted-foreground hover:bg-accent hover:text-foreground"
      style:padding-left={`${depth * 16 + 8}px`}
    >
      {#if node.type === "folder"}
        <ChevronDown class="h-3 w-3 shrink-0" />
        <Folder class="h-3.5 w-3.5 shrink-0" />
      {:else}
        <span class="w-3 shrink-0"></span>
        <Circle class="h-2 w-2 shrink-0" />
      {/if}
      <span class="truncate">{node.name}</span>
    </div>
    {#if node.children?.length}
      {@render tree(node.children, depth + 1)}
    {/if}
  {/each}
{/snippet}

<aside class="hidden w-96 shrink-0 overflow-y-auto border-l border-border bg-background p-4 xl:block">
  <div class="mb-4">
    <div class="text-xs font-medium uppercase tracking-widest text-muted-foreground">Folder tree</div>
    <h2 class="mt-2 text-lg font-semibold text-foreground">Project files</h2>
    <p class="mt-1 truncate text-xs text-muted-foreground">
      {activeProject?.name ?? "No project"} · {activeWorktree?.branch ?? "No worktree"}
    </p>
  </div>

  {#if activeProject && activeWorktree}
    <section class="mb-4 rounded-2xl border border-border bg-card p-3">
      <div class="mb-3 rounded-xl border border-border bg-background p-3">
        <div class="truncate text-sm font-semibold text-foreground">{activeWorktree.name}</div>
        <div class="mt-1 truncate font-mono text-xs text-muted-foreground">{activeWorktree.path}</div>
      </div>

      <div class="rounded-2xl border border-border bg-background p-2">
        <div class="flex items-center gap-2 rounded-lg px-2 py-1.5 font-mono text-sm text-foreground">
          <ChevronDown class="h-3 w-3 shrink-0" />
          <Folder class="h-3.5 w-3.5 shrink-0" />
          <span class="truncate">{activeProject.name}</span>
        </div>
        {@render tree(activeWorktree.tree, 1)}
      </div>
    </section>

    <section class="rounded-2xl border border-border bg-card p-3">
      <h3 class="text-sm font-semibold text-foreground">Worktree metadata</h3>
      <div class="mt-3 grid gap-2 text-xs">
        <div class="flex justify-between gap-3"><span class="text-muted-foreground">Branch</span><span class="truncate text-foreground">{activeWorktree.branch}</span></div>
        <div class="flex justify-between gap-3"><span class="text-muted-foreground">Status</span><span class="text-foreground">{activeWorktree.status}</span></div>
        <div class="flex justify-between gap-3"><span class="text-muted-foreground">Project root</span><span class="truncate font-mono text-foreground">{activeProject.rootPath}</span></div>
      </div>
    </section>
  {:else}
    <section class="rounded-2xl border border-dashed border-border p-6 text-center">
      <div class="text-sm font-medium text-foreground">No folder tree</div>
      <p class="mt-2 text-xs text-muted-foreground">Add a project and select a worktree to inspect its folders.</p>
    </section>
  {/if}
</aside>
