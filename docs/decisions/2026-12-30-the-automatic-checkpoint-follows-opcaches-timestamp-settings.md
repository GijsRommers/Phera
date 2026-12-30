# The automatic checkpoint follows opcache's timestamp settings

- Date: 2026-12-30
- Area: Server and requests
- Decided by: Claude (design), approved by the plan's orchestrator

## Decision

A worker starts an ordinary script from its automatic checkpoint under the
same rules as opcache uses a compiled file (`crates/runtime/src/prefix.rs`):

- `opcache.validate_timestamps=0`: the checkpoint is made and used, and the
  included files are never looked at again.
- `opcache.validate_timestamps=1`: the files and their directories are looked
  at once per `opcache.revalidate_freq` (2 seconds), and in every request
  with `opcache.revalidate_path=1` or an interval of 0.
- What the script itself asked the filesystem (`file_exists`, `realpath`, a
  relative include's missing candidates) is checked before every fork,
  whatever the settings.
- When a check fails, the request runs from the top. The worker's code cache
  then looks at each file by the same settings, and keeps its resolved paths:
  a new `flag` file must not make an edited file show before its interval
  ends (with `validate_timestamps=0`: ever), as in PHP. A request that ran an
  edited file's first code keeps no checkpoint, and the next one tries again.
- Without timestamps but with `opcache.revalidate_path=1` there is no
  checkpoint: only an ordinary include can look a path up again.

With checks on, an edited file can show up to `opcache.revalidate_freq`
seconds later. PHP does the same, and so did Phera's ordinary includes. The
test `an_edited_file_shows_when_opcache_shows_it` compares both with PHP.

## Why

The checkpoint was off with `validate_timestamps=0`, which many production
servers set, for no recorded reason. Those servers ran every request from the
top. With checks on, it looked at every file in every request, which PHP does
not do.
