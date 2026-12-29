--TEST--
Warmed 1-arg isset($this->a[$key]) method uses unit-rebased site_arguments
--FILE--
<?php
declare(strict_types=1);

class Bag {
    public function __construct(public array $a) {}
    public function has($key) { return isset($this->a[$key]); }
    public function sink($x, $y = null) { return [$x, $y]; }
}

function pad_one(Bag $bag, $v) {
    return $bag->sink($v);
}

function pad_two(Bag $bag, $u, $v) {
    return $bag->sink($u, $v);
}

// Preceding functions contribute 3 site_arguments, so this function's first
// site has a unit-rebased offset of 3, which falls in-range on $decoy in
// function-local site_arguments.
function check_in_range(Bag $bag, $key, $decoy): bool {
    $res = $bag->has($key);
    $bag->sink($decoy, $decoy);
    $bag->sink($decoy, $decoy);
    return $res;
}

// This function has only 1 local site argument, so its unit-rebased offset
// is out-of-range of its function-local site_arguments.
function check_out_of_range(Bag $bag, $key): bool {
    return $bag->has($key);
}

function run(): void {
    $bag = new Bag([
        7 => 'int-seven',
        '07' => 'leading-zero',
        'false' => false,
        'null' => null,
    ]);
    $ref = 'val';
    $bag->a['ref'] =& $ref;

    pad_one($bag, 'p');
    pad_two($bag, 'p', 'q');

    $keys = [7, '7', '07', 'false', 'missing', 'null', 'ref'];

    // Warm both call sites with an absent decoy and a present decoy.
    $absentDecoy = [];
    $presentDecoy = [];
    $outOfRange = [];
    for ($i = 0; $i < 210; ++$i) {
        $k = $keys[$i % count($keys)];
        $r1 = check_in_range($bag, $k, 'missing');
        $r2 = check_in_range($bag, $k, '7');
        $r3 = check_out_of_range($bag, $k);
        if ($i >= 210 - count($keys)) {
            $absentDecoy[] = $r1;
            $presentDecoy[] = $r2;
            $outOfRange[] = $r3;
        }
    }
    echo 'absent-decoy:  ', json_encode($absentDecoy), "\n";
    echo 'present-decoy: ', json_encode($presentDecoy), "\n";
    echo 'out-of-range:  ', json_encode($outOfRange), "\n";

    // Mutate the by-reference element to null and back after warming.
    $ref = null;
    echo 'ref-null: ', json_encode([
        check_in_range($bag, 'ref', '7'),
        check_out_of_range($bag, 'ref'),
    ]), "\n";

    $alias =& $bag->a;
    $alias['ref'] = 0;
    echo 'ref-zero: ', json_encode([
        check_in_range($bag, 'ref', 'missing'),
        check_out_of_range($bag, 'ref'),
    ]), "\n";
}

run();
--EXPECT--
absent-decoy:  [true,true,true,true,false,false,true]
present-decoy: [true,true,true,true,false,false,true]
out-of-range:  [true,true,true,true,false,false,true]
ref-null: [false,false]
ref-zero: [true,true]
