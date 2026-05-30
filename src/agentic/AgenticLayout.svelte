<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import InspectorPanel from "./InspectorPanel.svelte";
  import PaneWorkspace from "./PaneWorkspace.svelte";
  import Sidebar from "./Sidebar.svelte";
  import { projects as seedProjects } from "./mock-data";
  import type { FolderNode, Project, Worktree } from "./types";

  let projects = $state<Project[]>(seedProjects);
  let activeProjectId = $state(seedProjects[0]?.id ?? "");
  let activeWorktreeId = $state(seedProjects[0]?.worktrees[0]?.id ?? "");
  let isAddingProject = $state(false);
  let projectError = $state("");

  let activeProject = $derived(projects.find((project) => project.id === activeProjectId));
  let activeWorktree = $derived(
    activeProject?.worktrees.find((worktree) => worktree.id === activeWorktreeId) ?? activeProject?.worktrees[0]
  );

  function slug(value: string) {
    return value.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "item";
  }

  function basename(path: string) {
    return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
  }

  function selectProject(id: string) {
    const nextProject = projects.find((project) => project.id === id);

    if (!nextProject) return;

    activeProjectId = id;
    activeWorktreeId = nextProject.worktrees[0]?.id ?? "";
  }

  function selectWorktree(id: string) {
    const parentProject = projects.find((project) => project.worktrees.some((worktree) => worktree.id === id));

    if (parentProject) {
      activeProjectId = parentProject.id;
    }

    activeWorktreeId = id;
  }

  function updateFolderChildren(nodes: FolderNode[], folderId: string, children: FolderNode[]): FolderNode[] {
    return nodes.map((node) => {
      if (node.id === folderId) {
        return { ...node, children };
      }

      if (node.children) {
        return { ...node, children: updateFolderChildren(node.children, folderId, children) };
      }

      return node;
    });
  }

  async function loadFolderChildren(worktreeId: string, folderPath: string) {
    const children = await invoke<FolderNode[]>("read_folder_tree", { path: folderPath });

    projects = projects.map((project) => ({
      ...project,
      worktrees: project.worktrees.map((worktree) =>
        worktree.id === worktreeId
          ? { ...worktree, tree: updateFolderChildren(worktree.tree, folderPath, children) }
          : worktree
      )
    }));
  }

  async function addProjectFromFolder() {
    projectError = "";
    isAddingProject = true;

    try {
      const selected = await open({ directory: true, multiple: false });

      if (!selected || Array.isArray(selected)) return;

      const tree = await invoke<FolderNode[]>("read_folder_tree", { path: selected });
      const name = basename(selected);
      const id = `${slug(name)}-${Date.now()}`;
      const mainWorktree: Worktree = {
        id: `${id}-main`,
        name: "main",
        path: selected,
        branch: "main",
        status: "clean",
        tree
      };
      const project: Project = {
        id,
        name,
        rootPath: selected,
        worktrees: [mainWorktree]
      };

      projects = [...projects, project];
      activeProjectId = project.id;
      activeWorktreeId = mainWorktree.id;
    } catch (error) {
      projectError = error instanceof Error ? error.message : String(error);
    } finally {
      isAddingProject = false;
    }
  }

</script>

<main class="flex h-svh overflow-hidden bg-background text-foreground">
  <Sidebar
    {projects}
    {activeProjectId}
    {activeWorktreeId}
    {isAddingProject}
    {projectError}
    onSelectProject={selectProject}
    onSelectWorktree={selectWorktree}
    onAddProject={addProjectFromFolder}
  />

  <section class="flex min-w-0 flex-1 flex-col">
    <div class="flex min-h-0 flex-1">
      <PaneWorkspace {activeProject} {activeWorktree} />

      <InspectorPanel {activeProject} {activeWorktree} onLoadFolder={loadFolderChildren} />
    </div>
  </section>
</main>
