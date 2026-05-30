# Kyber Phase 1 Layout Plan

## Context

Kyber is intended to be a lightweight local-first conductor for existing coding agent harnesses such as `codex`, `pi`, and `claude-code`. The app should not become a new agent harness. Instead, it should feel closer to `tmux` for coding agents: persistent panes, terminal/chat views, session metadata, goals/tasks, and later CLI/API control so agents can spawn or control other panes.

For Phase 1, the goal is only to finish the product layout and interaction prototype in Svelte/Tauri. No PTY runner, no persistence, no real harness execution, and no backend changes yet.

Current repo findings:

- App stack is SvelteKit + Tauri 2.
- Tailwind is already configured via `@tailwindcss/vite` in `vite.config.js`.
- Global CSS imports Tailwind from `src/app.css`, including theme tokens for background, card, border, status colors, etc.
- The starter page has already been replaced: `src/routes/+page.svelte` imports and renders `src/agentic/AgenticLayout.svelte`.
- The layout is already componentized under `src/agentic/` with mock data, types, style helpers, sidebar, pane workspace, pane cards, and inspector.
- Already implemented: full-height shell, left sidebar, pane grid, active pane selection, terminal/chat rendering per pane from mock data, status/task styling helpers, and inspector metadata.
- Product direction from review: prioritize finding the best layout before adding pane mechanics. Start with the common desktop pattern: left sidebar for projects/worktrees, running agents with statuses, and reusable scripts/commands such as `bun dev`; center for agent chat/terminal panes; right panel for Git diff/review context.
- Tabs per project/worktree may be added later, but should not drive the first layout pass.
- Files listing is still a UX question; recommended Phase 1 default is to keep a compact project/worktree/file context in the left sidebar and reserve the right panel for Git diff, because the right side should become review/change context rather than navigation.
- Still missing/needs revision from the current implementation: project/worktree-oriented sidebar, scripts/commands section, right Git diff panel, top bar/command search, user-controlled terminal/chat toggle, mock split/close actions, and empty/closed pane resilience.

## Approach

Revise the existing prototype around a project/worktree-first layout. Keep the current componentized structure rather than collapsing back to a single route file.

Target UI structure:

```txt
┌──────────────────────────────────────────────────────────────┐
│ Top bar: active project/worktree, quick command/search, state │
├─────────────────┬──────────────────────────────┬─────────────┤
│ Left sidebar    │ Center workspace             │ Right panel │
│                 │                              │             │
│ Projects        │ Agent chat/terminal panes    │ Git diff    │
│ Worktrees       │ Active pane controls         │ Changed     │
│ Running agents  │ Mock logs/messages           │ files/review │
│ Scripts/commands│                              │ context     │
│ Compact files?  │                              │             │
└─────────────────┴──────────────────────────────┴─────────────┘
```

Recommended layout choices for this phase:

- Left sidebar owns navigation and launch context: projects/worktrees, running agents + statuses, and scripts/commands (`bun dev`, `bun check`, etc.).
- Center owns live agent interaction: chat/terminal panes and pane actions.
- Right panel owns change/review context: mock Git diff, changed files, and selected pane/session metadata if there is room.
- File listing starts as a compact optional section in the left sidebar under the active project/worktree. Do not put the main file tree in the right panel yet; keep the right panel focused on Git diff.
- Project tabs are a later enhancement. The first pass should make the sidebar model work; tabs can be added if switching projects from the sidebar feels too slow.

Use Svelte local state for the remaining mock interactions:

- Preserve already-working active pane selection.
- Add mock project/worktree selection state.
- Add a top bar with active project/worktree, command/search placeholder, and session state.
- Add controls to toggle the selected pane between terminal and chat view by updating `panes` state.
- Add mock split right / split down actions by cloning/adding another pane to the visible pane list with a unique id/title/session id.
- Add mock close pane and choose a safe next active pane when the active pane is closed.
- Preserve inspector/session metadata, but make Git diff the primary purpose of the right panel.

Keep styling lightweight and functional with Tailwind utility classes and the existing theme tokens. Prioritize information architecture over polish.

## Files to modify

- `src/agentic/AgenticLayout.svelte`
  - Add project/worktree selection state, top bar, and remaining local state handlers for toggle, split, and close actions.
- `src/agentic/Sidebar.svelte`
  - Rework sidebar sections around projects/worktrees, running agents with statuses, scripts/commands, and optional compact files/context.
