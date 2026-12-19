<script lang="ts">
  import Icon from "./Icon.svelte";

  let { failure, retry, cancel }: { failure: string; retry: () => void; cancel: () => void } = $props();

  // The first part of the error, such as "composer install failed"; the details hold the rest.
  const reason = $derived(
    (failure.split("\n")[0]?.split(": ")[0] ?? "").replace(/^./, (first) => first.toUpperCase()),
  );
</script>

<div class="body">
  <div class="alert">
    <Icon name="alert" size={20} />
    <div class="text">
      <strong>The project could not be created</strong>
      <span>{reason}. Fix it and try again: the files already created are kept.</span>
    </div>
  </div>
  <details class="panel">
    <summary>Technical details</summary>
    <pre class="mono">{failure}</pre>
  </details>
</div>
<footer>
  <button class="ghost start" onclick={() => navigator.clipboard.writeText(failure)}>Copy details</button>
  <button class="btn" onclick={cancel}>Cancel</button>
  <button class="btn primary" onclick={retry}>Try again</button>
</footer>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 20px 24px 24px;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  summary {
    padding: 8px 16px;
    font-weight: 600;
    cursor: pointer;
  }

  pre {
    margin: 0;
    padding: 16px;
    max-height: 160px;
    overflow-y: auto;
    background: var(--sunken);
    font-size: 12px;
    line-height: 20px;
    white-space: pre-wrap;
    user-select: text;
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 16px;
    padding: 16px 24px;
    border-top: 1px solid var(--line);
  }

  .start {
    margin-right: auto;
  }
</style>
