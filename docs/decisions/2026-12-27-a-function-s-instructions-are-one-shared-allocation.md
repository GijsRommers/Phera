# A function's instructions are one shared allocation

- Date: 2026-12-27
- Area: speed
- Decided by: Design

Every call and every return makes Tier 1 go on in other instructions. It found
them through a pointer to a `Vec`, and the `Vec` through its own pointer: two
loads that wait for each other before the first instruction can be read.

- The compiler still builds a function in a `Vec`. `Code::finish` then moves
  the instructions into one `Arc<[Instruction]>`. The compiler and the decoder
  of an image call it when a function is complete.
- `FunctionFacts` holds that address and length itself, so a switch reads one
  record and then the instructions. The plan of compiled sequences, which only
  a guarded call of a built-in needs, is in `ColdFacts`.
- The record stays 64 bytes. The eight bytes come from three fields that said
  the same thing twice or had room to spare: the declared return type is a mask
  with one value for "none", the shape is the bit in `call_flags` that was
  there already, and where Tier 2 may take over is one byte that Tier 1
  compares once instead of three times.

- Rejected: a separate column of addresses and lengths. A switch needs the rest
  of the record too, so it would read two cache lines instead of one.
- Rejected: `Arc<[Instruction]>` while compiling. The passes add instructions
  and would copy the function each time.
