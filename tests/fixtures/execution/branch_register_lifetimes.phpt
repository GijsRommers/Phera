--TEST--
Branch temporaries respect loop backedges, catch cleanup, aliases and destructor order
--FILE--
<?php
class Marker {
    function __construct(public string $name) {}
    function __destruct() { echo "drop $this->name\n"; }
}

function collectMarkers(Marker $a, Marker $b, string $suffix): string {
    return $a->name . $b->name . $suffix;
}

function failArgument(): never {
    throw new Exception('failed');
}

function choose(int $which, array &$shared): string {
    $outer = new Marker("keep$which");
    $copy = $shared;
    $last =& $shared['last'];
    for ($i = 0; $i < 2; $i++) {
        $last = "$which.$i";
        if ($which === 0) {
            $first = collectMarkers(new Marker('a'), new Marker('b'), $last);
            return $first . '/' . $copy['last'];
        }
        if ($i === 0) {
            $previous = collectMarkers(new Marker('c'), new Marker('d'), $last);
            continue;
        }
        try {
            return collectMarkers(new Marker('e'), new Marker('f'),
                $which === 1 ? $previous : failArgument());
        } catch (Exception $error) {
            echo "caught ", $error->getMessage(), "\n";
            return collectMarkers(new Marker('g'), new Marker('h'),
                $outer->name . '/' . $previous . '/' . $copy['last']);
        }
    }
}

$state = ['last' => 'start'];
foreach ([0, 1, 2] as $choice) {
    $answer = choose($choice, $state);
    echo "$answer - ", $state['last'], "\n";
}
--EXPECT--
drop a
drop b
drop keep0
ab0.0/start - 0.0
drop c
drop d
drop e
drop f
drop keep1
efcd1.0 - 1.1
drop c
drop d
drop e
drop f
caught failed
drop g
drop h
drop keep2
ghkeep2/cd2.0/1.1 - 2.1
