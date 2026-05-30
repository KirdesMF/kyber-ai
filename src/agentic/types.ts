export type ViewMode = "terminal" | "chat";
export type PaneStatus = "running" | "idle" | "exited";
export type Harness = "pi" | "codex" | "claude-code" | "custom";
export type ScriptStatus = "idle" | "running" | "failed";
export type ChangeStatus = "modified" | "added" | "deleted";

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
  resume: string;
  startedAt: string;
  viewMode: ViewMode;
  terminal: string[];
  chat: ChatMessage[];
};

export type Task = {
  id: string;
  title: string;
  status: "done" | "active" | "queued";
};

export type Goal = {
  title: string;
  summary: string;
  tasks: Task[];
};

export type Workspace = {
  name: string;
  rootPath: string;
  branch: string;
  health: string;
};

export type Worktree = {
  id: string;
  name: string;
  path: string;
  branch: string;
  status: "clean" | "dirty";
};

export type Project = {
  id: string;
  name: string;
  rootPath: string;
  worktrees: Worktree[];
  files: string[];
};

export type ScriptCommand = {
  id: string;
  worktreeId: string;
  label: string;
  command: string;
  status: ScriptStatus;
};

export type ChangedFile = {
  path: string;
  status: ChangeStatus;
  additions: number;
  deletions: number;
};

export type DiffHunk = {
  file: string;
  header: string;
  lines: string[];
};
