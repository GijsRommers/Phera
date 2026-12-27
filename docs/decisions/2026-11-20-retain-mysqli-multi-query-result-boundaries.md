# Retain mysqli multi-query result boundaries

- Date: 2026-11-20
- Area: Scope and compatibility
- Decided by: Design

## Decision

Buffer `mysqli_multi_query()` results.

## Why

`mysqli_more_results()` reads the flag even before PHP fetches the first row.
The server sends that flag after the last row, so without a buffer the answer
would have to read the rest of the current result first.

## Turned down

Guessing the number of result sets from the SQL text or delivering the next
statement's error while the script is still reading the preceding result.
