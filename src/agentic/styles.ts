import type { PaneStatus, Task } from "./types";

export function statusClasses(status: PaneStatus) {
  return status === "running"
    ? "bg-success/15 text-success ring-success/20"
    : status === "idle"
      ? "bg-warning/15 text-warning ring-warning/20"
      : "bg-muted text-foreground/80 ring-border";
}

export function taskClasses(status: Task["status"]) {
  return status === "done"
    ? "border-success/20 bg-success/10 text-success"
    : status === "active"
      ? "border-info/30 bg-info/10 text-info"
      : "border-border bg-muted text-muted-foreground";
}
