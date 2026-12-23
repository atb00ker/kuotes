# Data on the Server

What a Kuotes server stores, field by field, and who can read it. This page follows the code as of December 2026.

Everything it stores is meant to be public. There are no accounts and nothing is encrypted.

## Fields

The collection is one JSON file or one table (`quotes`) in SQLite or PostgreSQL. The fields are the same.

| Field | Content | Who reads it |
| --- | --- | --- |
| `quote` | The text | Everybody who reaches the server |
| `author` | Who said it | Everybody |
| `notes` | Optional notes | Everybody. Do not write anything private here |
| `date_added` | The day it was added | Everybody |
| `category` | Optional category | Everybody |

`GET /quotes/download.json` gives the whole collection to anybody.

## What Is Not Stored

- The edit token. It comes from `KUOTES_EDIT_TOKEN` and stays in memory.
- Who added or changed a quote, and who reads one. The server has no request log. A proxy in front of it can have one.

## Where End-to-End Encryption Does Not Apply

| Case | Why |
| --- | --- |
| Quotes | They are public, so there is nobody to hide them from |
| Edit token | The server compares it with the one in a request |

## Copies

A [backup](./setup.md#backup-and-restore) holds the same public data. It has no secrets.

## Differences From the Design

None found.
