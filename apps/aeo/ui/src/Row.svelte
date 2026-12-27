<script lang="ts">
import type { Snippet } from "svelte";

let { name, strong = false, open, toggle, children }: { name: string; strong?: boolean; open: boolean; toggle: () => void; children: Snippet } = $props();
</script>

<section class={{ open }}>
  <button class="line" aria-expanded={open} onclick={toggle}>
    <span class={["name", { strong }]}>{name}</span>
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5" /></svg>
  </button>
  {#if open}<div class="body">{@render children()}</div>{/if}
</section>
