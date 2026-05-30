# Kyber Phase 3 Real Folder Projects Plan

## Context

Phase 2 simplified Kyber into a project/folder-first shell: folder tabs in the left pane, an empty center pane, and a right panel that displays a folder tree. The current “add project” flow is still fake: it uses text inputs and creates a mocked tree.

The next phase should make projects real local folders. Clicking the `+` button in the left pane should open the native folder picker/Finder. After the user selects a folder, Kyber should add it as a project tab and the right panel should show that folder’s real directory tree.

## Approach

Use Tauri for native OS integration and filesystem reads while keeping the Svelte UI state-driven.

Recommended implementation:

- Add Tauri dialog support so the left-pane `+` button opens a native directory picker.
- Add a small Tauri command to read one selected directory level at a time and return its immediate files/folders.
- Keep selected folders in Svelte local state for now; no persistence yet.
- Derive project name from the selected folder basename.
- Treat the selected folder as the default `main` worktree for this phase.
- Replace the bottom add-project text form with direct folder picking.
- Update the right panel using lazy-loaded real directory entries returned by the backend.
- Keep the middle pane empty.

Use a backend command for reading the directory tree instead of exposing broad frontend filesystem permissions. This keeps filesystem access narrow and easy to control.

For this phase, plain Rust filesystem APIs are enough. Use `std::fs::read_dir` for a single directory level; no extra directory-walking crate is required. This is more responsive than recursively walking the project during add because folders start closed and their children are loaded only when expanded.

Tree-reading constraints:

- Read only the requested directory's immediate children.
- Show all folders, including `.git`, `node_modules`, build outputs, and hidden folders.
- Sort folders before files, then alphabetically.
- Lazy-load a folder's children when the user expands that folder.
- Cache loaded children in frontend state after first expansion.
- Return errors as user-visible messages instead of crashing the UI.

## Files to modify

- `package.json`
  - Add Tauri dialog JS package if needed: `@tauri-apps/plugin-dialog`.
- `src-tauri/Cargo.toml`
  - Add `tauri-plugin-dialog` if using the Tauri dialog plugin.
- `src-tauri/src/lib.rs`
  - Register dialog plugin if needed.
  - Add `read_folder_tree(path: String) -> Result<Vec<FolderNode>, String>` for immediate children only.
  - Remove or ignore the starter `greet` command if it is no longer useful.
- `src-tauri/capabilities/default.json`
  - Add required dialog permission if the dialog plugin needs it.
- `src/agentic/types.ts`
  - Ensure `FolderNode` matches the Rust response shape.
  - Add small frontend error/loading state types if useful.
- `src/agentic/AgenticLayout.svelte`
  - Replace mocked add-project handler with native folder selection and root child loading.
  - Add loading/error state for folder import.
  - Create a project/worktree from the selected folder and returned tree.
- `src/agentic/Sidebar.svelte`
  - Make the bottom `+` button call the folder picker directly.
  - Remove the leftover text-entry add-project form.
  - Optionally show loading state while selecting/reading a folder.
- `src/agentic/InspectorPanel.svelte`
  - Continue rendering `activeWorktree.tree`, now populated from the real filesystem.
  - Add folder expand/collapse with lazy child loading.
  - Add an empty/error state if the tree cannot be loaded.
- `src/agentic/mock-data.ts`
  - Keep only seed/demo data if still useful, or start with no projects if the desired app start is empty.

Likely no changes needed:

- `src/routes/+page.svelte`
- `src/app.css`
- `vite.config.js`
- `src/agentic/PaneWorkspace.svelte` except for small copy updates if needed.

## Reuse

Reuse existing Phase 2 structure:

- `Sidebar.svelte` left-pane folder tabs and `+` button.
- `AgenticLayout.svelte` as the owner of project/worktree state.
- `InspectorPanel.svelte` folder tree rendering.
- `FolderNode`, `Project`, and `Worktree` models from `types.ts`.
- Existing Tailwind styling and `cn` helper.

## Steps

- [x] Add and configure the Tauri dialog plugin/dependency if needed.
- [x] Add a Rust `FolderNode` response type matching the frontend tree model.
- [x] Implement `read_folder_tree` as a single-directory-level Rust helper.
- [x] Sort folders before files and alphabetically while preserving all folder names.
- [x] Register the `read_folder_tree` Tauri command.
- [x] Add required Tauri permissions/capabilities.
- [x] Replace the sidebar add-project form with a direct native folder picker action.
- [x] After folder selection, call `read_folder_tree` for the selected root path.
- [x] Create and select a project from the folder basename/path and returned tree.
- [x] Ensure the right panel renders the real selected folder tree.
- [x] Add loading and error UI for folder picking/tree reading.
- [x] Keep the center pane empty.
- [x] Run checks and build.
- [x] Manually test with several local folders, including folders with `.git`, `node_modules`, hidden folders, and build output directories.

## Verification

Run:

```bash
bun run check
bun run build
bun run tauri dev
```

Manual checks:

- Clicking `+` in the left pane opens the native folder picker/Finder.
- Canceling the picker does not add a project or show an error.
- Selecting a folder adds a new folder tab in the left pane.
- The new folder tab is selected automatically.
- The right panel shows the selected folder's immediate children from disk.
- Folders such as `.git`, `node_modules`, hidden folders, and build output directories are shown when present.
- Expanding a folder loads its children lazily.
- Large folders do not freeze the UI because the app avoids recursive upfront tree reads.
- The center pane remains empty.
- No clone, Git branch creation, persistence, or terminal behavior is added in this phase.
