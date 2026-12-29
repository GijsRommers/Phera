# Tier 2 reads class constants

- Date: 2026-12-29
- Area: speed and method
- Decided by: Measurement

`self::RATE`, `parent::STEP` and `Status::Active` run in Tier 2. A method with
one of them no longer keeps itself, and the loops that call it, in the
interpreter.

One op does it, out of line. It finds the class by the link that its file
keeps for the name, and reads the constant with the same `ConstantReader` as
the interpreter. So visibility, deprecations and enum cases have one set of
rules, and Tier 2 has no copy of a value that could be out of date.

The op leaves the instruction to the interpreter when

- the class is not declared yet: that can load it;
- the constant has no value yet: that evaluates its expression;
- the constant is deprecated or not visible from there;
- the register's old value has a destructor to run.

`static::RATE` and `$object::RATE` stay in the interpreter. They compile to
two instructions, by way of the name of the class.

- Rejected: a cell per place in the code with the value. The read is a small
  part of a method call, and a second place for the value would need rules for
  requests, forks and rebound closures.
