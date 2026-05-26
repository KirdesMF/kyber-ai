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
