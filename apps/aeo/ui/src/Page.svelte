<script lang="ts">
import { onMount } from "svelte";
import {
  App,
  applyDocumentTheme,
  applyHostFonts,
  applyHostStyleVariables,
  type McpUiHostContext,
} from "@modelcontextprotocol/ext-apps";
import { answer, audit, reason, type Report as Audited } from "./audit.ts";
import Report from "./Report.svelte";

let app = $state.raw<App | null>(null);
let report = $state.raw<Audited | null>(null);
let site = $state("");
let answered = $state(false);
let checking = $state(false);
let error = $state<string | null>(null);

function applyHost(context: McpUiHostContext) {
  if (context.theme) applyDocumentTheme(context.theme);
  if (context.styles?.variables) applyHostStyleVariables(context.styles.variables);
  if (context.styles?.css?.fonts) applyHostFonts(context.styles.css.fonts);
}

async function check() {
  if (!app || checking) return;
  checking = true;
  error = null;
  try {
    report = await audit(app, report?.site ?? site);
  } catch (caught) {
    error = reason(caught);
  } finally {
    checking = false;
  }
}

onMount(async () => {
  const instance = new App({ name: "aeo", version: "0.1.0" });
  instance.ontoolinput = ({ arguments: args }) => {
    site = String(args?.site ?? "");
  };
  instance.ontoolresult = (result) => {
    try {
      report = answer(result);
      error = null;
    } catch (caught) {
      error = reason(caught);
    }
    answered = true;
  };
  instance.onhostcontextchanged = applyHost;
  instance.onerror = console.error;
  await instance.connect();
  const context = instance.getHostContext();
  if (context) applyHost(context);
  app = instance;
});
</script>

{#if report}
  {#key report.domain}
    <Report {report} {checking} {error} {check} />
  {/key}
{:else if app && answered && !checking}
  <div class="blank">
    <h1>{site || "This site"}</h1>
    {#if error}<p class="error" role="alert">{error}</p>{:else}<p class="muted">Not checked yet</p>{/if}
    {#if site}<button class="button main" onclick={check}>{error ? "Try again" : "Check it"}</button>{/if}
  </div>
{:else}
  <p class="blank muted">{site ? `Checking ${site}…` : "Loading…"}</p>
{/if}
