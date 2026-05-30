<script lang="ts">
  import InspectorPanel from "./InspectorPanel.svelte";
  import PaneWorkspace from "./PaneWorkspace.svelte";
  import Sidebar from "./Sidebar.svelte";
  import { basePanes, changedFiles, diffHunks, projects, scripts, workspace } from "./mock-data";
  import type { AgentPane, ViewMode } from "./types";

  let panes = $state<AgentPane[]>(basePanes);
  let activePaneId = $state(basePanes[0]?.id ?? "");
  let activeProjectId = $state(projects[0]?.id ?? "");
  let activeWorktreeId = $state(projects[0]?.worktrees[0]?.id ?? "");
  let splitCount = 1;

  let activePane = $derived(panes.find((pane) => pane.id === activePaneId) ?? panes[0]);
  let activeProject = $derived(projects.find((project) => project.id === activeProjectId) ?? projects[0]);
  let activeWorktree = $derived(
    activeProject?.worktrees.find((worktree) => worktree.id === activeWorktreeId) ?? activeProject?.worktrees[0]
  );

  function selectPane(id: string) {
    activePaneId = id;
  }

  function selectProject(id: string) {
    const nextProject = projects.find((project) => project.id === id);

    if (!nextProject) return;

    activeProjectId = id;
    activeWorktreeId = nextProject.worktrees[0]?.id ?? "";
  }

  function selectWorktree(id: string) {
    activeWorktreeId = id;
  }

  function togglePaneView(id: string, viewMode?: ViewMode) {
    panes = panes.map((pane) => {
      if (pane.id !== id) return pane;

      return {
        ...pane,
        viewMode: viewMode ?? (pane.viewMode === "terminal" ? "chat" : "terminal")
      };
    });
  }

  function splitPane(id: string, direction: "right" | "down") {
    const source = panes.find((pane) => pane.id === id) ?? activePane;

    if (!source) return;

    const suffix = splitCount++;
    const clone: AgentPane = {
      ...source,
      id: `${source.id}-${direction}-${suffix}`,
      title: `${source.title} ${direction === "right" ? "right" : "down"} split`,
      status: "idle",
      sessionId: `${source.sessionId}-${suffix}`,
      startedAt: "mock split",
      terminal: [...source.terminal, `# mock ${direction} split from ${source.title}`],
      chat: [...source.chat, { speaker: "system", text: `Mock ${direction} split cloned from ${source.title}.` }]
    };

    panes = [...panes, clone];
    activePaneId = clone.id;
  }

  function closePane(id: string) {
    const index = panes.findIndex((pane) => pane.id === id);
    const nextPanes = panes.filter((pane) => pane.id !== id);

    panes = nextPanes;

    if (activePaneId !== id) return;

    activePaneId = nextPanes[index]?.id ?? nextPanes[index - 1]?.id ?? nextPanes[0]?.id ?? "";
  }
</script>

<main class="flex h-svh overflow-hidden bg-background text-foreground">
  <Sidebar
    {projects}
    {activeProjectId}
    {activeWorktreeId}
    {panes}
    {activePaneId}
    {scripts}
    onSelectProject={selectProject}
    onSelectWorktree={selectWorktree}
    onSelectPane={selectPane}
  />

  <section class="flex min-w-0 flex-1 flex-col">
    <header class="flex h-16 shrink-0 items-center gap-4 border-b border-border bg-card/70 px-4">
      <div class="min-w-0 flex-1">
        <div class="truncate text-sm font-semibold text-foreground">
          {activeProject?.name ?? "No project"} / {activeWorktree?.name ?? "No worktree"}
        </div>
        <div class="truncate font-mono text-xs text-muted-foreground">
          {activeWorktree?.branch ?? "detached"} · {activeWorktree?.path ?? workspace.rootPath}
        </div>
      </div>

      <button
        type="button"
        class="hidden min-w-72 rounded-xl border border-border bg-background px-3 py-2 text-left text-sm text-muted-foreground md:block"
      >
        ⌘K Run command, switch pane, or search mock sessions
      </button>

      <div class="rounded-full border border-border bg-background px-3 py-1 text-xs text-muted-foreground">
        {workspace.health} · {panes.length} panes
      </div>
    </header>

    <div class="flex min-h-0 flex-1">
      <PaneWorkspace
        {panes}
        {activePaneId}
        onSelectPane={selectPane}
        onToggleView={togglePaneView}
        onSplitPane={splitPane}
        onClosePane={closePane}
      />

      <InspectorPanel
        {activePane}
        {activeProject}
        {activeWorktree}
        {changedFiles}
        {diffHunks}
      />
    </div>
  </section>
</main>
