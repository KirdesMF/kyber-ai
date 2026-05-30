# Kyber Phase 5 Git-Aware Folder State Plan

## Context

Phase 4 made local folder projects persistent. Kyber can now add real folders, restore them after restart, lazily browse folder trees, remove projects, and refresh the selected folder tree.

The next step is to make folder projects Git-aware. Kyber should detect whether a folder is a Git repository and show basic repository state: current branch, dirty/clean status, and changed files.

## Approach

Use the local `git` CLI from Rust for this phase. This is simpler than adding a Git library and matches what developers already have installed. Keep the implementation read-only.

Add a Tauri command:

```rust
read_git_status(path: String) -> Result<GitStatus, String>
```

Frontend shape:

```ts
type GitStatus = {
  isRepo: boolean;
  branch: string;
  isDirty: boolean;
  changedFiles: GitChangedFile[];
};

type GitChangedFile = {
  path: string;
  status: string;
};
```

Suggested Git commands:

```bash
git -C <path> rev-parse --is-inside-work-tree
git -C <path> branch --show-current
git -C <path> status --porcelain
```

Behavior:

- When a project is added, read its Git status.
- When projects are restored, re-read Git status for each root worktree.
- When selecting a project/worktree, ensure the right panel reflects that worktree’s Git state.
- When refreshing the selected folder tree, also refresh Git status.
- If a folder is not a Git repo, show a quiet “not a Git repository” state.
- If `git` is missing or errors, show a user-visible but non-fatal message.

Keep the feature read-only. Do not create branches, worktrees, commits, or clones in this phase.

## Files to modify

- `src-tauri/src/lib.rs`
  - Add `GitStatus` and `GitChangedFile` response types.
  - Add `read_git_status` Tauri command.
  - Register the command in `generate_handler!`.
- `src/agentic/types.ts`
  - Add `GitStatus` and `GitChangedFile` types.
  - Add optional `gitStatus` to `Worktree`.
  - Update persisted state as needed; recommended: do not persist Git status, re-read it on restore.
- `src/agentic/AgenticLayout.svelte`
  - Read Git status when adding a folder project.
  - Re-read Git status when restoring persisted projects.
  - Add a refresh helper for selected worktree Git status.
  - Refresh Git status together with folder tree refresh.
- `src/agentic/Sidebar.svelte`
  - Show current branch and clean/dirty state in the folder/worktree tab.
  - Keep this compact.
- `src/agentic/InspectorPanel.svelte`
  - Show selected worktree Git status below or near the folder tree.
  - Show changed files list when dirty.
  - Show non-repo state when `isRepo` is false.

Likely no changes needed:

- `package.json`
- `src-tauri/Cargo.toml`
- `src-tauri/capabilities/default.json`
- `src/agentic/PaneWorkspace.svelte`

## Reuse

- Existing project/worktree state in `AgenticLayout.svelte`.
- Existing refresh action in `InspectorPanel.svelte`.
- Existing persisted metadata flow from Phase 4.
- Existing `Worktree.status` clean/dirty UI space in the left pane can be reused or replaced with `gitStatus`.

## Steps

- [x] Add Git status types to Rust.
- [x] Implement `read_git_status` using the local `git` CLI.
- [x] Parse `git status --porcelain` into changed file entries.
- [x] Register `read_git_status` in the Tauri invoke handler.
- [x] Add Git status types to frontend shared types.
- [x] Add optional `gitStatus` to worktrees.
- [x] Load Git status when adding a folder project.
- [x] Re-read Git status when restoring persisted projects.
- [x] Refresh selected worktree Git status from the existing refresh action.
- [x] Show branch and clean/dirty state in the left pane.
- [x] Show Git status and changed files in the right pane.
- [x] Handle non-Git folders gracefully.
- [x] Handle missing `git` or Git command errors without crashing.
- [x] Run checks and build.
- [x] Manually test with a clean Git repo, dirty Git repo, and non-Git folder.

## Verification

Run:

```bash
bun run check
bun run build
cd src-tauri && cargo check
```

Manual checks:

- Add a clean Git repo folder: branch is shown and status is clean.
- Add a dirty Git repo folder: status is dirty and changed files appear.
- Add a non-Git folder: UI shows it is not a Git repository without error.
- Refresh updates branch/status/changed files.
- Restart restores projects and re-reads Git status.
- No clone, branch creation, commit, terminal, PTY, or agent behavior is added.
