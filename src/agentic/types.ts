export type ViewMode = "terminal" | "chat";
export type PaneStatus = "running" | "idle" | "exited";
export type Harness = "pi" | "codex" | "claude-code" | "custom";

export type ChatMessage = {
  speaker: "user" | "agent" | "system";
  text: string;
};

export type AgentPane = {
  id: string;
  title: string;
  harness: Harness;
  role: string;
  status: PaneStatus;
  worktreeId: string;
  cwd: string;
  command: string;
  sessionId: string;
  terminalSessionId?: string;
  resume: string;
  startedAt: string;
  viewMode: ViewMode;
  chat: ChatMessage[];
};

export type TerminalPaneState = {
  id: string;
  projectId: string;
  worktreeId: string;
  sessionId: string;
  title: string;
  cwd: string;
};

export type Task = {
  id: string;
  title: string;
  status: "done" | "active" | "queued";
};

export type Workspace = {
  name: string;
  rootPath: string;
  branch: string;
  health: string;
};

export type FolderNode = {
  id: string;
  name: string;
  type: "folder" | "file";
  children?: FolderNode[];
};

export type GitChangedFile = {
  path: string;
  status: string;
};

export type GitStatus = {
  isRepo: boolean;
  branch: string;
  isDirty: boolean;
  changedFiles: GitChangedFile[];
};

export type Worktree = {
  id: string;
  name: string;
  path: string;
  branch: string;
  status: "clean" | "dirty";
  tree: FolderNode[];
  gitStatus?: GitStatus;
};

export type Project = {
  id: string;
  name: string;
  rootPath: string;
  worktrees: Worktree[];
};

export type NewProjectInput = {
  name: string;
  rootPath: string;
};

export type NewWorktreeInput = {
  name: string;
  branch: string;
  path: string;
};

export type PersistedWorktree = Omit<Worktree, "tree" | "gitStatus">;

export type PersistedProject = Omit<Project, "worktrees"> & {
  worktrees: PersistedWorktree[];
};

export type PersistedWorkspaceState = {
  projects: PersistedProject[];
  activeProjectId: string;
  activeWorktreeId: string;
};
