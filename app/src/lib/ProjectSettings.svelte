<script lang="ts">
  import * as api from "../api";
  import { home } from "./format";
  import Icon from "./Icon.svelte";
  import { attempt, remove, reveal, station } from "./station.svelte";

  let { project }: { project: api.Project } = $props();

  const language = $derived(station.languages.find((known) => known.name === project.language));
</script>

<div class="content">
  <div class="panel">
    <div class="row">
      <span class="label">
        {language?.label ?? "PHP"} version<span class="hint">A running project stops to change it</span>
      </span>
      <span class="dropdown">
        <select
          aria-label="Version"
          value={project.version}
          onchange={(event) => attempt(() => api.setVersion(project.name, event.currentTarget.value))}
        >
          {#each language?.versions ?? [] as version (version)}
            <option value={version}>{language?.label} {version}</option>
          {/each}
        </select>
        <Icon name="down" />
      </span>
    </div>
    <div class="row last">
      <span class="label">
        Runs with<span class="hint">
          {project.has_compose ? "Docker uses the project's compose.yaml" : "Run ./orbel capsule:install to use Docker"}
        </span>
      </span>
      <span class="dropdown">
        <select
          aria-label="Runs with"
          value={project.engine}
          disabled={!project.has_compose && project.engine === "native"}
          onchange={(event) => attempt(() => api.setEngine(project.name, event.currentTarget.value as api.Engine))}
        >
          <option value="native">Native</option>
          <option value="capsule">Docker</option>
        </select>
        <Icon name="down" />
      </span>
    </div>
  </div>

  <div class="panel">
    <div class="row">
      <span class="label">Folder<span class="hint mono">{home(project.path, station.home)}</span></span>
      <button class="btn" onclick={() => reveal(project)}><Icon name="folder" />Show</button>
    </div>
    <div class="row last">
      <span class="label">Remove from Orbel Station<span class="hint">The folder stays on your computer</span></span>
      <button class="btn danger" onclick={() => remove(project.name)}>Remove…</button>
    </div>
  </div>
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: 16px;
    flex: 1;
    min-height: 0;
    max-width: 704px;
    padding: 24px 32px;
    overflow-y: auto;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 64px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--line);
  }

  .row.last {
    border-bottom: 0;
  }

  .label {
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-weight: 600;
  }

  .hint {
    color: var(--muted);
    font-size: 12px;
    line-height: 16px;
    font-weight: 400;
  }

  .danger {
    color: var(--danger);
  }
</style>
