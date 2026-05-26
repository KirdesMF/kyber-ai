import type { AgentPane, Goal, Workspace } from "./types";

export const workspace: Workspace = {
  name: "Kyber / agentic-lab",
  rootPath: "~/code/kyber-ai",
  branch: "phase-1-layout",
  health: "3 mock sessions restored"
};

export const goal: Goal = {
  title: "Design the persistent agent pane manager",
  summary: "Prototype the tmux-like GUI for coding agent sessions before wiring PTYs.",
  tasks: [
    { id: "t1", title: "Shape the shell layout", status: "done" },
    { id: "t2", title: "Model panes and session metadata", status: "active" },
    { id: "t3", title: "Plan PTY runner boundary", status: "queued" },
    { id: "t4", title: "Sketch CLI/API spawn flow", status: "queued" }
  ]
};

export const basePanes: AgentPane[] = [
  {
    id: "pane-implementer",
    title: "Implementer",
    harness: "pi",
    role: "Build UI shell",
    status: "running",
    cwd: "~/code/kyber-ai",
    command: "pi --dangerously-skip-permissions",
    sessionId: "sess_8fd2",
    resume: "pi resume sess_8fd2",
    startedAt: "09:42",
    viewMode: "terminal",
    terminal: [
      "$ pi --workspace ~/code/kyber-ai",
      "✓ loaded repo index: 28 files",
      "→ reading PLAN.md",
      "→ replacing starter Svelte route with Kyber shell",
      "… waiting for operator approval"
    ],
    chat: [
      { speaker: "system", text: "Session restored from previous layout design run." },
      { speaker: "user", text: "Build the Phase 1 Kyber shell with mock panes." },
      { speaker: "agent", text: "I will keep this Svelte-only and avoid backend work." }
    ]
  },
  {
    id: "pane-reviewer",
    title: "Reviewer",
    harness: "claude-code",
    role: "Review UX model",
    status: "idle",
    cwd: "~/code/kyber-ai",
    command: "claude-code --continue",
    sessionId: "sess_41ac",
    resume: "claude-code --resume sess_41ac",
    startedAt: "10:05",
    viewMode: "chat",
    terminal: [
      "$ claude-code --continue",
      "Restored conversation sess_41ac",
      "Review focus: pane semantics, inspector metadata, chat/terminal toggle",
      "No issues found in current interaction model."
    ],
    chat: [
      { speaker: "system", text: "Reviewer pane attached to the active goal." },
      { speaker: "agent", text: "The app should make resume state visible without pretending the process is alive." },
      { speaker: "agent", text: "Terminal log can remain the source of truth while chat view is a projection." }
    ]
  },
  {
    id: "pane-refactor",
    title: "Refactor Scout",
    harness: "codex",
    role: "Find extraction seams",
    status: "running",
    cwd: "~/code/kyber-ai/src/routes",
    command: "codex --model gpt-5-codex",
    sessionId: "sess_b913",
    resume: "codex resume sess_b913",
    startedAt: "10:18",
    viewMode: "terminal",
    terminal: [
      "$ codex --model gpt-5-codex",
      "Scanning route modules…",
      "Candidate components: Sidebar, AgentPaneCard, InspectorPanel",
      "Recommendation: keep single-file until interactions settle."
    ],
    chat: [
      { speaker: "user", text: "Where should we split components later?" },
      { speaker: "agent", text: "Extract after Phase 1: app shell, pane card, and inspector are clear seams." }
    ]
  }
];
