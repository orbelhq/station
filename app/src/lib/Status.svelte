<script lang="ts">
  import type { Status } from "../api";

  let { status }: { status: Status } = $props();

  const words = { running: "Running", stopped: "Stopped", failed: "Error", starting: "Starting" };
</script>

<span class="status {status}"><span class="dot"></span>{words[status]}</span>

<style>
  .status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--muted);
    font-size: 13px;
    line-height: 20px;
    font-weight: 600;
    white-space: nowrap;
  }

  .running {
    color: var(--ion);
  }

  .running .dot {
    background: var(--ion);
  }

  .failed {
    color: var(--danger);
  }

  .failed .dot {
    background: var(--danger);
  }

  .starting .dot {
    background: var(--flare);
  }
</style>
