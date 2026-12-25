<script lang="ts">
  import type { Project } from "../api";
  import { projectMenu, statusOf } from "./actions";
  import { lastRun, uptime } from "./format";
  import Icon from "./Icon.svelte";
  import Menu from "./Menu.svelte";
  import Status from "./Status.svelte";
  import { isUp, runsOn, show, toggle } from "./station.svelte";

  let { project, now }: { project: Project; now: number } = $props();

  const status = $derived(statusOf(project));
  const up = $derived(isUp(project));
  const when = $derived(
    status === "failed"
      ? (project.failure ?? "")
      : status === "running" && project.started_at !== null
        ? uptime(project.started_at, now)
        : status === "starting"
          ? "Preparing"
          : lastRun(project.last_started, now),
  );
</script>

<div class="row">
  <button class="stretched" aria-label="Open {project.name}" onclick={() => show("project", project.name)}></button>
  <span class="name">
    <span class="monogram" aria-hidden="true">{project.name[0]?.toUpperCase()}</span>
    <span class="text">
      <strong>{project.name}</strong>
      <span class="mono muted">{project.url.replace(/^https?:\/\//, "")}</span>
    </span>
  </span>
  <span class="chips">
    <span class="chip">{runsOn(project)}</span>
    <span class="chip">{project.engine === "capsule" ? "Docker" : "Native"}</span>
    <span class="chip">:{project.port}</span>
  </span>
  <Status {status} />
  <span class="when" class:error={status === "failed"}>{when}</span>
  <span class="actions">
    <button
      class="icon-btn"
      disabled={status === "starting" && !up}
      aria-label="{up ? 'Stop' : 'Start'} {project.name}"
      title="{up ? 'Stop' : 'Start'} {project.name}"
      onclick={() => toggle(project)}
    >
      <Icon name={up ? "stop" : "play"} />
    </button>
    <Menu
      label="More actions for {project.name}"
      items={projectMenu(project, () => show("project", project.name, "logs"))}
    />
  </span>
</div>

<style>
  .row {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 220px 104px 120px 72px;
    align-items: center;
    gap: 16px;
    height: 56px;
    padding: 0 8px 0 20px;
    border-bottom: 1px solid var(--line);
  }

  .row:last-child {
    border-bottom: 0;
  }

  .row:hover {
    background: var(--hover);
  }

  .stretched {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    background: none;
  }

  .actions:has(:global([role="menu"])) {
    z-index: 5;
  }

  .actions {
    position: relative;
    z-index: 1;
    display: flex;
    justify-content: flex-end;
    gap: 4px;
  }

  .name {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .monogram {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    flex-shrink: 0;
    border-radius: 8px;
    background: var(--sunken);
    font-weight: 600;
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .text strong {
    font-weight: 600;
  }

  .text .mono {
    font-size: 12px;
    line-height: 16px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chips {
    display: flex;
    gap: 8px;
  }

  .when {
    color: var(--muted);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .when.error {
    color: var(--danger);
  }
</style>
