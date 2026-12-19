<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let {
    title,
    subtitle = "",
    back,
    children,
  }: { title: string; subtitle?: string; back?: () => void; children?: Snippet } = $props();
</script>

<header data-tauri-drag-region>
  {#if back}
    <button class="back" aria-label="Back to Projects" title="Back to Projects" onclick={back}>
      <Icon name="back" size={18} />
    </button>
  {/if}
  <span class="title" data-tauri-drag-region>
    <strong>{title}</strong>
    {#if subtitle}<span class="subtitle">{subtitle}</span>{/if}
  </span>
  <span class="actions">{@render children?.()}</span>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 52px;
    flex-shrink: 0;
    padding: 0 32px;
    border-bottom: 1px solid var(--line);
  }

  .back {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    margin-left: -8px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--muted);
  }

  .back:hover {
    background: var(--hover);
  }

  .title {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  strong {
    font-size: 15px;
    line-height: 20px;
    font-weight: 600;
  }

  .subtitle {
    color: var(--muted);
    font-size: 12px;
    line-height: 16px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
  }
</style>
