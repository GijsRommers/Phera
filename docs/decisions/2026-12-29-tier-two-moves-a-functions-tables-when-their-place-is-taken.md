# Tier 2 moves a function's tables when their place is taken

2026-12-29

Tier 2 keeps the tables of four functions at hand (`OopTables`): their
literals, property sites and method sites. A function's place there was its
number modulo four, and nothing else.

A caller and its callee with the same place then took turns: each call loaded
the callee's tables over the caller's, and each return loaded the caller's
again. That happens to one pair in four, and depends on how many functions the
file declares between them. A loop that calls a small getter took 975
instructions a round, and 1,220 when exactly three functions stood between the
two.

A function whose place is taken now goes to one of the other three entries, in
turn, and is found there by a search. The same loop takes 1,002 instructions
in that case, and 971 in the others.

- **More entries** would make the collision rarer, not cheaper, and each entry
  is 128 bytes that a run of Tier 2 fills when it starts.
- **Always searching** costs every first use in a frame about 40 instructions.
- **Returning the entry's number from the search** made plain number loops 5%
  slower: the compiler then kept it in a register that the loop needs. The
  search leaves it in the table instead.
