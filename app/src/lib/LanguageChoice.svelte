<script lang="ts">
  // The language of a new project, then what runs it: a PHP version of the app, or the tools of the computer.
  import type { Language } from "../api";
  import RunsWith from "./RunsWith.svelte";
  import { languageOf, station, toolsOf } from "./station.svelte";

  let { chosen = $bindable(), version = $bindable() }: { chosen: string; version: string } = $props();

  const language = $derived(languageOf(chosen));
  const installed = (known: string) =>
    station.runtimes.some((runtime) => runtime.version === known && runtime.installed);

  // What is under the name of a language: the version found, or that there is none.
  const found = (known: Language) => {
    const tool = toolsOf(known)[0];

    return tool ? (tool.version ?? "Not found") : "Included";
  };
</script>

<div class="field">
  <span class="label">Language</span>
  <div class="choices five">
    {#each station.languages as known (known.name)}
      <button aria-pressed={chosen === known.name} onclick={() => (chosen = known.name)}>
        <strong>{known.label}</strong><span>{found(known)}</span>
      </button>
    {/each}
  </div>
</div>
{#if language && language.tools.length > 0}
  <div class="field">
    <span class="label">Runs with</span>
    <RunsWith tools={toolsOf(language)} />
  </div>
{:else}
  <div class="field">
    <span class="label">{language?.label} version</span>
    <div class="choices two">
      {#each language?.versions ?? [] as known (known)}
        <button aria-pressed={version === known} onclick={() => (version = known)}>
          <strong>{known}</strong><span>{installed(known) ? "Installed" : "Download"}</span>
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .label {
    font-weight: 600;
  }

  .choices {
    display: grid;
    gap: 8px;
  }

  .five {
    grid-template-columns: repeat(5, minmax(0, 1fr));
  }

  .two {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .choices button {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    height: 48px;
    padding: 0 12px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
    text-align: left;
  }

  .choices button[aria-pressed="true"] {
    padding: 0 11px;
    border: 2px solid var(--ink);
  }

  .choices button:disabled {
    opacity: 1;
    color: var(--muted);
  }

  .choices strong {
    font-weight: 600;
  }

  .choices span {
    color: var(--muted);
    font-size: 12px;
    line-height: 16px;
  }
</style>
