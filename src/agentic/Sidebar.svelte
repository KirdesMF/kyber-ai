<script lang="ts">
  import { cn } from "$lib/cn";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { ChevronRight, FolderPlus, LoaderCircle, PanelLeft, SquareTerminal, X } from "@lucide/svelte";
  import type { Project, TerminalPaneState, Worktree } from "./types";

  let {
    projects,
    activeProjectId,
    activeWorktreeId,
    isAddingProject,
    projectError,
    onSelectProject,
    onSelectWorktree,
    onAddProject,
    onRemoveProject,
    terminalPanes,
    activeTerminalPaneIdsByScope,
    onSelectTerminal
  }: {
    projects: Project[];
    activeProjectId: string;
    activeWorktreeId: string;
    isAddingProject: boolean;
    projectError: string;
    onSelectProject: (id: string) => void;
    onSelectWorktree: (id: string) => void;
    onAddProject: () => void;
    onRemoveProject: (id: string) => void;
    terminalPanes: TerminalPaneState[];
    activeTerminalPaneIdsByScope: Record<string, string>;
    onSelectTerminal: (pane: TerminalPaneState) => void;
  } = $props();

  let expandedProjectIds = $state<string[]>(["kyber-ai"]);
  let isCollapsed = $state(false);

  function projectIsExpanded(id: string) {
    return expandedProjectIds.includes(id);
  }

  function toggleProjectExpansion(id: string) {
    if (expandedProjectIds.includes(id)) {
      expandedProjectIds = expandedProjectIds.filter((projectId) => projectId !== id);
      return;
    }

    expandedProjectIds = [...expandedProjectIds, id];
  }

  function selectWorktree(worktree: Worktree) {
    onSelectWorktree(worktree.id);
  }

  function terminalsForWorktree(projectId: string, worktreeId: string) {
    return terminalPanes.filter((pane) => pane.projectId === projectId && pane.worktreeId === worktreeId);
  }

  async function confirmRemoveProject(project: Project) {
    const shouldRemove = await confirm(`Remove ${project.name} from Kyber?`, {
      title: "Remove folder",
      kind: "warning",
      okLabel: "Remove",
      cancelLabel: "Cancel"
    });

    if (shouldRemove) {
      onRemoveProject(project.id);
    }
  }
</script>

