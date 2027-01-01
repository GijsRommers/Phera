# How often a script is observed for the automatic checkpoint

- Date: 2027-01-01
- Area: Server and requests
- Decided by: Claude (design), asked for by the plan's orchestrator

## Decision

Finding out how far a script does the same in every request makes that one
request many times slower. It must stay a cost that is paid once.

- **A worker remembers 64 scripts and keeps the checkpoints of 8.** The least
  recently used one goes first. Before this, a worker had one, and two scripts
  requested in turn were observed at every request.
- **That a version of a script was observed is remembered longer**, as one bit
  per file revision. More than 64 scripts in turn are observed once each.
- **A checkpoint that is lost is made again, but less and less often.** A file
  that a script asks for can come and go at each request. The first three
  times the next request is observed, as after an edit or while a cache fills.
  After that 1, 3, 7, … up to 1,023 requests pass first. A checkpoint that
  served 32 requests before it was lost starts this again from zero. One that
  made room for another script has its pauses at once.
- **Observed steps count towards the time slice.** After 8,192 of them,
  which take as long as a turn of ordinary code, the worker's other requests
  get theirs. Steps in callbacks of built-in functions count too.

## Why eight

A checkpoint of CodeIgniter, CakePHP, Mezzio, Slim or WordPress takes 1 to
1.5 MB, next to the 36 to 46 MB that a worker with the application has. So
eight cost up to about 12 MB. Symfony and Laravel are not counted here: their
adapters end the request's observation and make a snapshot of their own.

## Turned down

- **Never observing a script again after a lost checkpoint**: a cache that
  fills in the first requests after a deployment would cost the checkpoint
  until the worker stops.
- **A limit in bytes**: a checkpoint shares most of its strings, arrays and
  code with the worker, and what it costs alone is only known once it is gone.
