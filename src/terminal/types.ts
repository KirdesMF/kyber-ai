export type TerminalStatus = {
  sessionId: string;
  cwd: string;
  alive: boolean;
  attached: number;
  bufferBytes: number;
};

export type TerminalCreateOptions = {
  cwd: string;
  cols?: number;
  rows?: number;
};

export type TerminalOutputEvent = {
  sessionId: string;
  chunk: string;
};

export type TerminalExitEvent = {
  sessionId: string;
};
