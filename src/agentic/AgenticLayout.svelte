<script lang="ts">
  import InspectorPanel from "./InspectorPanel.svelte";
  import PaneWorkspace from "./PaneWorkspace.svelte";
  import Sidebar from "./Sidebar.svelte";
  import TopBar from "./TopBar.svelte";
  import { basePanes, goal, workspace } from "./mock-data";
  import type { AgentPane, ViewMode } from "./types";

  let panes = $state<AgentPane[]>(basePanes);
  let activePaneId = $state(basePanes[0].id);

  let activePane = $derived(panes.find((pane) => pane.id === activePaneId) ?? panes[0]);

  function selectPane(id: string) {
    activePaneId = id;
  }

  function toggleView(mode: ViewMode) {
    panes = panes.map((pane) => (pane.id === activePaneId ? { ...pane, viewMode: mode } : pane));
  }

  function splitPane(direction: "right" | "down") {
    const source = activePane;
    if (!source) return;

    const copyId = `pane-${direction}-${Date.now()}`;
    panes = [
      ...panes,
      {
        ...source,
        id: copyId,
        title: `${source.title} ${direction === "right" ? "↔" : "↕"}`,
        role: `Mock split ${direction}`,
        status: "idle",
        sessionId: `mock_${panes.length + 1}`,
        startedAt: "just now",
        terminal: [
          `$ kyber split --${direction} --from ${source.id}`,
          "Created mock pane. Real PTY/session spawning arrives in a later phase.",
          "Pane is selectable and uses the same inspector contract."
        ],
        chat: [
          { speaker: "system", text: `Mock ${direction} split created from ${source.title}.` },
          { speaker: "agent", text: "When the CLI/API exists, this action can be called by another agent." }
        ]
      }
    ];
    activePaneId = copyId;
  }

  function closePane(id: string) {
    const remaining = panes.filter((pane) => pane.id !== id);
    panes = remaining;
    if (activePaneId === id && remaining.length > 0) {
      activePaneId = remaining[0].id;
    }
  }
</script>

<main class="flex h-svh overflow-hidden bg-background text-foreground">
  <Sidebar {workspace} {panes} {activePaneId} {goal} onSelectPane={selectPane} />

  <section class="flex min-w-0 flex-1 flex-col">
    <TopBar {workspace} />

    <div class="flex min-h-0 flex-1">
      <PaneWorkspace
        {panes}
        {activePane}
        {activePaneId}
        onSelectPane={selectPane}
        onToggleView={toggleView}
        onSplitPane={splitPane}
        onClosePane={closePane}
      />

      <InspectorPanel {activePane} {goal} />
    </div>
  </section>
</main>
