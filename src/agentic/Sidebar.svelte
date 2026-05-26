<script lang="ts">
  import { cn } from "$lib/cn";
  import { statusClasses } from "./styles";
  import type { AgentPane, Goal, Workspace } from "./types";

  let { workspace, panes, activePaneId, goal, onSelectPane }: {
    workspace: Workspace;
    panes: AgentPane[];
    activePaneId: string;
    goal: Goal;
    onSelectPane: (id: string) => void;
  } = $props();
</script>

<aside class="flex w-72 shrink-0 flex-col border-r border-border bg-background">
  <div class="border-b border-border p-4">
    <div class="text-xs font-medium uppercase tracking-widest text-primary">Kyber</div>
    <h1 class="mt-2 text-lg font-semibold text-foreground">Agentic Control</h1>
    <p class="mt-1 text-xs text-muted-foreground">tmux-like panes for existing coding agents</p>
  </div>

  <div class="flex flex-col gap-5 overflow-y-auto p-4">
    <section>
      <div class="mb-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">Workspace</div>
      <div class="rounded-xl border border-border bg-card p-3">
        <div class="font-medium text-foreground">{workspace.name}</div>
        <div class="mt-1 truncate text-xs text-muted-foreground">{workspace.rootPath}</div>
        <div class="mt-3 flex items-center gap-2 text-xs text-muted-foreground">
          <span class="h-2 w-2 rounded-full bg-success"></span>
          {workspace.branch}
        </div>
      </div>
    </section>

    <section>
      <div class="mb-2 flex items-center justify-between">
        <div class="text-xs font-medium uppercase tracking-wider text-muted-foreground">Panes</div>
        <span class="rounded-full bg-muted px-2 py-0.5 text-xs text-muted-foreground">{panes.length}</span>
      </div>
      <div class="flex flex-col gap-2">
        {#each panes as pane (pane.id)}
          <button
            type="button"
            class={cn(
              "w-full rounded-xl border p-3 text-left transition",
              pane.id === activePaneId ? "border-primary bg-primary/10" : "border-border bg-card hover:border-input hover:bg-accent"
            )}
            onclick={() => onSelectPane(pane.id)}
          >
            <div class="flex items-center justify-between gap-2">
              <span class="font-medium text-foreground">{pane.title}</span>
              <span class={cn("rounded-full px-2 py-0.5 text-xs ring-1", statusClasses(pane.status))}>{pane.status}</span>
            </div>
            <div class="mt-1 text-xs text-muted-foreground">{pane.harness} · {pane.role}</div>
          </button>
        {/each}
      </div>
    </section>

    <section>
      <div class="mb-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">Goal</div>
      <div class="rounded-xl border border-border bg-card p-3">
        <div class="text-sm font-medium text-foreground">{goal.title}</div>
        <p class="mt-2 text-xs leading-5 text-muted-foreground">{goal.summary}</p>
      </div>
    </section>
  </div>
</aside>
