# Small native functions get a restartable direct form: Rust locals, Rust arguments, and the canonical call when anything could be seen

- Date: 2026-12-06
- Area: Speed and method
- Decided by: Design

## Decision

- **A second, direct form for small pure functions.** Next to its
  canonical body, `phera-native-gen` gives a function a direct form
  `fast_u{unit}_f{ordinal}(ctx, f, this, depth, a0, ..) -> Option<Value>`
  when every instruction it can run is one that PHP code cannot observe:
  moves, literals and unit constants, operators that raise nothing, casts
  to scalars, forward branches, `switch` over literal cases, `$this`,
  property and array-element reads (`isset`, `??` and `empty` included),
  type checks of parameters and of the return value, default parameters,
  and calls of functions, methods (`$this->`, `$object->`) and static
  methods (`self::`, `parent::`, `Class::`) that have a direct form too
  (`DirectSet::build` decides this for the whole build, as a fixpoint). The
  form keeps PHP variables in Rust locals (`Option<Value>`, `None` is
  unset), takes its arguments as Rust arguments and returns its result: no
  `Frame`, no register window, no `Machine::run`.
- **Restart instead of undo.** Every step that could be observed — a
  warning, a conversion, an exception, an uncached property or method
  lookup, a callee that differs from the one the code was generated for, a
  recursion past `MAX_DIRECT_DEPTH` (64) — answers `None` before it is
  taken. The form has changed nothing anybody can see by then, so its
  caller makes the same call the canonical way, from the start. Backtraces,
  exception lines, `static::`, visibility, references, copy-on-write and
  destructor order are therefore always the interpreter's own; no shadow
  frames or lazy frame materialisation are needed. The guarded loop (a live
  object has a destructor) never runs a direct form.
- **Where direct forms are entered.** A canonical body tries the direct
  form before a call whose callee it knows statically (`CallDirect`,
  `CallMethod`, `InitStaticCall` + sends + `Call`), checking at run time
  that the callee really is that body (`direct_method` / `direct_static` /
  `direct_function` compare the canonical body's address, after the VM's
  own method-site and static-site records). A canonical body that has a
  direct form also tries it on entry (`resume == 0`), so calls from the
  interpreter, from Tier 2 or from a site whose record missed still run
  the Rust form.
- **Tier 2 keeps its functions.** A direct call leaves a callee Tier 2
  runs (recursion such as `fib`) to Tier 2, as the canonical call does:
  Tier 2's typed loop beat the direct form there (43 ms against 52 ms on
  bench-fib). `defers_to_fast_tier` stays `true`.
- **A restart budget per form.** A restart costs the work the form did
  before it, done again canonically. Each form has a `Restarts` tally
  (`AtomicU32`, relaxed loads and stores): a restart adds 2, a finished
  call takes 1 off, and at 256 the form turns itself off for the rest of
  the process. A recursion past the depth bound turns it off at once.
- **A property read resolves on a site miss.** When the property site
  describes another class than the receiver's (a subclass redeclaring
  `$keyType`, receivers of several classes), `direct_prop_resolve` looks
  the property up in the receiver's class and reads it when it is a plain
  readable declared property visible from the method's class; only
  anything else restarts. With restarts on a miss, Laravel-style getters
  restarted on a third of their calls and turned themselves off.
- **Abstract methods have no body for call targets.** `ProjectIndex`
  resolved `$this->getTable()` inside an abstract `Model` to the abstract
  declaration, whose body is `return null`. Every canonical call then
  failed its expectation check, and `qualifyColumn` restarted its direct
  form twice per call. An abstract declaration now resolves to no body.
- **Switch dispatch is shared.** The literal-`switch` finders moved to
  `crates/native-gen/src/switches.rs`; the canonical body and the direct
  form each write their own `match`. A direct form returns a literal
  (`return 'x';`) without the register the bytecode loads it into, so a
  50-arm `switch` of `return` statements does not keep 50 locals alive.

## Why

