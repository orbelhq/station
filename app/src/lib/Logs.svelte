<script lang="ts">
  import { save } from "@tauri-apps/plugin-dialog";
  import * as api from "../api";
  import { clock } from "./format";
  import Icon from "./Icon.svelte";
  import { attempt } from "./station.svelte";

  // The overview shows the last lines only, with a way to all of them.
  let { project, lines, seeAll }: { project: api.Project; lines: api.LogLine[]; seeAll?: () => void } = $props();
  let text = $state("");
  let level = $state<"all" | api.LogLine["level"]>("all");
  let list: HTMLElement;

  const words = { info: "Info", warn: "Warn", error: "Error" };
  const shown = $derived(
    lines.filter(
      (line) =>
        (level === "all" || line.level === level) && line.message.toLowerCase().includes(text.trim().toLowerCase()),
    ),
  );
  const plain = () => shown.map((line) => `${clock(line.at)} ${words[line.level]} ${line.message}`).join("\n");

  // New lines keep the list at its end, unless the person scrolled up to read.
  $effect.pre(() => {
    void shown.length;
    const atEnd = list && list.scrollHeight - list.scrollTop - list.clientHeight < 32;

    if (atEnd) {
      queueMicrotask(() => list.scrollTo({ top: list.scrollHeight }));
    }
  });

  async function download() {
    const path = await save({ title: "Save the logs", defaultPath: `${project.name}.log` });

    if (path !== null) {
      await attempt(() => api.saveLogs(path, plain()));
    }
  }
</script>

<section class="panel" aria-label="Logs">
  <div class="tools">
    {#if seeAll}
      <strong class="title">Recent logs</strong>
    {:else}
      <label class="search filter">
        <Icon name="search" />
        <input placeholder="Filter logs" aria-label="Filter logs" bind:value={text} />
      </label>
      <span class="dropdown">
        <select aria-label="Level" bind:value={level}>
          <option value="all">All levels</option>
          <option value="info">Info</option>
          <option value="warn">Warnings</option>
          <option value="error">Errors</option>
        </select>
        <Icon name="down" />
      </span>
    {/if}
    <span class="end">
      {#if project.status === "running"}
        <span class="live"><span class="dot"></span>Live</span>
      {/if}
      {#if seeAll}
        <button class="ghost" title="See the logs (⌘L)" onclick={seeAll}>See all logs</button>
      {:else}
        <button
          class="plain-icon"
          aria-label="Copy logs"
          title="Copy logs"
          onclick={() => attempt(() => navigator.clipboard.writeText(plain()))}
        >
          <Icon name="copy" />
        </button>
        <button class="plain-icon" aria-label="Download logs" title="Download logs" onclick={download}>
          <Icon name="download" />
        </button>
      {/if}
    </span>
  </div>
  <div class="line head"><span>Time</span><span>Level</span><span>Message</span></div>
  <div class="lines" bind:this={list}>
    {#each shown as line, index (index)}
      <div class="line {line.level} mono">
        <span class="muted">{clock(line.at)}</span><span class="level">{words[line.level]}</span><span
          class="message">{line.message}</span
        >
      </div>
    {:else}
      <p class="empty muted">
        {lines.length === 0 ? "The server logs show here once the project runs." : "No line matches."}
      </p>
    {/each}
  </div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 48px;
    flex-shrink: 0;
    padding: 0 8px;
    border-bottom: 1px solid var(--line);
  }

  .filter {
    width: 220px;
  }

  .title {
    padding: 0 8px;
    font-weight: 600;
  }

  .end {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-left: auto;
  }

  .live {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 12px;
    border-radius: 999px;
    background: var(--ion-tint);
    color: var(--ion);
    font-size: 12px;
    font-weight: 600;
  }

  .live .dot {
    width: 6px;
    height: 6px;
    background: var(--ion);
  }

  .line {
    display: grid;
    grid-template-columns: 72px 56px minmax(0, 1fr);
    gap: 12px;
    align-items: center;
    min-height: 32px;
    padding: 0 16px;
    font-size: 12px;
    line-height: 18px;
  }

  .line.head {
    height: 33px;
    flex-shrink: 0;
    border-bottom: 1px solid var(--line);
    color: var(--muted);
    font-weight: 600;
  }

  .lines {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    user-select: text;
  }

  .level {
    font-weight: 600;
  }

  .info .level {
    color: var(--ion);
  }

  .warn {
    background: var(--warn-tint);
  }

  .warn .level {
    color: var(--flare-text);
  }

  .error {
    background: var(--danger-tint);
  }

  .error .level {
    color: var(--danger);
  }

  .message {
    padding: 7px 0;
    overflow-wrap: anywhere;
  }

  .empty {
    padding: 48px 16px;
    text-align: center;
  }
</style>