<aside class={cn("flex shrink-0 flex-col border-r border-border bg-background transition-all duration-200", isCollapsed ? "w-12" : "w-80")}>
  <div class={cn("min-h-0 flex-1 overflow-y-auto transition-opacity duration-150", isCollapsed && "pointer-events-none opacity-0")}>
    <section class="border-b border-border">
      {#if projects.length > 0}
        {#each projects as project (project.id)}
          <div>
            <div
              class={cn(
                "group flex w-full items-center gap-1 px-1.5 py-1 text-left transition hover:bg-accent",
                project.id === activeProjectId && "bg-card"
              )}
            >
              <button
                type="button"
                class="grid h-5 w-5 shrink-0 place-items-center rounded hover:bg-accent"
                aria-label={projectIsExpanded(project.id) ? "Collapse project" : "Expand project"}
                onclick={() => toggleProjectExpansion(project.id)}
              >
                <ChevronRight class={cn("h-3 w-3 text-muted-foreground transition-transform", projectIsExpanded(project.id) && "rotate-90")} />
              </button>
              <button
                type="button"
                class="min-w-0 flex-1 truncate py-0.5 text-left text-xs font-medium text-foreground"
                onclick={() => onSelectProject(project.id)}
              >
                {project.name}
              </button>
              <button
                type="button"
                class="grid h-5 w-5 shrink-0 place-items-center rounded text-muted-foreground opacity-0 hover:bg-accent hover:text-destructive group-hover:opacity-100"
                aria-label="Remove project"
                onclick={() => confirmRemoveProject(project)}
              >
                <X class="h-3 w-3" />
              </button>
            </div>

            {#if projectIsExpanded(project.id)}
              <div class="pb-1">
                {#each project.worktrees as worktree (worktree.id)}
                  <button
                    type="button"
                    class={cn(
                      "mx-2 my-1 flex w-[calc(100%-1rem)] items-center gap-1.5 rounded-lg border px-2 py-1.5 text-left transition hover:bg-accent",
                      worktree.id === activeWorktreeId ? "border-primary bg-primary/5" : "border-border bg-card/60"
                    )}
                    onclick={() => selectWorktree(worktree)}
                  >
                    <span class="min-w-0 flex-1">
                      <span class="flex items-center gap-1.5 truncate text-xs font-medium text-foreground">
                        <span class="truncate">{worktree.gitStatus?.isRepo ? worktree.gitStatus.branch || "detached" : worktree.name}</span>
                        {#if worktree.gitStatus?.isRepo}
                          <span class={cn("h-1.5 w-1.5 shrink-0 rounded-full", worktree.gitStatus.isDirty ? "bg-warning" : "bg-success")}></span>
                        {/if}
                      </span>
                      <span class="block truncate font-mono text-[10px] text-muted-foreground">{worktree.gitStatus?.isRepo ? (worktree.gitStatus.isDirty ? "dirty" : "clean") : "not git"} · {worktree.path}</span>
                    </span>
                  </button>

                  {@const worktreeTerminals = terminalsForWorktree(project.id, worktree.id)}
                  {#if worktreeTerminals.length > 0}
                    <div class="mx-3 -mt-0.5 mb-1 space-y-0.5 border-l border-border pl-3">
                      {#each worktreeTerminals as pane (pane.id)}
                        <button
                          type="button"
                          class={cn(
                            "flex w-full items-center gap-1.5 rounded-md px-2 py-1 text-left text-[11px] transition hover:bg-accent",
                            activeTerminalPaneIdsByScope[`${pane.projectId}:${pane.worktreeId}`] === pane.id && pane.projectId === activeProjectId && pane.worktreeId === activeWorktreeId
                              ? "bg-primary/10 text-primary"
                              : "text-muted-foreground"
                          )}
                          onclick={() => onSelectTerminal(pane)}
                        >
                          <SquareTerminal class="h-3 w-3 shrink-0" />
                          <span class="min-w-0 flex-1 truncate">{pane.title}</span>
                        </button>
                      {/each}
                    </div>
                  {/if}
                {/each}
              </div>
            {/if}
          </div>
        {/each}
      {:else}
        <div class="px-4 pb-4 text-sm text-muted-foreground">No projects yet.</div>
      {/if}
    </section>
  </div>

  <div class="border-t border-border p-2">
    {#if projectError && !isCollapsed}
      <div class="mb-2 rounded-lg border border-destructive/30 bg-destructive/10 px-2 py-1.5 text-xs text-destructive">
        {projectError}
      </div>
    {/if}

    <div class={cn("flex items-center", isCollapsed ? "justify-center" : "justify-between")}>
      <button
        type="button"
        class="grid h-7 w-7 place-items-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground"
        aria-label={isCollapsed ? "Expand sidebar" : "Collapse sidebar"}
        onclick={() => (isCollapsed = !isCollapsed)}
      >
        <PanelLeft class={cn("h-3.5 w-3.5 transition-transform", isCollapsed && "rotate-180")} />
      </button>

      {#if !isCollapsed}
        <button
          type="button"
          class="grid h-7 w-7 place-items-center rounded-md text-primary hover:bg-accent disabled:cursor-wait disabled:opacity-60"
          aria-label="Add project"
          disabled={isAddingProject}
          onclick={onAddProject}
        >
          {#if isAddingProject}
            <LoaderCircle class="h-3.5 w-3.5 animate-spin" />
          {:else}
            <FolderPlus class="h-3.5 w-3.5" />
          {/if}
        </button>
      {/if}
    </div>
  </div>
</aside>
