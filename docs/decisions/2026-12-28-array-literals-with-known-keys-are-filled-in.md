# Array literals with known keys are filled in

- Date: 2026-12-28
- Area: speed
- Decided by: Design

`['id' => $id, 'type' => 'text']` is a constant array with every key in it,
and one `ArrayFill` for each value that is only known when the code runs. The
constant has `null` in those places.

The keys of such a literal are the same each time, so finding their places
again for every array was work without a result. A constant element now costs
nothing.

This holds only when every key is known and none comes twice. A list, a
computed key, a spread or a reference is built with `NewArray` and one
instruction for each element, as before: a list has no keys to save, and
`call_user_func([$object, 'method'])` is recognised by those instructions.

Values are still computed in the order in which they are written, and PHP code
never sees the array before it is full.

`ReflectionClass::newInstanceArgs(['name' => $value])` has a shortcut that
reads its instructions. It knows both forms.

The copy of the constant has room for four elements. An exact fit made
`$options = ['a' => $a]; $options += $defaults;` 18% slower, as the array then
grew right away.

- Rejected: a case for `ArrayFill` in the interpreter's loop itself. Literals
  gained up to 5% more, but loops that only read `$row['key']` took 5 to 7%
  more cycles.
