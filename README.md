# Kyber AI

Kyber AI is a desktop workspace for organizing local coding projects and preparing them for agent-driven work. The current app focuses on project setup: adding local repositories, inspecting worktrees, viewing folder structure, and checking Git state from a native Tauri shell.

## Features

- Add local project folders through the native desktop folder picker.
- Persist the selected workspace between app launches.
- Browse a selected worktree's folder tree.
- Refresh project files from the UI.
- Display Git repository status, including branch, dirty/clean state, and changed files.
- Remove projects from the workspace without deleting files from disk.

> Status: terminal panes are backed by Rust-owned PTY sessions and rendered only when visible. Live agent panes are planned next.

## Terminal performance notes

- PTY processes, cwd validation, lifecycle, output batching, and bounded reconnect buffers live in Rust.
- The WebView uses xterm.js only as an imperative renderer; terminal output is not stored in Svelte arrays or global stores.
- Hidden terminals detach from live output events while Rust keeps only bounded recent output for snapshots/reconnects.
- Keep scrollback limits conservative and profile before adding xterm addons or user-configurable large buffers.

## Tech Stack

- [Tauri 2](https://tauri.app/) for the native desktop app shell.
- [SvelteKit](https://svelte.dev/docs/kit) and [Svelte 5](https://svelte.dev/) for the UI.
- [TypeScript](https://www.typescriptlang.org/) for frontend code.
- [Vite](https://vite.dev/) for development and bundling.
- [Tailwind CSS](https://tailwindcss.com/) for styling.
- Rust for Tauri commands that read folders and Git status.
- [Bun](https://bun.sh/) for package management and scripts.

## Prerequisites

Install these before running the app:

- Bun
- Rust and Cargo
- Tauri system dependencies for your operating system
- Git

For platform-specific Tauri setup, see the [Tauri prerequisites guide](https://tauri.app/start/prerequisites/).

## Setup

```bash
git clone https://github.com/KirdesMF/kyber-ai.git
cd kyber-ai
bun install
```

## Development

Run the Tauri desktop app in development mode:

```bash
bun run tauri dev
```

Run only the web frontend dev server:

```bash
bun run dev
```

## Checks and Builds

Type-check the Svelte and TypeScript code:

```bash
bun run check
```

Build the frontend:

```bash
bun run build
```

Build the desktop app bundle:

```bash
bun run tauri build
```

Preview the built frontend:

```bash
bun run preview
```

## Project Structure

```text
src/
  agentic/        Workspace UI components, project state, and types
  lib/            Shared frontend utilities
  routes/         SvelteKit routes
src-tauri/
  src/lib.rs      Tauri commands for folder trees and Git status
  tauri.conf.json Tauri app configuration
static/           Static frontend assets
```

## License

MIT
