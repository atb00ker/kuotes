# Requirements

| Issue | Requirement |
| --- | --- |
| #2 | Keep the Kindle CLI, fonts and CSV format working under `apps/kindle`. Verify bulk generation, ad-hoc generation and rotation in an isolated copy. |
| #3 | Serve random, individual and list reads as public JSON. |
| #4 | Require the environment bearer token to create, update or delete records. Missing configuration disables writes. |
| #5 | Return a public URL for a complete JSON attachment. |
| #6 | Expose the same reads, edits and download link over MCP. |
| #7 | Select JSON, SQLite or PostgreSQL at startup. JSON and SQLite work with local files. |
| #8 | Use one PostgreSQL application table with exactly five columns. |

Each store supports the same five fields. Quote text and author are nonblank. Notes and category can be null. The service sets the UTC creation date and preserves it on edit. The built-in category list includes `political` and can be extended through configuration.

The Kindle app still accepts a missing CSV speaker. Existing CSV data stays separate from the service. If importing it manually, use the text as `quote` and supply an `author`. This version serves a backend with no frontend or account registration.
