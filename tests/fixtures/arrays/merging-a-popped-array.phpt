--TEST--
Merging an array that was large once does not keep its old size
--INI--
memory_limit=32M
--FILE--
<?php
// The array was large once. Its nine keys are all that a merge copies.
function popped(int $size): array {
    $array = [];
    for ($i = 0; $i < $size; $i++) {
        $array["key$i"] = $i;
    }
    while (count($array) > 9) {
        array_pop($array);
    }
    return $array;
}
function keep(int $size, int $times): void {
    $popped = popped($size);
    $forms = [
        'array_merge' => fn($i) => array_merge($popped, ['key0' => $i]),
        'array_merge, new key' => fn($i) => array_merge($popped, ['new' => $i]),
        '+' => fn($i) => ['key0' => $i] + $popped,
        '+=' => function ($i) use ($popped) {
            $added = ['key0' => $i];
            $added += $popped;
            return $added;
        },
    ];
    foreach ($forms as $form => $make) {
        $kept = [];
        for ($i = 0; $i < $times; $i++) {
            $kept[] = $make($i);
        }
        echo "$size, $form: ", count($kept), ' ', json_encode($kept[$times - 1]), "\n";
    }
}
keep(32768, 100);
keep(500, 4000);
--EXPECT--
32768, array_merge: 100 {"key0":99,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8}
32768, array_merge, new key: 100 {"key0":0,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8,"new":99}
32768, +: 100 {"key0":99,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8}
32768, +=: 100 {"key0":99,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8}
500, array_merge: 4000 {"key0":3999,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8}
500, array_merge, new key: 4000 {"key0":0,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8,"new":3999}
500, +: 4000 {"key0":3999,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8}
500, +=: 4000 {"key0":3999,"key1":1,"key2":2,"key3":3,"key4":4,"key5":5,"key6":6,"key7":7,"key8":8}
