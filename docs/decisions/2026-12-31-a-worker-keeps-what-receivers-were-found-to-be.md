# A worker keeps what a file's method and property sites found

- Date: 2026-12-31
- Area: speed
- Decided by: Design

## The problem

A request that starts from a checkpoint shares the checkpoint's files, and what their sites found, with every
request before it. A file it loads after the checkpoint started from nothing each time:

```php
require 'Post.php';     // every request
$post->save();          // finds Post::save() by name, every request
$post->title;           // finds the slot of $title, every request
```

In Slim and CakePHP filling such cells again was the largest part of what loading classes costs more than in PHP.
The files of the checkpoint itself lost everything too as soon as one cell named a class of the request.

## What a cell depends on

| cell | depends on | after the request |
|---|---|---|
| method site, property site | the receiver's class and the scope the code is in | stays |
| name of a class (`new Post`, `Post::find()`, type checks, static calls) | what the request has declared under that name | emptied |
| name of a function, `strlen()` in a namespace | the functions the request has declared | as before |
| static property and variable, constant, enum case, default value, `global`, closure, `__get` guard | the request | emptied, or never in a cell |

The first kind compares the receiver's class by address before anything else. An object of the class exists only if this
request declared the class, so a hit needs no other check, and two files that declare the same name are two classes with two
addresses. It holds no value of the request and no reference to an object, so that destructors run when they did.

A site that found no method or property keeps that only as a fact about the class (`__call`, `__get`, an undeclared
property). That a class, a function or a constant does not exist is never kept.

## What keeps an address true

A linked class belongs to the worker and is freed when nothing holds the compiled file that declares it. So the recycled
table keeps the files that its requests loaded, set aside: `find` does not see them, and included files, functions and
classes are the request's as before. Loading such a file again resets what the earlier request changed in its function
records (the class, the state of Tier 2), instead of copying them from the worker.

The rule: **every class that a cell names is declared by a file in the same table.** All files of a finished request are
set aside together, and when one has to go, all go, with every site that names a class of theirs. That happens when

- a file was edited (a request loads another compile of the same path): also in the tables that wait for a request;
- the table has more than 4,096 files aside;
- the checkpoint is replaced: its tables go with it.

A class that is one request's alone (anonymous, of `eval()`'d code, one whose linking raised a diagnostic, or one that
extends such a class) gives its number and address back. The cells that name one are emptied at the end of the request, one
by one: the file keeps the others.

A request that ends by `exit`, a fatal error or a timeout is not different: a cell is written in one go, after its answer
is found. After a panic the table is dropped.

## Not chosen

- Keeping what a name was found to be, with a check on first use that the request has declared that class or no function:
  what is left of filling caches is 2 to 3 % of a Slim or CakePHP request, before the cost of the checks.
- A counter of freed classes, compared when a request takes a table: a class can also be freed while a request runs.
- Files aside in a list of their own: moving them out and in again costs more than a bit in the table's index.
