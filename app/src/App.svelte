<script lang="ts">
  import { onMount } from "svelte";
  import { open as pickFolder } from "@tauri-apps/plugin-dialog";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import * as api from "./api";
  import mark from "./mark.svg?raw";

  let list = $state<api.Project[]>([]);
  let selected = $state<string | null>(null);
  let lines = $state<string[]>([]);
  let busy = $state(false);
  let error = $state("");
  let newName = $state("");
  let languages = $state<api.Language[]>([]);
  let newVersion = $state("");
  let update = $state("");
  let domains = $state(true);

  // New projects are PHP projects until another language has its skeleton.
  const php = $derived(languages.find((language) => language.name === "php"));
  const language = (project: api.Project) => languages.find((known) => known.name === project.language);
  const current = $derived(list.find((project) => project.name === selected) ?? list[0]);

  async function attempt(task: () => Promise<unknown>) {
    busy = true;
    error = "";

    try {
      await task();
    } catch (reason) {
      error = String(reason);
    } finally {
      busy = false;
      await refresh();
    }
  }

  async function refresh() {
    list = await api.projects();
    domains = await api.domainsEnabled();
    lines = current ? await api.logs(current.name) : [];
  }

  async function openFolder() {
    const path = await pickFolder({ directory: true, title: "Open an Orbel project" });

    if (path !== null) {
      await attempt(() => api.addProject(path));
    }
  }

  async function create() {
    const folder = await pickFolder({ directory: true, title: "Create the project in" });

    if (folder !== null && newName !== "") {
      await attempt(() => api.createProject(folder, newName, newVersion));
      selected = newName;
      newName = "";
    }
  }

  onMount(() => {
    api.languages().then((list) => {
      languages = list;
      newVersion = list.find((known) => known.name === "php")?.default_version ?? "";
    });
    api.onUpdateReady((version) => (update = version));
    refresh();
    const timer = setInterval(refresh, 1000);

    return () => clearInterval(timer);
  });
</script>

<div class="app">
  <aside>
    <header>
      <span class="mark">{@html mark}</span>
      <strong>Orbel Station</strong>
    </header>

    <nav>
      {#each list as project (project.name)}
        <button class:active={project === current} onclick={() => (selected = project.name)}>
          <span class="dot" class:on={project.running}></span>
          {project.name}
        </button>
      {/each}
    </nav>

    <form onsubmit={(event) => { event.preventDefault(); create(); }}>
      <input placeholder="new-api" bind:value={newName} pattern="[a-z0-9-]+" />
      <select bind:value={newVersion} aria-label="Version of the new project">
        {#each php?.versions ?? [] as version (version)}
          <option value={version}>{php?.label} {version}</option>
        {/each}
      </select>
      <button class="primary" disabled={busy || newName === ""}>New project</button>
    </form>
    <button disabled={busy} onclick={openFolder}>Open a folder</button>
    {#if !domains}
      <button
        disabled={busy}
        title="Serve each project on https://name.test; asks once for the administrator password"
        onclick={() => attempt(api.enableDomains)}
      >
        Use .test domains
      </button>
    {/if}
  </aside>

  <main>
    {#if update}
      <p class="update">
        Orbel Station {update} is installed.
        <button class="primary" onclick={api.restart}>Restart now</button>
      </p>
    {/if}

    {#if error}
      <p class="error">{error}</p>
    {/if}

    {#if current}
      <section class="head">
        <div>
          <h1>{current.name}</h1>
          <p class="path">{current.path}</p>
        </div>
        <div class="actions">
          <select
            value={current.version}
            disabled={busy}
            aria-label="Version"
            onchange={(event) => attempt(() => api.setVersion(current.name, event.currentTarget.value))}
          >
            {#each language(current)?.versions ?? [] as version (version)}
              <option value={version}>{language(current)?.label} {version}</option>
            {/each}
          </select>
          {#if current.has_compose || current.engine === "capsule"}
            <select
              value={current.engine}
              disabled={busy}
              aria-label="Engine"
              onchange={(event) => attempt(() => api.setEngine(current.name, event.currentTarget.value as api.Engine))}
            >
              <option value="native">Native</option>
              <option value="capsule">Docker (Capsule)</option>
            </select>
          {/if}
          {#if current.running}
            <button onclick={() => openUrl(current.url)}>Open {current.url}</button>
            <button disabled={busy} onclick={() => attempt(() => api.stopProject(current.name))}>Stop</button>
          {:else}
            <button class="primary" disabled={busy} onclick={() => attempt(() => api.startProject(current.name))}>
              {busy ? "Starting…" : "Start"}
            </button>
            <button disabled={busy} onclick={() => attempt(() => api.removeProject(current.name))}>Remove</button>
          {/if}
        </div>
      </section>

      <pre class="logs">{lines.length ? lines.join("\n") : "The server logs show here once the project runs."}</pre>
    {:else}
      <section class="empty">
        <h1>Run your first Orbel API</h1>
        <p>Name a new project and pick its folder, or open a project you already have. Nothing else to install.</p>
      </section>
    {/if}
  </main>
</div>

<style>
  .app {
    display: grid;
    grid-template-columns: 240px 1fr;
    height: 100vh;
  }

  aside {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
    border-right: 1px solid var(--line);
  }

  header {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 16px;
  }

  .mark :global(svg) {
    width: 28px;
    height: 28px;
    display: block;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
    overflow-y: auto;
  }

  nav button {
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
    font-weight: 400;
    border-color: transparent;
    background: none;
  }

  nav button.active {
    background: var(--panel);
    border-color: var(--line);
    font-weight: 600;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    border: 1.5px solid var(--quiet);
  }

  .dot.on {
    background: var(--ion);
    border-color: var(--ion);
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  main {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 24px;
    min-width: 0;
  }

  .head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
  }

  h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 600;
  }

  .path {
    margin: 4px 0 0;
    color: var(--quiet);
    font-family: "JetBrains Mono", monospace;
    font-size: 12px;
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  .logs {
    flex: 1;
    margin: 0;
    padding: 16px;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
    font-family: "JetBrains Mono", monospace;
    font-size: 12px;
    white-space: pre-wrap;
  }

  .empty {
    margin: auto;
    max-width: 420px;
    text-align: center;
  }

  .empty p {
    color: var(--quiet);
  }

  .update {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0;
    padding: 10px 14px;
    border: 1px solid var(--ion);
    border-radius: 8px;
  }

  .error {
    margin: 0;
    padding: 10px 14px;
    border: 1px solid var(--flare);
    border-radius: 8px;
    color: var(--flare-text);
  }
</style>
