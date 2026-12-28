<script lang="ts">
  import orbiReverse from "../assets/orbi-reverse.svg";
  import orbi from "../assets/orbi.svg";
  import mark from "../mark.svg?raw";
  import Icon from "./Icon.svelte";
  import { enableDomains, openFolder, php, station } from "./station.svelte";

  let { create }: { create: () => void } = $props();

  const version = $derived(station.settings?.version ?? php()?.default_version ?? "");
  const ready = $derived(station.runtimes.some((runtime) => runtime.version === version && runtime.installed));
  const steps = $derived([
    {
      title: ready ? `PHP ${version} is ready` : `PHP ${version}`,
      detail: ready ? "Composer included. Other versions in Runtimes." : "Downloads with your first project.",
      done: ready,
    },
    {
      title: "Local domains",
      detail: "Each project on https://name.test, after your password.",
      done: station.domains,
    },
    { title: "Your first API", detail: "Create a project, or open one you already have.", done: false },
  ]);
</script>

<main data-tauri-drag-region>
  <div class="intro">
    <div class="brand"><span class="mark">{@html mark}</span><strong>Orbel Station</strong></div>
    <div>
      <h1>Your API, in orbit<br />in a minute.</h1>
      <p class="muted lead">
        Run your Orbel projects on this computer. PHP comes with the app; Go, Node.js, Rust and Kotlin use your own tools.
      </p>
    </div>
    <ol>
      {#each steps as step, index (step.title)}
        <li>
          {#if step.done}
            <span class="number done"><Icon name="check" size={18} /></span>
          {:else}
            <span class="number">{index + 1}</span>
          {/if}
          <span class="text"><strong>{step.title}</strong><span class="muted">{step.detail}</span></span>
        </li>
      {/each}
    </ol>
    <div class="buttons">
      <button class="btn primary" title="New project (⌘N)" onclick={create}>
        <Icon name="plus" />Create my first project
      </button>
      <button class="btn" title="Open a folder (⌘O)" onclick={openFolder}><Icon name="folder" />Open a folder</button>
      {#if !station.domains}
        <button class="btn" onclick={enableDomains}><Icon name="globe" />Use .test domains</button>
      {/if}
    </div>
  </div>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset={orbiReverse} />
    <img src={orbi} alt="Orbi, the armadillo of Orbel" draggable="false" />
  </picture>
</main>

<style>
  main {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 400px;
    align-items: center;
    gap: 48px;
    flex: 1;
    padding: 64px 96px;
  }

  .intro {
    display: flex;
    flex-direction: column;
    gap: 32px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 16px;
  }

  .brand strong {
    font-weight: 600;
  }

  .mark {
    display: flex;
  }

  .mark :global(svg) {
    width: 28px;
    height: 28px;
  }

  h1 {
    font-size: 40px;
    line-height: 48px;
    font-weight: 600;
    letter-spacing: -0.8px;
  }

  .lead {
    margin-top: 16px;
    font-size: 16px;
    line-height: 26px;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .number {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    flex-shrink: 0;
    border: 1.5px solid var(--line-strong);
    border-radius: 999px;
    font-weight: 600;
  }

  .number.done {
    border: 0;
    background: var(--ion-tint);
    color: var(--ion);
  }

  .text {
    display: flex;
    flex-direction: column;
  }

  .text strong {
    font-weight: 600;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 16px;
  }

  img {
    width: 400px;
    height: 400px;
    object-fit: contain;
  }
</style>
