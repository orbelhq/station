<script lang="ts">
  import type { CreateStep, Language } from "../api";
  import Icon from "./Icon.svelte";
  import { station, toolsOf } from "./station.svelte";

  interface Props {
    name: string;
    language: Language | undefined;
    version: string;
    step: CreateStep;
    address: string;
  }

  let { name, language, version, step, address }: Props = $props();

  const order: CreateStep[] = ["runtime", "files", "start"];
  const index = $derived(order.indexOf(step));
  const download = $derived(station.downloads[version]);
  const installed = $derived(station.runtimes.some((known) => known.version === version && known.installed));
  const ratio = $derived(download?.total ? download.received / download.total : 0);
  const percent = $derived(Math.round(((index + (index === 0 ? ratio : 0.5)) / order.length) * 100));
  const state = (at: number) => (at < index ? "done" : at === index ? "run" : "todo");
  const tool = $derived(toolsOf(language)[0]);
  const rows = $derived([
    tool
      ? { text: `${tool.name} ${tool.version}`, detail: "Found on this computer" }
      : {
          text: `${language?.label} ${version}`,
          detail: index > 0 ? "Ready" : installed ? "Already installed" : `Downloading · ${Math.round(ratio * 100)}%`,
        },
    { text: "Project files", detail: "The Orbel skeleton and its packages" },
    { text: `Start on ${address}`, detail: tool ? "The first start downloads and builds what the project needs" : "" },
  ]);
</script>

<div class="body">
  <ol aria-label="Steps of the creation of {name}">
    {#each rows as row, at (row.text)}
      <li class={state(at)}>
        <span class="mark">
          {#if state(at) === "done"}<Icon name="check" size={20} />{:else}<span class="ring"></span>{/if}
        </span>
        <span class="text">
          {row.text}{#if row.detail && state(at) !== "todo"}<span class="muted">{row.detail}</span>{/if}
        </span>
      </li>
    {/each}
  </ol>
  <div
    class="bar"
    role="progressbar"
    aria-label="Progress"
    aria-valuenow={percent}
    aria-valuemin={0}
    aria-valuemax={100}
  >
    <span style:width="{percent}%"></span>
  </div>
  <p class="muted">
    {tool ? "A few minutes" : "About a minute"} the first time. You can hide this window, the project keeps being created.
  </p>
</div>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: 24px;
    padding: 20px 24px 24px;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: flex-start;
    gap: 16px;
  }

  .mark {
    display: flex;
    padding-top: 1px;
    color: var(--ion);
  }

  .ring {
    width: 20px;
    height: 20px;
    border: 1.5px solid var(--line-strong);
    border-radius: 999px;
  }

  .run .ring {
    border: 2px solid var(--line);
    border-top-color: var(--flare);
    animation: turn 0.9s linear infinite;
  }

  .text {
    display: flex;
    flex-direction: column;
  }

  .run .text {
    font-weight: 600;
  }

  .run .muted {
    font-weight: 400;
  }

  .todo .text {
    color: var(--muted);
  }

  .bar {
    height: 8px;
    border-radius: 999px;
    background: var(--sunken);
    overflow: hidden;
  }

  .bar span {
    display: block;
    height: 100%;
    background: var(--flare);
    transition: width 0.3s;
  }

  @keyframes turn {
    to {
      transform: rotate(1turn);
    }
  }
</style>
