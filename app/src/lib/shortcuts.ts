// The keyboard shortcuts of the main window, as macOS writes them: ⌘ is Ctrl on Linux and Windows.
import { openSettings, type Project } from "../api";
import * as s from "./station.svelte";

interface Context {
  project: Project | undefined;
  search: HTMLInputElement | undefined;
  create: () => void;
  logs: () => void;
}

export function shortcut(event: KeyboardEvent, context: Context) {
  const typing = event.target instanceof HTMLInputElement;

  if (event.key === "Escape" && !s.station.creating && s.station.view === "project" && !typing) {
    return s.show("projects");
  }

  if (!(event.metaKey || event.ctrlKey) || event.altKey) return;

  const key = (event.shiftKey ? "⇧" : "") + event.key.toLowerCase();
  const action = global(key, context) ?? (context.project && onProject(key, context.project, context, typing));

  if (action) {
    event.preventDefault();
    action();
  }
}

function global(key: string, context: Context): (() => unknown) | undefined {
  const actions: Record<string, () => unknown> = {
    n: context.create,
    o: s.openFolder,
    k: () => context.search?.focus(),
    ",": openSettings,
    "1": () => s.show("projects"),
    "2": () => s.show("runtimes"),
    r: () => s.station.view === "runtimes" && s.refreshRuntimes(),
  };

  return key === "r" && s.station.view !== "runtimes" ? undefined : actions[key];
}

function onProject(key: string, project: Project, context: Context, typing: boolean): (() => unknown) | undefined {
  const actions: Record<string, () => unknown> = {
    r: () => s.start(project.name),
    ".": () => s.stop(project.name),
    b: () => s.browse(project),
    l: context.logs,
    e: () => s.editor(project),
    "⇧r": () => s.reveal(project),
    "⇧c": () => s.copyAddress(project),
  };

  if (key === "backspace" && !typing) return () => s.remove(project.name);

  return actions[key];
}
