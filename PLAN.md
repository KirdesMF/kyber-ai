# Kyber Phase 4 Persist Projects Plan

## Context

Phase 3 added real local folder projects: the left `FolderPlus` button opens the native folder picker, selected folders become project tabs, and the right panel lazily loads folder contents. The center pane remains empty.

Projects are still session-only. If the app restarts, selected folders and the active selection are lost. Phase 4 should persist local folder projects and restore them on app launch.

## Approach

Use Tauri Store for lightweight local persistence. This is enough for project metadata and active selection; SQLite is too early.

Persist only stable metadata:

- project `id`
- project `name`
- project `rootPath`
- worktree `id`
- worktree `name`
- worktree `path`
- worktree `branch`
- worktree `status`
- active project id
- active worktree id

Do not persist deeply loaded folder trees. On app launch, restore project metadata and reload each root worktree's immediate children with the existing `read_folder_tree` Tauri command. Nested folders remain lazy-loaded on expand.

Add minimal management actions:

- Remove a project from the left pane.
- Refresh the selected folder tree from disk.

Keep scope narrow:

- No Git detection.
- No clone.
- No terminal/PTY behavior.
- No agent panes.
- No database.

## Files to modify

- `package.json`
  - Add `@tauri-apps/plugin-store`.
- `src-tauri/Cargo.toml`
  - Add `tauri-plugin-store`.
- `src-tauri/src/lib.rs`
  - Register the Tauri store plugin.
- `src-tauri/capabilities/default.json`
  - Add `store:default` permission.
- `src/agentic/types.ts`
  - Add persistence shape types if useful, for example `PersistedProject` and `PersistedWorkspaceState`.
- `src/agentic/AgenticLayout.svelte`
  - Load stored projects on mount.
  - Rehydrate root folder trees with `read_folder_tree`.
  - Save projects and active selection after add/remove/select.
  - Add refresh selected worktree behavior.
- `src/agentic/Sidebar.svelte`
  - Add remove project action.
  - Keep add folder behavior as-is.
- `src/agentic/InspectorPanel.svelte`
  - Add refresh action for the selected root tree if needed.

Likely no changes needed:

- `src/agentic/PaneWorkspace.svelte`
- `src/routes/+page.svelte`
- `src/app.css`

## Reuse

- Existing `read_folder_tree` command for root tree reload and refresh.
- Existing lazy child loading in `InspectorPanel.svelte`.
- Existing local project/worktree model.
- Existing left-pane folder tabs and right-pane folder tree.

## Steps

- [x] Add Tauri Store JS and Rust dependencies.
- [x] Register the Tauri Store plugin.
- [x] Add `store:default` to app capabilities.
- [x] Define persisted project/workspace state types.
- [x] Load persisted workspace state on app mount.
- [x] Rehydrate each restored root folder tree with `read_folder_tree`.
- [x] Persist project list after adding a folder project.
- [x] Persist active project/worktree selection after selection changes.
- [x] Add remove project action in the left pane.
- [x] Persist project list after removal and choose a safe next active project.
- [x] Add refresh selected folder tree action.
- [x] Ensure nested folder lazy loading still works after restore.
- [x] Run checks and build.
- [x] Manually verify projects survive app restart.

## Verification

Run:

```bash
bun run check
bun run build
bun run tauri dev
```

Manual checks:

- Add a local folder project.
- Restart the app.
- The project tab appears again.
- The previously selected project/worktree is restored when possible.
- The right panel shows the restored root folder's immediate children.
- Expanding nested folders still lazy-loads children.
- Removing a project deletes it from the stored project list.
- Refresh reloads the selected root folder tree from disk.
- No Git, clone, terminal, PTY, or agent behavior is added.
