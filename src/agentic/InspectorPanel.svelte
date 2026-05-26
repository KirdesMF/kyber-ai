<script lang="ts">
  import { cn } from "$lib/cn";
  import { taskClasses } from "./styles";
  import type { AgentPane, Goal } from "./types";

  let { activePane, goal }: {
    activePane: AgentPane | undefined;
    goal: Goal;
  } = $props();
</script>

<aside class="hidden w-80 shrink-0 overflow-y-auto border-l border-border bg-background p-4 xl:block">
  <div class="mb-4">
    <div class="text-xs font-medium uppercase tracking-widest text-muted-foreground">Inspector</div>
    <h2 class="mt-2 text-lg font-semibold text-foreground">{activePane?.title ?? "No pane selected"}</h2>
  </div>

  {#if activePane}
    <div class="flex flex-col gap-4">
      <section class="rounded-2xl border border-border bg-card p-4">
        <div class="mb-3 text-sm font-medium text-foreground">Session</div>
        <dl class="flex flex-col gap-3 text-sm">
          <div><dt class="text-xs text-muted-foreground">Harness</dt><dd class="mt-1 text-card-foreground">{activePane.harness}</dd></div>
          <div><dt class="text-xs text-muted-foreground">Command</dt><dd class="mt-1 font-mono text-xs text-foreground/80">{activePane.command}</dd></div>
          <div><dt class="text-xs text-muted-foreground">CWD</dt><dd class="mt-1 truncate font-mono text-xs text-foreground/80">{activePane.cwd}</dd></div>
          <div><dt class="text-xs text-muted-foreground">Session ID</dt><dd class="mt-1 font-mono text-xs text-primary">{activePane.sessionId}</dd></div>
          <div><dt class="text-xs text-muted-foreground">Resume</dt><dd class="mt-1 font-mono text-xs text-success">{activePane.resume}</dd></div>
        </dl>
      </section>

      <section class="rounded-2xl border border-border bg-card p-4">
        <div class="mb-3 text-sm font-medium text-foreground">Related goal</div>
        <p class="text-sm leading-6 text-muted-foreground">{goal.summary}</p>
        <div class="mt-4 flex flex-col gap-2">
          {#each goal.tasks as task (task.id)}
            <div class={cn("rounded-xl border px-3 py-2 text-sm", taskClasses(task.status))}>
              <div class="flex items-center justify-between gap-2">
                <span>{task.title}</span>
                <span class="text-xs uppercase tracking-wider opacity-70">{task.status}</span>
              </div>
            </div>
          {/each}
        </div>
      </section>

      <section class="rounded-2xl border border-border bg-card p-4">
        <div class="mb-3 text-sm font-medium text-foreground">Recovery metadata</div>
        <div class="flex flex-col gap-2 text-xs text-muted-foreground">
          <div>Transcript: ~/.kyber/logs/{activePane.sessionId}.jsonl</div>
          <div>PTY log: ~/.kyber/logs/{activePane.sessionId}.ansi</div>
          <div>Capability: resume when harness supports it; otherwise replay logs and restart.</div>
        </div>
      </section>
    </div>
  {/if}
</aside>
