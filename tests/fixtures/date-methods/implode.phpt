--TEST--
Dense string joins handle binary separators, reference reads, holes and string conversion
--FILE--
<?php
class Piece { function __toString() { echo "converted\n"; return "done"; } }
function combine($values, $sep) { return implode($sep, $values); }
$values = array_fill(0, 20, 'a');
$values[3] = '';
$values[5] = "x\0y";
echo bin2hex(combine($values, "\0")), "\n";
echo bin2hex(combine($values, '')), "\n";
$ref = 'a';
$values[15] =& $ref;
$ref = 'b';
$values[] = new Piece;
echo bin2hex(combine($values, '-')), "\n";
unset($values[5]);
echo combine($values, '.'), "\n";
?>
--EXPECT--
61006100610000610078007900610061006100610061006100610061006100610061006100610061
616161617800796161616161616161616161616161
converted
612d612d612d2d612d7800792d612d612d612d612d612d612d612d612d612d622d612d612d612d612d646f6e65
converted
a.a.a..a.a.a.a.a.a.a.a.a.a.b.a.a.a.a.done
