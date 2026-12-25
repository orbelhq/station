// The state of the main window and the actions on it, shared by every view.
import { ask, open as pickFolder } from "@tauri-apps/plugin-dialog";
import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import * as api from "../api";

export type View = "projects" | "project" | "runtimes";
export type Tab = "overview" | "logs" | "settings";
export type Filter = "all" | api.Status;

export const station = $state({
  projects: [] as api.Project[],
  languages: [] as api.Language[],
  settings: null as api.Settings | null,
  runtimes: [] as api.Runtime[],
  tools: [] as api.Tool[],
  domains: true,
  version: "",
  update: null as api.Update | null,
  home: "",
  loaded: false,
  view: "projects" as View,
  selected: "",
  tab: "overview" as Tab,
  query: "",
  filter: "all" as Filter,
  layout: "grid" as "grid" | "list",
  creating: false,
  // The names of the projects that are being prepared: the runtime downloads and the dependencies install first.
  starting: [] as string[],
  // The PHP versions that are downloading, with how far they are.
  downloads: {} as Record<string, { received: number; total: number | null }>,
  error: "",
});

export const current = () => station.projects.find((project) => project.name === station.selected);

export async function refresh() {
  station.projects = await api.projects();
  station.domains = await api.domainsEnabled();
  station.loaded = true;
}

export async function refreshRuntimes() {
  [station.runtimes, station.tools] = await Promise.all([api.runtimes(), api.tools()]);
}

// Runs an action, shows its error at the top of the window, then refreshes what it changed.
export async function attempt(task: () => Promise<unknown>) {
  station.error = "";

  try {
    await task();
  } catch (reason) {
    station.error = String(reason);
  } finally {
    await refresh();
  }
}

// Opens a page; the one of a project opens on its overview unless another tab is asked.
export function show(view: View, project = "", tab: Tab = "overview") {
  station.view = view;
  station.selected = project;
  station.tab = tab;
}

export async function start(name: string) {
  station.starting = [...station.starting, name];
  await attempt(() => api.startProject(name));
  station.starting = station.starting.filter((known) => known !== name);
}

export const stop = (name: string) => attempt(() => api.stopProject(name));

// Whether a server runs, even one that does not answer yet: it can be stopped.
export const isUp = (project: api.Project) => project.status === "running" || project.status === "starting";

export const toggle = (project: api.Project) => (isUp(project) ? stop(project.name) : start(project.name));

export async function remove(name: string) {
  const confirmed = await ask(`The folder stays on your computer. You can open it again later.`, {
    title: `Remove ${name} from Orbel Station?`,
    kind: "warning",
    okLabel: "Remove",
    cancelLabel: "Cancel",
  });

  if (confirmed) {
    await attempt(() => api.removeProject(name));
    show("projects");
  }
}

export async function openFolder() {
  const path = await pickFolder({ directory: true, title: "Open an Orbel project" });

  if (path !== null) {
    await attempt(() => api.addProject(path));
  }
}

export const browse = (project: api.Project) => attempt(() => openUrl(project.url));
export const reveal = (project: api.Project) => attempt(() => revealItemInDir(project.path));
export const copyAddress = (project: api.Project) => attempt(() => navigator.clipboard.writeText(project.url));
export const editor = (project: api.Project) => attempt(() => api.openInEditor(project.name));
export const terminal = (project: api.Project) => attempt(() => api.openTerminal(project.name));
export const restart = () => attempt(api.restart);
export const enableDomains = () => attempt(api.enableDomains);

export const languageOf = (name: string) => station.languages.find((language) => language.name === name);
export const php = () => languageOf("php");

// The language of a project, with its version when it is one of the app.
export const runsOn = (project: api.Project) =>
  `${languageOf(project.language)?.label ?? project.language} ${project.version}`.trim();

// The tools of the computer that a language needs, the one that runs its projects first.
export const toolsOf = (language: api.Language | undefined) =>
  station.tools
    .filter((tool) => language?.tools.includes(tool.command))
    .sort((one, other) => (language?.tools.indexOf(one.command) ?? 0) - (language?.tools.indexOf(other.command) ?? 0));

export const isUsable = (tool: api.Tool) => tool.version !== null && !tool.too_old;
