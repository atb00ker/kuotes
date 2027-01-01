# Kuotes Features

Kuotes has two independent uses. Anyone can read a public quote collection. Only a bearer-token holder can change it. A separate offline tool produces Kindle covers from local text. It requires neither an account nor a running service. There is no hosted editor or registration flow.

Supported describes behavior present in the reviewed revision. Required identifies approved work that remains. Open questions are outside those commitments.

## Feature Index

| ID | Area | Outcome | Status |
| --- | --- | --- | --- |
| [F-001](#f-001-browse-every-quote) | Public collection | Browse every quote | Supported |
| [F-002](#f-002-read-one-record-by-reference) | Public collection | Read one record by reference | Supported |
| [F-003](#f-003-read-a-random-quote) | Public collection | Read a random quote | Supported |
| [F-004](#f-004-download-a-portable-collection) | Public collection | Download a portable collection | Supported |
| [F-005](#f-005-authorize-changes) | Editing | Authorize changes | Supported |
| [F-006](#f-006-create-a-unique-quotation) | Editing | Create a unique quotation | Supported |
| [F-007](#f-007-edit-without-losing-omitted-values) | Editing | Edit without losing omitted values | Supported |
| [F-008](#f-008-delete-a-quotation) | Editing | Delete a quotation | Supported |
| [F-009](#f-009-operate-through-mcp) | Integrations | Operate through MCP | Supported |
| [F-010](#f-010-choose-durable-storage) | Integrations | Choose durable storage | Supported |
| [F-011](#f-011-bound-incomplete-requests) | Integrations | Bound incomplete requests | Required |
| [F-012](#f-012-generate-covers-in-batches) | Kindle covers | Generate covers in batches | Supported |
| [F-013](#f-013-compose-one-cover) | Kindle covers | Compose one cover | Supported |
| [F-014](#f-014-rotate-generated-covers) | Kindle covers | Rotate generated covers | Supported |

## Public collection

### F-001 Browse every quote

**Supported.** Listen on 127.0.0.1:3000 by default. Invalid listener configuration prevents startup. A public list returns a JSON array. Each record exposes exactly quote, author, notes, category and date_added. Notes and category may be null. Everything in the collection, including notes, is public. The health check returns 204 separately from collection reads.

**Acceptance.** A new empty store returns an empty list. After an editor adds a record without notes or a category, both keys appear with null values.

### F-002 Read one record by reference

**Supported.** Identify a record by its exact text and author. Encode the compact UTF-8 JSON pair [quote, author] using literal Unicode, JSON escaping and URL-safe Base64 without padding. Single-record responses expose the reference in X-Quote-Reference. Malformed or absent references resolve to no record.

**Acceptance.** Look up a quote containing punctuation and non-ASCII characters by its returned reference. A missing pair returns 404, never the first matching author.

### F-003 Read a random quote

**Supported.** Select a record from the current collection for each call. There is no promise of a new result on consecutive reads.

**Acceptance.** An empty collection returns 404. A collection with only one entry returns that entry on every call.

### F-004 Download a portable collection

**Supported.** Give any reader a public link to the complete JSON array as an attachment named quotes.json. Use the configured public origin or derive it from the listener. The link identifies a live export, without a private edit credential.

**Acceptance.** Follow the link without authentication after adding a quote. The downloaded five-field entries match the public list, including nulls.

## Editing

### F-005 Authorize changes

**Supported.** Use the server's KUOTES_EDIT_TOKEN for create, edit and delete. With no configured token edits are disabled. Missing or invalid bearer credentials receive 401. Public reading remains available.

**Acceptance.** Try a deletion without authorization. The same record remains retrievable and no secret is echoed in the failure.

### F-006 Create a unique quotation

**Supported.** Require nonblank quote and author, at most 2048 and 256 UTF-8 bytes respectively. Notes allow at most 8192 bytes. Reject null characters in those strings, unknown fields, client dates and unconfigured categories. Always offer political plus comma-separated configured categories. Trim configured category names. Match submitted categories exactly, including case and spaces. Preserve nonblank text as submitted. Bound the request body to 32 KiB. Set the creation date as YYYY-MM-DD in UTC.

**Acceptance.** A valid create returns 201. A repeated text and author returns 409 while another author may use the text. A 2049-byte quote fails validation with 400.

### F-007 Edit without losing omitted values

**Supported.** An edit preserves omitted fields and the server creation date. Explicit null clears notes or category, never text or author. A new quote or author changes the reference. Reject invalid or colliding edits without replacing another record.

**Acceptance.** Change only notes, clear category, then rename the author. The original date survives, the old reference stops working and the new reference reads the edited record.

### F-008 Delete a quotation

**Supported.** Remove only the exact addressed pair. Report a successful deletion with a true deleted flag. A missing record yields 404. Application failures carry a JSON error message.

**Acceptance.** Delete one of two authors' versions. The other remains available by reference and in subsequent exports.

## Integrations

### F-009 Operate through MCP

**Supported.** Expose list, random, lookup, download URL, create, update and delete tools over standard input and output. Connect to the configured HTTP or HTTPS API base without embedded credentials. Default to the loopback service on port 3000. The MCP process supplies its own configured edit token to the API for edits.

**Acceptance.** With no MCP token, read and download still work while an edit returns a tool error. After an authorized edit the HTTP reader sees the same value. An omitted field survives an MCP patch.

### F-010 Choose durable storage

**Supported.** At startup select JSON by default, SQLite or PostgreSQL. The JSON file defaults to quotes.json with an existing parent directory. SQLite defaults to `sqlite://quotes.db?mode=rwc`. Fail startup if storage cannot be initialized. Stop before copying file stores, restore to a separate path and verify before switching. Use native backup and restore for PostgreSQL. Supply a database URL for a remote database. PostgreSQL stores the five fields in a single application table. The same validation, references and uniqueness apply across stores.

**Acceptance.** Create two records, restart against the same store and verify dates, nullable fields and reference lookups on each backend. Switching backends does not import Kindle data.

### F-011 Bound incomplete requests

**Required.** Limit outstanding connections and expire requests that never finish sending headers. A slow client must not keep a server slot indefinitely or prevent unrelated readers using the collection.

**Acceptance.** Hold an incomplete request beyond the configured deadline and verify closure. A normal subsequent health check and quote read complete.

## Kindle covers

### F-012 Generate covers in batches

**Supported.** Scan the local data folder for CSV files. Skip blank lines and bare unquoted lines without a comma. Use a quoted quotation for an unsigned row. This limited reader does not guarantee arbitrary CSV dialects. Quoted fields can contain commas and line breaks. Render individual PNGs in the output folder as `<stem>_quote_NNN.png`. Report missing input instead of writing service data.

**Acceptance.** Process two files, including one unsigned quotation. The covers identify their source and the unsigned one needs no invented attribution. No service record is created.

### F-013 Compose one cover

**Supported.** The interactive menu also accepts a single quote and optional speaker. Reject empty input. Reusing the output name overwrites the prior file. Create an ad hoc PNG with a text-derived filename. Fit wrapped text to an 800 by 600 white canvas using high contrast black type, local TrueType fonts when available and fallback fonts otherwise.

**Acceptance.** Enter a long quotation. It wraps without a CSV file. At the minimum font size excessive text can still overflow. An invalid menu choice lets the operator try again.

### F-014 Rotate generated covers

**Supported.** The rotation option overwrites PNG, JPG, JPEG, BMP and TIFF images case-insensitively in place after a half turn. Report missing output and continue past corrupt images. Exiting the menu requires no upload, synchronization or device connection.

**Acceptance.** Apply rotation twice to a PNG. Its orientation returns to the original and no second copy is needed.

## Open Questions

Direct protection is unverified. Whether to require a limiting proxy or enforce limits within the service is undecided. The exact incomplete-request timeout and connection budget remain operational choices. There is no automatic CSV migration. A manual import must supply an author for unsigned text.
