// The commands of the Rust core, one function each. Errors arrive as ready-to-show text.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Status = "starting" | "running" | "stopped" | "failed";

export interface Project {
  name: string;
  path: string;
  port: number;
  language: string;
  version: string;
  engine: Engine;
  last_started?: number;
  url: string;
  status: Status;
  started_at: number | null;
  failure: string | null;
  has_compose: boolean;
}

// "native" runs the runtime of the app or the tools of the computer, "capsule" the project's compose.yaml in Docker.
export type Engine = "native" | "capsule";

// A language Orbel projects are written in, as the Rust core lists them.
export interface Language {
  name: string;
  label: string;
  // The versions of the app, none when the tools of the computer run the projects.
  versions: string[];
  default_version: string;
  // The commands of these tools: the one that runs the projects, then those that create them.
  tools: string[];
}

export interface LogLine {
  at: number;
  level: "info" | "warn" | "error";
  message: string;
}

export interface Runtime {
  version: string;
  installed: boolean;
  exact_version: string | null;
  projects: number;
}

export interface Tool {
  name: string;
  command: string;
  oldest: string | null;
  purpose: string;
  url: string;
  version: string | null;
  path: string | null;
  too_old: boolean;
}

export interface Settings {
  version: string;
  projects_folder: string;
  menu_bar: boolean;
}

// A newer version that a restart applies, with its release notes in Markdown.
export interface Update {
  version: string;
  notes: string;
}

// The steps of a project's creation, in order.
export type CreateStep = "runtime" | "files" | "start";

export const languages = () => invoke<Language[]>("languages");
export const projects = () => invoke<Project[]>("projects");
export const addProject = (path: string) => invoke("add_project", { path });
export const createProject = (project: { folder: string; name: string; language: string; version: string }) =>
  invoke("create_project", { project });
export const setVersion = (name: string, version: string) => invoke("set_version", { name, version });
export const setEngine = (name: string, engine: Engine) => invoke("set_engine", { name, engine });
export const removeProject = (name: string) => invoke("remove_project", { name });
export const startProject = (name: string) => invoke("start_project", { name });
export const stopProject = (name: string) => invoke("stop_project", { name });
export const logs = (name: string) => invoke<LogLine[]>("logs", { name });
export const saveLogs = (path: string, text: string) => invoke("save_logs", { path, text });
export const openInEditor = (name: string) => invoke("open_in_editor", { name });
export const openTerminal = (name: string) => invoke("open_terminal", { name });
export const domainsEnabled = () => invoke<boolean>("domains_enabled");
export const enableDomains = () => invoke("enable_domains");
export const settings = () => invoke<Settings>("settings");
export const setSettings = (settings: Settings) => invoke("set_settings", { settings });
export const runtimes = () => invoke<Runtime[]>("runtimes");
export const tools = () => invoke<Tool[]>("tools");
export const installRuntime = (version: string) => invoke("install_runtime", { version });
export const cancelInstall = (version: string) => invoke("cancel_install", { version });
export const removeRuntime = (version: string) => invoke("remove_runtime", { version });
export const openSettings = () => invoke("open_settings");
export const update = () => invoke<Update | null>("update");
export const checkUpdates = () => invoke<Update | null>("check_updates");
export const restart = () => invoke("restart");

// Fires once a newer version is downloaded; it takes effect after a restart.
export const onUpdateReady = (show: (update: Update) => void) =>
  listen<Update>("update-ready", (event) => show(event.payload));

// Fires as a PHP version downloads, with the bytes received and the total size when known.
export const onRuntimeProgress = (show: (version: string, received: number, total: number | null) => void) =>
  listen<{ version: string; received: number; total: number | null }>("runtime-progress", ({ payload }) =>
    show(payload.version, payload.received, payload.total),
  );

// Fires once the install of a PHP version ends, whether it succeeded, failed or was cancelled.
export const onRuntimeEnded = (show: (version: string) => void) =>
  listen<string>("runtime-ended", (event) => show(event.payload));

// Fires in every window once the settings are saved, from any of them.
export const onSettingsChanged = (show: (settings: Settings) => void) =>
  listen<Settings>("settings-changed", (event) => show(event.payload));

// Fires as each step of a project's creation begins.
export const onCreateProgress = (show: (name: string, step: CreateStep) => void) =>
  listen<{ name: string; step: CreateStep }>("create-progress", ({ payload }) => show(payload.name, payload.step));
