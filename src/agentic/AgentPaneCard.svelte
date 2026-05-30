<script lang="ts">
  import { cn } from "$lib/cn";
  import { statusClasses } from "./styles";
  import type { AgentPane, ViewMode } from "./types";

  let {
    pane,
    isActive,
    onSelect,
    onToggleView,
    onSplit,
    onClose,
  }: {
    pane: AgentPane;
    isActive: boolean;
    onSelect: (id: string) => void;
    onToggleView: (id: string, viewMode?: ViewMode) => void;
    onSplit: (id: string, direction: "right" | "down") => void;
    onClose: (id: string) => void;
  } = $props();

  function stopAndRun(event: MouseEvent, callback: () => void) {
    event.stopPropagation();
    callback();
  }
</script>

<article
  class={cn(
    "flex min-h-72 flex-col overflow-hidden rounded-2xl border bg-card/80 shadow-2xl shadow-background/30",
    isActive ? "border-primary ring-1 ring-ring" : "border-border",
  )}
>
  <div class="flex items-start gap-3 border-b border-border bg-card p-3">
    <button
      type="button"
      class="min-w-0 flex-1 text-left"
      onclick={() => onSelect(pane.id)}
    >
      <div class="flex items-center gap-2">
        <h3 class="truncate font-medium text-foreground">{pane.title}</h3>
        <span
          class={cn(
            "rounded-full px-2 py-0.5 text-xs ring-1",
            statusClasses(pane.status),
          )}>{pane.status}</span
        >
      </div>
      <div class="mt-1 truncate text-xs text-muted-foreground">
        {pane.harness} · {pane.cwd}
      </div>
    </button>

    <div class="flex shrink-0 flex-wrap justify-end gap-1">
      <button
        type="button"
        class={cn(
          "rounded-lg border px-2 py-1 text-xs",
          pane.viewMode === "terminal"
            ? "border-primary/40 bg-primary/10 text-primary"
            : "border-border text-muted-foreground hover:bg-accent",
        )}
        onclick={(event) =>
          stopAndRun(event, () => onToggleView(pane.id, "terminal"))}
      >
        Term
      </button>
      <button
        type="button"
        class={cn(
          "rounded-lg border px-2 py-1 text-xs",
          pane.viewMode === "chat"
            ? "border-primary/40 bg-primary/10 text-primary"
            : "border-border text-muted-foreground hover:bg-accent",
        )}
        onclick={(event) =>
          stopAndRun(event, () => onToggleView(pane.id, "chat"))}
      >
        Chat
      </button>
      <button
        type="button"
        class="rounded-lg border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
        onclick={(event) => stopAndRun(event, () => onSplit(pane.id, "right"))}
      >
        ↣
      </button>
      <button
        type="button"
        class="rounded-lg border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
        onclick={(event) => stopAndRun(event, () => onSplit(pane.id, "down"))}
      >
        ↧
      </button>
      <button
        type="button"
        class="rounded-lg border border-destructive/30 px-2 py-1 text-xs text-destructive hover:bg-destructive/10"
        onclick={(event) => stopAndRun(event, () => onClose(pane.id))}
      >
        ×
      </button>
    </div>
  </div>

  <button
    type="button"
    class="min-h-0 flex-1 overflow-auto p-4 text-left"
    onclick={() => onSelect(pane.id)}
  >
    {#if pane.viewMode === "terminal"}
      <div class="font-mono text-sm leading-7 text-foreground/80">
        {#each pane.terminal as line, index (`${pane.id}-terminal-${index}`)}
          <div><span class="select-none text-primary">›</span> {line}</div>
        {/each}
      </div>
    {:else}
      <div class="flex flex-col gap-3 text-sm">
        {#each pane.chat as message, index (`${pane.id}-chat-${index}`)}
          <div
            class={cn(
              "rounded-xl border px-3 py-2",
              message.speaker === "user"
                ? "ml-8 border-primary/30 bg-primary/10"
                : message.speaker === "agent"
                  ? "mr-8 border-border bg-background"
                  : "border-border bg-muted/70 text-muted-foreground",
            )}
          >
            <div
              class="mb-1 text-xs uppercase tracking-wider text-muted-foreground"
            >
              {message.speaker}
            </div>
            <div class="text-foreground/85">{message.text}</div>
          </div>
        {/each}
      </div>
    {/if}
  </button>

  <div
    class="flex items-center justify-between gap-2 border-t border-border p-3 text-xs text-muted-foreground"
  >
    <span>{pane.sessionId} · started {pane.startedAt}</span>
    <span class="rounded-full bg-muted px-2 py-0.5">{pane.viewMode}</span>
  </div>
</article>
