// The commands of the Rust core, one function each. Errors arrive as ready-to-show text.
import { invoke } from "@tauri-apps/api/core";

export interface Project {
  name: string;
  path: string;
  port: number;
  php: string;
  url: string;
  running: boolean;
}

export const phpVersions = () => invoke<string[]>("php_versions");
export const projects = () => invoke<Project[]>("projects");
export const addProject = (path: string) => invoke("add_project", { path });
export const createProject = (folder: string, name: string, php: string) =>
  invoke("create_project", { folder, name, php });
export const setPhp = (name: string, php: string) => invoke("set_php", { name, php });
export const removeProject = (name: string) => invoke("remove_project", { name });
export const startProject = (name: string) => invoke("start_project", { name });
export const stopProject = (name: string) => invoke("stop_project", { name });
export const logs = (name: string) => invoke<string[]>("logs", { name });
