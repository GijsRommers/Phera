# The release is trained with an application of its own

- Date: 2026-12-27
- Area: Speed and method
- Decided by: Measurement

## Decision

The release build is trained with `.github/training`, a web application
written for it, next to the benchmark scripts. It has the parts most PHP
applications have: a container, middleware, a small model layer over SQLite,
templates, validation, sessions, events, dates, a theme with global functions
and hooks, and a page that plans work with ordinary objects. It holds no code
and no names of a framework or of an application that Phera is measured with.

- `train-web.py` asks for its pages in the three ways Phera serves an
  application, and checks every status.
- The benchmark scripts also run once while an object with a destructor lives
  (`held.php`). Phera has separate loops for that, which no training reached.
- The pages count four times in the profile. The benchmark loops run so often
  that the compiler otherwise takes the code of the pages for cold.
- LLVM makes only cold code smaller (`-pgso-cold-code-only-for-instr-pgo`).
  The broader profile crosses its limit for a large program (12,500 blocks),
  past which it shrinks hot code too: `bench-fib` took 4.7% more instructions.

## Measured

User cycles for each request, against the release recipe before this change,
median of 3. None of these pages is part of the training.

| Page | Before | After | Change |
| --- | ---: | ---: | ---: |
| Laravel, list of 50 rows | 73,577k | 64,586k | -12.2% |
| Laravel, one row | 11,304k | 10,513k | -7.0% |
| Symfony, ping | 1,919k | 1,709k | -11.0% |
| Symfony, products | 2,539k | 2,322k | -8.6% |
| Twig | 9,829k | 8,245k | -16.1% |
| WordPress | 15,632k | 14,299k | -8.5% |

Training with these Laravel and Symfony pages themselves shows what is within
reach. The own application gets 49% to 59% of that on the four pages.

The CLI benchmarks take between 4.1% fewer and 1.9% more instructions.

## Rejected

- Training with Laravel or Symfony. The measured pages would then say nothing
  about other applications.
- More rounds instead of a weight. More rounds only take longer.
- The broader profile with LLVM's own limits: `bench-fib` +4.7% and
  `bench-function-array` +2.1% instructions, and no faster pages.
- Raising LLVM's limits for a large and a huge program to 100,000 blocks. The
  pages gain as much, but `bench-arithmetic` takes 3.3% more instructions.
