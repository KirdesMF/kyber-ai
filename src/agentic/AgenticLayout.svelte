<script lang="ts">
  import InspectorPanel from "./InspectorPanel.svelte";
  import PaneWorkspace from "./PaneWorkspace.svelte";
  import Sidebar from "./Sidebar.svelte";
  import { basePanes, projects, scripts } from "./mock-data";
  import type { AgentPane } from "./types";

  let panes = $state<AgentPane[]>(basePanes);
  let activePaneId = $state(basePanes[0]?.id ?? "");
  let activeProjectId = $state(projects[0]?.id ?? "");
  let activeWorktreeId = $state(projects[0]?.worktrees[0]?.id ?? "");

  let activePane = $derived(panes.find((pane) => pane.id === activePaneId) ?? panes[0]);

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
    <div class="flex min-h-0 flex-1">
      <PaneWorkspace
        {panes}
        {activePaneId}
        onSelectPane={selectPane}
        onClosePane={closePane}
      />

      <InspectorPanel />
    </div>
  </section>
</main>
