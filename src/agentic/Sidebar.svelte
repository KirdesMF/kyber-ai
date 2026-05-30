<script lang="ts">
  import { cn } from "$lib/cn";
  import type { NewProjectInput, NewWorktreeInput, Project, Worktree } from "./types";

  let {
    projects,
    activeProjectId,
    activeWorktreeId,
    onSelectProject,
    onSelectWorktree,
    onAddProject,
    onCreateWorktree
  }: {
    projects: Project[];
    activeProjectId: string;
    activeWorktreeId: string;
    onSelectProject: (id: string) => void;
    onSelectWorktree: (id: string) => void;
    onAddProject: (input: NewProjectInput) => void;
    onCreateWorktree: (projectId: string, input: NewWorktreeInput) => void;
  } = $props();

  let expandedProjectIds = $state<string[]>(["kyber-ai"]);
  let projectName = $state("");
  let projectPath = $state("");
  let worktreeName = $state("");
  let worktreeBranch = $state("");
  let worktreePath = $state("");

  let activeProject = $derived(projects.find((project) => project.id === activeProjectId));

  function projectIsExpanded(id: string) {
    return expandedProjectIds.includes(id);
  }

  function expandProject(id: string) {
    if (projectIsExpanded(id)) return;
    expandedProjectIds = [...expandedProjectIds, id];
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
  }

  function submitWorktree() {
    if (!activeProject || !worktreeBranch.trim()) return;

    onCreateWorktree(activeProject.id, {
      name: worktreeName.trim(),
      branch: worktreeBranch.trim(),
      path: worktreePath.trim()
    });
    expandProject(activeProject.id);
    worktreeName = "";
    worktreeBranch = "";
    worktreePath = "";
  }
</script>

<aside class="flex w-80 shrink-0 flex-col border-r border-border bg-background">
  <div class="border-b border-border p-4">
    <div class="text-xs font-medium uppercase tracking-widest text-primary">Kyber</div>
    <h1 class="mt-2 text-lg font-semibold text-foreground">Project Setup</h1>
    <p class="mt-1 text-xs text-muted-foreground">add projects → create branches/worktrees</p>
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto">
    <section class="border-b border-border p-4">
      <div class="mb-3 text-xs font-medium uppercase tracking-wider text-muted-foreground">Add project</div>
      <div class="space-y-2">
        <input
          class="w-full rounded-lg border border-border bg-card px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:border-primary"
          placeholder="Project name"
          bind:value={projectName}
          onkeydown={(event) => event.key === "Enter" && submitProject()}
        />
        <input
          class="w-full rounded-lg border border-border bg-card px-3 py-2 font-mono text-sm text-foreground outline-none placeholder:text-muted-foreground focus:border-primary"
          placeholder="~/code/project"
          bind:value={projectPath}
          onkeydown={(event) => event.key === "Enter" && submitProject()}
        />
        <button
          type="button"
          class="w-full rounded-lg bg-primary px-3 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:cursor-not-allowed disabled:opacity-40"
          disabled={!projectName.trim() || !projectPath.trim()}
          onclick={submitProject}
        >
          Add project
        </button>
      </div>
    </section>

    <section class="border-b border-border">
      <div class="px-4 py-3 text-xs font-medium uppercase tracking-wider text-muted-foreground">Projects</div>

      {#if projects.length > 0}
        {#each projects as project (project.id)}
          <div>
            <button
              type="button"
              class={cn(
                "flex w-full items-center gap-3 px-4 py-3 text-left transition hover:bg-accent",
                project.id === activeProjectId && "bg-card"
              )}
              onclick={() => toggleProject(project.id)}
            >
              <span class="text-muted-foreground">{projectIsExpanded(project.id) ? "⌄" : "›"}</span>
              <span class="text-base">💻</span>
              <span class="min-w-0 flex-1 truncate font-semibold text-foreground">{project.name}</span>
              <span class="rounded-full bg-muted px-2 py-0.5 text-xs text-muted-foreground">{project.worktrees.length}</span>
            </button>

            {#if projectIsExpanded(project.id)}
              <div class="pb-3">
                {#each project.worktrees as worktree (worktree.id)}
                  <button
                    type="button"
                    class={cn(
                      "mx-3 my-1 flex w-[calc(100%-1.5rem)] items-center gap-2 rounded-xl border px-3 py-3 text-left transition hover:bg-accent",
                      worktree.id === activeWorktreeId ? "border-primary bg-primary/5" : "border-border bg-card/60"
                    )}
                    onclick={() => selectWorktree(worktree)}
                  >
                    <span class="text-muted-foreground">⑂</span>
                    <span class="min-w-0 flex-1">
                      <span class="block truncate text-sm font-semibold text-foreground">{worktree.name}</span>
                      <span class="block truncate font-mono text-xs text-muted-foreground">{worktree.branch} · {worktree.path}</span>
                    </span>
                    <span class={cn("rounded-full px-2 py-0.5 text-xs", worktree.status === "dirty" ? "bg-warning/15 text-warning" : "bg-success/15 text-success")}>{worktree.status}</span>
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

    <section class="p-4">
      <div class="mb-3 text-xs font-medium uppercase tracking-wider text-muted-foreground">Create branch / worktree</div>
      {#if activeProject}
        <div class="mb-3 rounded-xl border border-border bg-card/60 p-3 text-xs text-muted-foreground">
          Target: <span class="text-foreground">{activeProject.name}</span>
        </div>
        <div class="space-y-2">
          <input
            class="w-full rounded-lg border border-border bg-card px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:border-primary"
            placeholder="Name, e.g. layout-v2"
            bind:value={worktreeName}
          />
          <input
            class="w-full rounded-lg border border-border bg-card px-3 py-2 font-mono text-sm text-foreground outline-none placeholder:text-muted-foreground focus:border-primary"
            placeholder="Branch, e.g. feature/layout-v2"
            bind:value={worktreeBranch}
            onkeydown={(event) => event.key === "Enter" && submitWorktree()}
          />
          <input
            class="w-full rounded-lg border border-border bg-card px-3 py-2 font-mono text-sm text-foreground outline-none placeholder:text-muted-foreground focus:border-primary"
            placeholder="Optional path"
            bind:value={worktreePath}
            onkeydown={(event) => event.key === "Enter" && submitWorktree()}
          />
          <button
            type="button"
            class="w-full rounded-lg border border-primary/40 bg-primary/10 px-3 py-2 text-sm font-medium text-primary hover:bg-primary/15 disabled:cursor-not-allowed disabled:opacity-40"
            disabled={!worktreeBranch.trim()}
            onclick={submitWorktree}
          >
            Create entry
          </button>
        </div>
      {:else}
        <div class="rounded-xl border border-dashed border-border p-3 text-sm text-muted-foreground">
          Add or select a project first.
        </div>
      {/if}
    </section>
  </div>
</aside>
