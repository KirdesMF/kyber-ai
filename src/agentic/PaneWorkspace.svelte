<script lang="ts">
  import AgentPaneCard from "./AgentPaneCard.svelte";
  import type { AgentPane, ViewMode } from "./types";

  let {
    panes,
    activePaneId,
    onSelectPane,
    onToggleView,
    onSplitPane,
    onClosePane
  }: {
    panes: AgentPane[];
    activePaneId: string;
    onSelectPane: (id: string) => void;
    onToggleView: (id: string, viewMode?: ViewMode) => void;
    onSplitPane: (id: string, direction: "right" | "down") => void;
    onClosePane: (id: string) => void;
  } = $props();

  let activePane = $derived(panes.find((pane) => pane.id === activePaneId) ?? panes[0]);
</script>

<div class="flex min-w-0 flex-1 flex-col bg-background p-3">
  <div class="mb-3 flex shrink-0 items-center gap-3 rounded-2xl border border-border bg-card px-3 py-2">
    <div class="min-w-0 flex-1">
      <div class="text-sm font-medium text-foreground">Agent panes</div>
      <div class="truncate text-xs text-muted-foreground">
        {#if activePane}
          Active: {activePane.title} · {activePane.harness} · {activePane.cwd}
        {:else}
          No active pane. Close resilience is working.
        {/if}
      </div>
    </div>

    {#if activePane}
      <div class="flex shrink-0 items-center gap-2">
        <button
          type="button"
          class="rounded-lg border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
          onclick={() => onToggleView(activePane.id)}
        >
          Show {activePane.viewMode === "terminal" ? "chat" : "terminal"}
        </button>
        <button
          type="button"
          class="rounded-lg border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
          onclick={() => onSplitPane(activePane.id, "right")}
        >
          Split right
        </button>
        <button
          type="button"
          class="rounded-lg border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
          onclick={() => onSplitPane(activePane.id, "down")}
        >
          Split down
        </button>
      </div>
    {/if}
  </div>

  {#if panes.length > 0}
    <div class="grid min-h-0 flex-1 auto-rows-fr gap-3 lg:grid-cols-2">
      {#each panes as pane (pane.id)}
        <AgentPaneCard
          {pane}
          isActive={pane.id === activePaneId}
          onSelect={onSelectPane}
          onToggleView={onToggleView}
          onSplit={onSplitPane}
          onClose={onClosePane}
        />
      {/each}
    </div>
  {:else}
    <div class="grid flex-1 place-items-center rounded-2xl border border-dashed border-border text-center text-muted-foreground">
      <div>
        <div class="text-sm font-medium text-foreground">No panes to show.</div>
        <div class="mt-1 text-xs">Launch controls come with the runner phase.</div>
      </div>
    </div>
  {/if}
</div>
