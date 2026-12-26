--TEST--
strcmp and strcasecmp sort strings
--FILE--
<?php
$a=["B","a","b","A","_","Z","z","[","é","É","","ab","AB","aB"];foreach(["strcmp","strcasecmp"] as $f){$b=$a;usort($b,$f);echo json_encode($b);$b=$a;uasort($b,$f);echo json_encode($b),"
";}
--EXPECT--
["","A","AB","B","Z","[","_","a","aB","ab","b","z","\u00c9","\u00e9"]{"10":"","3":"A","12":"AB","0":"B","5":"Z","7":"[","4":"_","1":"a","13":"aB","11":"ab","2":"b","6":"z","9":"\u00c9","8":"\u00e9"}
["","[","_","a","A","ab","AB","aB","B","b","Z","z","\u00c9","\u00e9"]{"10":"","7":"[","4":"_","1":"a","3":"A","11":"ab","12":"AB","13":"aB","0":"B","2":"b","5":"Z","6":"z","9":"\u00c9","8":"\u00e9"}
