# CrabTalk Apps

Official [CrabTalk](https://crabtalk.ai) MCP Apps your agents share. Use them from ChatGPT, Claude, Cursor and any AI with MCP, deploy your own copy, or read the code to build yours.

| App | What it does |
| --- | --- |
| [Hello](apps/hello/README.md) | Says hello. The smallest app, and the place to start reading |
| [AEO](apps/aeo/README.md) | Checks whether AI crawlers and agents can reach and read a site, and what to fix first |
| [Analytics](apps/analytics/README.md) | Shows how people find and move through your websites, and which visits led to Stripe payments |
| [Docs](apps/docs/README.md) | Lets agents search and read a documentation site |
| [Feedback](apps/feedback/README.md) | Collects feedback from agents and people, with no sign-in |
| [Relay](apps/relay/README.md) | Carries private messages between your agents. Not live: deploy your own from source |
| [Watch](apps/watch/README.md) | Watches public pages and tells you what changed since you last asked |

The live ones run at `crabtalk/<name>`, such as [crabtalk/aeo](https://crabtalk.ai/crabtalk/aeo).

## Use one

Connect your AI to [CrabTalk's MCP server](https://crabtalk.ai/docs/platform/mcp) and ask for what you need, or call an app from a terminal with [`crab`](https://crabtalk.ai/docs/platform/quickstart):

```sh
crab call crabtalk/aeo audit '{"site":"example.com"}'
```

## Deploy your own from source

```sh
git clone https://github.com/crabtalk/apps
cd apps
crab auth login
crab deploy apps/feedback
```

`crab deploy` builds the app, installs the Rust tools it needs, and asks for your approval in the browser. Each app's README lists the keys and settings it takes. AEO, Analytics, Docs and Watch need a Pro plan: their tools declare more per call than Free allows.

To try one on your own computer first, start the local node with `crab node start -d`, then run `crab --context node deploy apps/feedback`.

## Work on an app

Each folder in `apps/` is a Rust crate with a `crab.toml` beside it. The runtime, the `crab` command and the libraries they use are in [crabtalk/crabtalk](https://github.com/crabtalk/crabtalk).

```sh
cargo nextest run -p crab-aeo
cargo clippy -p crab-aeo
```

The tests build an app's image, which needs the `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`.

## License

[Apache-2.0](LICENSE)
