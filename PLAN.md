# Kyber Phase 2 Terminal Behavior Plan

## Context

Phase 1 completed the Kyber layout prototype with mocked projects, worktrees, panes, scripts, and review context. The next move should not be terminal behavior yet. Before terminal interaction details, Kyber needs the real project/worktree navigation shape: adding a project, creating a branch/worktree, showing the folder tree, and leaving the center workspace empty until real panes are justified.

Phase 2 therefore refocuses on project/worktree setup and navigation. The existing terminal/chat mock panes should be removed from the primary flow for now.

## Goal

Make the shell feel like a real local project/worktree manager instead of a mock agent dashboard.

Target behavior:

- Left sidebar can add a local project.
- A selected project can create a new branch or worktree.
- Right sidebar shows the selected project/worktree folder tree.
- Middle pane shows an empty state, not mock agent panes.

## Scope

Project and worktree behavior only:

- Replace hard-coded project mock flow with frontend state that can add projects during the session.
- Add a simple “Add project” UI in the left sidebar.
- Store added projects in local Svelte state for this phase.
- Add UI to create either:
  - a new branch under the selected project, or
  - a new worktree-like entry with branch/path metadata.
- Show projects and worktrees in the left sidebar.
- Show a folder tree in the right sidebar for the selected project/worktree.
- Show a center empty state explaining that no agent panes are running yet.
- Keep the current app visual shell and Tailwind styling.

## Non-goals

- No terminal behavior work.
- No PTY implementation.
- No Tauri backend changes unless folder picking is already trivial and optional.
- No real `git worktree` command execution.
- No real branch creation through Git yet.
- No real agent panes.
- No process spawning.
- No persistence across restart.
- No database or config file.
- No CLI/API.
- No Git diff/review work in this phase.

## Approach

Keep the implementation frontend-only and state-driven. The UI should model the intended behavior without performing filesystem or Git mutations yet.

Recommended layout for Phase 2:

```txt
┌──────────────────────────────────────────────────────────────┐
│ Top bar: selected project/worktree and setup state            │
├─────────────────────┬──────────────────────┬─────────────────┤
│ Left sidebar        │ Center               │ Right sidebar   │
│                     │                      │                 │
│ Add project         │ Empty state          │ Folder tree     │
│ Projects            │ No running panes     │ Selected root   │
│ Worktrees/branches  │ Next actions         │ Files/folders   │
│ Create branch/tree  │                      │                 │
└─────────────────────┴──────────────────────┴─────────────────┘
```

Data should remain local and explicit:

- `Project` has `id`, `name`, `rootPath`, `worktrees`, and `files` or `tree`.
- `Worktree` has `id`, `name`, `path`, `branch`, and `status`.
- Folder tree data can be mocked from the project path for now, but should be attached to the selected project/worktree rather than hard-coded inside the right sidebar.

Interaction details:

- “Add project” can be a compact inline form with project name and path.
- Creating a branch/worktree can be an inline form under the selected project.
- After adding a project, select it automatically.
- After creating a worktree/branch, select it automatically.
- If no project exists, the left sidebar and center pane should guide the user to add one.
- If a project exists but no worktree is selected, guide the user to select or create one.

## Files to modify

- `src/agentic/types.ts`
  - Adjust project/worktree/folder tree types as needed.
  - Remove or de-emphasize pane-specific types only if they obstruct the new flow; otherwise leave them for later.
- `src/agentic/mock-data.ts`
  - Replace broad mock dashboard data with project/worktree/folder-tree seed data.
- `src/agentic/AgenticLayout.svelte`
  - Own project/worktree local state.
  - Add handlers for add project, create branch, and create worktree.
  - Render center empty state instead of pane workspace.
- `src/agentic/Sidebar.svelte`
  - Rework around add project, project selection, worktree selection, and branch/worktree creation controls.
- `src/agentic/InspectorPanel.svelte`
  - Reframe as folder tree for selected project/worktree.
- `src/agentic/PaneWorkspace.svelte`
  - Replace active pane grid usage with an empty workspace state, or leave component as a reusable empty-state component.
- `src/agentic/AgentPaneCard.svelte`
  - Likely unused in this phase; avoid modifying unless needed for cleanup.

Likely no changes needed:

- `src-tauri/**`
- `src/routes/+page.svelte`
- `src/app.css`
- `vite.config.js`

## Reuse

Reuse existing Phase 1 structure:

- `src/agentic/AgenticLayout.svelte` for top-level shell state.
- `src/agentic/Sidebar.svelte` for left navigation.
- `src/agentic/InspectorPanel.svelte` for the right-side panel, now folder tree instead of Git diff.
- `src/agentic/PaneWorkspace.svelte` for the center region, now empty state.
- `src/lib/cn.ts` for conditional styling.
- Existing Tailwind theme tokens from `src/app.css`.

## Steps

- [x] Replace Phase 1 mock pane-first flow with project/worktree-first local state.
- [x] Add local form state for creating a project with name and path.
- [x] Add an “Add project” control to the left sidebar.
- [x] Automatically select a newly added project.
- [x] Add local form state for creating a branch/worktree under the selected project.
- [x] Add branch/worktree creation controls to the left sidebar.
- [x] Automatically select the newly created branch/worktree.
- [x] Render projects and worktrees from state, not static-only mock sections.
- [x] Replace center pane grid with an empty state for no running panes.
- [x] Move folder/file tree responsibility to the right sidebar.
- [x] Ensure the right sidebar reflects the selected project/worktree.
- [x] Add empty states for no project and no selected worktree.
- [x] Keep styling in Tailwind classes and existing theme tokens.
- [x] Run checks and build.

## Verification

Run:

```bash
bun run check
bun run build
```

Manual checks:

- App opens with project/worktree navigation as the primary flow.
- Left sidebar has an add-project control.
- Adding a project updates the sidebar and selects the new project.
- Creating a branch/worktree updates the selected project and selects the new entry.
- Middle pane shows an empty state instead of mock terminal/chat panes.
- Right sidebar shows a folder tree for the selected project/worktree.
- No terminal behavior, PTY behavior, backend commands, or persistence are introduced.
