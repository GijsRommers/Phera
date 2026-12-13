# Committed native calls

Use `phera build --native-bodies committed` to opt in. The default `auto`
policy is unchanged. For a large project, collect a representative profile
with `phera serve --record-hot hot.json` and pass `--hot hot.json` to the
build. Committed mode takes up to 400 entries by call count from a recorded
profile. An explicit JSON array selects exactly the listed candidates.
`PHERA_EXPLAIN_NATIVE=1` prints the generation counts.

## Execution

* The VM enters the first generated body with a normal window. Its values
  move to a fixed-size Rust array for the generated blocks. A window that
  contains PHP reference cells stays in the VM.
* Nested calls validate the current target, parameter types, arity, depth
  and cooperative work budget before consuming any caller temporaries.
  They push a regular 16-byte frame with a virtual register base. Its
  receiver, late-bound class and local values live on the Rust stack.
  The VM's method-site cache is shared with generated calls. Same-unit
  direct calls check the loaded entry before using the named Rust symbol.
* On a normal nested return the result is checked, the frame is popped
  and the caller continues. No register window is allocated for that call.
  Array iteration keeps its snapshot in the existing frame side table.
* A miss before entry leaves the entire call untouched. A miss after entry
  restores the suspended frames, including method prefixes, to their
  virtual bases. Only the innermost instruction is pending. Ancestor IPs
  already identify their continuations. This distinction matters for
  writes followed by an exception, callback or warning.
* Synchronous VM steps can run directly after restoring the outer window.
  The VM handles async work, exception propagation, finally continuations,
  observable destructor ordering and operations that need a PHP frame.
  This mode does not run stack-local bodies while destructors are guarded.

The emitter currently limits bodies to 64 registers and 512 instructions.
It excludes top-level code, generators, captures, variable-variable scope,
argument introspection, variadics, by-reference signatures and functions
ineligible for normal native lowering. Calls with complex sends use the VM
binder. The Rust recursion bound is separate from PHP's call depth limit.

## Measurement

Set `PHERA_DISABLE_NATIVE=1` when launching the generated executable to
install an empty registry for an interpreter control with the same embedded
image and binary layout. The switch is checked only at startup.

Measure generated CPU share separately from throughput. During steady
traffic, record the worker, then run the included analysis script.

```sh
perf record -e instructions:u -c 200003 -p "$worker_pid" -- sleep 10
python3 crates/native-gen/generated_share.py perf.data
```

This estimates exclusive instruction share by symbol. It includes inlined
helpers in the enclosing generated body and excludes out-of-line VM and
extension helpers. It is independent of the fraction of PHP calls selected
by the profile.
