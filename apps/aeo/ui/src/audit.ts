import type { App } from "@modelcontextprotocol/ext-apps";
import type { Tools } from "../crab.d.ts";

export type Report = Tools["audit"]["result"];
type Stored = Tools["report"]["result"];
type CallToolResult = Awaited<ReturnType<App["callServerTool"]>>;

// The audit in what `audit` or `report` answered; null for a site never checked.
export function answer(result: CallToolResult): Report | null {
  if (result.isError) {
    const block = result.content.find((block) => block.type === "text");
    throw new Error(block?.type === "text" ? block.text : "The check failed.");
  }
  const found = result.structuredContent as Report | NonNullable<Stored> | undefined;
  if (!found) return null;
  return "report" in found ? found.report : found;
}

export const audit = async (app: App, site: string) => answer(await app.callServerTool({ name: "audit", arguments: { site } }));

export const reason = (caught: unknown) => (caught instanceof Error ? caught.message : String(caught));
