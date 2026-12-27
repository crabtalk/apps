<script lang="ts">
import type { App } from "@modelcontextprotocol/ext-apps";
import { untrack } from "svelte";
import Row from "./Row.svelte";
import { call, reason, type Asked, type Inbox, type Message } from "./feedback.ts";

let { app, opened, asked }: { app: App; opened: Inbox; asked: Asked } = $props();

const COUNTED = 1000;

const { since, until } = untrack(() => asked);
const period = !!(since || until);

let done = $state<boolean | null>(untrack(() => asked.done ?? (period ? null : false)));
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

const full = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "long", year: "numeric" });

function range() {
  const from = since ? new Date(since) : null;
  const to = until ? new Date(new Date(until).getTime() - 1) : null;
  if (from && to && from <= to) return full.formatRange(from, to);
  if (from) return `Since ${full.format(from)}`;
  return to ? `Up to ${full.format(to)}` : "";
}

function day(at: number) {
  const date = new Date(at);
  const today = new Date();
  const yesterday = new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1);
  if (date.toDateString() === today.toDateString()) return "Today";
  if (date.toDateString() === yesterday.toDateString()) return "Yesterday";
  return full.format(date);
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

const show = (tab: boolean | null) =>
  act(async () => {
    inbox = await call(app, "feedback", { done: tab, since, until });
    done = tab;
    open = null;
  });

const older = () =>
  act(async () => {
    const page = await call(app, "feedback", { done, since, until, before: inbox.next });
    inbox = { ...page, messages: [...inbox.messages, ...page.messages] };
  });

async function drop(id: number, change: number) {
  const messages = inbox.messages.filter((message) => message.id !== id);
  inbox = { ...inbox, messages, open: Math.max(0, inbox.open + change) };
  if (!messages.length && inbox.next != null) inbox = await call(app, "feedback", { done, since, until });
}

const mark = (message: Message) =>
  act(async () => {
    const marked = { ...message, done: !message.done };
    const change = marked.done ? -1 : 1;
    await call(app, "mark", { id: marked.id, done: marked.done });
    if (done !== null) return drop(marked.id, change);
    inbox = {
      ...inbox,
      messages: inbox.messages.map((other) => (other.id === marked.id ? marked : other)),
      open: Math.max(0, inbox.open + change),
    };
  });

const remove = (message: Message) =>
  act(async () => {
    await call(app, "delete", { id: message.id });
    await drop(message.id, message.done ? 0 : -1);
  });
</script>

<header>
  <h1>Feedback</h1>
  {#if period}<span class="period">{range()}</span>{:else if shared}<span class="address">crabtalk.ai/{inbox.address}/use</span>{/if}
</header>
<div class="tabs" role="tablist">
  {#if period}<button role="tab" aria-selected={done === null} onclick={() => show(null)}>All</button>{/if}
  <button role="tab" aria-selected={done === false} onclick={() => show(false)}>Inbox{#if count}<span>{count}</span>{/if}</button>
  <button role="tab" aria-selected={done === true} onclick={() => show(true)}>Done</button>
</div>
{#if error}<p class="notice error" role="alert">{error}</p>{/if}
<div class={["list", done === null && "all"]} role="tabpanel" aria-busy={busy}>
  {#each days as { name, messages } (name)}
    <h2>{name}</h2>
    {#each messages as message (message.id)}
      <Row
        {message}
        {busy}
        open={open === message.id}
        toggle={() => (open = open === message.id ? null : message.id)}
        mark={() => mark(message)}
        remove={() => remove(message)}
      />
    {/each}
  {:else}
    <div class="blank">
      {#if period}
        <strong>Nothing in this period</strong>
      {:else if done}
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
