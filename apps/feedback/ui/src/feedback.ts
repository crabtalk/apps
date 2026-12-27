import type { App } from "@modelcontextprotocol/ext-apps";
import type { Tools } from "../crab.d.ts";

export type Inbox = Tools["feedback"]["result"];
export type Asked = Pick<Tools["feedback"]["arguments"], "done" | "since" | "until">;
export type Message = Inbox["messages"][number];
export type CallToolResult = Awaited<ReturnType<App["callServerTool"]>>;

export function answer(result: CallToolResult): unknown {
  if (!result.isError) return result.structuredContent;
  const block = result.content.find((block) => block.type === "text");
  throw new Error(block?.type === "text" ? block.text : "The call failed.");
}

export async function call<Name extends keyof Tools>(app: App, name: Name, args: Tools[Name]["arguments"]) {
  return answer(await app.callServerTool({ name, arguments: args as Record<string, unknown> })) as Tools[Name]["result"];
}

export const reason = (caught: unknown) => (caught instanceof Error ? caught.message : String(caught));
