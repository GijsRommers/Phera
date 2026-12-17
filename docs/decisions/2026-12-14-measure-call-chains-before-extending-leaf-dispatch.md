# Measure complete call chains before extending leaf dispatch

- Date: 2026-12-14
- Area: Speed and method
- Decided by: Design

## Decision

Keep the existing VM and generated call paths. The Stage 13B experiment
required evidence for removing at least one in five PHP frames before adding
a second evaluator. The measured multi-hop pool fell short even when we
ignored site misses. Keep the forwarding, unwind, frame-limit and snapshot
tests for any future attempt.

## Why

On `2070ee26`, trace one warmed, preloaded Chirper request. Record
`CallStack::push`, returns and detachments, plus the function and IP when
Tier 1 fetches an instruction. Count `finish_leaf` and the separate
frameless method and closure completions once each. The snapshot resumes
with an existing script frame. Exclude that frame from the push count.
The request made **32,316 pushes** and **10,065 leaf completions**.
Counting only executed `Return` instructions misses implicit returns and
calls completed by other paths.

For each push, compute the height of its dynamic subtree on exit. A leaf
has height one. There were 15,836, 6,602, 3,428 and 6,450 pushes at heights
one, two, three and four or more respectively. A deep stack alone tells
little about how many frames can disappear together.

Replay the observed paths bottom up. Admit reads, literal defaults, local
moves, type tests, scalar operations, branches, argument sends, calls to
eligible children and common scalar builtins. Reject magic methods,
captures, generators, reference or variadic signatures, mutations of
shared state, array construction, iteration, unaccounted calls and any
subtree with a rejected child. Bound a recipe to four entered levels and
64 Tier 1 instruction fetches across the subtree. Count each covered
frame once, including the root and terminal frame. A call to an existing
frameless getter contributes no new child frame.

| Candidate set | Pushes | Tier 1 fetches |
| --- | ---: | ---: |
| At least two entered frames, ignoring linkage | 3,919 | 28,229 |
| Same, requiring an immediate link at every entry | 1,836 | 12,641 |
| Including standalone frames, requiring immediate links | 5,308 | 43,424 |
| Including standalone frames, ignoring linkage | 9,059 | 93,954 |

An immediate link means the dispatch that pushed the frame hit the
method site's primary or alternate class and scope, or the static site
returned the same function ID. This deliberately leaves out later pushes
from prepared calls. Counting those requires tracking the pending target
across argument evaluation. Neither the observed paths nor the site hits
prove that every value, type, property and observer guard would succeed.
These are candidate counts. Actual frames eliminated by this change are zero.

## Turned down

- Using all 9,059 paths as evidence for multi-hop fusion. That total
  includes 5,140 standalone frames outside any eligible nested subtree.
  Even lifting both bounds and admitting every direct native and
  unmatched call gives 4,924 frames in nested subtrees, below the 6,464
  needed. Such calls can have observable effects.
- Projecting the interpreter counts onto native code. Generated bodies
  can use direct forms before calling a shared VM helper. An experiment
  targeting standalone reads or prepared calls should measure those
  paths separately in both engines.
