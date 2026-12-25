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
  const domain = $derived(project.url.replace(/^https?:\/\//, ""));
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

<article class:failed={status === "failed"}>
  <button class="stretched" aria-label="Open {project.name}" onclick={() => show("project", project.name)}></button>
  <div class="head">
    <span class="monogram" aria-hidden="true">{project.name[0]?.toUpperCase()}</span>
    <span class="name">
      <strong>{project.name}</strong>
      <span class="domain mono">{domain}</span>
    </span>
    <span class="above">
      <Menu
        label="More actions for {project.name}"
        items={projectMenu(project, () => show("project", project.name, "logs"))}
      />
    </span>
  </div>
  <div class="chips">
    <span class="chip">{runsOn(project)}</span>
    <span class="chip">{project.engine === "capsule" ? "Docker" : "Native"}</span>
    <span class="chip">:{project.port}</span>
  </div>
  <div class="foot">
    <span class="state">
      <Status {status} /><span class="bar">|</span><span class="when" class:error={status === "failed"}>{when}</span>
    </span>
    <span class="above">
      <button
        class="icon-btn"
        disabled={status === "starting" && !up}
        aria-label="{up ? 'Stop' : 'Start'} {project.name}"
        title="{up ? 'Stop' : 'Start'} {project.name}"
        onclick={() => toggle(project)}
      >
        <Icon name={up ? "stop" : "play"} />
      </button>
    </span>
  </div>
</article>

<style>
  article {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 20px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--panel);
  }

  article.failed {
    border-color: var(--danger-line);
  }

  article:hover {
    border-color: var(--line-strong);
  }

  .stretched {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    border-radius: inherit;
    background: none;
  }

  .above {
    position: relative;
    z-index: 1;
  }

  /* An open menu covers the cards and buttons that come after it. */
  .above:has(:global([role="menu"])) {
    z-index: 5;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .monogram {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    flex-shrink: 0;
    border-radius: 8px;
    background: var(--sunken);
    font-size: 16px;
    font-weight: 600;
  }

  .name {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }

  .name strong {
    font-size: 15px;
    line-height: 20px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .domain {
    color: var(--muted);
    font-size: 12px;
    line-height: 20px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chips {
    display: flex;
    gap: 8px;
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }

  .state {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    font-size: 12px;
    line-height: 16px;
  }

  .bar {
    color: var(--line);
  }

  .when {
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .when.error {
    color: var(--danger);
  }
</style>
