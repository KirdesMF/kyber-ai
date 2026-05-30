# Kyber Phase 2 Terminal Behavior Plan

## Context

Phase 1 completed the Kyber layout prototype: sidebar, pane workspace, top bar, pane controls, and right review context. Phase 2 should not expand product scope into broader project, script, review, persistence, or agent-harness behavior.

Phase 2 is only about making terminal panes feel correct as an interaction model. The goal is to define and implement terminal-specific behavior in the existing mock UI before adding real process execution.

## Goal

Improve terminal-pane behavior using local frontend state only.

A terminal pane should feel like a controllable terminal surface even though it still uses mock output. This phase should answer how terminal panes are selected, focused, typed into, scrolled, cleared, split, closed, and visually distinguished from chat panes.

## Scope

Terminal behavior only:

- Terminal focus and active-pane behavior.
- Keyboard input area for terminal-mode panes.
- Mock command submission that appends typed lines to the terminal log.
- Basic command history navigation for submitted mock commands.
- Auto-scroll behavior when new terminal lines are appended.
- Clear terminal action.
- Terminal/chat mode toggle remains, but Phase 2 work is focused on the terminal side.
- Split and close behavior should continue to work with terminal panes.
- Empty-pane state should remain safe.
- Terminal log should be capped to avoid unbounded frontend state growth.

## Non-goals

- No PTY implementation.
- No Tauri backend changes.
- No `portable-pty` dependency.
- No real process spawning.
- No `codex`, `pi`, or `claude-code` execution.
- No persistence.
- No CLI/API.
- No script/command launcher work beyond mock terminal input.
- No xterm.js or full terminal emulator dependency.
- No Git/review panel changes.
- No sidebar IA changes unless needed to keep terminal state coherent.

## Approach

Keep all behavior in Svelte local state and extend the existing Phase 1 components.

Recommended behavior:

- A terminal pane has an input row at the bottom when `viewMode === "terminal"`.
- Typing and pressing Enter appends a prompt line like `$ <input>` and a deterministic mock response.
- Up/Down arrows cycle through that pane’s command history.
- `Ctrl+L` or a clear button clears the visible terminal log for that pane.
- Appending terminal output scrolls the terminal viewport to the bottom unless the user has intentionally scrolled up.
- Clicking anywhere in a pane selects it; clicking the terminal input also focuses it.
- Split panes inherit terminal mode, terminal contents, and cwd, but get their own input/history state.
- Closing the active pane keeps the existing safe fallback behavior.
- Terminal logs are capped, for example to the latest 300 lines.

## Files to modify

- `src/agentic/types.ts`
  - Add terminal behavior fields to `AgentPane`, such as optional `commandHistory`, `historyIndex`, or separate terminal state types if preferred.
- `src/agentic/mock-data.ts`
  - Seed terminal panes with any additional mock terminal metadata required by the UI.
- `src/agentic/AgenticLayout.svelte`
  - Own terminal command submission, clear, history, and capped log updates.
  - Ensure split panes receive independent terminal behavior state.
- `src/agentic/PaneWorkspace.svelte`
  - Pass terminal behavior callbacks to pane cards.
- `src/agentic/AgentPaneCard.svelte`
  - Render terminal input row.
  - Handle Enter, Up/Down history, Ctrl+L clear, and auto-scroll.
  - Keep chat rendering unchanged except for preserving the existing toggle.

Likely no changes needed:

- `src-tauri/**`
- `src/routes/+page.svelte`
- `src/app.css`
- `vite.config.js`

## Reuse

Reuse existing Phase 1 code:

- `src/agentic/AgenticLayout.svelte` for top-level pane state and split/close handlers.
- `src/agentic/AgentPaneCard.svelte` for terminal/chat rendering and pane controls.
- `src/agentic/PaneWorkspace.svelte` for active pane controls.
- `src/agentic/mock-data.ts` for seed terminal logs.
- `src/agentic/types.ts` for `AgentPane` and `ViewMode`.
- `src/lib/cn.ts` and `src/agentic/styles.ts` for styling helpers.

## Steps

- [ ] Add terminal behavior state shape to the pane model.
- [ ] Add a terminal input row to terminal-mode panes.
- [ ] Submit typed commands on Enter and append prompt/output lines to the pane terminal log.
- [ ] Add per-pane command history and Up/Down keyboard navigation.
- [ ] Add clear terminal behavior via button and `Ctrl+L`.
- [ ] Add auto-scroll-to-bottom for new terminal output.
- [ ] Cap terminal logs to a fixed maximum line count.
- [ ] Ensure split panes get independent input/history state.
- [ ] Ensure close-pane fallback and empty state still work.
- [ ] Preserve existing chat/terminal toggle behavior.
- [ ] Run checks and build.

## Verification

Run:

```bash
bun run check
bun run build
```

Manual checks:

- Terminal panes show an input row.
- Pressing Enter appends the command and mock response to that pane only.
- Up/Down cycles through command history for that pane.
- `Ctrl+L` clears the current terminal.
- Clear button clears the current terminal.
- New terminal output scrolls to the bottom.
- Split panes preserve terminal content but maintain independent input/history after splitting.
- Closing panes still chooses a safe next active pane.
- Chat panes still render chat content and can toggle back to terminal.
- No backend/Tauri behavior is added in this phase.
