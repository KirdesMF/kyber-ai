<script lang="ts">
  import { cn } from "$lib/cn";
  import { ChevronRight, Plus } from "@lucide/svelte";
  import type { NewProjectInput, Project, Worktree } from "./types";

  let {
    projects,
    activeProjectId,
    activeWorktreeId,
    onSelectProject,
    onSelectWorktree,
    onAddProject
  }: {
    projects: Project[];
    activeProjectId: string;
    activeWorktreeId: string;
    onSelectProject: (id: string) => void;
    onSelectWorktree: (id: string) => void;
    onAddProject: (input: NewProjectInput) => void;
  } = $props();

  let expandedProjectIds = $state<string[]>(["kyber-ai"]);
  let projectName = $state("");
  let projectPath = $state("");
  let showProjectForm = $state(false);

  function projectIsExpanded(id: string) {
    return expandedProjectIds.includes(id);
  }

  function toggleProject(id: string) {
    onSelectProject(id);

    if (projectIsExpanded(id)) {
      expandedProjectIds = expandedProjectIds.filter((projectId) => projectId !== id);
      return;
    }

    expandedProjectIds = [...expandedProjectIds, id];
  }

  function selectWorktree(worktree: Worktree) {
    onSelectWorktree(worktree.id);
  }

  function submitProject() {
    const name = projectName.trim();
    const rootPath = projectPath.trim();

    if (!name || !rootPath) return;

    onAddProject({ name, rootPath });
    projectName = "";
    projectPath = "";
    showProjectForm = false;
  }
</script>

<aside class="flex w-80 shrink-0 flex-col border-r border-border bg-background">
  <div class="min-h-0 flex-1 overflow-y-auto">
    <section class="border-b border-border">
      {#if projects.length > 0}
        {#each projects as project (project.id)}
          <div>
            <button
              type="button"
              class={cn(
                "flex w-full items-center gap-2 px-2.5 py-1.5 text-left transition hover:bg-accent",
                project.id === activeProjectId && "bg-card"
              )}
              onclick={() => toggleProject(project.id)}
            >
              <ChevronRight class={cn("h-3 w-3 text-muted-foreground transition-transform", projectIsExpanded(project.id) && "rotate-90")} />
              <span class="min-w-0 flex-1 truncate text-xs font-medium text-foreground">{project.name}</span>
              <span class="rounded-full bg-muted px-1.5 py-0.5 text-[10px] text-muted-foreground">{project.worktrees.length}</span>
            </button>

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
                      <span class="block truncate text-xs font-medium text-foreground">{worktree.name}</span>
                      <span class="block truncate font-mono text-[10px] text-muted-foreground">{worktree.branch} · {worktree.path}</span>
                    </span>
                  </button>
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

  <div class="border-t border-border p-3">
    {#if showProjectForm}
      <div class="mb-3 space-y-2 rounded-2xl border border-border bg-card p-3">
        <input
          class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:border-primary"
          placeholder="Project name"
          bind:value={projectName}
          onkeydown={(event) => event.key === "Enter" && submitProject()}
        />
        <input
          class="w-full rounded-lg border border-border bg-background px-3 py-2 font-mono text-sm text-foreground outline-none placeholder:text-muted-foreground focus:border-primary"
          placeholder="~/code/project"
          bind:value={projectPath}
          onkeydown={(event) => event.key === "Enter" && submitProject()}
        />
        <div class="flex gap-2">
          <button
            type="button"
            class="flex-1 rounded-lg bg-primary px-3 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:cursor-not-allowed disabled:opacity-40"
            disabled={!projectName.trim() || !projectPath.trim()}
            onclick={submitProject}
          >
            Add
          </button>
          <button
            type="button"
            class="rounded-lg border border-border px-3 py-2 text-sm text-muted-foreground hover:bg-accent hover:text-foreground"
            onclick={() => (showProjectForm = false)}
          >
            Cancel
          </button>
        </div>
      </div>
    {/if}

    <button
      type="button"
      class="grid h-8 w-8 place-items-center rounded-full border border-border bg-card text-lg text-primary shadow hover:bg-accent"
      aria-label="Add project"
      onclick={() => (showProjectForm = !showProjectForm)}
    >
      <Plus class="h-4 w-4" />
    </button>
  </div>
</aside>
