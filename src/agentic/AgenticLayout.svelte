<script lang="ts">
  import InspectorPanel from "./InspectorPanel.svelte";
  import PaneWorkspace from "./PaneWorkspace.svelte";
  import Sidebar from "./Sidebar.svelte";
  import { projectTree, projects as seedProjects, workspace } from "./mock-data";
  import type { NewProjectInput, NewWorktreeInput, Project, Worktree } from "./types";

  let projects = $state<Project[]>(seedProjects);
  let activeProjectId = $state(seedProjects[0]?.id ?? "");
  let activeWorktreeId = $state(seedProjects[0]?.worktrees[0]?.id ?? "");

  let activeProject = $derived(projects.find((project) => project.id === activeProjectId));
  let activeWorktree = $derived(
    activeProject?.worktrees.find((worktree) => worktree.id === activeWorktreeId) ?? activeProject?.worktrees[0]
  );

  function slug(value: string) {
    return value.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "item";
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

  function addProject(input: NewProjectInput) {
    const name = input.name.trim();
    const rootPath = input.rootPath.trim();

    if (!name || !rootPath) return;

    const id = `${slug(name)}-${Date.now()}`;
    const mainWorktree: Worktree = {
      id: `${id}-main`,
      name: "main",
      path: rootPath,
      branch: "main",
      status: "clean",
      tree: projectTree(name)
    };
    const project: Project = {
      id,
      name,
      rootPath,
      worktrees: [mainWorktree]
    };

    projects = [...projects, project];
    activeProjectId = project.id;
    activeWorktreeId = mainWorktree.id;
  }

  function createWorktree(projectId: string, input: NewWorktreeInput) {
    const project = projects.find((candidate) => candidate.id === projectId);
    const branch = input.branch.trim();

    if (!project || !branch) return;

    const name = input.name.trim() || branch;
    const path = input.path.trim() || `${project.rootPath}-${slug(branch)}`;
    const worktree: Worktree = {
      id: `${project.id}-${slug(name)}-${Date.now()}`,
      name,
      path,
      branch,
      status: "clean",
      tree: projectTree(project.name)
    };

    projects = projects.map((candidate) =>
      candidate.id === projectId ? { ...candidate, worktrees: [...candidate.worktrees, worktree] } : candidate
    );
    activeProjectId = projectId;
    activeWorktreeId = worktree.id;
  }
</script>

<main class="flex h-svh overflow-hidden bg-background text-foreground">
  <Sidebar
    {projects}
    {activeProjectId}
    {activeWorktreeId}
    onSelectProject={selectProject}
    onSelectWorktree={selectWorktree}
    onAddProject={addProject}
    onCreateWorktree={createWorktree}
  />

  <section class="flex min-w-0 flex-1 flex-col">
    <header class="flex h-16 shrink-0 items-center gap-4 border-b border-border bg-card/70 px-4">
      <div class="min-w-0 flex-1">
        <div class="truncate text-sm font-semibold text-foreground">
          {activeProject?.name ?? "No project"} / {activeWorktree?.name ?? "No worktree"}
        </div>
        <div class="truncate font-mono text-xs text-muted-foreground">
          {activeWorktree?.branch ?? "select or create a worktree"} · {activeWorktree?.path ?? workspace.rootPath}
        </div>
      </div>

      <div class="hidden min-w-72 rounded-xl border border-border bg-background px-3 py-2 text-left text-sm text-muted-foreground md:block">
        Project setup first. Panes come later.
      </div>

      <div class="rounded-full border border-border bg-background px-3 py-1 text-xs text-muted-foreground">
        {workspace.health}
      </div>
    </header>

    <div class="flex min-h-0 flex-1">
      <PaneWorkspace {activeProject} {activeWorktree} />

      <InspectorPanel {activeProject} {activeWorktree} />
    </div>
  </section>
</main>
