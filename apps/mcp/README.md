# Kuotes MCP server

Build the stdio server with `cargo build -p kuotes-mcp` from the repository root. Run the Kuotes HTTP API before connecting an MCP client, then set the client's MCP command to the absolute path of `target/debug/kuotes-mcp`.

The server connects to `http://127.0.0.1:3000` by default. Set `KUOTES_API_URL` in the MCP process environment to point at a different API base URL. For a remote API, use HTTPS when configuring edits. Give trusted editing sessions the same `KUOTES_EDIT_TOKEN` as the API using your client's environment or secret configuration. Read-only sessions need only the API URL when using a non-default address.

| Tool | Operation |
| --- | --- |
| `random_quote` | Fetch a random quote and its reference |
| `list_quotes` | Fetch the collection with references |
| `get_quote` | Fetch a quote by reference |
| `get_download_url` | Fetch the public JSON download URL |
| `create_quote` | Add a quote with text and author |
| `update_quote` | Edit supported fields by reference |
| `delete_quote` | Remove the quote at a reference |

The reference sits beside the quote in tool results. The quote itself contains `quote`, `author`, `notes`, `date_added` and `category`. The API sets the creation date. Omit fields to preserve them on update, or pass null to clear notes or category. Keep the latest reference after changing a quote's text or author.
