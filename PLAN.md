# Kyber Phase 1 Layout Plan

## Context

Kyber is intended to be a lightweight local-first conductor for existing coding agent harnesses such as `codex`, `pi`, and `claude-code`. The app should not become a new agent harness. Instead, it should feel closer to `tmux` for coding agents: persistent panes, terminal/chat views, session metadata, goals/tasks, and later CLI/API control so agents can spawn or control other panes.

For Phase 1, the goal is only to implement the product layout and interaction prototype in Svelte/Tauri. No PTY runner, no persistence, no real harness execution, and no backend changes yet.

Current repo findings:

- App stack is SvelteKit + Tauri 2.
- Tailwind is already configured via `@tailwindcss/vite` in `vite.config.js`.
- Global CSS imports Tailwind from `src/app.css`.
- The current page at `src/routes/+page.svelte` is still the starter Tauri/Svelte screen.

## Approach

Implement a static-but-interactive layout prototype using mock workspace, pane, session, and task data. The layout should establish the core mental model before backend work begins.

Recommended UI structure:

```txt
┌────────────────────────────────────────────────────┐
│ Top bar: workspace, command/search, app/session state│
├──────────────┬────────────────────────┬────────────┤
│ Left sidebar │ Main agent pane area    │ Inspector  │
│              │                        │            │
│ Workspaces   │ Split panes/tabs        │ Pane info  │
│ Agent panes  │ Terminal/chat toggle    │ Goal/tasks │
│ Goals        │ Mock terminal output    │ Context    │
└──────────────┴────────────────────────┴────────────┘
```

Use Svelte local state for mock interactions:

- Select active pane.
- Toggle selected pane between terminal and chat view.
- Mock split right / split down actions by adding another pane to the visible pane list.
- Mock close pane.
- Display selected pane metadata in the inspector.

Keep styling lightweight and functional with Tailwind utility classes. Prioritize information architecture over polish.

## Files to modify

- `src/routes/+page.svelte`
  - Replace the starter page with the Phase 1 Kyber shell layout and local mock state.

Optional only if the page grows too large during implementation:

- `src/lib/types.ts`
  - Shared TypeScript types for `Workspace`, `AgentPane`, `Goal`, and `Task`.
- `src/lib/components/AppShell.svelte`
- `src/lib/components/Sidebar.svelte`
- `src/lib/components/AgentPane.svelte`
- `src/lib/components/Inspector.svelte`

For Phase 1, a single-file implementation in `+page.svelte` is acceptable to move fast. Components can be extracted after the UX shape stabilizes.

## Reuse

Existing setup to reuse:

- Tailwind configuration in `vite.config.js`.
- Global Tailwind import in `src/app.css`.
- SvelteKit route at `src/routes/+page.svelte`.
- Existing Tauri/Svelte app shell from `src/routes/+layout.svelte`.

No backend/Tauri command reuse is needed in Phase 1.

## Steps

- [ ] Replace the starter content in `src/routes/+page.svelte` with a full-height Kyber shell.
- [ ] Define mock data for one workspace, several agent panes, one goal, and a short task list.
- [ ] Add top bar with workspace name, command/search placeholder, and mock status indicator.
- [ ] Add left sidebar showing workspace navigation, pane list, and goal summary.
- [ ] Add main pane area with mock agent panes.
- [ ] Show each pane with title, harness, status, cwd, and either terminal-style or chat-style mock output.
- [ ] Add local state for selecting the active pane.
- [ ] Add terminal/chat toggle for the active pane.
- [ ] Add mock split and close controls.
- [ ] Add right inspector panel showing selected pane details, session metadata, resume capability, and related goal/tasks.
- [ ] Keep all styling in Tailwind classes; avoid adding custom CSS unless necessary.

## Verification

Run static checks/build after implementation:

```bash
bun run check
bun run build
```

Manual verification:

- App opens to the Kyber layout instead of the starter screen.
- Layout fills the viewport.
- Sidebar, pane area, and inspector are visible.
- Clicking panes updates the active pane and inspector.
- Terminal/chat toggle changes the pane view.
- Mock split creates another visible pane or clearly demonstrates the split interaction.
- Mock close removes or hides a pane without breaking layout.
- No backend or real process execution is required for this phase.

## Explicit non-goals for Phase 1

- No PTY implementation.
- No real `codex`, `pi`, or `claude-code` process spawning.
- No persistence across restart.
- No SQLite/JSON storage.
- No CLI/API.
- No custom agent framework or harness.
