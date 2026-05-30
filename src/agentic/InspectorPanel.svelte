<script lang="ts">
  const tree = [
    { depth: 0, icon: "▾", name: "kyber-ai" },
    { depth: 1, icon: "▾", name: "src" },
    { depth: 2, icon: "▾", name: "agentic" },
    { depth: 3, icon: "", name: "AgenticLayout.svelte" },
    { depth: 3, icon: "", name: "Sidebar.svelte" },
    { depth: 3, icon: "", name: "PaneWorkspace.svelte" },
    { depth: 3, icon: "", name: "InspectorPanel.svelte" },
    { depth: 1, icon: "▾", name: "routes" },
    { depth: 2, icon: "", name: "+page.svelte" },
    { depth: 1, icon: "", name: "package.json" },
    { depth: 1, icon: "", name: "PLAN.md" }
  ];
</script>

<aside class="hidden w-80 shrink-0 overflow-y-auto border-l border-border bg-background p-4 xl:block">
  <div class="mb-4">
    <div class="text-xs font-medium uppercase tracking-widest text-muted-foreground">Files</div>
    <h2 class="mt-2 text-lg font-semibold text-foreground">Project tree</h2>
  </div>

  <div class="rounded-2xl border border-border bg-card p-3">
    <div class="flex flex-col gap-1 font-mono text-sm">
      {#each tree as item (`${item.depth}-${item.name}`)}
        <div class="flex items-center gap-2 rounded-lg px-2 py-1.5 text-muted-foreground hover:bg-accent hover:text-foreground" style:padding-left={`${item.depth * 16 + 8}px`}>
          <span class="w-4 text-xs">{item.icon}</span>
          <span class="truncate">{item.name}</span>
        </div>
      {/each}
    </div>
  </div>
</aside>
