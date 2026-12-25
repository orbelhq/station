<script lang="ts">
  import * as api from "../api";
  import { projectMenu, statusOf } from "./actions";
  import { ago, home, lastRun } from "./format";
  import Icon from "./Icon.svelte";
  import Logs from "./Logs.svelte";
  import Menu from "./Menu.svelte";
  import ProjectSettings from "./ProjectSettings.svelte";
  import Status from "./Status.svelte";
  import { browse, editor, isUp, languageOf, show, station, terminal, toggle, toolsOf } from "./station.svelte";
  import Toolbar from "./Toolbar.svelte";

  let { project, lines, now }: { project: api.Project; lines: api.LogLine[]; now: number } = $props();

  const status = $derived(statusOf(project));
  const errors = $derived(lines.filter((line) => line.level === "error").length);
  const up = $derived(isUp(project));
  const language = $derived(languageOf(project.language));
  const tool = $derived(toolsOf(language)[0]);
  const exact = $derived(
    tool?.version ??
      station.runtimes.find((runtime) => runtime.version === project.version)?.exact_version ??
      project.version,
  );
  const started = $derived(
    project.started_at !== null
      ? ago(project.started_at, now)
      : lastRun(project.last_started, now),
  );
</script>

<Toolbar title={project.name} subtitle={project.url} back={() => show("projects")}>
  <Status {status} />
  <span class="separator"></span>
  <Menu label="More actions" items={projectMenu(project, () => (station.tab = "logs"))} />
  <button
    class="btn"
    disabled={status === "starting" && !up}
    title={up ? "Stop (⌘.)" : "Start (⌘R)"}
    onclick={() => toggle(project)}
  >
    <Icon name={up ? "stop" : "play"} />{up ? "Stop" : "Start"}
  </button>
  <button
    class="btn primary"
    disabled={status !== "running"}
    title="Open in browser (⌘B)"
    onclick={() => browse(project)}
  >
    <Icon name="open" />Open in browser
  </button>
</Toolbar>

<div class="tabs" role="tablist" aria-label="Project">
  <button role="tab" aria-selected={station.tab === "overview"} onclick={() => (station.tab = "overview")}>
    Overview
  </button>
  <button role="tab" aria-selected={station.tab === "logs"} onclick={() => (station.tab = "logs")}>
    Logs{#if errors > 0}<span class="badge">{errors}</span>{/if}
  </button>
  <button role="tab" aria-selected={station.tab === "settings"} onclick={() => (station.tab = "settings")}>
    Settings
  </button>
</div>

{#if station.tab !== "settings"}
  <div class="content">
    {#if station.tab === "logs"}
      <Logs {project} {lines} />
    {:else}
      <Logs {project} lines={lines.slice(-50)} seeAll={() => (station.tab = "logs")} />
    {/if}
    <aside class="panel" aria-label="Details">
      <div class="title">Details</div>
      <div class="row"><span class="muted">{tool?.name ?? language?.label}</span><span>{exact}</span></div>
      <div class="row">
        <span class="muted">Runs with</span><span>{project.engine === "capsule" ? "Docker" : "Native"}</span>
      </div>
      <div class="row"><span class="muted">Address</span><span class="mono">127.0.0.1:{project.port}</span></div>
      <div class="row">
        <span class="muted">Folder</span>
        <span class="mono path" title={project.path}>{home(project.path, station.home)}</span>
      </div>
      <div class="row last">
        <span class="muted">{up ? "Started" : "Last run"}</span><span>{started}</span>
      </div>
      <div class="buttons">
        <button class="btn" title="Open in editor (⌘E)" onclick={() => editor(project)}>
          <Icon name="code" />Open in editor
        </button>
        <button class="btn" onclick={() => terminal(project)}><Icon name="terminal" />Open a terminal</button>
      </div>
    </aside>
  </div>
{:else}
  <ProjectSettings {project} />
{/if}

<style>
  .separator {
    width: 1px;
    height: 20px;
    margin: 0 4px;
    background: var(--line);
  }

  .tabs {
    display: flex;
    gap: 24px;
    height: 41px;
    flex-shrink: 0;
    padding: 0 32px;
    border-bottom: 1px solid var(--line);
  }

  .tabs button {
    display: inline-flex;
    align-items: center;
    height: 40px;
    padding: 0;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--muted);
    font-weight: 600;
  }

  .tabs button[aria-selected="true"] {
    border-bottom-color: var(--ink);
    color: var(--ink);
  }

  .badge {
    margin-left: 6px;
    padding: 0 6px;
    border-radius: 999px;
    background: var(--danger-tint);
    color: var(--danger);
    font-size: 11px;
    line-height: 16px;
  }

  .content {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 272px;
    gap: 16px;
    flex: 1;
    min-height: 0;
    padding: 24px 32px;
  }

  aside {
    display: flex;
    flex-direction: column;
  }

  .title {
    display: flex;
    align-items: center;
    height: 48px;
    flex-shrink: 0;
    padding: 0 16px;
    border-bottom: 1px solid var(--line);
    font-weight: 600;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: 45px;
    flex-shrink: 0;
    margin: 0 16px;
    border-bottom: 1px solid var(--line);
  }

  .row.last {
    height: 44px;
    border-bottom: 0;
  }

  .row .mono {
    font-size: 12.5px;
  }

  .path {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .buttons {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: auto;
    padding: 16px;
    border-top: 1px solid var(--line);
  }

  .buttons .btn {
    width: 100%;
  }
</style>
