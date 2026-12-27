# Phera speaks MySQL itself

- Date: 2026-12-27
- Area: Speed and method
- Decided by: Design

## Decision

PDO and mysqli use Phera's own MySQL client, `drivers/mysql/wire`, in place of
`mysql_async`. A row goes from the received packet straight into PHP values.
The names of a column stay in the packets that described it, and a statement
that runs again with the same columns keeps them.

## Why

`mysql_async` made a value of its own for each cell, a column object for each
column of each result and a vector for each packet, which Phera then turned
into PHP values. An Eloquent query for one row with a native prepared statement
took 190,000 instructions with it, PHP takes 174,000, and the own client 107,000.

The client also has what PHP code can see and the library hid: the character
set number that logs in, the zero-fill flag and display length of a number,
the state of the session after each reply, and a server that asks for a file.

## Turned down

Patching the library: its row and column types are part of its interface, so
the conversions would have stayed.
