<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import { Store } from "@tauri-apps/plugin-store";
  import { onMount } from "svelte";
  import InspectorPanel from "./InspectorPanel.svelte";
  import PaneWorkspace from "./PaneWorkspace.svelte";
  import Sidebar from "./Sidebar.svelte";
  import { projects as seedProjects } from "./mock-data";
  import type { FolderNode, GitStatus, PersistedProject, PersistedWorkspaceState, Project, TerminalPaneState, Worktree } from "./types";

  const STORE_PATH = "workspace.json";
  const STORE_KEY = "workspace";

  let projects = $state<Project[]>(seedProjects);
  let activeProjectId = $state(seedProjects[0]?.id ?? "");
  let activeWorktreeId = $state(seedProjects[0]?.worktrees[0]?.id ?? "");
  let isAddingProject = $state(false);
  let isRefreshingTree = $state(false);
  let projectError = $state("");
  let store = $state<Store>();
  let terminalPanes = $state<TerminalPaneState[]>([]);
  let activeTerminalPaneIdsByScope = $state<Record<string, string>>({});

  let activeProject = $derived(projects.find((project) => project.id === activeProjectId));
  let activeWorktree = $derived(
    activeProject?.worktrees.find((worktree) => worktree.id === activeWorktreeId) ?? activeProject?.worktrees[0]
  );

  onMount(() => {
    void restoreWorkspace();
  });

  function slug(value: string) {
    return value.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "item";
  }

  function basename(path: string) {
    return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
  }

  function toPersistedProject(project: Project): PersistedProject {
    return {
      id: project.id,
      name: project.name,
      rootPath: project.rootPath,
      worktrees: project.worktrees.map(({ tree: _tree, gitStatus: _gitStatus, ...worktree }) => worktree)
    };
  }

  async function readTree(path: string) {
    return await invoke<FolderNode[]>("read_folder_tree", { path });
  }

  async function readGitStatus(path: string) {
    return await invoke<GitStatus>("read_git_status", { path });
  }

  async function restoreWorkspace() {
    try {
      store = await Store.load(STORE_PATH);
      const persisted = await store.get<PersistedWorkspaceState>(STORE_KEY);

      if (!persisted?.projects.length) return;

      const restoredProjects = await Promise.all(
        persisted.projects.map(async (project) => ({
          ...project,
          worktrees: await Promise.all(
            project.worktrees.map(async (worktree) => {
              const gitStatus = await readGitStatus(worktree.path).catch(() => undefined);

              return {
                ...worktree,
                branch: gitStatus?.branch || worktree.branch,
                status: gitStatus?.isDirty ? "dirty" as const : "clean" as const,
                gitStatus,
                tree: await readTree(worktree.path).catch(() => [])
              };
            })
          )
        }))
      );

      projects = restoredProjects;
      activeProjectId = restoredProjects.some((project) => project.id === persisted.activeProjectId)
        ? persisted.activeProjectId
        : restoredProjects[0]?.id ?? "";
      activeWorktreeId = restoredProjects
        .flatMap((project) => project.worktrees)
        .some((worktree) => worktree.id === persisted.activeWorktreeId)
        ? persisted.activeWorktreeId
        : restoredProjects[0]?.worktrees[0]?.id ?? "";
    } catch (error) {
      projectError = error instanceof Error ? error.message : String(error);
    }
  }

  async function persistWorkspace(nextProjects = projects, nextProjectId = activeProjectId, nextWorktreeId = activeWorktreeId) {
    const activeStore = store ?? await Store.load(STORE_PATH);
    store = activeStore;
    await activeStore.set(STORE_KEY, {
      projects: nextProjects.map(toPersistedProject),
      activeProjectId: nextProjectId,
      activeWorktreeId: nextWorktreeId
    } satisfies PersistedWorkspaceState);
    await activeStore.save();
  }

  function selectProject(id: string) {
    const nextProject = projects.find((project) => project.id === id);

    if (!nextProject) return;

    activeProjectId = id;
    activeWorktreeId = nextProject.worktrees[0]?.id ?? "";
    void persistWorkspace(projects, activeProjectId, activeWorktreeId);
  }

  function selectWorktree(id: string) {
    const parentProject = projects.find((project) => project.worktrees.some((worktree) => worktree.id === id));

    if (parentProject) {
      activeProjectId = parentProject.id;
    }

    activeWorktreeId = id;
    void persistWorkspace(projects, activeProjectId, activeWorktreeId);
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
    const children = await readTree(folderPath);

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

      const [tree, gitStatus] = await Promise.all([
        readTree(selected),
        readGitStatus(selected).catch(() => undefined)
      ]);
      const name = basename(selected);
      const id = `${slug(name)}-${Date.now()}`;
      const mainWorktree: Worktree = {
        id: `${id}-main`,
        name: "main",
        path: selected,
        branch: gitStatus?.branch || "main",
        status: gitStatus?.isDirty ? "dirty" : "clean",
        gitStatus,
        tree
      };
      const project: Project = {
        id,
        name,
        rootPath: selected,
        worktrees: [mainWorktree]
      };
      const nextProjects = [...projects, project];

      projects = nextProjects;
      activeProjectId = project.id;
      activeWorktreeId = mainWorktree.id;
      await persistWorkspace(nextProjects, project.id, mainWorktree.id);
    } catch (error) {
      projectError = error instanceof Error ? error.message : String(error);
    } finally {
      isAddingProject = false;
    }
  }

  async function removeProject(id: string) {
    const nextProjects = projects.filter((project) => project.id !== id);
    const nextProject = activeProjectId === id ? nextProjects[0] : projects.find((project) => project.id === activeProjectId);
    const nextProjectId = nextProject?.id ?? "";
    const nextWorktreeId = nextProject?.worktrees[0]?.id ?? "";

    projects = nextProjects;
    activeProjectId = nextProjectId;
    activeWorktreeId = nextWorktreeId;
    await persistWorkspace(nextProjects, nextProjectId, nextWorktreeId);
  }

  async function refreshActiveWorktree() {
    if (!activeWorktree) return;

    isRefreshingTree = true;
    projectError = "";

    try {
      const [tree, gitStatus] = await Promise.all([
        readTree(activeWorktree.path),
        readGitStatus(activeWorktree.path).catch(() => undefined)
      ]);

      projects = projects.map((project) => ({
        ...project,
        worktrees: project.worktrees.map((worktree) =>
          worktree.id === activeWorktree.id
            ? {
              ...worktree,
              branch: gitStatus?.branch || worktree.branch,
              status: gitStatus?.isDirty ? "dirty" : "clean",
              gitStatus,
              tree
            }
            : worktree
        )
      }));
    } catch (error) {
      projectError = error instanceof Error ? error.message : String(error);
    } finally {
      isRefreshingTree = false;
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
    onRemoveProject={removeProject}
    terminalPanes={terminalPanes}
    activeTerminalPaneIdsByScope={activeTerminalPaneIdsByScope}
    onSelectTerminal={(pane) => {
      selectProject(pane.projectId);
      selectWorktree(pane.worktreeId);
      activeTerminalPaneIdsByScope = { ...activeTerminalPaneIdsByScope, [`${pane.projectId}:${pane.worktreeId}`]: pane.id };
    }}
  />

  <section class="flex min-w-0 flex-1 flex-col">
    <div class="flex min-h-0 flex-1">
      <PaneWorkspace
        {activeProject}
        {activeWorktree}
        panes={terminalPanes}
        activePaneIdsByScope={activeTerminalPaneIdsByScope}
        onPanesChange={(panes) => (terminalPanes = panes)}
        onActivePaneIdsByScopeChange={(ids) => (activeTerminalPaneIdsByScope = ids)}
      />

      <InspectorPanel
        {activeProject}
        {activeWorktree}
        {isRefreshingTree}
        onLoadFolder={loadFolderChildren}
        onRefreshTree={refreshActiveWorktree}
      />
    </div>
  </section>
</main>
