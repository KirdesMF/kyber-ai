import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { TerminalCreateOptions, TerminalExitEvent, TerminalOutputEvent, TerminalStatus } from "./types";

export async function createTerminal(options: TerminalCreateOptions) {
  return invoke<TerminalStatus>("terminal_create", { options });
}

export async function writeTerminal(sessionId: string, data: string) {
  return invoke<void>("terminal_write", { sessionId, data });
}

export async function resizeTerminal(sessionId: string, cols: number, rows: number) {
  return invoke<void>("terminal_resize", { sessionId, cols, rows });
}

export async function killTerminal(sessionId: string) {
  return invoke<void>("terminal_kill", { sessionId });
}

export async function snapshotTerminal(sessionId: string) {
  return invoke<string>("terminal_snapshot", { sessionId });
}

export async function listTerminals() {
  return invoke<TerminalStatus[]>("terminal_list");
}

export async function attachTerminal(sessionId: string) {
  return invoke<void>("terminal_attach", { sessionId });
}

export async function detachTerminal(sessionId: string) {
  return invoke<void>("terminal_detach", { sessionId });
}

export async function onTerminalOutput(callback: (event: TerminalOutputEvent) => void): Promise<UnlistenFn> {
  return listen<TerminalOutputEvent>("terminal://output", (event) => callback(event.payload));
}

export async function onTerminalExit(callback: (event: TerminalExitEvent) => void): Promise<UnlistenFn> {
  return listen<TerminalExitEvent>("terminal://exit", (event) => callback(event.payload));
}
