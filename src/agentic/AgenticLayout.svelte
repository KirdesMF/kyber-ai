<script lang="ts">
  import InspectorPanel from "./InspectorPanel.svelte";
  import PaneWorkspace from "./PaneWorkspace.svelte";
  import Sidebar from "./Sidebar.svelte";
  import { projectTree, projects as seedProjects } from "./mock-data";
  import type { NewProjectInput, Project, Worktree } from "./types";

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

</script>

<main class="flex h-svh overflow-hidden bg-background text-foreground">
  <Sidebar
    {projects}
    {activeProjectId}
    {activeWorktreeId}
    onSelectProject={selectProject}
    onSelectWorktree={selectWorktree}
    onAddProject={addProject}
  />

  <section class="flex min-w-0 flex-1 flex-col">
    <div class="flex min-h-0 flex-1">
      <PaneWorkspace {activeProject} {activeWorktree} />

      <InspectorPanel {activeProject} {activeWorktree} />
    </div>
  </section>
</main>