A6 left two costs on every compiled call: the VM's frame (push, register
window, argument copies, return through `return_nested`) and the
per-instruction helper calls on registers in that frame. The direct form
removes both for the small getters, predicates and helpers that framework
code calls most, without any new mechanism for exceptions or traces: a
form that cannot finish unseen does not start the visible part.

Release builds on an M-series Mac, `phera build --native --lto fat` of the
nine `benchmarks/bench-*.php` scripts plus the 50-arm `switch` probe and
the cross-file OOP benchmark (Laravel-style `Model` getters across four
files). Median of 9 runs, runners interleaved per round, the machine shared
with other work (load 5-6); every run's output equals PHP 8.5's.

Wall time (ms):

| script | interpreted | native A6 | native A7 | PHP 8.5 `-n` |
| --- | ---: | ---: | ---: | ---: |
| framework-patterns | 245 | 203 | **186** | 126 |
| calls | 181 | 175 | **162** | 102 |
| methods | 149 | 150 | 149 | 243 |
| objects | 52 | 52 | 52 | 88 |
| properties | 37 | 36 | 36 | 58 |
| closures | 157 | 159 | 160 | 87 |
| exceptions | 122 | 124 | 123 | 74 |
| natives | 58 | 56 | 56 | 63 |
| fib | 42 | 42 | 42 | 72 |
| 50-arm `switch` | 139 | 146 | 145 | 52 |
| cross-file OOP | 332 | 248 | 250 | 129 |

Instructions retired and cycles (`/usr/bin/time -l`, lowest of 5), which
the shared machine disturbs far less than wall time:

| script | native A6 | native A7 | change |
| --- | ---: | ---: | ---: |
| framework-patterns | 5.026 Gi / 0.770 Gc | 4.593 Gi / 0.715 Gc | -8.6% / -7.2% |
| calls | 3.928 Gi / 0.680 Gc | 3.671 Gi / 0.629 Gc | -6.5% / -7.6% |
| methods, objects, properties, closures, exceptions, natives, fib, `switch` | | | 0.0% / within ±0.8% |
| cross-file OOP | 5.088 Gi / 0.984 Gc | 5.177 Gi / 0.989 Gc | +1.7% / +0.5% |

The build has 30 direct forms and 28 call sites that try one (15 method,
5 static, 8 function calls). The Tier-2 scripts (methods, objects,
properties, closures, fib) run as before: their hot functions are Tier 2's.
The cross-file OOP benchmark calls getters on receivers of alternating
classes. An instrumented build counted no restarts there any more, so its
remaining +1.7% instructions are the cost of trying: attempts that the
method-site record turns down before the canonical call, and entry
wrappers. Before `direct_prop_resolve` and the abstract-method fix it was
+4.1%.

Code size (`nm`, distance to the next symbol):

| | native A6 | native A7 |
| --- | ---: | ---: |
| canonical bodies (`phera_aot_u*`) | 78 symbols, 91,100 B | 87 symbols, 142,760 B |
| direct forms (`fast_u*`) | - | 18 symbols, 41,000 B |
| largest direct form (`Unit::get`, 50-arm `switch`) | - | 17,284 B |
| whole `__text` | 33,753,680 B | 33,900,624 B |

The canonical bodies grow because the optimizer inlines small direct forms
into the call sites that try them (bench-calls' `run` +6.5 KB); 12 direct
forms have no symbol of their own for the same reason. `Unit::get`'s
direct form was 33.9 KB before literal returns stopped using a register
and a `switch` with a default stopped keeping its comparison chain.

## Turned down

- Lazy frames (`ShadowFrame`, `direct_frames`) materialised on demand for
  `debug_backtrace()` and exceptions: restarting gives exact traces with no
  bookkeeping on the fast path, and a function that throws or warns is not
  one that gains from skipping its frame.
- Unboxed scalar locals (`i64`/`f64` registers proven by type): not in this
  change. Locals are `Option<Value>`; the integer arms of `direct::binary`
  are inline, the rest calls `plain_binary`.
- Running direct forms in place of Tier 2 (`defers_to_fast_tier: false`):
  slower on bench-fib, above.
