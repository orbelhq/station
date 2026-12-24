<script lang="ts">
  import { onMount } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { homeDir } from "@tauri-apps/api/path";
  import * as api from "./api";
  import Icon from "./lib/Icon.svelte";
  import NewProject from "./lib/NewProject.svelte";
  import ProjectsView from "./lib/ProjectsView.svelte";
  import ProjectView from "./lib/ProjectView.svelte";
  import RuntimesView from "./lib/RuntimesView.svelte";
  import SettingsWindow from "./lib/SettingsWindow.svelte";
  import Sidebar from "./lib/Sidebar.svelte";
  import { shortcut } from "./lib/shortcuts";
  import * as s from "./lib/station.svelte";
  import Welcome from "./lib/Welcome.svelte";

  const settingsWindow = location.hash === "#settings";
  const station = s.station;
  let lines = $state<api.LogLine[]>([]);
  let now = $state(Date.now());
  let refreshing = false;
  let search = $state<HTMLInputElement>();

  const project = $derived(station.view === "project" ? s.current() : undefined);
  const welcome = $derived(station.loaded && station.projects.length === 0 && !station.creating);

  // A refresh waits for the one before it: they pile up while the system asks for the administrator password.
  async function tick() {
    now = Date.now();

    if (refreshing) return;

    refreshing = true;

    try {
      await s.refresh();
      lines = project ? await api.logs(project.name) : [];
    } finally {
      refreshing = false;
    }
  }

  onMount(() => {
    api.languages().then((list) => (station.languages = list));
    api.settings().then((settings) => (station.settings = settings));
    getVersion().then((version) => (station.version = version));
    homeDir().then((folder) => (station.home = folder.replace(/[\\/]$/, "")));
    s.refreshRuntimes();
    api.onUpdateReady((update) => (station.update = update));
    api.update().then((update) => (station.update ??= update));
    api.onRuntimeProgress((version, received, total) => {
      station.downloads[version] = { received, total };
    });
    api.onRuntimeEnded((version) => {
      delete station.downloads[version];
      s.refreshRuntimes();
    });
    api.onSettingsChanged((settings) => (station.settings = settings));
    tick();
    const timer = setInterval(tick, 1000);

    return () => clearInterval(timer);
  });

  const keys = (event: KeyboardEvent) =>
    shortcut(event, { project, search, create: () => (station.creating = true), logs: () => (station.tab = "logs") });
</script>

<svelte:window onkeydown={settingsWindow ? undefined : keys} />

{#if settingsWindow}
  <SettingsWindow />
{:else if welcome}
  <div class="app"><Welcome create={() => (station.creating = true)} /></div>
{:else}
  <div class="app">
    <Sidebar bind:search />
    <main>
      {#if project}
        <ProjectView {project} {lines} {now} />
      {:else if station.view === "runtimes"}
        <RuntimesView />
      {:else}
        <ProjectsView {now} create={() => (station.creating = true)} />
      {/if}

      {#if station.creating}
        <NewProject close={() => (station.creating = false)} />
      {/if}

      {#if station.error}
        <div class="alert toast" role="alert">
          <Icon name="alert" size={20} />
          <span class="message">{station.error}</span>
          <button class="plain-icon" aria-label="Dismiss" onclick={() => (station.error = "")}>
            <Icon name="plus" />
          </button>
        </div>
      {/if}
    </main>
  </div>
{/if}

<style>
  .app {
    display: flex;
    height: 100%;
  }

  main {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }

  .toast {
    position: absolute;
    right: 32px;
    bottom: 24px;
    left: 32px;
    z-index: 30;
    align-items: flex-start;
    border: 1px solid var(--danger-line);
  }

  .message {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .toast .plain-icon {
    margin: -6px -8px -6px 0;
    transform: rotate(45deg);
  }
</style>
