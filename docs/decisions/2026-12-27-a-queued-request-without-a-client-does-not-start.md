# A queued request without a client does not start

- Date: 2026-12-27
- Area: Server and requests
- Decided by: Design

## Decision

A worker runs a limited number of requests at once
(`--max-active-requests`, 32 by default) and the others wait for a place.
A request that had to wait now asks, when it gets its place, whether its
client is still there. If not, PHP does not start for it. A request that
has started always finishes, as
[decided before](2026-11-20-finish-buffered-php-after-disconnect.md).
It works the same over HTTP/1.1 and HTTP/2, for ordinary scripts and for
`Phera\Http\Router`.

## Why

When many clients of a slow page left, the worker still made every page,
and new clients waited for them. PHP-FPM behind nginx and FrankenPHP also
finish what they started; FrankenPHP drops a request whose client leaves
before a PHP thread takes it.

The server already watches the connection of a request that waits, so
this costs nothing for a request that finds a place at once.

## Turned down

Asking the socket before every request starts. That is a system call for
each request, and it misses the ones that wait: they reach the queue
within milliseconds, while their client is still there.

## Not covered

The first 32 requests start at once and all finish. A client that closes
only its sending side counts as gone, as it already did after a flush.

An HTTP/1.1 client that sends its next request before it has the answer
to the last (pipelining) is not watched while the bytes of that next
request wait: then the server cannot tell from the socket whether the
client left. Such requests still run after it did, as before.
