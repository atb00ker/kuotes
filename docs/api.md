# HTTP API

All quote reads and the download are public. Supply `Authorization: Bearer <token>` for POST, PATCH and DELETE. The token comes from the server's `KUOTES_EDIT_TOKEN`. Requests with absent or invalid credentials receive 401.

| Method | Route | Result |
| --- | --- | --- |
| GET | `/health` | 204 when the server is running |
| GET | `/quotes` | Array of quotes, empty if the collection is empty |
| GET | `/quotes/random` | A random quote, or 404 when empty |
| GET | `/quotes/{reference}` | A single quote, or 404 when absent |
| POST | `/quotes` | Created quote with status 201 |
| PATCH | `/quotes/{reference}` | Updated quote with status 200 |
| DELETE | `/quotes/{reference}` | `{"deleted":true}` with status 200 |
| GET | `/quotes/download` | A JSON object containing the public attachment `url` |
| GET | `/quotes/download.json` | A complete JSON array with attachment filename `quotes.json` |

A quote returned by any read has five fields.

```json
{
  "quote": "Example quote",
  "author": "Example author",
  "notes": null,
  "date_added": "2026-01-15",
  "category": "political"
}
```

A reference is the unpadded URL-safe Base64 encoding of the compact UTF-8 JSON array `[quote,author]` (using literal Unicode and standard JSON escapes). Individual quote responses carry the reference in the `X-Quote-Reference` header. Quote text and author uniquely identify the record. A change to either field yields a new reference. The same text can have several authors.

POST requires quote and author. PATCH preserves omitted fields. Set notes or category to null to clear them. The service sets `date_added` when a quote is first added and rejects it in write bodies. Quote text and author have byte limits of 2048 and 256. Notes have a limit of 8192 bytes. The API rejects invalid input with 400, an unknown record with 404 and a duplicate quote and author with 409. Application errors use the JSON shape `{"error":"message"}`.

```sh
curl -i http://127.0.0.1:3000/quotes \
  -H "Authorization: Bearer ${KUOTES_EDIT_TOKEN}" \
  -H 'Content-Type: application/json' \
  --data '{"quote":"Example quote","author":"Example author"}'

curl http://127.0.0.1:3000/quotes/download
curl --remote-name http://127.0.0.1:3000/quotes/download.json
```
