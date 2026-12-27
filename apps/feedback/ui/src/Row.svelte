<script lang="ts">
import type { Message } from "./feedback.ts";

let {
  message,
  busy,
  open,
  toggle,
  mark,
  remove,
}: {
  message: Message;
  busy: boolean;
  open: boolean;
  toggle: () => void;
  mark: () => void;
  remove: () => void;
} = $props();

let asking = $state(false);

const time = $derived(new Date(message.at).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" }));
</script>

<article class={{ open, done: message.done }}>
  <button class="line" aria-expanded={open} onclick={toggle}>
    <time datetime={new Date(message.at).toISOString()}>{time}</time>
    <span class="text">{message.text}</span>
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5" /></svg>
  </button>
  {#if open}
    <div class="actions">
      {#if asking}
        <span>Delete it for good?</span>
        <button class="button" disabled={busy} onclick={remove}>Delete</button>
        <button class="button" onclick={() => (asking = false)}>Keep</button>
      {:else}
        <button class="button main" disabled={busy} onclick={mark}>{message.done ? "Move to inbox" : "Mark done"}</button>
        <button class="button" onclick={() => (asking = true)}>Delete</button>
      {/if}
    </div>
  {/if}
</article>
