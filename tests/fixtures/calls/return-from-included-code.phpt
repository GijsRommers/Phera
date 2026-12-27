--TEST--
Values returned by included files
--FILE--
<?php
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~{$this->n} ";}}
interface I{} class A implements I{public $v=1;} class B extends A{} class C{}
function say($x){ if(is_object($x)) echo get_class($x)," "; else {echo json_encode($x)," ";} }
function tryit($f){ try{ say($f()); }catch(Throwable $e){ echo get_class($e),": ",preg_replace('~(, called)? in /\S+( on line \d+)?~','',$e->getMessage()),"@",$e->getLine()," "; } }
$f=tempnam(sys_get_temp_dir(),"ph"); file_put_contents($f,'<?php $q=$i+1; if($i%2) return new A; return $q;'); for($i=0;$i<6;$i++){say(include $f);}
function g($f,$i){return include $f;}
for($i=0;$i<6;$i++){say(g($f,$i));}
file_put_contents($f,"<?php \$z=1;"); say(include $f); unlink($f);
$x=null; echo "|\n";
--EXPECT--
1 A 3 A 5 A 1 A 3 A 5 A 1 |
