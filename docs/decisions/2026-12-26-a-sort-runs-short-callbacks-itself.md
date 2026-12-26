# A sort runs short callbacks itself

- Date: 2026-12-26
- Area: speed
- Decided by: Design

`usort($rows, fn ($a, $b) => $a['k'] <=> $b['k'])` cost about 2,090 instructions
per comparison (PHP: 720). The callback's body is five instructions. The rest
went into leaving its frame, stepping the sort and entering the frame again, and
into `<=>`, which took the general way even for two integers.

- A callback is short when it has at most 64 instructions, no loop, and only
  instructions that leave nothing beside the frame's registers. The function
  remembers the answer in two bits.
- The step of the built-in runs a short body itself, element after element, in
  the frame that is there. A sort has a loop of its own for this, because it makes
  many more calls than it has elements.
- The frame stays a real one. Where the body needs more (a call that gets a frame,
  a warning, a value to convert), the interpreter loop goes on at that
  instruction, and nothing is done twice.
- `Machine::run` is not touched. The debugger and the instruction counter still
  see every instruction, because short bodies are not run this way for them.
- `usort($names, 'strcmp')` and `'strcasecmp'` on strings call no PHP code, and the
  order is total, so nobody can see the comparisons. Such a sort is one plain sort.
- `<=>` on two integers, two floats or two strings has a direct answer. A string
  whose first byte comes after `9` cannot be a number, so two strings are mostly
  compared by their bytes right away.

- Rejected: writing PHP's sort a second time without `async`. It would have to make
  the same comparisons as the first one forever. A comparison with an empty
  callback now costs about 550 instructions in all (PHP: 440), so there is little
  to gain.
- Rejected: recognising more bodies by their shape. That is still done for the
  shortest ones, but each shape is one more rule, and most callbacks fit none.
