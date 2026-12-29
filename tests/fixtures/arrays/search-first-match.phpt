--TEST--
array_search keeps the first matching key and compares objects only when reached
--FILE--
<?php
class Label {
    public function __toString(): string {
        echo "converted\n";
        return 'match';
    }
}
$label = new Label;
$map = [-8=>'x', 'gone'=>'match', 'id'=>'match', 9=>'match', 'late'=>$label];
unset($map['gone']);
end($map);
var_dump(array_search('match', $map), key($map));
var_dump(array_search('match', ['no', $label, 'match'], false));
var_dump(array_search('match', ['no', $label, 'match'], true));
var_dump(array_search('match', ['no', true, 'match']));
var_dump(array_search('', ['abc', null, '']));
var_dump(array_search(2, [1, '02', 2]), array_search(2, [1, '02', 2], true));
var_dump(array_search(' 1e1 ', ['x', '010', ' 1e1 ']));
var_dump(array_search('1e1x', ['10', '1e1x', '1e1x']));
var_dump(array_search('a'.chr(0).'b', ['a', "a\0", "a\0b"]));
var_dump(array_search("\xff", ["\xfe", "\xff"]));
$packed = [-4=>11, 12, 13, 14, 14];
unset($packed[-3]);
var_dump(array_search(14, $packed), array_search(15, $packed), array_search(11, $packed));
$ref = 'match';
$items = ['x', 'live'=>&$ref, 'exact'=>'match'];
var_dump(array_search('match', $items), array_search('match', $items, true));
$ref = 'changed';
var_dump(array_search('match', $items), array_search('changed', $items));
${'42'} = 'raw';
var_dump(array_search('raw', compact('42')));
var_dump(array_search('missing', []), array_search(1, [1, 1]));
$alias = $label;
$withAlias = ['a', 'b', 'object'=>&$alias, 'exact'=>'match'];
var_dump(array_search('match', $withAlias));
$alias = true;
var_dump(array_search('other', $withAlias));
$alias = '0042';
var_dump(array_search(42, $withAlias));
var_dump(array_search('match', ['no', ['match'], 7.5, 'match']));
--EXPECT--
string(2) "id"
string(4) "late"
converted
int(1)
int(2)
int(1)
int(1)
int(1)
int(2)
int(1)
int(1)
int(2)
int(1)
int(-1)
bool(false)
int(-4)
string(4) "live"
string(4) "live"
string(5) "exact"
string(4) "live"
string(2) "42"
bool(false)
int(0)
converted
string(6) "object"
string(6) "object"
string(6) "object"
int(3)