- `src/agentic/PaneWorkspace.svelte`
  - Keep the center focused on agent chat/terminal panes; pass action callbacks and/or render workspace-level controls above the pane grid.
- `src/agentic/AgentPaneCard.svelte`
  - Add per-pane controls for select, terminal/chat toggle, split, and close.
- `src/agentic/InspectorPanel.svelte`
  - Reframe the right panel toward mock Git diff and changed-file review context; keep selected pane/session metadata as secondary content if useful.
- `src/agentic/mock-data.ts`
  - Add/extend mock projects, worktrees, scripts/commands, changed files, and diff snippets; reuse existing pane/session/goal data.
- `src/agentic/types.ts`
  - Extend existing shared types with `Project`, `Worktree`, `ScriptCommand`, and Git diff/change types as needed.

Likely no changes needed:

- `src/routes/+page.svelte` already renders `AgenticLayout`.
- `src/app.css`, `vite.config.js`, and `src/routes/+layout.svelte` already provide the app shell/Tailwind setup.

## Reuse

Existing setup and code to reuse:

- Tailwind configuration in `vite.config.js`.
- Global Tailwind import and theme tokens in `src/app.css`.
- SvelteKit route at `src/routes/+page.svelte`, which already renders `AgenticLayout`.
- Existing Tauri/Svelte app shell from `src/routes/+layout.svelte`.
- `src/agentic/AgenticLayout.svelte` for top-level Svelte `$state` / `$derived` pane state.
- `src/agentic/mock-data.ts` for workspace, goal, task, and base pane mock data; extend it rather than inventing hard-coded component-local data.
- `src/agentic/types.ts` for `Workspace`, `AgentPane`, `Goal`, `Task`, `ViewMode`, and statuses; extend it for project/worktree/scripts/diff models.
- `src/agentic/styles.ts` for `statusClasses` and `taskClasses`.
- `src/lib/cn.ts` for conditional Tailwind class composition.

No backend/Tauri command reuse is needed in Phase 1.

## Steps

- [x] Replace the starter content in `src/routes/+page.svelte` with a full-height Kyber shell via `AgenticLayout`.
- [x] Define mock data for one workspace, several agent panes, one goal, and a short task list in `src/agentic/mock-data.ts`.
- [x] Add left sidebar showing workspace details, pane list, and goal summary.
- [x] Add main pane area with mock agent panes.
- [x] Show each pane with title, harness, status, cwd, and either terminal-style or chat-style mock output.
- [x] Add local state for selecting the active pane.
- [x] Add right inspector panel showing selected pane details, session metadata, resume capability, and related goal/tasks.
- [x] Rework the left sidebar into the primary navigation/launch surface: projects, worktrees, running agents with statuses, scripts/commands, and a compact file/context area.
- [x] Add mock project/worktree/script/diff data to `src/agentic/mock-data.ts` and matching types to `src/agentic/types.ts`.
- [x] Reframe the right panel as Git diff/review context with changed files and mock diff hunks; keep pane/session metadata secondary.
- [x] Add top bar with active project/worktree, command/search placeholder, and mock app/session state.
- [x] Add terminal/chat toggle controls that update pane `viewMode` state.
- [x] Add mock split-right and split-down controls that add visible mock panes.
- [x] Add mock close controls with safe active-pane fallback and empty-state handling.
- [x] Keep all styling in Tailwind classes and existing theme tokens; avoid adding custom CSS unless necessary.

## Verification

Run static checks/build after implementation:

```bash
bun run check
bun run build
```

Manual verification:

- App opens to the existing Kyber layout instead of the starter screen.
- Layout fills the viewport.
- Left sidebar shows projects/worktrees, running agents with statuses, scripts/commands, and compact file/context area.
- Center pane area remains focused on agent chat/terminal panes.
- Right panel shows Git diff/review context and changed files.
- Top bar shows the active project/worktree and command/search placeholder.
- Clicking panes updates the active pane and any secondary session metadata.
- Terminal/chat toggle changes the selected pane view and preserves other pane data.
- Mock split creates another visible pane with a unique id/session label.
- Mock close removes or hides a pane, picks a sensible next active pane, and does not break the empty layout.
- No backend or real process execution is required for this phase.

## Explicit non-goals for Phase 1

- No PTY implementation.
- No real `codex`, `pi`, or `claude-code` process spawning.
- No persistence across restart.
- No SQLite/JSON storage.
- No CLI/API.
- No custom agent framework or harness.
