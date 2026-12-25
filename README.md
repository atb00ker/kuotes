<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<img src="docs/brand/logo/svg/kuotes-icon.svg" width="88" height="88" alt="" />

# Kuotes

[![Code quality](https://github.com/atb00ker/kuotes/actions/workflows/code-quality.yml/badge.svg)](https://github.com/atb00ker/kuotes/actions/workflows/code-quality.yml)
[![License](https://img.shields.io/github/license/atb00ker/kuotes)](LICENSE)

</div>

Kuotes serves an editable quote collection over HTTP and MCP. It also includes the offline Kindle cover generator.

| Component | Purpose |
| --- | --- |
| [HTTP API](docs/api.md) | Read quotes, edit with a bearer token, and download the collection |
| `packages/database` | Shared quote persistence and database connections |
| [MCP server](apps/mcp/README.md) | Use the same API from a local MCP client |
| [Kindle generator](apps/kindle/README.md) | Generate and rotate cover images from CSV files or interactive input |
| [Data on the server](docs/server-data.md) | Every stored field and who can read it |
| [Product requirements](docs/product/requirements.md) | Quote fields, storage choices and compatibility requirements |
| [Brand kit](docs/brand/README.md) | Logo, icons, colours and usage rules |

## Quick start

Use the Rust toolchain in `rust-toolchain.toml`. From the repository root:

```sh
mkdir -p .run
KUOTES_JSON_PATH=.run/quotes.json cargo run --locked -p kuotes-api
curl http://127.0.0.1:3000/quotes
```

This starts with an empty JSON collection and public reads. Set `KUOTES_EDIT_TOKEN` in the API process environment to enable edits. See [setup and deployment](docs/setup.md) for SQLite, PostgreSQL, backups and containers.

For the Kindle app, run `pip install .` and `python src/main.py` from `apps/kindle`. Place local CSV files in `apps/kindle/data/`. Generated images go to `apps/kindle/output/`.

See [development guidance](CLAUDE.md) for verification commands and [template provenance](docs/template/README.md) for the RustInit import.

## License

[MIT](LICENSE). The Kuotes™ name and logo are trademarks of this project and are not covered by the license. See [TRADEMARKS.md](TRADEMARKS.md) before using them anywhere else.
