# Property chains read one property at a time, and `implode()` builds short results inline

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A read of a property chain is one read per property.** The compiler
  splits `$m->author->name` into a read of `$m->author` into a temporary
  and a read of `->name` of that temporary (`Compiler::emit_property_reads`),
  as PHP fetches them (`FETCH_OBJ_R` per property). A split falls between
  two named properties in a row; other steps stay in one path, so
  `$this->items[$key]`, `$rows[$i]->name` and `$this->a->b[$k]`'s last part
  (`[Property, Index]`) keep the reads made for them. A `__get` that answers
  the middle of a chain is then entered by the loop like that of any
  one-property read (`PropSite::PROP_MAGIC_GET`), and the next read starts
  from its result. Before, the whole chain was one path that the loop could
  not resume after `__get`, so the VM read it (`read_property_path`).
- **`isset()`, `empty()` and `??` split the same way.** The reads before
  the last are quiet reads (PHP's `FETCH_OBJ_IS`, which asks `__isset` and
  then `__get`); the last keeps its mode.
- **The keys are evaluated first, the temporaries are cleared at once.**
  Every key of the path is evaluated before the first read, as before (and
  as PHP's delayed fetches do), and each temporary is cleared right after
  the read that used it, so an object only it held is destroyed before the
  result is used, as in PHP (`echo $m->temp->n` destroys the temporary
  before the echo).
- **Nullsafe chains name their properties.** `$a?->b->c` used to load each
  written-out name into a register and read it as a dynamic property, which
  the loop's property sites and `__get` entry did not cover; it is now a
  named step.
- **Writes keep their paths.** Assignments, compound assignments,
  increments, `unset()`, references (`&$a->b->c`) and arguments that may be
  passed by reference (`SendPath`) still go through one path with its write
  semantics (indirect modification, by-reference `__get`, errors on null).
- **`implode()` builds short results inline.** `phera_value::StringBuilder`
  writes into the inline buffer of the string it becomes while the bytes
  fit (38), and moves them to a `Vec` past that. The loop's `implode` reads
  each piece once into one (integers through the digit table instead of
  `write!`); the native's synchronous body, which knows the length first,
  builds a short result inline and a long one at its exact size.
- **By-reference sends work inside `foreach`.** A frame whose side table
  holds `foreach` loops (or other state) but no variables made by name
  (`FrameExtras::variables_are_registers`) makes a local a reference in the
  loop for `preg_match($p, $s, $m)` and the like, as the VM's send does
  (which touches no iterator state either).

## Why

The Hades profile of Laravel 13 put `read_property_path` at 10.7% inclusive,
nearly all of `Vm::dispatch`: `$m->author->name` took 16 µs (8.3x PHP),
while `$t = $m->author; $t->name` already stayed in the loop.

Measured against `15f01c401` (instructions and cycles, lowest of five, release
builds, `php -n` 8.5.13 beside it):

| Case | Before | After | PHP 8.5 |
| --- | --- | --- | --- |
| `$m->author->name`, both `__get` (500k reads) | 7.30Gi 1.52Gc | 2.14Gi 0.37Gc | 1.49Gi 0.30Gc |
| `$m->a->b->c->v`, all `__get` (500k) | 11.95Gi 2.42Gc | 3.75Gi 0.64Gc | 2.04Gi 0.39Gc |
| `isset()` and `??` of a `__get` chain (200k each) | 7.86Gi 1.69Gc | 3.16Gi 0.58Gc | 1.62Gi 0.33Gc |
| declared `$o->a->b->c`, `$this->x->a->b->c` (2M) | 2.92Gi 0.46Gc | 2.05Gi 0.28Gc | 1.20Gi 0.24Gc |
| declared `$this->b->name`, `$this->b->items['k']` (2M) | 4.98Gi 0.71Gc | 3.27Gi 0.47Gc | 1.44Gi 0.27Gc |
| `implode()` of short pieces (4M) | 6.95Gi 1.17Gc | 4.91Gi 0.82Gc | 3.19Gi 0.48Gc |
| `implode()` short and long, in a namespace (2M) | 6.55Gi 1.13Gc | 5.86Gi 0.97Gc | 3.02Gi 0.52Gc |
| `preg_match(.., $m)` inside `foreach` (250k) | 1.46Gi 0.27Gc | 1.16Gi 0.22Gc | 1.10Gi 0.22Gc |

`benchmarks/bench-*.php` stay within 0.06% instructions apart from
`bench-natives` -1.5% and `bench-reflection` -0.14%; `Zend/bench.php`
+0.02%. Cycles move within the noise of the machine (±2%).
`array_key_exists($key, $this->attributes)` was already answered in the
loop (`GuardBuiltin`, `FetchProp`, `ArrayKeyExists`) and costs what it did.

The Laravel request gate (load-test app, one worker, four alternating pairs
of 200 requests): `/api/hello` 12.90M to 12.88M instructions per request
(-0.19%), `/api/posts?page=2` 24.10M to 24.00M (-0.41%). Those JSON routes
read few relations through `__get`; the gain is in code that does
(`$post->author->name` in a view or a resource). `gap.py shapes` is
unchanged.

`StringBuilder` made `Bytes::extend` a function with several callers, and
LLVM stopped inlining it into `.=`: `Zend/bench.php`'s `strcat` went up 4%
until `extend` was marked `#[inline(always)]`.

## Turned down

- **Resuming the rest of a path after `__get` in the loop.** A return
  cannot continue the VM's general read, and a continuation per path would
  be a second path walker. Splitting in the compiler reuses the
  one-property read and its `__get` entry, and PHP reads chains this way.
- **Splitting `SendPath`.** `e($m->author->name)` to a function the
  compiler cannot see still leaves the loop: if the parameter takes a
  reference, PHP fetches the chain for writing, which errors on a null in
  the middle where a read warns. Telling the two apart needs the callee,
  which only the run time has; that is a separate change.
- **Splitting between a property and a key too** (`$m->list['k']`). A
  property followed by keys has its own read (`read_property_elements`,
  `$this->items[$key]`), which such a split would lose; `__get` returning an
  array that is then indexed is rare next to it.
