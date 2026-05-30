<script lang="ts">
  import { cn } from "$lib/cn";
  import { statusClasses } from "./styles";
  import type { AgentPane, Project, ScriptCommand, Worktree } from "./types";

  let {
    projects,
    activeProjectId,
    activeWorktreeId,
    panes,
    activePaneId,
    scripts,
    onSelectProject,
    onSelectWorktree,
    onSelectPane
  }: {
    projects: Project[];
    activeProjectId: string;
    activeWorktreeId: string;
    panes: AgentPane[];
    activePaneId: string;
    scripts: ScriptCommand[];
    onSelectProject: (id: string) => void;
    onSelectWorktree: (id: string) => void;
    onSelectPane: (id: string) => void;
  } = $props();

  let expandedProjectIds = $state<string[]>(["kyber-ai"]);
  let activeProject = $derived(projects.find((project) => project.id === activeProjectId) ?? projects[0]);

  function agentsFor(worktreeId: string) {
    return panes.filter((pane) => pane.worktreeId === worktreeId);
  }

  function scriptsFor(worktreeId: string) {
    return scripts.filter((script) => script.worktreeId === worktreeId);
  }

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
</script>

<aside class="flex w-80 shrink-0 flex-col border-r border-border bg-background">
  <div class="border-b border-border p-4">
    <div class="text-xs font-medium uppercase tracking-widest text-primary">Kyber</div>
    <h1 class="mt-2 text-lg font-semibold text-foreground">Agentic Control</h1>
    <p class="mt-1 text-xs text-muted-foreground">projects → worktrees → agents + commands</p>
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto">
    {#each projects as project (project.id)}
      <section class="border-b border-border">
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
        </button>

        {#if projectIsExpanded(project.id)}
          <div class="pb-3">
            {#each project.worktrees as worktree (worktree.id)}
              {@const worktreeAgents = agentsFor(worktree.id)}
              {@const worktreeScripts = scriptsFor(worktree.id)}

              <div class={cn("mx-3 my-2 rounded-xl border", worktree.id === activeWorktreeId ? "border-primary bg-primary/5" : "border-border bg-card/60")}>
                <button
                  type="button"
                  class="flex w-full items-center gap-2 px-3 py-3 text-left"
                  onclick={() => selectWorktree(worktree)}
                >
                  <span class="text-muted-foreground">⌄</span>
                  <span class="min-w-0 flex-1 truncate text-sm font-semibold text-foreground">{worktree.name}</span>
                  <span class={cn("rounded-full px-2 py-0.5 text-xs", worktree.status === "dirty" ? "bg-warning/15 text-warning" : "bg-success/15 text-success")}>{worktree.status}</span>
                </button>

                <div class="px-3 pb-3">
                  <div class="mb-3 truncate font-mono text-xs text-muted-foreground">{worktree.branch} · {worktree.path}</div>

                  <div class="mb-4">
                    <div class="mb-2 flex items-center gap-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">
                      <span>✧</span>
                      <span>Running agents</span>
                      <span class="h-px flex-1 bg-border"></span>
                      <span>{worktreeAgents.length}</span>
                    </div>

                    <div class="flex flex-col gap-1">
                      {#if worktreeAgents.length > 0}
                        {#each worktreeAgents as pane (pane.id)}
                          <button
                            type="button"
                            class={cn(
                              "w-full rounded-lg px-3 py-2 text-left transition hover:bg-accent",
                              pane.id === activePaneId && "bg-primary/10"
                            )}
                            onclick={() => onSelectPane(pane.id)}
                          >
                            <div class="flex items-center gap-2">
                              <span class={cn("h-2 w-2 rounded-full", pane.status === "running" ? "bg-success" : pane.status === "idle" ? "bg-warning" : "bg-muted-foreground")}></span>
                              <span class="min-w-0 flex-1 truncate text-sm font-medium text-foreground">{pane.title}</span>
                              <span class={cn("rounded-full px-2 py-0.5 text-xs ring-1", statusClasses(pane.status))}>{pane.status}</span>
                            </div>
                            <div class="mt-1 truncate pl-4 text-xs text-muted-foreground">{pane.harness} · {pane.role}</div>
                          </button>
                        {/each}
                      {:else}
                        <div class="rounded-lg px-3 py-2 text-xs text-muted-foreground">No agents attached.</div>
                      {/if}
                    </div>
                  </div>

                  <div>
                    <div class="mb-2 flex items-center gap-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">
                      <span>▱</span>
                      <span>Scripts / commands</span>
                      <span class="h-px flex-1 bg-border"></span>
                      <span>{worktreeScripts.length}</span>
                    </div>

                    <div class="flex flex-col gap-1">
                      {#if worktreeScripts.length > 0}
                        {#each worktreeScripts as script (script.id)}
                          <button type="button" class="w-full rounded-lg px-3 py-2 text-left hover:bg-accent">
                            <div class="flex items-center gap-2">
                              <span class={cn("h-2 w-2 rounded-full", script.status === "running" ? "bg-success" : script.status === "failed" ? "bg-destructive" : "bg-muted-foreground/60")}></span>
                              <span class="min-w-0 flex-1 truncate text-sm font-medium text-foreground">{script.label}</span>
                              <span class={cn("rounded-full px-2 py-0.5 text-xs", script.status === "running" ? "bg-success/15 text-success" : script.status === "failed" ? "bg-destructive/15 text-destructive" : "bg-muted text-muted-foreground")}>{script.status}</span>
                            </div>
                            <div class="mt-1 truncate pl-4 font-mono text-xs text-muted-foreground">{script.command}</div>
                          </button>
                        {/each}
                      {:else}
                        <div class="rounded-lg px-3 py-2 text-xs text-muted-foreground">No commands configured.</div>
                      {/if}
                    </div>
                  </div>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </section>
    {/each}

    <section class="border-b border-border p-4">
      <div class="mb-2 flex items-center gap-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">
        <span>Files / context</span>
        <span class="h-px flex-1 bg-border"></span>
      </div>
      <div class="rounded-xl border border-border bg-card/60 p-2 font-mono text-xs text-muted-foreground">
        {#each activeProject?.files ?? [] as file (file)}
          <div class="truncate rounded-lg px-2 py-1.5 hover:bg-accent hover:text-foreground">{file}</div>
        {/each}
      </div>
    </section>
  </div>
</aside>
