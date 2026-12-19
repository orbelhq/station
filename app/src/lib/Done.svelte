<script lang="ts">
  import Icon from "./Icon.svelte";

  let { name, url, open, go }: { name: string; url: string; open: () => void; go: () => void } = $props();
</script>

<div class="done">
  <span class="check"><Icon name="check" size={28} /></span>
  <strong>{name} is running</strong>
  <span class="mono muted">{url}</span>
</div>
<footer>
  <button class="btn" onclick={go}>Go to the project</button>
  <button class="btn primary" onclick={open}><Icon name="open" />Open in browser</button>
</footer>

<style>
  .done {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 16px;
    padding: 40px 32px;
    text-align: center;
  }

  strong {
    font-size: 18px;
    line-height: 26px;
    font-weight: 600;
  }

  .check {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 56px;
    height: 56px;
    border-radius: 999px;
    background: var(--ion-tint);
    color: var(--ion);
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
