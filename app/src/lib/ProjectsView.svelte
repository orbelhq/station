<script lang="ts">
  import type { Project } from "../api";
  import Icon from "./Icon.svelte";
  import ProjectCard from "./ProjectCard.svelte";
  import ProjectRow from "./ProjectRow.svelte";
  import { isUp, openFolder, station, type Filter } from "./station.svelte";
  import Toolbar from "./Toolbar.svelte";

  let { now, create }: { now: number; create: () => void } = $props();

  // A project that starts counts as running.
  const matches = (project: Project, filter: Filter) =>
    filter === "all" || project.status === filter || (filter === "running" && isUp(project));
  const count = (filter: Filter) => station.projects.filter((project) => matches(project, filter)).length;
  const filters: [Filter, string][] = [
    ["all", "All"],
    ["running", "Running"],
    ["stopped", "Stopped"],
    ["failed", "Error"],
  ];
  const shown = $derived(
    station.projects.filter(
      (project) =>
        matches(project, station.filter) &&
        project.name.toLowerCase().includes(station.query.trim().toLowerCase()),
    ),
  );
  const subtitle = $derived(
    [
      `${count("running")} running`,
      count("failed") > 0 ? `${count("failed")} ${count("failed") === 1 ? "needs" : "need"} attention` : "",
    ]
      .filter(Boolean)
      .join(" · "),
  );
</script>

<Toolbar title="Projects" {subtitle}>
  <span class="segmented" role="group" aria-label="View">
    {#each [["grid", "Grid"], ["list", "List"]] as const as [layout, label] (layout)}
      <button
        class="icon"
        aria-label={label}
        title={label}
        aria-pressed={station.layout === layout}
        onclick={() => (station.layout = layout)}
      >
        <Icon name={layout} />
      </button>
    {/each}
  </span>
  <button class="icon-btn" aria-label="Open a folder" title="Open a folder (⌘O)" onclick={openFolder}>
    <Icon name="folder" />
  </button>
  <button class="btn primary" title="New project (⌘N)" onclick={create}><Icon name="plus" />New project</button>
</Toolbar>

<div class="content">
  <div class="filters">
    <span class="segmented" role="group" aria-label="Status">
      {#each filters as [filter, label] (filter)}
        <button aria-pressed={station.filter === filter} onclick={() => (station.filter = filter)}>
          {label}
          {count(filter)}
        </button>
      {/each}
    </span>
    <label class="search filter">
      <Icon name="search" />
      <input placeholder="Filter projects" aria-label="Filter projects" bind:value={station.query} />
    </label>
  </div>

  {#if shown.length === 0}
    <p class="none muted">No project matches.</p>
  {:else if station.layout === "grid"}
    <section class="grid" aria-label="Projects">
      {#each shown as project (project.name)}
        <ProjectCard {project} {now} />
      {/each}
    </section>
  {:else}
    <section class="panel" aria-label="Projects">
      {#each shown as project (project.name)}
        <ProjectRow {project} {now} />
      {/each}
    </section>
  {/if}
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: 24px;
    flex: 1;
    min-height: 0;
    padding: 24px 32px;
    overflow-y: auto;
  }

  .filters {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .filter {
    width: 240px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    grid-auto-rows: 196px;
    gap: 16px;
  }

  .panel {
    overflow: visible;
  }

  .none {
    padding: 48px 0;
    text-align: center;
  }
</style>
