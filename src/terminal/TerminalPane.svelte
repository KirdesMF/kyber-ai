<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { Terminal } from "@xterm/xterm";
  import { FitAddon } from "@xterm/addon-fit";
  import "@xterm/xterm/css/xterm.css";
  import { attachTerminal, detachTerminal, onTerminalExit, onTerminalOutput, resizeTerminal, snapshotTerminal, writeTerminal } from "./terminalClient";

  let { sessionId, active = true }: { sessionId: string; active?: boolean } = $props();

  let host: HTMLDivElement;
  let term: Terminal | undefined;
  let fit: FitAddon | undefined;
  let observer: ResizeObserver | undefined;
  let unlistenOutput: (() => void) | undefined;
  let unlistenExit: (() => void) | undefined;
  let lastCols = 0;
  let lastRows = 0;
  let disposed = false;

  function fitAndResize() {
    if (!term || !fit || !active) return;
    fit.fit();
    const { cols, rows } = term;
    if (cols > 0 && rows > 0 && (cols !== lastCols || rows !== lastRows)) {
      lastCols = cols;
      lastRows = rows;
      void resizeTerminal(sessionId, cols, rows);
    }
  }

  $effect(() => {
    if (!active || !term) return;

    requestAnimationFrame(() => {
      fitAndResize();
      term?.refresh(0, term.rows - 1);
      term?.focus();
    });
  });

  onMount(async () => {
    term = new Terminal({
      cursorBlink: true,
      scrollback: 5000,
      convertEol: true,
      fontSize: 13,
      fontFamily: '"Geist Mono", "GeistMono Nerd Font", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace',
      allowProposedApi: false
    });
    fit = new FitAddon();
    term.loadAddon(fit);
    term.open(host);
    term.onData((data) => void writeTerminal(sessionId, data));

    await attachTerminal(sessionId);
    const snapshot = await snapshotTerminal(sessionId).catch(() => "");
    if (snapshot) term.write(snapshot);

    unlistenOutput = await onTerminalOutput((event) => {
      if (!disposed && event.sessionId === sessionId) term?.write(event.chunk);
    });
    unlistenExit = await onTerminalExit((event) => {
      if (!disposed && event.sessionId === sessionId) term?.write("\r\n[process exited]\r\n");
    });

    observer = new ResizeObserver(() => fitAndResize());
    observer.observe(host);
    requestAnimationFrame(() => {
      fitAndResize();
      term?.refresh(0, term.rows - 1);
      if (active) term?.focus();
    });
  });

  onDestroy(() => {
    disposed = true;
    observer?.disconnect();
    unlistenOutput?.();
    unlistenExit?.();
    term?.dispose();
    void detachTerminal(sessionId);
  });
</script>

<div bind:this={host} class="h-full min-h-0 w-full overflow-hidden rounded-b-2xl bg-black p-2" hidden={!active}></div>
