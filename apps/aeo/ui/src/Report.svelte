<script lang="ts">
import { untrack } from "svelte";
import type { Report } from "./audit.ts";
import Row from "./Row.svelte";
import { fix, PASSES, title } from "./words.ts";

let { report, checking, error, check }: { report: Report; checking: boolean; error: string | null; check: () => void } = $props();

// How long a check answers before the site is read again.
const FRESH = 10 * 60_000;
const WORST = ["keeps_agents_out", "fix", "info"];

const failed = $derived(
  report.checks
    .filter((one) => !one.passed)
    .sort((a, b) => WORST.indexOf(a.severity ?? "info") - WORST.indexOf(b.severity ?? "info")),
);
const passed = $derived(report.checks.filter((one) => one.passed));

let open = $state<string | null>(untrack(() => failed[0]?.check ?? "passed"));
const toggle = (name: string) => (open = open === name ? null : name);

let now = $state(Date.now());
$effect(() => {
  const timer = setInterval(() => (now = Date.now()), 10_000);
  return () => clearInterval(timer);
});
const wait = $derived(Math.ceil((report.audited_at + FRESH - now) / 60_000));

const checked = $derived.by(() => {
  const at = new Date(report.audited_at);
  return at.toDateString() === new Date(now).toDateString()
    ? `today at ${at.toLocaleTimeString("en-US", { hour: "numeric", minute: "2-digit" })}`
    : at.toLocaleDateString("en-US", { day: "numeric", month: "long", year: "numeric" });
});

const short = (url: string) => url.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "");
</script>

<header>
  <span class="letter" aria-hidden="true">{report.domain[0]?.toUpperCase()}</span>
  <div>
    <h1>{report.domain}</h1>
    <p class="muted">Checked {checked}</p>
  </div>
  <p class="score"><b>{report.score.passed}</b> of {report.score.of}</p>
</header>
<div class="bar" aria-hidden="true">
  {#each { length: report.score.of } as _, i (i)}<i class={{ on: i < report.score.passed }}></i>{/each}
</div>

{#each failed as one (one.check)}
  <Row name={title(one.issues[0])} strong open={open === one.check} toggle={() => toggle(one.check)}>
    {#each one.issues as issue, i (i)}
      <div class="issue">
        {#if i && issue.code !== one.issues[i - 1].code}<strong>{title(issue)}</strong>{/if}
        <p class="muted">{fix(issue, report)}</p>
        {#if issue.samples.length}
          <ul class="urls">
            {#each issue.samples as url (url)}<li>{short(url)}</li>{/each}
            {#if issue.pages > issue.samples.length}<li class="muted">and {(issue.pages - issue.samples.length).toLocaleString()} more</li>{/if}
          </ul>
        {/if}
      </div>
    {/each}
  </Row>
{/each}
{#if passed.length}
  <Row name={passed.length === report.score.of ? "Every check passes" : `${passed.length} ${passed.length === 1 ? "check passes" : "checks pass"}`} open={open === "passed"} toggle={() => toggle("passed")}>
    <ul class="passes">{#each passed as one (one.check)}<li>{PASSES[one.check]}</li>{/each}</ul>
  </Row>
{/if}

<footer>
  {#if error}<span class="error" role="alert">{error}</span>{:else}<span class="muted">Reads the public site only</span>{/if}
  <button class="button" disabled={checking || wait > 0} onclick={check}>{checking ? "Checking…" : wait > 0 ? `Check again in ${wait} min` : "Check again"}</button>
</footer>
