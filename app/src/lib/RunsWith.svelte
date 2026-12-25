<script lang="ts">
  // What runs the projects of a language that the app does not install: the tool found, or the one to get.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import type { Tool } from "../api";
  import { home } from "./format";
  import Icon from "./Icon.svelte";
  import { attempt, isUsable, station } from "./station.svelte";

  let { tools }: { tools: Tool[] } = $props();

  const lacking = $derived(tools.find((tool) => !isUsable(tool)));
</script>

{#if lacking}
  <div class="alert">
    <Icon name="alert" size={20} />
    <span class="text">
      <strong>{lacking.name} {lacking.version ? `${lacking.version} is too old` : "is not installed"}</strong>
      <span>
        {lacking.oldest ? `Orbel projects need ${lacking.name} ${lacking.oldest} or later.` : lacking.purpose}
      </span>
    </span>
    <button class="btn" onclick={() => attempt(() => openUrl(lacking.url))}>
      <Icon name="open" />Get {lacking.name}
    </button>
  </div>
{:else if tools[0]}
  <div class="found">
    <span class="ok"><Icon name="check" />{tools[0].name} {tools[0].version}</span>
    <span class="mono muted path">{home(tools[0].path ?? "", station.home)}</span>
  </div>
{/if}

<style>
  .alert {
    align-items: center;
    padding: 12px 12px 12px 16px;
  }

  .text {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }

  .found {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    height: 38px;
    padding: 0 12px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
  }

  .ok {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--ion);
    font-weight: 600;
    white-space: nowrap;
  }

  .path {
    min-width: 0;
    overflow: hidden;
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
