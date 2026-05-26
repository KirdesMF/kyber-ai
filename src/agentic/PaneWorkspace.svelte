<script lang="ts">
  import { cn } from "$lib/cn";
  import AgentPaneCard from "./AgentPaneCard.svelte";
  import type { AgentPane, ViewMode } from "./types";

  let { panes, activePane, activePaneId, onSelectPane, onToggleView, onSplitPane, onClosePane }: {
    panes: AgentPane[];
    activePane: AgentPane | undefined;
    activePaneId: string;
    onSelectPane: (id: string) => void;
    onToggleView: (mode: ViewMode) => void;
    onSplitPane: (direction: "right" | "down") => void;
    onClosePane: (id: string) => void;
  } = $props();
</script>

<div class="flex min-w-0 flex-1 flex-col bg-background p-4">
  <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
    <div>
      <h2 class="text-xl font-semibold text-foreground">Agent panes</h2>
      <p class="text-sm text-muted-foreground">Mock sessions now; PTY-backed harnesses later.</p>
    </div>
    <div class="flex items-center gap-2">
      <div class="rounded-xl border border-border bg-muted p-1">
        <button
          type="button"
          class={cn(
            "rounded-lg px-3 py-1.5 text-sm",
            activePane?.viewMode === "terminal" ? "bg-primary text-primary-foreground" : "text-muted-foreground hover:text-foreground"
          )}
          onclick={() => onToggleView("terminal")}
        >Terminal</button>
        <button
          type="button"
          class={cn(
            "rounded-lg px-3 py-1.5 text-sm",
            activePane?.viewMode === "chat" ? "bg-primary text-primary-foreground" : "text-muted-foreground hover:text-foreground"
          )}
          onclick={() => onToggleView("chat")}
        >Chat</button>
      </div>
      <button type="button" class="rounded-xl border border-border bg-card px-3 py-2 text-sm text-foreground/80 hover:bg-accent" onclick={() => onSplitPane("right")}>Split right</button>
      <button type="button" class="rounded-xl border border-border bg-card px-3 py-2 text-sm text-foreground/80 hover:bg-accent" onclick={() => onSplitPane("down")}>Split down</button>
    </div>
  </div>

  {#if panes.length > 0}
    <div class="grid min-h-0 flex-1 auto-rows-fr gap-3 lg:grid-cols-2">
      {#each panes as pane (pane.id)}
        <AgentPaneCard
          {pane}
          isActive={pane.id === activePaneId}
          onSelect={onSelectPane}
          onClose={onClosePane}
        />
      {/each}
    </div>
  {:else}
    <div class="grid flex-1 place-items-center rounded-2xl border border-dashed border-border text-muted-foreground">
      All mock panes are closed. Refresh to restore the Phase 1 seed data.
    </div>
  {/if}
</div>
