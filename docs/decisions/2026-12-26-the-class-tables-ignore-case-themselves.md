# The class tables ignore case themselves

- Date: 2026-12-26
- Area: speed and method
- Decided by: Design

PHP finds a class by its name in any case. A name in a string, as in
`new $class` or `$object instanceof $class`, was first made into the lowercase
key of a hash table: checked for UTF-8, searched for capitals, copied, hashed,
and hashed again for the table of built-in classes.

Now the tables take the bytes as they are. The hash folds the letters of eight
bytes at a time, and so does the comparison with the lowercase name that is
stored. One hash serves the names of the worker and the built-in ones.

A name with bytes that are not UTF-8 is not found this way, and takes the
general lookup as before.

- Rejected: a cache from the string to its class at each call site. It would
  hide the cost of the lookup only where the name stays the same.
- Rejected: folding the bytes exactly while hashing. `| 0x20` also makes `[` and
  `{` equal, which costs a hash collision at worst: the comparison is exact.
