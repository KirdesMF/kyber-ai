<script lang="ts">
  import { cn } from "$lib/cn";
  import { ChevronRight, Circle, Folder, LoaderCircle, RefreshCw } from "@lucide/svelte";
  import type { FolderNode, Project, Worktree } from "./types";

  let {
    activeProject,
    activeWorktree,
    isRefreshingTree,
    onLoadFolder,
    onRefreshTree
  }: {
    activeProject?: Project;
    activeWorktree?: Worktree;
    isRefreshingTree: boolean;
    onLoadFolder: (worktreeId: string, folderPath: string) => Promise<void>;
    onRefreshTree: () => Promise<void>;
  } = $props();

  let expandedFolderIds = $state<string[]>([]);
  let loadingFolderIds = $state<string[]>([]);
  let folderError = $state("");

  function folderIsExpanded(id: string) {
    return expandedFolderIds.includes(id);
  }

  function folderIsLoading(id: string) {
    return loadingFolderIds.includes(id);
  }

  async function toggleFolder(node: FolderNode) {
    if (!activeWorktree || node.type !== "folder") return;

    folderError = "";

    if (folderIsExpanded(node.id)) {
      expandedFolderIds = expandedFolderIds.filter((id) => id !== node.id);
      return;
    }

    expandedFolderIds = [...expandedFolderIds, node.id];

    if (node.children !== undefined) return;

    loadingFolderIds = [...loadingFolderIds, node.id];

    try {
      await onLoadFolder(activeWorktree.id, node.id);
    } catch (error) {
      folderError = error instanceof Error ? error.message : String(error);
    } finally {
      loadingFolderIds = loadingFolderIds.filter((id) => id !== node.id);
    }
  }
</script>

{#snippet tree(nodes: FolderNode[], depth = 0)}
  {#each nodes as node (node.id)}
    <button
      type="button"
      class="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left font-mono text-sm text-muted-foreground hover:bg-accent hover:text-foreground"
      style:padding-left={`${depth * 16 + 8}px`}
      onclick={() => toggleFolder(node)}
    >
      {#if node.type === "folder"}
        {#if folderIsLoading(node.id)}
          <LoaderCircle class="h-3 w-3 shrink-0 animate-spin" />
        {:else}
          <ChevronRight class={cn("h-3 w-3 shrink-0 transition-transform", folderIsExpanded(node.id) && "rotate-90")} />
        {/if}
        <Folder class="h-3.5 w-3.5 shrink-0" />
      {:else}
        <span class="w-3 shrink-0"></span>
        <Circle class="h-2 w-2 shrink-0" />
      {/if}
      <span class="truncate">{node.name}</span>
    </button>
    {#if node.type === "folder" && folderIsExpanded(node.id) && node.children?.length}
      {@render tree(node.children, depth + 1)}
    {/if}
  {/each}
{/snippet}

<aside class="hidden w-96 shrink-0 overflow-y-auto border-l border-border bg-background p-4 xl:block">
  {#if folderError}
    <div class="mb-3 rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-xs text-destructive">
      {folderError}
    </div>
  {/if}

  {#if activeProject && activeWorktree}
    {#key activeWorktree.id}
      <section class="mb-4 rounded-2xl border border-border bg-card p-3">
        <div class="mb-3 rounded-xl border border-border bg-background p-3">
          <div class="truncate text-sm font-semibold text-foreground">{activeWorktree.name}</div>
          <div class="mt-1 truncate font-mono text-xs text-muted-foreground">{activeWorktree.path}</div>
        </div>

        <div class="rounded-2xl border border-border bg-background p-2">
          <div class="flex items-center gap-2 rounded-lg px-2 py-1.5 font-mono text-sm text-foreground">
            <Folder class="h-3.5 w-3.5 shrink-0" />
            <span class="min-w-0 flex-1 truncate">{activeWorktree.name}</span>
            <button
              type="button"
              class="grid h-6 w-6 place-items-center rounded text-muted-foreground hover:bg-accent hover:text-foreground disabled:cursor-wait disabled:opacity-60"
              aria-label="Refresh folder tree"
              disabled={isRefreshingTree}
              onclick={onRefreshTree}
            >
              <RefreshCw class={cn("h-3.5 w-3.5", isRefreshingTree && "animate-spin")} />
            </button>
          </div>
          {@render tree(activeWorktree.tree, 1)}
        </div>
      </section>

      <section class="rounded-2xl border border-border bg-card p-3">
        {#if activeWorktree.gitStatus?.isRepo}
          <div class="flex items-center gap-2 text-xs text-muted-foreground">
            <span class={cn("h-2 w-2 rounded-full", activeWorktree.gitStatus.isDirty ? "bg-warning" : "bg-success")}></span>
            <span class="font-medium text-foreground">{activeWorktree.gitStatus.branch || "detached"}</span>
            <span>{activeWorktree.gitStatus.isDirty ? "dirty" : "clean"}</span>
          </div>

          {#if activeWorktree.gitStatus.changedFiles.length > 0}
            <div class="mt-3 flex flex-col gap-1">
              {#each activeWorktree.gitStatus.changedFiles as file (`${file.status}-${file.path}`)}
                <div class="flex items-center gap-2 rounded-lg bg-background px-2 py-1.5 font-mono text-xs text-muted-foreground">
                  <span class="w-6 shrink-0 text-warning">{file.status}</span>
                  <span class="truncate text-foreground/80">{file.path}</span>
                </div>
              {/each}
            </div>
          {/if}
        {:else}
          <div class="text-xs text-muted-foreground">Not a Git repository.</div>
        {/if}
      </section>
    {/key}

  {:else}
    <section class="rounded-2xl border border-dashed border-border p-6 text-center">
      <div class="text-sm font-medium text-foreground">No folder tree</div>
      <p class="mt-2 text-xs text-muted-foreground">Add a project and select a worktree to inspect its folders.</p>
    </section>
  {/if}
</aside>
