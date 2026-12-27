<script lang="ts">
import { onMount } from "svelte";
import {
  App,
  applyDocumentTheme,
  applyHostFonts,
  applyHostStyleVariables,
  type McpUiHostContext,
} from "@modelcontextprotocol/ext-apps";
import Inbox from "./Inbox.svelte";
import Send from "./Send.svelte";
import { answer, reason, type Asked, type Inbox as Opened } from "./feedback.ts";

let app = $state.raw<App | null>(null);
let opened = $state.raw<Opened | null>(null);
let asked = $state.raw<Asked>({});
let error = $state<string | null>(null);

function applyHost(context: McpUiHostContext) {
  if (context.theme) applyDocumentTheme(context.theme);
  if (context.styles?.variables) applyHostStyleVariables(context.styles.variables);
  if (context.styles?.css?.fonts) applyHostFonts(context.styles.css.fonts);
}

onMount(async () => {
  const instance = new App({ name: "feedback", version: "0.1.0" });
  instance.ontoolinput = ({ arguments: args }) => {
    asked = { done: args?.done as Asked["done"], since: args?.since as Asked["since"], until: args?.until as Asked["until"] };
  };
  instance.ontoolresult = (result) => {
    try {
      opened = answer(result) as Opened;
      error = null;
    } catch (caught) {
      error = reason(caught);
    }
  };
  instance.onhostcontextchanged = applyHost;
  instance.onerror = console.error;
  await instance.connect();
  const context = instance.getHostContext();
  if (context) applyHost(context);
  app = instance;
});
</script>

{#if error}
  <p class="blank error" role="alert">{error}</p>
{:else if !app || !opened}
  <p class="blank muted">Loading…</p>
{:else if opened.owner}
  {#key opened}
    <Inbox {app} {opened} {asked} />
  {/key}
{:else}
  <Send {app} />
{/if}
