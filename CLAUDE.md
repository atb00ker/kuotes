# Development Guidance

Before starting a substantial task, check the current [DotMCP development working agreement](https://github.com/atb00ker/dotmcp/blob/main/development/CLAUDE.md) and its linked rules and skills on the default branch. Follow the guidance relevant to the task alongside the user’s latest instructions and this repository’s instructions. If DotMCP is unavailable, use the owner’s reviewed brief and local guidance, and report the access limitation.

## Workspace and verification

- `apps/api` owns the HTTP contract and selects a store from the runtime configuration.
- `packages/database` owns PostgreSQL and SQLite connections, the schema and JSON-file persistence.
- `apps/mcp` is a local stdio client for the API. See its README for connection settings.
- `apps/kindle` is the standalone Python generator.
- Run `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` and `cargo test --locked --workspace`.
- Build the workspace and run `python3 scripts/smoke.py` to exercise JSON and SQLite through HTTP. Set `KUOTES_TEST_POSTGRES_URL` to a disposable empty database to exercise PostgreSQL as well.
- Run `python3 scripts/smoke-mcp.py target/debug/kuotes-api target/debug/kuotes-mcp` to exercise the MCP protocol and HTTP interoperability.
- Set `git config --local core.hooksPath hooks` to enable the push safeguard. Use the DotMCP shipping workflow for verified merges.
