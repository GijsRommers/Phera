# The server compiles at run time only when asked

- Date: 2026-12-30
- Area: Speed and method
- Decided by: Measurement

## Decision

`phera serve` leaves the runtime JIT off unless `PHERA_JIT=1` is set. Scripts
keep it. Compiled code inside a package made by `phera build` runs as before.

The JIT compiles short regions of a function and hands calls, returns and most
writes back to the interpreter. Framework code is mostly calls, so 0.75% of a
Symfony request's cycles ran in compiled code, while 4% to 7% of a Symfony or
Laravel request went into trying to enter it.

## Measured

Requests per second with the profile-guided release build of 46787cf8e, four
workers on four cores, eight clients, no added database delay.

| Page | JIT on | JIT off | Change |
| --- | ---: | ---: | ---: |
| Symfony, ping | 8,829 | 9,853 | +11.6% |
| Symfony, products | 6,518 | 7,237 | +11.0% |
| Laravel, one row | 1,372 | 1,559 | +13.6% |
| Laravel, list | 217 | 240 | +10.6% |
| CakePHP, items | 918 | 1,058 | +15.2% |
| Slim, ping | 8,410 | 8,899 | +5.8% |
| Mezzio, ping | 5,691 | 6,019 | +5.8% |
| Mezzio, items | 5,103 | 4,944 | -3.1% |
| `/plaintext` | 167,889 | 166,640 | -0.7% |
| `/json` | 162,991 | 161,519 | -0.9% |
| `/db` | 51,146 | 52,692 | +3.0% |
| `/fortunes` | 41,207 | 40,373 | -2.0% |

A page that calculates in long loops of integers or floats becomes slower and
is the reason to set `PHERA_JIT=1`.

This is meant to be reversed when whole functions are compiled and the JIT
makes these pages faster than the interpreter does.

## Rejected

- Fewer attempts instead of none. The compiled share is so small that the
  best result is no loss.
- Turning it off for scripts too. The 25 command line benchmarks take 20%
  fewer cycles with it (geometric mean).
