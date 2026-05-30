<script lang="ts">
  import { taskClasses } from "./styles";
  import { goal } from "./mock-data";
  import type { AgentPane, ChangedFile, DiffHunk, Project, Worktree } from "./types";

  let {
    activePane,
    activeProject,
    activeWorktree,
    changedFiles,
    diffHunks
  }: {
    activePane?: AgentPane;
    activeProject?: Project;
    activeWorktree?: Worktree;
    changedFiles: ChangedFile[];
    diffHunks: DiffHunk[];
  } = $props();

  function changeLabel(file: ChangedFile) {
    return `${file.additions}+ / ${file.deletions}-`;
  }
</script>

<aside class="hidden w-96 shrink-0 overflow-y-auto border-l border-border bg-background p-4 xl:block">
  <div class="mb-4">
    <div class="text-xs font-medium uppercase tracking-widest text-muted-foreground">Review context</div>
    <h2 class="mt-2 text-lg font-semibold text-foreground">Git diff</h2>
    <p class="mt-1 truncate text-xs text-muted-foreground">
      {activeProject?.name ?? "No project"} · {activeWorktree?.branch ?? "No branch"}
    </p>
  </div>

  <section class="mb-4 rounded-2xl border border-border bg-card p-3">
    <div class="mb-3 flex items-center justify-between gap-2">
      <h3 class="text-sm font-semibold text-foreground">Changed files</h3>
      <span class="rounded-full bg-muted px-2 py-0.5 text-xs text-muted-foreground">{changedFiles.length}</span>
    </div>

    <div class="flex flex-col gap-2">
      {#each changedFiles as file (file.path)}
        <button type="button" class="rounded-xl border border-border bg-background p-3 text-left hover:bg-accent">
          <div class="flex items-center gap-2">
            <span class="rounded-full bg-info/15 px-2 py-0.5 text-xs text-info">{file.status}</span>
            <span class="ml-auto font-mono text-xs text-muted-foreground">{changeLabel(file)}</span>
          </div>
          <div class="mt-2 truncate font-mono text-xs text-foreground">{file.path}</div>
        </button>
      {/each}
    </div>
  </section>

  <section class="mb-4 rounded-2xl border border-border bg-card p-3">
    <h3 class="mb-3 text-sm font-semibold text-foreground">Mock diff hunks</h3>
    <div class="flex flex-col gap-3">
      {#each diffHunks as hunk (`${hunk.file}-${hunk.header}`)}
        <div class="overflow-hidden rounded-xl border border-border bg-background">
          <div class="border-b border-border px-3 py-2 font-mono text-xs text-muted-foreground">{hunk.file}</div>
          <div class="px-3 py-2 font-mono text-xs text-info">{hunk.header}</div>
          <div class="px-3 pb-3 font-mono text-xs leading-6">
            {#each hunk.lines as line, index (`${hunk.file}-${index}`)}
              <div class={line.startsWith("+") ? "text-success" : line.startsWith("-") ? "text-destructive" : "text-muted-foreground"}>{line}</div>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  </section>

  <section class="mb-4 rounded-2xl border border-border bg-card p-3">
    <h3 class="mb-3 text-sm font-semibold text-foreground">Selected session</h3>
    {#if activePane}
      <div class="grid gap-2 text-xs">
        <div class="flex justify-between gap-3"><span class="text-muted-foreground">Pane</span><span class="truncate text-foreground">{activePane.title}</span></div>
        <div class="flex justify-between gap-3"><span class="text-muted-foreground">Harness</span><span class="text-foreground">{activePane.harness}</span></div>
        <div class="flex justify-between gap-3"><span class="text-muted-foreground">Session</span><span class="font-mono text-foreground">{activePane.sessionId}</span></div>
        <div class="flex justify-between gap-3"><span class="text-muted-foreground">Mode</span><span class="text-foreground">{activePane.viewMode}</span></div>
        <div class="rounded-xl bg-background p-2 font-mono text-muted-foreground">{activePane.resume}</div>
      </div>
    {:else}
      <div class="text-xs text-muted-foreground">No selected pane.</div>
    {/if}
  </section>

  <section class="rounded-2xl border border-border bg-card p-3">
    <h3 class="text-sm font-semibold text-foreground">Goal</h3>
    <p class="mt-1 text-xs text-muted-foreground">{goal.summary}</p>
    <div class="mt-3 flex flex-col gap-2">
      {#each goal.tasks as task (task.id)}
        <div class={`rounded-xl border px-3 py-2 text-xs ${taskClasses(task.status)}`}>{task.title}</div>
      {/each}
    </div>
  </section>
</aside>
