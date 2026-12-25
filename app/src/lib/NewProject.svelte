<script lang="ts">
  import { onMount } from "svelte";
  import { open as pickFolder } from "@tauri-apps/plugin-dialog";
  import * as api from "../api";
  import { home } from "./format";
  import Done from "./Done.svelte";
  import Failed from "./Failed.svelte";
  import LanguageChoice from "./LanguageChoice.svelte";
  import Steps from "./Steps.svelte";
  import { browse, isUsable, languageOf, refresh, refreshRuntimes, show, station, toolsOf } from "./station.svelte";

  let { close }: { close: () => void } = $props();

  let name = $state("");
  let chosen = $state("php");
  let version = $state(station.settings?.version ?? languageOf("php")?.default_version ?? "");
  let folder = $state(station.settings?.projects_folder ?? "");
  let phase = $state<"form" | "run" | "done" | "error">("form");
  let step = $state<api.CreateStep>("runtime");
  let failure = $state("");
  let created = $state<api.Project | undefined>();
  let input = $state<HTMLInputElement>();

  const language = $derived(languageOf(chosen));
  const tools = $derived(toolsOf(language));
  const valid = $derived(
    /^[a-z0-9][a-z0-9-]*$/.test(name) && tools.length === language?.tools.length && tools.every(isUsable),
  );
  const address = $derived(station.domains ? `https://${name || "name"}.test` : "http://localhost");
  const heading = $derived(
    { form: "New project", run: `Creating ${name}`, done: "Ready", error: "Something went wrong" }[phase],
  );
  const subtitle = $derived(
    {
      form: "An Orbel API, ready to run.",
      run: `Step ${["runtime", "files", "start"].indexOf(step) + 1} of 3`,
      done: "Your API is in orbit.",
      error: `${name} was not created completely.`,
    }[phase],
  );

  onMount(() => {
    input?.focus();
    // A tool may have been installed since the last look.
    refreshRuntimes();
    const unlisten = api.onCreateProgress((project, next) => project === name && (step = next));

    return () => unlisten.then((stop) => stop());
  });

  async function create() {
    if (!valid || phase === "run") return;

    phase = "run";
    step = "runtime";

    try {
      await api.createProject({ folder, name, language: chosen, version });
      created = (await api.projects()).find((project) => project.name === name);
      phase = "done";

      // The files are there, but the server stopped, by itself or by the person: its logs say why.
      if (created?.status !== "running") {
        show("project", name, "logs");
        close();
      }
    } catch (reason) {
      failure = String(reason);
      phase = "error";
    } finally {
      await refresh();
      await refreshRuntimes();
    }
  }

  async function change() {
    const picked = await pickFolder({ directory: true, title: "Create the project in", defaultPath: folder });

    if (picked !== null) folder = picked;
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "Escape" && phase !== "run") close();
    if (event.key === "Enter" && phase === "form") create();
  }
</script>

<svelte:window onkeydown={keydown} />

<div class="scrim">
  <div class="sheet" role="dialog" aria-modal="true" aria-label={heading}>
    <header>
      <h1>{heading}</h1>
      <p class="muted">{subtitle}</p>
    </header>

    {#if phase === "form"}
      <div class="body">
        <label class="field">
          <span class="label">Name</span>
          <input class="input" bind:this={input} bind:value={name} placeholder="invoices-api" spellcheck="false" />
          <span class="muted">Opens on <span class="mono ink">{address}</span></span>
        </label>
        <LanguageChoice bind:chosen bind:version />
        <div class="field">
          <span class="label">Location</span>
          <div class="input location">
            <span class="mono">{home(folder, station.home)}</span>
            <button class="ghost" onclick={change}>Change…</button>
          </div>
        </div>
      </div>
      <footer>
        <button class="btn" onclick={close}>Cancel</button>
        <button class="btn primary" disabled={!valid} title="Create project (Return)" onclick={create}>
          Create project
        </button>
      </footer>
    {:else if phase === "run"}
      <Steps {name} {language} {version} {step} {address} />
      <footer>
        <button class="btn" onclick={close}>Hide</button>
      </footer>
    {:else if phase === "done"}
      <Done
        {name}
        url={created?.url ?? address}
        open={() => created && browse(created)}
        go={() => (show("project", name), close())}
      />
    {:else}
      <Failed {failure} retry={create} cancel={close} />
    {/if}
  </div>
</div>

<style>
  .scrim {
    position: absolute;
    inset: 52px 0 0;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--scrim);
  }

  .sheet {
    width: 546px;
    border: 1px solid var(--edge);
    border-radius: 12px;
    background: var(--cream);
  }

  header {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 24px 24px 0;
  }

  h1 {
    font-size: 17px;
    line-height: 24px;
    font-weight: 600;
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 20px 24px 24px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .label {
    font-weight: 600;
  }

  .ink {
    color: var(--ink);
  }

  .input {
    height: 38px;
    padding: 0 12px;
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    outline: 0;
    background: var(--panel);
    font-size: 14px;
    user-select: text;
  }

  .input:focus {
    border-color: var(--flare);
  }

  .location {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px 0 12px;
    font-size: 13px;
  }

  .location .ghost {
    height: 30px;
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 16px;
    padding: 16px 24px;
    border-top: 1px solid var(--line);
  }
</style>
