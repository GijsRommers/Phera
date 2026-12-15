--TEST--
MARK with a numeric backreference and branch reset groups
--FILE--
<?php
$re = '~(?|(a|b)(?=\\1)(?|a(*MARK:first)|b(*:second))|(c))~';
foreach ([0, PREG_OFFSET_CAPTURE, PREG_UNMATCHED_AS_NULL, PREG_OFFSET_CAPTURE | PREG_UNMATCHED_AS_NULL] as $flags) {
    preg_match($re, 'bb', $m, $flags);
    preg_match_all($re, 'aacbb', $columns, $flags);
    preg_match_all($re, 'aacbb', $rows, PREG_SET_ORDER | $flags);
    echo json_encode([$m, $columns['MARK'], array_column($rows, 'MARK')]), "\n";
}
--EXPECT--
[{"0":"bb","1":"b","MARK":"second"},{"0":"first","2":"second"},["first","second"]]
[{"0":["bb",0],"1":["b",0],"MARK":"second"},{"0":"first","2":"second"},["first","second"]]
[{"0":"bb","1":"b","MARK":"second"},{"0":"first","2":"second"},["first","second"]]
[{"0":["bb",0],"1":["b",0],"MARK":"second"},{"0":"first","2":"second"},["first","second"]]
