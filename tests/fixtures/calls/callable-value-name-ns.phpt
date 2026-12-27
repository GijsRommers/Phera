--TEST--
Names in variables are never relative to the namespace
--FILE--
<?php
namespace A\B;
function f($a){$z=$a;return "ns$z";}
function strlen($x){return "mine";}
foreach(["f","A\\B\\f","\\A\\B\\f","a\\b\\F","strlen","A\\B\\strlen","\\A\\B\\STRLEN"] as $f)for($k=0;$k<2;$k++){try{echo $f("abc"),"\n";}catch(\Error $e){echo $e->getMessage(),"\n";}}
--EXPECT--
Call to undefined function f()
Call to undefined function f()
nsabc
nsabc
nsabc
nsabc
nsabc
nsabc
3
3
mine
mine
mine
mine
