<script lang="ts">
import type { App } from "@modelcontextprotocol/ext-apps";
import { untrack } from "svelte";
import Row from "./Row.svelte";
import { call, reason, type Inbox, type Message } from "./feedback.ts";

let { app, opened, startDone }: { app: App; opened: Inbox; startDone: boolean } = $props();

const COUNTED = 1000;

let done = $state(untrack(() => startDone));
let inbox = $state.raw(untrack(() => opened));
let open = $state<number | null>(untrack(() => opened.messages[0]?.id ?? null));
let busy = $state(false);
let error = $state<string | null>(null);

const shared = $derived(inbox.address.includes("/"));
const count = $derived(inbox.open >= COUNTED ? `${COUNTED - 1}+` : inbox.open || "");
const days = $derived.by(() => {
  const groups: { name: string; messages: Message[] }[] = [];
  for (const message of inbox.messages) {
    const name = day(message.at);
    if (groups.at(-1)?.name === name) groups.at(-1)!.messages.push(message);
    else groups.push({ name, messages: [message] });
  }
  return groups;
});

function day(at: number) {
  const date = new Date(at);
  const today = new Date();
  const yesterday = new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1);
  if (date.toDateString() === today.toDateString()) return "Today";
  if (date.toDateString() === yesterday.toDateString()) return "Yesterday";
  return date.toLocaleDateString(undefined, { day: "numeric", month: "long", year: "numeric" });
}

async function act(work: () => Promise<void>) {
  if (busy) return;
  busy = true;
  error = null;
  try {
    await work();
  } catch (caught) {
    error = reason(caught);
  } finally {
    busy = false;
  }
}

const show = (tab: boolean) =>
  act(async () => {
    inbox = await call(app, "feedback", { done: tab });
    done = tab;
    open = null;
  });

const older = () =>
  act(async () => {
    const page = await call(app, "feedback", { done, before: inbox.next });
    inbox = { ...page, messages: [...inbox.messages, ...page.messages] };
  });

async function drop(id: number, change: number) {
  const messages = inbox.messages.filter((message) => message.id !== id);
  inbox = { ...inbox, messages, open: Math.max(0, inbox.open + change) };
  if (!messages.length && inbox.next != null) inbox = await call(app, "feedback", { done });
}

const mark = (id: number) =>
  act(async () => {
    await call(app, "mark", { id, done: !done });
    await drop(id, done ? 1 : -1);
  });

const remove = (id: number) =>
  act(async () => {
    await call(app, "delete", { id });
    await drop(id, done ? 0 : -1);
  });
</script>

<header>
  <h1>Feedback</h1>
  {#if shared}<span class="address">crabtalk.ai/{inbox.address}/use</span>{/if}
</header>
<div class="tabs" role="tablist">
  <button role="tab" aria-selected={!done} onclick={() => show(false)}>Inbox{#if count}<span>{count}</span>{/if}</button>
  <button role="tab" aria-selected={done} onclick={() => show(true)}>Done</button>
</div>
{#if error}<p class="notice error" role="alert">{error}</p>{/if}
<div class="list" role="tabpanel" aria-busy={busy}>
  {#each days as { name, messages } (name)}
    <h2>{name}</h2>
    {#each messages as message (message.id)}
      <Row
        {message}
        {done}
        {busy}
        open={open === message.id}
        toggle={() => (open = open === message.id ? null : message.id)}
        mark={() => mark(message.id)}
        remove={() => remove(message.id)}
      />
    {/each}
  {:else}
    <div class="blank">
      {#if done}
        <strong>Nothing done yet</strong>
      {:else}
        <strong>Nothing to read</strong>
        {#if shared}<span class="muted">Share the link above. Anyone who adds it to their AI can write to you.</span>{/if}
      {/if}
    </div>
  {/each}
</div>
<footer>
  <span class="muted">Only the owner sees this</span>
  {#if inbox.next != null}<button class="button" disabled={busy} onclick={older}>Show older</button>{/if}
</footer>
