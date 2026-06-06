# Terminal Integration Plan

## Context

Kyber AI is a Tauri 2 + Svelte 5 desktop app. The current app has project/worktree management and placeholder terminal UI (`AgentPaneCard.svelte` renders mocked `terminal: string[]` lines), but no real PTY or live process support yet.

Goal: add many concurrent project terminals while keeping the app small, responsive, and efficient. The recommended architecture is a Rust-owned PTY/session backend with a lightweight imperative xterm.js renderer in the WebView. Rust should own processes, buffers, lifecycle, cwd/env, and batching; Svelte should not store or diff terminal output.

## Approach

Use `portable-pty` in Rust for cross-platform PTY support and `@xterm/xterm` plus `@xterm/addon-fit` in the frontend for terminal rendering. Avoid extra xterm addons initially unless profiling proves they are needed.

Create a `TerminalManager` in Rust that owns terminal sessions in a shared `State`. Each session has a stable ID, cwd, PTY writer, child process, output reader thread/task, bounded ring buffer, and lifecycle status. Frontend components create/attach/detach visible xterm instances and subscribe to batched output events. Hidden terminals may continue running, but Rust buffers only bounded recent output and avoids sending live chunks when there is no visible subscriber.

Critical performance rules:

- Do not put terminal output in Svelte arrays/stores.
- Batch PTY output before emitting to the WebView, targeting about one flush per animation frame for active terminals.
- Bound per-session scrollback/snapshot memory.
- Mount xterm instances only for visible panes.
- Debounce/ignore duplicate resize events.
- Kill sessions explicitly and clean up exited sessions.

## Files to modify

- `src-tauri/Cargo.toml` — add minimal PTY/test dependencies.
- `src-tauri/src/lib.rs` — register terminal commands and managed state.
- `src-tauri/src/terminal.rs` — new Rust terminal manager/session implementation.
- `src-tauri/src/terminal_tests.rs` or inline `#[cfg(test)]` module — Rust unit tests for session/buffer/command behavior.
- `package.json` — add only required xterm packages.
- `src/terminal/TerminalPane.svelte` — new imperative xterm wrapper component.
- `src/terminal/terminalClient.ts` — typed Tauri command/event client.
- `src/terminal/types.ts` — terminal session DTOs.
- `src/agentic/PaneWorkspace.svelte` — replace placeholder empty state with terminal launch/pane area.
- `src/agentic/AgentPaneCard.svelte` — remove mocked line rendering path or embed `TerminalPane` when a pane is terminal-backed.
- `src/agentic/types.ts` — replace `terminal: string[]` model with terminal session metadata.
- Optional: `src/agentic/mock-data.ts` — adjust mocks to avoid fake terminal output arrays.
- Optional: `scripts/terminal-perf.mjs` or `src-tauri/tests/terminal_perf.rs` — repeatable performance smoke check.

## Reuse

- Existing Tauri command pattern in `src-tauri/src/lib.rs` (`read_folder_tree`, `read_git_status`, `invoke_handler`).
- Existing project/worktree cwd data in `src/agentic/types.ts` and `src/agentic/AgenticLayout.svelte`.
- Existing pane shell in `src/agentic/AgentPaneCard.svelte`, but terminal content should move to an imperative xterm component instead of Svelte-rendered line arrays.
- Existing workspace selection in `src/agentic/PaneWorkspace.svelte` to launch terminals in the active worktree path.

## Steps

- [ ] Add a Rust `terminal` module with `TerminalManager`, `TerminalSession`, bounded output buffer, and session status DTOs.
- [ ] Add Tauri commands: `terminal_create`, `terminal_write`, `terminal_resize`, `terminal_kill`, `terminal_snapshot`, and `terminal_list`.
- [ ] Spawn platform-appropriate default shells from Rust: `$SHELL` on Unix/macOS, PowerShell or `cmd.exe` fallback on Windows.
- [ ] Start each PTY in the selected worktree cwd and validate that cwd is an existing directory.
- [ ] Implement PTY output reader with batched Tauri events, e.g. `terminal://output`, carrying `{ sessionId, chunk }`.
- [ ] Keep a bounded ring buffer per session for snapshots/reconnects; make max bytes/scrollback a constant first, not user-configurable UI.
- [ ] Track visible subscribers/attached panes so hidden terminals avoid unnecessary WebView event traffic.
- [ ] Add xterm packages and create `TerminalPane.svelte` that owns `Terminal`, `FitAddon`, event listeners, resize observer, attach/detach, and disposal.
- [ ] Add `terminalClient.ts` with typed wrappers around `invoke` and `listen` so Tauri IPC details stay out of UI components.
- [ ] Integrate terminal launch into `PaneWorkspace.svelte` using the active worktree path.
- [ ] Update pane types to reference terminal session IDs instead of storing terminal lines.
- [ ] Add explicit close/kill behavior and ensure component disposal detaches listeners without necessarily killing the process unless the pane is closed.
- [ ] Add Rust unit tests for bounded buffer truncation, invalid cwd rejection, manager create/list/kill lifecycle, and resize/write errors for missing sessions.
- [ ] Add frontend tests/checks where practical: typecheck terminal client types and ensure component cleanup paths are covered by Svelte check/build.
- [ ] Add a lightweight performance smoke check that launches many short-lived PTY sessions, records startup time and memory trend, and fails only on severe regressions.
- [ ] Document terminal performance constraints in README or a short developer note.

## Verification

- Run `bun run check` for Svelte/TypeScript validation.
- Run `bun run build` to verify frontend bundle creation.
- Run `cargo test` inside `src-tauri` for terminal manager and buffer tests.
- Run `bun run tauri dev` and manually verify:
  - launch terminal in active worktree
  - type commands and see output
  - resize panes and verify shell dimensions update
  - close terminal and confirm process exits
  - switch projects/worktrees and launch terminals with correct cwd
  - keep hidden terminals running without UI lag
- Performance smoke check:
  - launch 20–50 terminals across different cwd values
  - verify UI remains responsive
  - verify output batching does not flood events
  - verify memory stays bounded after large output commands
  - verify closing all terminals releases processes/listeners
