<script lang="ts" module>
  // One line of a menu, or a separator between two groups.
  export type Item = { label: string; key?: string; danger?: boolean; disabled?: boolean; run: () => void } | "-";
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";

  let { label, items }: { label: string; items: Item[] } = $props();
  let open = $state(false);
  let root: HTMLElement;

  function choose(item: Exclude<Item, "-">) {
    open = false;
    item.run();
  }

  function close(event: Event) {
    if (open && !root.contains(event.target as Node)) {
      open = false;
    }
  }
</script>

<svelte:window
  onpointerdown={close}
  onkeydown={(event) => event.key === "Escape" && (open = false)}
/>

<span class="anchor" bind:this={root}>
  <button
    class="plain-icon"
    aria-label={label}
    title={label}
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <Icon name="more" size={18} />
  </button>
  {#if open}
    <div class="menu" role="menu" aria-label={label}>
      {#each items as item, index (index)}
        {#if item === "-"}
          <span class="separator" role="separator"></span>
        {:else}
          <button
            role="menuitem"
            class:danger={item.danger}
            disabled={item.disabled}
            onclick={() => choose(item)}
          >
            <span>{item.label}</span>{#if item.key}<span class="key">{item.key}</span>{/if}
          </button>
        {/if}
      {/each}
    </div>
  {/if}
</span>

<style>
  .anchor {
    position: relative;
    display: flex;
  }

  .menu {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: 10;
    display: flex;
    flex-direction: column;
    width: 240px;
    padding: 4px;
    border: 1px solid var(--edge);
    border-radius: 10px;
    background: var(--panel);
  }

  .menu button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    height: 28px;
    padding: 0 8px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--ink);
    font-size: 13px;
    text-align: left;
  }

  .menu button:hover:not(:disabled) {
    background: var(--hover);
  }

  .menu button.danger {
    color: var(--danger);
  }

  .key {
    color: var(--muted);
    font-size: 12px;
  }

  .separator {
    height: 1px;
    margin: 4px 8px;
    background: var(--line);
  }
</style>
