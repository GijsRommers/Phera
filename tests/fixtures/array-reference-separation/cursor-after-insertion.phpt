--TEST--
Past-end array pointers distinguish packed growth, rehash and copy-on-write
--FILE--
<?php
foreach ([[1, 2], [1 => 'x', 2 => 'y'], [2 => 'x', 4 => 'y'], [1, 2, 3], ['x' => 1, 'y' => 2]] as $i => $input) {
    $out = [];
    foreach (['push', 'gap', 'string', 'assign', 'union', 'copy'] as $op) {
        $a = $input;
        if ($i === 3) unset($a[1]);
        end($a);
        next($a);
        switch ($op) {
            case 'push': array_push($a, 42); break;
            case 'gap': $a[9] = 42; break;
            case 'string': $a['more'] = 42; break;
            case 'assign': $a += ['more' => 42]; break;
            case 'union': $a = $a + ['more' => 42]; break;
            case 'copy': $b = $a; $a[] = 42; break;
        }
        $out[] = key($a);
        unset($b);
    }
    echo json_encode($out), "\n";
}
$a = [1, 2, 3];
unset($a[1]);
end($a);
next($a);
$a['z'] = 4;
var_dump(key($a));
$a[] = 5;
var_dump(key($a));
--EXPECT--
[2,9,"more","more",0,0]
[3,null,null,null,1,1]
[5,null,null,null,2,2]
[3,null,null,null,0,0]
[0,9,"more","more","x","x"]
NULL
int(3)
