# A loop and its calls are one native body

- Date: 2026-12-31
- Area: Speed and method
- Decided by: Design

## Decision

The runtime JIT compiles a loop that calls PHP functions together with the
bytecode of all those functions, as one body. There is no native call between
them and no frame. The body works on copies of the registers and declared
properties, and nothing changes for PHP until it stops.

What it cannot do is left to the VM. Inside a call that means the state from
before the outermost call: the VM makes that call from its beginning, with its
own warnings, exceptions and backtraces. Calls that were finished earlier in the
same round stay done.

The body holds no class, function number or address that belongs to a request.
Every entry proves again which registers hold the same object, which function
each call reaches, and the slot, type and visibility of each property.

A package keeps the regions that it had. The kinds of values, which this relies
on, are only known while the program runs.

## Why

A region had room for one call. A loop with two calls ran in Tier 2, where each
call costs about 30 cycles, although the functions did almost nothing.

## Measured

Release builds with fat LTO and without a profile, on one x86-64 machine. A loop
of three million rounds, in million cycles, with the change before this one and
with it.

| Calls of a method in a round | before | now |
| --- | ---: | ---: |
| 1 | 38.9 | 25.4 |
| 2 | 222.8 | 30.0 |
| 4 | 412.5 | 39.0 |
| 6 | 597.9 | 51.9 |

`bench-methods` goes from 77.1 to 45.0 million cycles.

## Rejected

- Building the frames of the callees when native code stops inside one. That
  needs every register and the call record of each depth at each exit, for
  something that runs once.
- Keeping the class or the number of a function in the body. A worker keeps its
  native code between requests, and those numbers may name something else then.
- One body for values of several kinds. It would test the kind at each use. A
  body for the kinds found at entry, made again when they change, does not.
