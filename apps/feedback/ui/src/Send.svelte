<script lang="ts">
import type { App } from "@modelcontextprotocol/ext-apps";
import { call, reason } from "./feedback.ts";

let { app }: { app: App } = $props();

const LIMIT = 4000;

let text = $state("");
let sent = $state(false);
let sending = $state(false);
let error = $state<string | null>(null);

async function send() {
  if (sending || !text.trim()) return;
  sending = true;
  error = null;
  try {
    await call(app, "send", { text });
    text = "";
    sent = true;
  } catch (caught) {
    error = reason(caught);
  } finally {
    sending = false;
  }
}
</script>

{#if sent}
  <div class="blank" role="status">
    <h1>Sent. Thank you!</h1>
    <button class="button" onclick={() => (sent = false)}>Send another</button>
  </div>
{:else}
  <div class="write">
    <h1>Send feedback</h1>
    <textarea bind:value={text} maxlength={LIMIT} aria-label="Your feedback" placeholder="What went wrong, what was unclear, or what worked"></textarea>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="end">
      <span class="muted">Only your words and the time are kept</span>
      <button class="button main" disabled={sending || !text.trim()} onclick={send}>Send</button>
    </div>
  </div>
{/if}
