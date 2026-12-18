// The commands of the Rust core, one function each. Errors arrive as ready-to-show text.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface Project {
  name: string;
  path: string;
  port: number;
  language: string;
  version: string;
  engine: Engine;
  url: string;
  running: boolean;
  has_compose: boolean;
}

// "native" runs the PHP runtime of the app, "capsule" runs the project's compose.yaml in Docker.
export type Engine = "native" | "capsule";

// A language Orbel projects are written in, as the Rust core lists them.
export interface Language {
  name: string;
  label: string;
  versions: string[];
  default_version: string;
}

export const languages = () => invoke<Language[]>("languages");
export const projects = () => invoke<Project[]>("projects");
export const addProject = (path: string) => invoke("add_project", { path });
export const createProject = (folder: string, name: string, version: string) =>
  invoke("create_project", { folder, name, version });
export const setVersion = (name: string, version: string) => invoke("set_version", { name, version });
export const setEngine = (name: string, engine: Engine) => invoke("set_engine", { name, engine });
export const removeProject = (name: string) => invoke("remove_project", { name });
export const startProject = (name: string) => invoke("start_project", { name });
export const stopProject = (name: string) => invoke("stop_project", { name });
export const logs = (name: string) => invoke<string[]>("logs", { name });
export const domainsEnabled = () => invoke<boolean>("domains_enabled");
export const enableDomains = () => invoke("enable_domains");
export const restart = () => invoke("restart");

// Fires once a newer version is installed; it takes effect after a restart.
export const onUpdateReady = (show: (version: string) => void) =>
  listen<string>("update-ready", (event) => show(event.payload));
