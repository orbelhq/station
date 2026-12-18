// The commands of the Rust core, one function each. Errors arrive as ready-to-show text.
import { invoke } from "@tauri-apps/api/core";

export interface Project {
  name: string;
  path: string;
  port: number;
  url: string;
  running: boolean;
}

export const projects = () => invoke<Project[]>("projects");
export const addProject = (path: string) => invoke("add_project", { path });
export const createProject = (folder: string, name: string) => invoke("create_project", { folder, name });
export const removeProject = (name: string) => invoke("remove_project", { name });
export const startProject = (name: string) => invoke("start_project", { name });
export const stopProject = (name: string) => invoke("stop_project", { name });
export const logs = (name: string) => invoke<string[]>("logs", { name });
