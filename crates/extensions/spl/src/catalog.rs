//! `spl_classes()` returns the classes and interfaces that ship with SPL.
//!
//! ```php
//! spl_classes()['ArrayObject']; // 'ArrayObject'
//! ```

use phera_extension_api::{
    ArrayKey, FunctionEntry, NativeEnv, NativeResult, PhpArray, Registry, Value,
};

const CLASSES: &[&str] = &[
    "AppendIterator",
    "ArrayIterator",
    "ArrayObject",
    "BadFunctionCallException",
    "BadMethodCallException",
    "CachingIterator",
    "CallbackFilterIterator",
    "DirectoryIterator",
    "DomainException",
    "EmptyIterator",
    "FilesystemIterator",
    "FilterIterator",
    "GlobIterator",
    "InfiniteIterator",
    "InvalidArgumentException",
    "IteratorIterator",
    "LengthException",
    "LimitIterator",
    "LogicException",
    "MultipleIterator",
    "NoRewindIterator",
    "OuterIterator",
    "OutOfBoundsException",
    "OutOfRangeException",
    "OverflowException",
    "ParentIterator",
    "RangeException",
    "RecursiveArrayIterator",
    "RecursiveCachingIterator",
    "RecursiveCallbackFilterIterator",
    "RecursiveDirectoryIterator",
    "RecursiveFilterIterator",
    "RecursiveIterator",
    "RecursiveIteratorIterator",
    "RecursiveRegexIterator",
    "RecursiveTreeIterator",
    "RegexIterator",
    "RuntimeException",
    "SeekableIterator",
    "SplDoublyLinkedList",
    "SplFileInfo",
    "SplFileObject",
    "SplFixedArray",
    "SplHeap",
    "SplMaxHeap",
    "SplMinHeap",
    "SplObjectStorage",
    "SplObserver",
    "SplPriorityQueue",
    "SplQueue",
    "SplStack",
    "SplSubject",
    "SplTempFileObject",
    "UnderflowException",
    "UnexpectedValueException",
];

fn classes(_: &mut dyn NativeEnv, _: &[Value]) -> NativeResult {
    Ok(Value::from(
        CLASSES
            .iter()
            .map(|&name| (ArrayKey::str(name), Value::from(name)))
            .collect::<PhpArray>(),
    ))
}

pub(crate) fn register(registry: &mut Registry) {
    registry.function(FunctionEntry::lean("spl_classes", &[], classes));
}
