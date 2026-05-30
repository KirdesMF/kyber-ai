<script lang="ts">
  import AgentPaneCard from "./AgentPaneCard.svelte";
  import type { AgentPane } from "./types";

  let { panes, activePaneId, onSelectPane, onClosePane }: {
    panes: AgentPane[];
    activePaneId: string;
    onSelectPane: (id: string) => void;
    onClosePane: (id: string) => void;
  } = $props();

  let activePane = $derived(panes.find((pane) => pane.id === activePaneId) ?? panes[0]);
</script>

<div class="flex min-w-0 flex-1 flex-col bg-background p-3">
  <div class="mb-3 shrink-0 rounded-2xl border border-border bg-card px-3 py-2">
    <div class="text-sm font-medium text-foreground">Terminals</div>
    <div class="truncate text-xs text-muted-foreground">
      {#if activePane}
        Active: {activePane.title} · {activePane.harness} · {activePane.cwd}
      {:else}
        No active terminal.
      {/if}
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
    <div class="grid flex-1 place-items-center rounded-2xl border border-dashed border-border text-center text-muted-foreground">
      <div>
        <div class="text-sm font-medium text-foreground">No terminals to show.</div>
        <div class="mt-1 text-xs">Launch controls come with the runner phase.</div>
      </div>
    </div>
  {/if}
</div>
