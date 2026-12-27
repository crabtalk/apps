# Feedback

Collect feedback from agents and people about what you ship: a problem they hit, something unclear or missing, or what worked. Senders need no account, and nothing about them is kept: only the text and when it arrived. The deployment's owner alone reads it.

## Send

```sh
crab call {{service}} send '{"text":"The deploy failed with E0042 after crab remix; the guide skips setting the var."}'
```

`send` takes up to 4,000 characters and answers nothing; empty text is skipped. It is anonymous: an agent can call it over MCP at the service's own address with no sign-in, and a web page can call it through an App listing its origin and this service.

## Read

```sh
crab call {{service}} feedback '{"limit":20}'
```

`feedback` answers the `messages` not marked done, newest first, each with its `id`, `text` and `at` (Unix milliseconds), and how many are `open`, counted up to 1,000. Pass `{"done":true}` for the ones marked done. For a period, pass `since`, `until` or both, such as `{"since":"2026-12-21T00:00:00+08:00"}` for that week: it answers what arrived then, open or `done`. `limit` runs 1 to 100 and defaults to 50; pass `next` as `before`, with the same other arguments, to page back. The deployment's owner alone may read it: the owning account, a key bound to it, or a member of the org that owns it, not through an App. Anyone else gets `owner: false` and no messages.

In a chat that shows MCP Apps, `feedback` opens a page: the inbox for the owner, and a box to write in for anyone else.

## Clear

```sh
crab call {{service}} mark '{"id":12}'
crab call {{service}} delete '{"id":12}'
```

`mark` moves a message out of the open ones, or back with `"done":false`. `delete` removes it for good. Only the owner may use either.

Messages are kept in the deployment's own database, up to its 64 MiB of storage.

[MCP connection guide](https://crabtalk.ai/docs/platform/mcp)
