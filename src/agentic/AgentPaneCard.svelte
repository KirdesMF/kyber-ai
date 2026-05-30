<script lang="ts">
  import { cn } from "$lib/cn";
  import { statusClasses } from "./styles";
  import type { AgentPane } from "./types";

  let { pane, isActive, onSelect, onClose }: {
    pane: AgentPane;
    isActive: boolean;
    onSelect: (id: string) => void;
    onClose: (id: string) => void;
  } = $props();

  function close(event: MouseEvent) {
    event.stopPropagation();
    onClose(pane.id);
  }
</script>

<article
  class={cn(
    "flex min-h-72 flex-col overflow-hidden rounded-2xl border bg-card/80 shadow-2xl shadow-background/30",
    isActive ? "border-primary ring-1 ring-ring" : "border-border"
  )}
>
  <div class="flex items-center gap-3 border-b border-border bg-card p-3">
    <button type="button" class="min-w-0 flex-1 text-left" onclick={() => onSelect(pane.id)}>
      <div class="flex items-center gap-2">
        <h3 class="font-medium text-foreground">{pane.title}</h3>
        <span class={cn("rounded-full px-2 py-0.5 text-xs ring-1", statusClasses(pane.status))}>{pane.status}</span>
      </div>
      <div class="mt-1 truncate text-xs text-muted-foreground">{pane.harness} · {pane.cwd}</div>
    </button>
    <button type="button" class="rounded-lg border border-destructive/30 px-2 py-1 text-xs text-destructive hover:bg-destructive/10" onclick={close}>Close</button>
  </div>

  <div class="min-h-0 flex-1 overflow-auto p-4">
    <div class="font-mono text-sm leading-7 text-foreground/80">
      {#each pane.terminal as line, index (`${pane.id}-terminal-${index}`)}
        <div><span class="select-none text-primary">›</span> {line}</div>
      {/each}
    </div>
  </div>

  <div class="border-t border-border p-3 text-xs text-muted-foreground">
    {pane.sessionId} · started {pane.startedAt}
  </div>
</article>
