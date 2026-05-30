# Kyber Phase 2 PTY Runner Plan

## Context

Phase 1 completed the Svelte/Tauri product layout prototype: project/worktree sidebar, agent pane workspace, mock pane controls, top bar, and Git diff/review panel. The app still uses mock data only.

Phase 2 should prove the smallest backend boundary for running local commands in panes. Kyber should remain a conductor for existing tools, not a new agent harness. The goal is a thin Tauri/Rust PTY runner that can spawn a local command, stream output into the existing pane UI, accept keyboard input, and stop the process.

Keep this phase narrow. No persistence, no real agent session restore, no SQLite, no CLI/API, and no complex terminal emulator yet.

## Product goal

Turn one or more mock panes into live local process panes while preserving the Phase 1 layout.

Target behavior:

```txt
Sidebar command/script button ──► Tauri pty_spawn
                              └─► new pane appears in center
PTY stdout/stderr events ───────► pane terminal log updates
Pane input box / send button ───► Tauri pty_write
Close/stop button ──────────────► Tauri pty_kill
Process exit event ─────────────► pane status becomes exited
```

## Scope

Implement a minimal local PTY runner:

- Rust/Tauri session manager stored in app state.
- Spawn command with cwd and args.
- Stream output to the frontend via Tauri events.
- Write text input to a running session.
- Kill/stop a running session.
- Track session id, command, cwd, started time, and status.
- Wire the existing Scripts/commands section to launch a live pane for at least `bun run check` or `bun run dev`.
- Add a small input row to terminal-mode panes for sending text to the process.
- Keep mock panes as fallback/demo data.

## Non-goals

- No persistence across restart.
- No process restore/resume after app restart.
- No SQLite/JSON storage.
- No CLI/API yet.
- No real harness-specific integrations beyond spawning local commands.
- No full xterm.js terminal emulator in this phase.
- No multi-window session sharing.
- No remote command execution.

## Architecture

### Backend

Use Rust in `src-tauri` as the process boundary.

Recommended dependency:

- `portable-pty` for cross-platform PTY support.

Tauri state:

```rust
struct PtyState {
    sessions: Mutex<HashMap<String, PtySession>>,
}
```

Commands:

- `pty_spawn(request: SpawnRequest) -> Result<SpawnResponse, String>`
- `pty_write(session_id: String, input: String) -> Result<(), String>`
- `pty_kill(session_id: String) -> Result<(), String>`
- `pty_list() -> Result<Vec<PtySessionInfo>, String>`

Events emitted to frontend:

- `pty://output` with `{ sessionId, chunk }`
- `pty://exit` with `{ sessionId, code }`

Keep command requests explicit:

```ts
type SpawnRequest = {
  program: string;
  args: string[];
  cwd: string;
  title: string;
  worktreeId: string;
};
```

Avoid shell string parsing for Phase 2. Store scripts as program + args so `bun run check` becomes `{ program: "bun", args: ["run", "check"] }`.

### Frontend

Add a thin runtime state layer in `AgenticLayout.svelte` first. Extract only if it gets noisy.

Needed frontend behavior:

- Register Tauri event listeners for PTY output/exit.
- Launch a live pane from a script command.
- Append output chunks to the pane terminal array.
- Set pane status to `running` on spawn and `exited` on exit.
- Send terminal input with `pty_write`.
- Stop live panes with `pty_kill`, then reuse existing close behavior.

Types to extend:

- `ScriptCommand` gets `program`, `args`, and `cwd`.
- `AgentPane` gets optional `runtimeSessionId` and `isLive`.
- Add shared frontend event payload types for PTY output/exit.

## Files likely to modify

### Rust/Tauri

- `src-tauri/Cargo.toml`
  - Add PTY dependency.
- `src-tauri/src/lib.rs`
  - Remove starter `greet` command if unused.
  - Add PTY state, commands, event emitters, and invoke handler registration.

### Svelte/TypeScript

- `src/agentic/types.ts`
  - Add spawn request/event payload/runtime fields.
- `src/agentic/mock-data.ts`
  - Convert script command mock data from shell strings to explicit program/args while preserving display command.
- `src/agentic/AgenticLayout.svelte`
  - Own live pane state, Tauri invokes, event listeners, launch/stop/write handlers.
- `src/agentic/Sidebar.svelte`
  - Add launch callback to script buttons.
- `src/agentic/PaneWorkspace.svelte`
  - Pass write/stop callbacks to pane cards.
- `src/agentic/AgentPaneCard.svelte`
  - Add terminal input row for live panes and stop button behavior.

Optional only if needed:

- `src/lib/tauri/pty.ts`
  - Small wrappers around `invoke` and `listen` if `AgenticLayout.svelte` gets too large.

## Steps

- [ ] Add PTY command/request/event types to frontend shared types.
- [ ] Convert script mock data to explicit `program`, `args`, `cwd`, plus display command.
- [ ] Add Rust PTY state and `pty_spawn` command.
- [ ] Emit `pty://output` events from spawned PTY reader threads.
- [ ] Add `pty_write`, `pty_kill`, and `pty_list` Tauri commands.
- [ ] Register PTY commands in the Tauri invoke handler.
- [ ] Add frontend Tauri invoke/listen wrappers or local functions.
- [ ] Wire script buttons to spawn live panes.
- [ ] Append PTY output events into the matching pane terminal log.
- [ ] Mark panes exited on `pty://exit`.
- [ ] Add terminal input row for live panes and send input via `pty_write`.
- [ ] Make close/stop kill live sessions before removing panes.
- [ ] Keep mock panes usable when no live process has been launched.
- [ ] Run static checks and build.
- [ ] Manually test launching `bun run check`, seeing output, sending input to a shell-like command if added, and stopping/closing panes.

## Verification

Run:

```bash
bun run check
bun run build
bun run tauri dev
```

Manual checks:

- App still opens to the Phase 1 layout.
- Clicking a script command creates a new live pane.
- Live pane receives command output.
- Process exit changes pane status to `exited`.
- Stop/close does not leave a running child process.
- Mock panes still toggle terminal/chat and split/close.
- No persistence is implied by the UI.

## Risks / decisions

- PTY lifetimes and thread cleanup need care. Keep the session manager simple and kill child processes on explicit stop/close.
- Shell parsing is intentionally avoided in Phase 2. Commands should use explicit program/args.
- A real terminal emulator may be needed later, but Phase 2 should only stream text lines/chunks into the existing terminal-style view.
- Long-running commands like `bun run dev` can produce large logs. Cap stored terminal lines in the frontend if output grows too large.
