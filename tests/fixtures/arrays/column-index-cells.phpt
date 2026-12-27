--TEST--
array_column normalizes index cells and skips unavailable append keys
--FILE--
<?php
set_error_handler(function ($err,$message){ echo "diag ",$message,"\n"; });
$v = 'original'; $key = '05';
$rows = [['name'=>'A','id'=>2], ['name'=>'B'], ['name'=>'C','id'=>'2'], ['id'=>0], ['name'=>&$v, 'id'=>&$key], ['name'=>'E','id'=>-5], ['name'=>'F','id'=>null], ['name'=>'G','id'=>1.5], ['name'=>'H','id'=>true]];
$a = array_column($rows, 'name', 'id');
$b = array_column($rows, 'name');
$v='new'; $key='3';
echo json_encode([$a,$b]),"\n";
foreach ([[[4,'a'], [7,'b'], [7,'c']], [], [true, null, [0=>'item']], [[0=>PHP_INT_MAX,1=>'x'],[1=>'y']]] as $data) {
    try { echo json_encode(array_column($data, '1', '0')),"\n"; } catch (Throwable $e) {echo get_class($e),' ',$e->getMessage(),"\n";}
}
try { array_column([['id'=>[], 'name'=>1]],'name','id'); } catch (Throwable $e) {echo get_class($e),' ',$e->getMessage(),"\n";}
class Row {
    function __isset($k){echo "isset $k "; return true;}
    function __get($k){echo "get $k "; return $k==='id'?'3':'foo';}
}
echo json_encode(array_column([['name'=>'first'],new Row], 'name','id')),"\n";
--EXPECT--
diag Using null as an array offset is deprecated, use an empty string instead
diag Implicit conversion from float 1.5 to int loses precision
[{"2":"C","3":"B","05":"original","-5":"E","":"F","1":"H"},["A","B","C","original","E","F","G","H"]]
{"4":"a","7":"c"}
[]
[]
{"9223372036854775807":"x"}
TypeError Cannot access offset of type array on array
isset name get name isset id get id {"0":"first","3":"foo"}
