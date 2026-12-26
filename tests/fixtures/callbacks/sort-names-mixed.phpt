--TEST--
strcmp and strcasecmp sort values that are no strings
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
$a=["b",3,"A",1.5,"2",null,true];foreach(["strcmp","strcasecmp"] as $f){$b=$a;usort($b,$f);echo json_encode($b);$b=array_flip(["x","Y","z",4,"a"]);uksort($b,$f);echo json_encode($b),"
";}
--EXPECT--

Deprecated: strcmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3
[null,true,1.5,"2",3,"A","b"]{"4":3,"Y":1,"a":4,"x":0,"z":2}

Deprecated: strcasecmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcasecmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcasecmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcasecmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcasecmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3

Deprecated: strcasecmp(): Passing null to parameter #2 ($string2) of type string is deprecated in FILE on line 3
[null,true,1.5,"2",3,"A","b"]{"4":3,"a":4,"x":0,"Y":1,"z":2}
