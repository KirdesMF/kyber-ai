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
</script>

<article
  class={cn(
    "flex min-h-72 flex-col overflow-hidden rounded-2xl border bg-card/80 shadow-2xl shadow-background/30",
    isActive ? "border-primary ring-1 ring-ring" : "border-border"
  )}
>
  <button type="button" class="flex items-center gap-3 border-b border-border bg-card p-3 text-left" onclick={() => onSelect(pane.id)}>
    <div class="min-w-0 flex-1">
      <div class="flex items-center gap-2">
        <h3 class="font-medium text-foreground">{pane.title}</h3>
        <span class={cn("rounded-full px-2 py-0.5 text-xs ring-1", statusClasses(pane.status))}>{pane.status}</span>
      </div>
      <div class="mt-1 truncate text-xs text-muted-foreground">{pane.harness} · {pane.cwd}</div>
    </div>
    <div class="rounded-lg bg-muted px-2 py-1 text-xs text-muted-foreground">{pane.viewMode}</div>
  </button>

  <div class="min-h-0 flex-1 overflow-auto p-4">
    {#if pane.viewMode === "terminal"}
      <div class="font-mono text-sm leading-7 text-foreground/80">
        {#each pane.terminal as line, index (`${pane.id}-terminal-${index}`)}
          <div><span class="select-none text-primary">›</span> {line}</div>
        {/each}
      </div>
    {:else}
      <div class="flex flex-col gap-3">
        {#each pane.chat as message, index (`${pane.id}-chat-${index}`)}
          <div
            class={cn(
              "rounded-xl border p-3 text-sm leading-6",
              message.speaker === "agent" && "border-primary/20 bg-primary/10 text-foreground",
              message.speaker === "user" && "border-secondary bg-secondary text-secondary-foreground",
              message.speaker === "system" && "border-border bg-card text-foreground/80"
            )}
          >
            <div class="mb-1 text-xs font-semibold uppercase tracking-wider text-muted-foreground">{message.speaker}</div>
            {message.text}
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <div class="flex items-center justify-between border-t border-border p-3 text-xs text-muted-foreground">
    <span>{pane.sessionId} · started {pane.startedAt}</span>
    <button type="button" class="rounded-lg px-2 py-1 text-muted-foreground hover:bg-destructive/10 hover:text-destructive" onclick={() => onClose(pane.id)}>Close</button>
  </div>
</article>
