// The actions on one project, shared by its card, its row and its page, with their shortcuts.
import type { Project } from "../api";
import type { Item } from "./Menu.svelte";
import * as s from "./station.svelte";

export function projectMenu(project: Project, logs: () => void): Item[] {
  const running = s.isUp(project);

  return [
    running
      ? { label: "Stop", key: "⌘.", run: () => s.stop(project.name) }
      : { label: "Start", key: "⌘R", run: () => s.start(project.name) },
    { label: "See the logs", key: "⌘L", run: logs },
    "-",
    { label: "Open in editor", key: "⌘E", run: () => s.editor(project) },
    { label: revealLabel, key: "⇧⌘R", run: () => s.reveal(project) },
    { label: "Copy the address", key: "⇧⌘C", run: () => s.copyAddress(project) },
    "-",
    { label: "Remove from Station…", key: "⌘⌫", danger: true, run: () => s.remove(project.name) },
  ];
}

// What the system calls its file manager.
const revealLabel = navigator.userAgent.includes("Mac")
  ? "Show in Finder"
  : navigator.userAgent.includes("Windows")
    ? "Show in Explorer"
    : "Show in Files";

// The status that a project shows: starting while the app prepares it, then until its server answers.
export function statusOf(project: Project): Project["status"] {
  return s.station.starting.includes(project.name) ? "starting" : project.status;
}
