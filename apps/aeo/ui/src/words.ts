import type { Report } from "./audit.ts";

type Check = Report["checks"][number];
type Issue = Check["issues"][number];

export const PASSES: Record<Check["check"], string> = {
  crawler_rules: "AI crawlers are allowed in",
  text_without_js: "Pages have text without JavaScript",
  indexable_pages: "Pages can be indexed",
  sitemaps: "Sitemaps work",
  llms_txt: "llms.txt works",
  markdown_copy: "Pages come in Markdown too",
  link_headers: "The home page points AIs to your docs",
  discovery_files: "AIs can look up what you offer",
  mcp_server: "There is an MCP server",
};

const NAMED = 4;

function names(list: string) {
  const all = list.split(", ");
  return all.length > NAMED + 1 ? `${all.slice(0, NAMED).join(", ")} and ${all.length - NAMED} more` : new Intl.ListFormat("en").format(all);
}

const pages = (count: number) => (count === 1 ? "1 page" : `${count.toLocaleString()} pages`);

function tried(issue: Issue, report: Report) {
  const all = report.evidence.samples.filter(({ status }) =>
    status != null && (issue.code === "page_not_ok" || (status >= 200 && status < 300))).length;
  if (issue.pages < all) return `${issue.pages} of the ${all} we tried`;
  return all === 1 ? "The page we tried" : `All ${all} we tried`;
}

const TITLES: Record<Issue["code"], string> = {
  robots_unreachable: "AIs can’t read robots.txt",
  crawler_blocked: "Some AIs are kept out",
  content_signal: "robots.txt asks AIs to leave the site out",
  content_needs_java_script: "Pages are empty without JavaScript",
  page_not_ok: "Some pages don’t open",
  noindex: "Some pages ask to be left out",
  canonical_elsewhere: "Some pages name another address",
  missing_sitemap: "There is no sitemap",
  unreadable_sitemap: "A sitemap can’t be read",
  sitemap_not_in_robots: "robots.txt doesn’t name the sitemap",
  missing_llms_txt: "There is no llms.txt",
  invalid_llms_txt: "llms.txt has no title",
  dead_llms_txt_links: "llms.txt has dead links",
  markdown_without_vary: "Browsers could be sent the Markdown copy",
  no_markdown: "AIs get HTML, not Markdown",
  missing_agent_links: "The home page doesn’t point AIs to your docs",
  invalid_discovery_file: "A file for AIs is broken",
  no_discovery_files: "AIs can’t look up what you offer",
  no_mcp_server: "There is no MCP server",
};

const FIXES: Record<Issue["code"], (issue: Issue, report: Report) => string> = {
  robots_unreachable: (_, { evidence }) => `It answered ${evidence.robots}, so AIs treat every page as closed. Make it answer 200, or 404 if you have none.`,
  crawler_blocked: ({ subject, pages: count }) => `robots.txt keeps ${names(subject ?? "")} off ${pages(count)}. Let them in, unless you want to stay out of their answers.`,
  content_signal: ({ subject }) => `It says ${subject}=no, which asks to stay out of ${subject === "search" ? "search results" : "AI answers"}. Remove that, unless you meant it.`,
  content_needs_java_script: (issue, report) => `${tried(issue, report)} had almost no text until scripts ran, and many crawlers run none. Put the text in the HTML your server sends.`,
  page_not_ok: (issue, report) => `${tried(issue, report)} answered with an error or a redirect. Fix that, or list the address that works in your sitemap.`,
  noindex: (issue, report) => `${tried(issue, report)} said noindex, which keeps a page out of search and AI answers. Remove it from pages you want found.`,
  canonical_elsewhere: (issue, report) => `${tried(issue, report)} named a different page as the original, so AIs cite that one. Make each page name its own address.`,
  missing_sitemap: () => "A sitemap lists your pages so AIs can find them. Publish one at /sitemap.xml and name it in robots.txt.",
  unreadable_sitemap: ({ message }) => `${message} Fix it, or stop naming it in robots.txt.`,
  sitemap_not_in_robots: (_, { site }) => `Add this line to robots.txt: Sitemap: ${new URL("/sitemap.xml", site)}`,
  missing_llms_txt: () => "It’s a short Markdown page that tells AIs what the site is and where to look. Publish one at /llms.txt.",
  invalid_llms_txt: () => "Start it with the site’s name as a heading, such as “# Your site”.",
  dead_llms_txt_links: () => "These pages are gone. Fix the links, or remove them.",
  markdown_without_vary: (issue, report) => `${tried(issue, report)} left out Vary: Accept, so a cache can mix up the two copies. Send it with every Markdown page.`,
  no_markdown: (issue, report) => `Markdown is shorter and easier for AIs to read. Serve a Markdown copy of each page at the same address. ${tried(issue, report)} only had HTML.`,
  missing_agent_links: () => "Add a Link header to the home page that names your docs and API description.",
  invalid_discovery_file: ({ subject }) => `${subject} is there, but it isn’t valid JSON, so AIs can’t read it.`,
  no_discovery_files: () => "Publish at least one of the files that list your API, skills or agents. The site has none.",
  no_mcp_server: (_, { domain }) => `With one, AIs can use your product as well as read about it. None answered at mcp.${domain} or ${domain}/mcp.`,
};

export const title = (issue: Issue) => TITLES[issue.code];
export const fix = (issue: Issue, report: Report) => FIXES[issue.code](issue, report);
