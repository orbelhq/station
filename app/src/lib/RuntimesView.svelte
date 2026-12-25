<script lang="ts">
  import { ask } from "@tauri-apps/plugin-dialog";
  import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
  import * as api from "../api";
  import Icon from "./Icon.svelte";
  import Menu from "./Menu.svelte";
  import { attempt, isUsable, languageOf, refreshRuntimes, station } from "./station.svelte";
  import Toolbar from "./Toolbar.svelte";

  const latest = $derived(station.runtimes[0]?.version);
  const used = (runtime: api.Runtime) =>
    [
      runtime.projects === 0 ? "" : `${runtime.projects} ${runtime.projects === 1 ? "project" : "projects"}`,
      runtime.version === station.settings?.version ? "new projects" : "",
    ]
      .filter(Boolean)
      .join(" · ") || "No project";

  async function install(version: string) {
    station.downloads[version] = { received: 0, total: null };
    await attempt(() => api.installRuntime(version));
  }

  async function remove(version: string) {
    const confirmed = await ask("Projects on this version download it again when they start.", {
      title: `Remove PHP ${version}?`,
      kind: "warning",
      okLabel: "Remove",
      cancelLabel: "Cancel",
    });

    if (confirmed) {
      await attempt(() => api.removeRuntime(version));
      await refreshRuntimes();
    }
  }

  async function makeDefault(version: string) {
    if (station.settings !== null) {
      const settings = { ...station.settings, version };
      await attempt(() => api.setSettings(settings));
    }
  }

  const percent = (version: string) => {
    const download = station.downloads[version];

    return download?.total ? Math.round((download.received / download.total) * 100) : 0;
  };
  // Red is for a tool that a project of the person cannot run without.
  const needed = (tool: api.Tool) =>
    station.projects.some((project) => languageOf(project.language)?.tools[0] === tool.command) ||
    (tool.command === "docker" && station.projects.some((project) => project.engine === "capsule"));
  const megabytes = (bytes: number) => Math.round(bytes / 1_000_000);
</script>

<Toolbar title="Runtimes" subtitle="PHP comes with Orbel Station, the other languages from this computer">
  <button class="ghost" title="Check again (⌘R)" onclick={refreshRuntimes}>Check again</button>
</Toolbar>

<div class="content">
  <section aria-label="PHP">
    <h2>PHP</h2>
    <div class="panel">
      <div class="row head"><span>Version</span><span>Status</span><span>Used by</span><span></span></div>
      {#each station.runtimes as runtime (runtime.version)}
        {@const download = station.downloads[runtime.version]}
        <div class="row">
          <span class="name">
            PHP {runtime.version}
            {#if runtime.version === latest}<span class="tag">Latest</span>{/if}
            {#if runtime.version === station.settings?.version}<span class="tag">Default</span>{/if}
          </span>
          <span class="state">
            {#if download}
              <span class="progress" role="progressbar" aria-label="Download of PHP {runtime.version}"
                aria-valuenow={percent(runtime.version)} aria-valuemin={0} aria-valuemax={100}
                ><span style:width="{percent(runtime.version)}%"></span></span
              ><span class="percent">{percent(runtime.version)}%</span>
            {:else if runtime.installed}
              <span class="ok"><Icon name="check" />{runtime.exact_version ?? runtime.version}</span>
            {:else}
              <span class="missing"><span class="ring"></span>Not installed</span>
            {/if}
          </span>
          <span class="detail">
            {#if download}
              {download.total
                ? `Downloading · ${megabytes(download.received)} of ${megabytes(download.total)} MB`
                : "Downloading"}
            {:else}
              {used(runtime)}
            {/if}
          </span>
          <span class="actions">
            {#if download}
              <button class="btn" onclick={() => api.cancelInstall(runtime.version)}>Cancel</button>
              <span class="slot"></span>
            {:else if runtime.installed}
              <Menu
                label="Actions for PHP {runtime.version}"
                items={[
                  {
                    label: "Use for new projects",
                    disabled: runtime.version === station.settings?.version,
                    run: () => makeDefault(runtime.version),
                  },
                  "-",
                  { label: "Remove…", danger: true, run: () => remove(runtime.version) },
                ]}
              />
            {:else}
              <button class="btn" onclick={() => install(runtime.version)}><Icon name="download" />Install</button>
              <span class="slot"></span>
            {/if}
          </span>
        </div>
      {/each}
    </div>
  </section>

  <section aria-label="Other languages and tools">
    <h2>Other languages and tools</h2>
    <div class="panel">
      <div class="row head"><span>Tool</span><span>Status</span><span>Location</span><span></span></div>
      {#each station.tools as tool (tool.name)}
        <div class="row">
          <span class="name">{tool.name}</span>
          <span class="state">
            {#if tool.too_old}
              <span class={needed(tool) ? "bad" : "missing"}><Icon name="alert" />{tool.version} is too old</span>
            {:else if tool.version}
              <span class="ok"><Icon name="check" />{tool.version}</span>
            {:else if needed(tool)}
              <span class="bad"><Icon name="alert" />Not found</span>
            {:else}
              <span class="missing"><span class="ring"></span>Not found</span>
            {/if}
          </span>
          <span class="detail">
            {#if tool.too_old}
              Orbel needs {tool.oldest} or later
            {:else if tool.path}
              <span class="mono path">{tool.path}</span>
            {:else}
              {tool.purpose}
            {/if}
          </span>
          <span class="actions">
            {#if tool.path && isUsable(tool)}
              {@const path = tool.path}
              <Menu
                label="Actions for {tool.name}"
                items={[{ label: "Show in Finder", run: () => attempt(() => revealItemInDir(path)) }]}
              />
            {:else}
              <button class="btn" onclick={() => attempt(() => openUrl(tool.url))}>
                <Icon name="open" />Get {tool.name}
              </button>
              <span class="slot"></span>
            {/if}
          </span>
        </div>
      {/each}
    </div>
  </section>
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: 20px;
    flex: 1;
    min-height: 0;
    padding: 24px 32px;
    overflow-y: auto;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  h2 {
    font-size: 15px;
    line-height: 22px;
    font-weight: 600;
  }

  .panel {
    overflow: visible;
  }

  .row {
    display: grid;
    grid-template-columns: 200px 220px minmax(0, 1fr) 160px;
    align-items: center;
    gap: 16px;
    min-height: 57px;
    padding: 0 8px 0 20px;
    border-bottom: 1px solid var(--line);
  }

  .row:last-child {
    min-height: 56px;
    border-bottom: 0;
  }

  .row.head {
    min-height: 37px;
    color: var(--muted);
    font-size: 12px;
    line-height: 16px;
    font-weight: 600;
  }

  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 600;
  }

  .state {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .ok,
  .bad,
  .missing {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-weight: 600;
  }

  .ok {
    color: var(--ion);
  }

  .bad {
    color: var(--danger);
  }

  .missing {
    color: var(--muted);
    font-weight: 400;
  }

  .ring {
    width: 14px;
    height: 14px;
    border: 1.5px solid var(--line-strong);
    border-radius: 999px;
  }

  .progress {
    flex: 1;
  }

  .percent {
    color: var(--muted);
    font-size: 12px;
  }

  .detail {
    min-width: 0;
    color: var(--muted);
  }

  .path {
    display: block;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
  }

  .slot {
    width: 32px;
    height: 32px;
  }
</style>
