<script lang="ts">
  import { PanelsTopLeft, Plus } from "@lucide/svelte";
  import TerminalPane from "../terminal/TerminalPane.svelte";
  import { createTerminal, killTerminal } from "../terminal/terminalClient";
  import type { Project, TerminalPaneState, Worktree } from "./types";

  let {
    activeProject,
    activeWorktree,
    panes,
    activePaneIdsByScope,
    onPanesChange,
    onActivePaneIdsByScopeChange
  }: {
    activeProject?: Project;
    activeWorktree?: Worktree;
    panes: TerminalPaneState[];
    activePaneIdsByScope: Record<string, string>;
    onPanesChange: (panes: TerminalPaneState[]) => void;
    onActivePaneIdsByScopeChange: (activePaneIdsByScope: Record<string, string>) => void;
  } = $props();
  let error = $state("");
  let isLaunching = $state(false);

  let activeScope = $derived(activeProject && activeWorktree ? `${activeProject.id}:${activeWorktree.id}` : "");
  let activePanes = $derived(
    panes.filter((pane) => pane.projectId === activeProject?.id && pane.worktreeId === activeWorktree?.id)
  );
  let activePaneId = $derived(activeScope ? activePaneIdsByScope[activeScope] ?? activePanes[0]?.id ?? "" : "");

  async function launchTerminal() {
    if (!activeProject || !activeWorktree || isLaunching) return;

    error = "";
    isLaunching = true;

    try {
      const status = await createTerminal({ cwd: activeWorktree.path, cols: 100, rows: 30 });
      const pane = {
        id: status.sessionId,
        projectId: activeProject.id,
        worktreeId: activeWorktree.id,
        sessionId: status.sessionId,
        title: `${activeWorktree.name} terminal`,
        cwd: activeWorktree.path
      };

      onPanesChange([...panes, pane]);
      onActivePaneIdsByScopeChange({ ...activePaneIdsByScope, [`${activeProject.id}:${activeWorktree.id}`]: pane.id });
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      isLaunching = false;
    }
  }

  async function closePane(pane: TerminalPaneState) {
    const scope = `${pane.projectId}:${pane.worktreeId}`;
    const nextPanes = panes.filter((item) => item.id !== pane.id);
    const nextScopedPane = nextPanes.find((item) => item.projectId === pane.projectId && item.worktreeId === pane.worktreeId);

    onPanesChange(nextPanes);
    onActivePaneIdsByScopeChange({ ...activePaneIdsByScope, [scope]: nextScopedPane?.id ?? "" });
    await killTerminal(pane.sessionId).catch(() => undefined);
  }
</script>

<div class="flex min-w-0 flex-1 flex-col bg-background p-3">
  <div class="mb-3 flex items-center justify-between gap-3">
    <div class="min-w-0">
      <h2 class="font-semibold text-foreground">Workspace</h2>
      <p class="truncate text-xs text-muted-foreground">
        {activeProject?.name ?? "No project"}{activeWorktree ? ` / ${activeWorktree.name}` : ""}
      </p>
    </div>
    <button
      type="button"
      class="inline-flex items-center gap-2 rounded-xl border border-border bg-card px-3 py-2 text-sm text-foreground hover:bg-accent disabled:opacity-50"
      disabled={!activeWorktree || isLaunching}
      onclick={launchTerminal}
    >
      <Plus class="h-4 w-4" />
      {isLaunching ? "Launching…" : "New terminal"}
    </button>
  </div>

  {#if error}
    <div class="mb-3 rounded-xl border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive">{error}</div>
  {/if}

  {#if activePanes.length === 0}
    <div class="grid flex-1 place-items-center rounded-2xl border border-dashed border-border bg-card/40 p-8 text-center">
      <div class="max-w-md">
        <div class="mx-auto grid h-14 w-14 place-items-center rounded-2xl border border-border bg-background text-primary">
          <PanelsTopLeft class="h-6 w-6" />
        </div>
        <h2 class="mt-5 text-xl font-semibold text-foreground">No running panes yet</h2>
        <p class="mt-2 text-sm text-muted-foreground">
          {activeWorktree ? "Launch a terminal in the selected worktree." : "Select a project worktree before launching terminals."}
        </p>
        {#if activeWorktree}
          <div class="mt-4 rounded-xl border border-border bg-background p-3 text-left font-mono text-xs text-muted-foreground">
            <div>root: {activeProject?.rootPath}</div>
            <div>worktree: {activeWorktree.path}</div>
            <div>branch: {activeWorktree.branch}</div>
          </div>
        {/if}
      </div>
    </div>
  {:else}
    {@const activePane = activePanes.find((pane) => pane.id === activePaneId) ?? activePanes[0]}
    <section class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden rounded-2xl border border-border bg-card shadow-2xl shadow-background/30">
      <header class="flex items-center gap-2 border-b border-border p-2 text-sm">
        <div class="flex min-w-0 flex-1 gap-1 overflow-auto">
          {#each activePanes as pane (pane.id)}
            <button
              type="button"
              class={pane.id === activePane.id
                ? "min-w-32 max-w-52 truncate rounded-lg bg-primary/10 px-3 py-2 text-left text-primary"
                : "min-w-32 max-w-52 truncate rounded-lg px-3 py-2 text-left text-muted-foreground hover:bg-accent hover:text-foreground"}
              onclick={() => onActivePaneIdsByScopeChange({ ...activePaneIdsByScope, [activeScope]: pane.id })}
            >
              {pane.title}
            </button>
          {/each}
        </div>
        <button
          type="button"
          class="rounded-lg border border-destructive/30 px-2 py-1 text-xs text-destructive hover:bg-destructive/10"
          onclick={() => closePane(activePane)}
        >
          ×
        </button>
      </header>
      <div class="border-b border-border px-3 py-2 text-xs text-muted-foreground">
        <div class="truncate">{activePane.cwd}</div>
      </div>
      <div class="relative min-h-0 flex-1">
        {#each activePanes as pane (pane.id)}
          <div class={pane.id === activePane.id ? "absolute inset-0" : "absolute inset-0 hidden"}>
            <TerminalPane sessionId={pane.sessionId} active={pane.id === activePane.id} />
          </div>
        {/each}
      </div>
    </section>
  {/if}
</div>
