# Included files are noted by number

- Date: 2027-01-02
- Area: Speed and method
- Decided by: Claude (design), approved by the plan's orchestrator

## Decision

The files that a request ran are a set of path numbers, next to the list that
`get_included_files()` shows. A path gets its number when a file is first
compiled from it, like the names of classes and methods, and every revision of
the file has the same one. Code from a stream has no number and is compared by
its path. So an `include` no longer hashes the path to look for it and then
again to add it.

An autoload carries one string for the class name: what it was asked for, what
the autoloader gets, and what keeps the same class from being loaded twice at
once.

## Turned down

- **Keeping the records of a file's functions as the last request left them**:
  each load writes them again, mostly with what is there. Leaving that out
  gained 0.3% to 0.8% on three frameworks, and everything that changes such a
  record would have to say so.
- **Remembering where a class name led**: see
  [autoloaders run as ordinary frames](2027-01-01-autoloaders-run-as-ordinary-frames.md).

What is left of a load is mostly waiting for memory: the worker's table of
paths, the compiled file and the linked class.
