<script lang="ts">
  import { onMount } from "svelte";
  import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
  import { open as pickFolder } from "@tauri-apps/plugin-dialog";
  import * as api from "../api";
  import { home, plain } from "./format";
  import Icon from "./Icon.svelte";
  import type { IconName } from "./icons";
  import { attempt, enableDomains, php, refresh, restart, station } from "./station.svelte";

  type Tab = "General" | "Domains" | "Updates";
  const tabs: [Tab, IconName][] = [
    ["General", "gear"],
    ["Domains", "globe"],
    ["Updates", "download"],
  ];
  let tab = $state<Tab>("General");
  let login = $state(false);
  let checking = $state(false);
  let upToDate = $state(false);
  const idle = $derived(upToDate ? "Up to date" : "Looks for a new version every 4 hours");

  onMount(() => {
    isEnabled().then((enabled) => (login = enabled));
  });

  async function change(patch: Partial<api.Settings>) {
    if (station.settings === null) return;

    const settings = { ...station.settings, ...patch };
    await attempt(() => api.setSettings(settings));
    station.settings = await api.settings();
  }

  async function toggleLogin() {
    await attempt(() => (login ? disable() : enable()));
    login = await isEnabled();
  }

  async function check() {
    [checking, upToDate] = [true, false];
    await attempt(async () => (upToDate = (station.update = await api.checkUpdates()) === null));
    checking = false;
  }

  async function choose() {
    const folder = await pickFolder({ directory: true, title: "New projects go in" });

    if (folder !== null) await change({ projects_folder: folder });
  }
</script>

<div class="window">
  <header data-tauri-drag-region>
    <strong>{tab}</strong>
    <div class="tabs" role="tablist" aria-label="Settings">
      {#each tabs as [name, icon] (name)}
        <button role="tab" aria-selected={tab === name} onclick={() => (tab = name)}>
          <Icon name={icon} size={20} />{name}
        </button>
      {/each}
    </div>
  </header>

  <div class="content">
    {#if station.error}
      <div class="alert"><Icon name="alert" size={20} /><span>{station.error}</span></div>
    {/if}

    {#if tab === "General" && station.settings}
      <div class="group">
        <div class="row">
          <span>Open at login</span>
          <button class="switch" role="switch" aria-checked={login} aria-label="Open at login" onclick={toggleLogin}
          ></button>
        </div>
        <div class="row">
          <span class="label">
            Show in the menu bar<span class="hint">Start and stop projects from the menu bar icon</span>
          </span>
          <button
            class="switch"
            role="switch"
            aria-checked={station.settings.menu_bar}
            aria-label="Show in the menu bar"
            onclick={() => change({ menu_bar: !station.settings?.menu_bar })}
          ></button>
        </div>
      </div>
      <div class="group">
        <div class="row">
          <span>New PHP projects use</span>
          <span class="dropdown small">
            <select
              aria-label="New PHP projects use"
              value={station.settings.version}
              onchange={(event) => change({ version: event.currentTarget.value })}
            >
              {#each php()?.versions ?? [] as version (version)}
                <option value={version}>PHP {version}</option>
              {/each}
            </select>
            <Icon name="down" size={14} />
          </span>
        </div>
        <div class="row">
          <span>New projects go in</span>
          <span class="choose">
            <span class="mono muted">{home(station.settings.projects_folder, station.home)}</span>
            <button class="small-btn" onclick={choose}>Choose…</button>
          </span>
        </div>
      </div>
    {:else if tab === "Domains"}
      <div class="group">
        <div class="row">
          <span class="label">
            .test domains<span class="hint">Each project on https://name.test, with a local certificate</span>
          </span>
          {#if station.domains}
            <span class="on"><Icon name="check" />On</span>
          {:else}
            <button class="small-btn" onclick={() => enableDomains().then(refresh)}>Turn on…</button>
          {/if}
        </div>
      </div>
    {:else if tab === "Updates"}
      <div class="group">
        <div class="row">
          <span class="label">
            Orbel Station {station.version}<span class="hint">{station.update ? "A new version is ready" : idle}</span>
          </span>
          {#if station.update}
            <button class="small-btn primary" onclick={restart}>Restart to update to {station.update.version}</button>
          {:else}
            <button class="small-btn" disabled={checking} onclick={check}>
              {checking ? "Checking…" : "Check for updates"}
            </button>
          {/if}
        </div>
      </div>
      {#if station.update?.notes}
        <div class="group notes">
          <strong>What's new in {station.update.version}</strong>
          <p>{plain(station.update.notes)}</p>
        </div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  header {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 16px 0 12px;
    border-bottom: 1px solid var(--line);
    background: var(--sidebar);
  }

  header strong {
    font-weight: 600;
  }

  .tabs {
    display: flex;
    gap: 4px;
  }

  .tabs button {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    width: 76px;
    height: 48px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--muted);
    font-size: 11px;
    line-height: 16px;
    font-weight: 600;
  }

  .tabs button[aria-selected="true"] {
    background: var(--sunken);
    color: var(--ink);
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: 16px;
    flex: 1;
    padding: 24px 32px;
    overflow-y: auto;
  }

  .group {
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--panel);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 52px;
    padding: 8px 16px;
    border-bottom: 1px solid var(--line);
  }

  .row:last-child {
    border-bottom: 0;
  }

  .notes {
    padding: 12px 16px;
  }

  .notes p {
    margin: 4px 0 0;
    color: var(--muted);
    white-space: pre-line;
  }

  .label {
    display: flex;
    flex-direction: column;
  }

  .hint {
    color: var(--muted);
    font-size: 12px;
    line-height: 16px;
  }

  .dropdown.small {
    height: 28px;
    border-radius: 6px;
  }

  .dropdown.small select {
    height: 26px;
    padding: 0 28px 0 10px;
    font-weight: 400;
  }

  .dropdown.small > :global(svg) {
    right: 8px;
  }

  .choose {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .choose .mono {
    font-size: 12px;
  }

  .small-btn {
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--panel);
    font-size: 13px;
    white-space: nowrap;
  }

  .small-btn.primary {
    border-color: var(--flare);
    background: var(--flare);
    color: #11131a;
    font-weight: 600;
  }

  .on {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--ion);
    font-weight: 600;
  }
</style>
