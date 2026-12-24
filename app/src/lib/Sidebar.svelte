<script lang="ts">
  import { openSettings } from "../api";
  import mark from "../mark.svg?raw";
  import Icon from "./Icon.svelte";
  import { restart, show, station } from "./station.svelte";

  let { search = $bindable() }: { search?: HTMLInputElement } = $props();

  const onProjects = $derived(station.view !== "runtimes");

  function find(event: Event) {
    station.query = (event.currentTarget as HTMLInputElement).value;
    show("projects");
  }
</script>

<aside>
  <div class="traffic" data-tauri-drag-region></div>

  <label class="search">
    <Icon name="search" />
    <input bind:this={search} placeholder="Search" aria-label="Search" value={station.query} oninput={find} />
    <kbd>⌘K</kbd>
  </label>

  <nav aria-label="Main">
    <span class="section">Station</span>
    <button class:active={onProjects} aria-current={onProjects ? "page" : undefined} onclick={() => show("projects")}>
      <Icon name="grid" size={18} /><span>Projects</span><span class="count">{station.projects.length}</span>
    </button>
    <button
      class:active={!onProjects}
      aria-current={onProjects ? undefined : "page"}
      onclick={() => show("runtimes")}
    >
      <Icon name="chip" size={18} /><span>Runtimes</span>
    </button>
  </nav>

  <footer>
    <span class="mark">{@html mark}</span>
    <span class="about">
      <strong>Orbel Station {station.version}</strong>
      {#if station.update}
        <button class="link" onclick={restart}>Restart to update to {station.update.version}</button>
      {:else}
        <span class="domains"><span class="dot" class:on={station.domains}></span>
          .test domains {station.domains ? "on" : "off"}</span
        >
      {/if}
    </span>
    <button class="gear" title="Settings (⌘,)" aria-label="Settings" onclick={openSettings}>
      <Icon name="gear" size={18} />
    </button>
  </footer>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    width: 240px;
    flex-shrink: 0;
    padding: 0 12px 16px;
    border-right: 1px solid var(--line);
    background: var(--sidebar);
  }

  .traffic {
    height: 52px;
    flex-shrink: 0;
  }

  .search {
    margin-top: 4px;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-top: 20px;
  }

  .section {
    display: flex;
    align-items: center;
    height: 24px;
    padding: 0 8px;
    color: var(--muted);
    font-size: 11px;
    line-height: 16px;
    font-weight: 600;
  }

  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 32px;
    padding: 0 8px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--ink);
    text-align: left;
  }

  nav button > :global(svg) {
    color: var(--muted);
  }

  nav button.active {
    background: var(--hover);
    font-weight: 600;
  }

  nav button.active > :global(svg) {
    color: var(--flare-text);
  }

  .count {
    margin-left: auto;
    color: var(--muted);
    font-size: 12px;
    font-weight: 400;
  }

  footer {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: auto;
    padding: 0 8px;
    font-size: 12px;
    line-height: 16px;
  }

  .mark {
    display: flex;
    color: var(--ink);
  }

  .mark :global(svg) {
    width: 24px;
    height: 24px;
  }

  .about {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .gear {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    margin-left: auto;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--muted);
  }

  .gear:hover {
    background: var(--hover);
    color: var(--ink);
  }

  .about strong {
    font-weight: 600;
  }

  .domains {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
  }

  .domains .dot {
    width: 6px;
    height: 6px;
  }

  .dot.on {
    background: var(--ion);
  }

  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--flare-text);
    font-size: 12px;
    line-height: 16px;
    font-weight: 600;
    text-align: left;
  }
</style>
