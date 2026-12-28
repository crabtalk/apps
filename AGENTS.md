# Scope

- An app here shows one use case built on CrabTalk, end to end. Its tools answer the questions that use case asks; a feature joins when the use case needs it.
- One folder per app in `apps/`, each a workspace member with its `crab.toml`, `README.md`, `migrations/` and `tests/`.
- The runtime, the `crab` command and the libraries come from crates.io at the versions in the root `Cargo.toml`. Their source is https://github.com/crabtalk/crabtalk.

# Tools

- Every tool agents call declares one to three `prompt`s, each what a person asks their agent, naming neither the tool, the service nor CrabTalk; the service page copies each with the tool's address and CrabTalk's setup link.
- Every public or anonymous tool has a `catalog` job. Private tools and cron and webhook handlers have none.

# Data

- A deployed app's storage is production data. Never edit a migration that has been deployed; add the next one.
- The `id` in a `crab.toml` names the running deployment. Keep it.

# Documentation

- Follow [README-guide.md](README-guide.md) when writing or changing an app's README. These READMEs appear on crabtalk.ai and in MCP.
- Source links target `main`.
- Update the README, `LIBRARY.md` and skills in the same change as the tools, credentials, variables or paths they describe, and check examples against the implementation.

# Checks

- `cargo fmt --check`, `cargo clippy -p <package>` and `cargo nextest run -p <package>` before finishing.
- Before publishing, size each tool's budget with [`crab budget bench`](https://crabtalk.ai/docs/platform/bench) on its largest supported input.
- A test never caps wall-clock time.
- Run `crab` by hand only with `HOME` set to a temporary directory and `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_RUNTIME_DIR` unset.
