--TEST--
A static call in a closure follows the scope, object and called class it is bound to
--FILE--
<?php
// One static call site in a closure, reached with other scopes, objects and called classes.
class A { 
  public static function pub($x) { return 'A::pub/' . static::class . "/$x"; }
  protected static function prot($x) { return 'A::prot/' . static::class . "/$x"; }
  private static function priv($x) { return 'A::priv/' . static::class . "/$x"; }
  public function inst($x) { return 'A::inst/' . static::class . '/' . get_class($this) . "/$x"; }
  private function hid($x) { return 'A::hid/' . static::class . "/$x"; }
  public static function over($x) { return 'A::over/' . static::class . "/$x"; }
  public function mk() { return [
    'self pub' => function ($x) { return self::pub($x); }, 'self prot' => function ($x) { return self::prot($x); }, 'self priv' => function ($x) { return self::priv($x); },
    'static pub' => function ($x) { return static::pub($x); }, 'static priv' => function ($x) { return static::priv($x); }, 'static over' => function ($x) { return static::over($x); },
    'named pub' => function ($x) { return A::pub($x); }, 'named priv' => function ($x) { return A::priv($x); }, 'named B' => function ($x) { return B::over($x); }, 'named prot' => function ($x) { return B::prot($x); },
    'self inst' => function ($x) { return self::inst($x); }, 'named inst' => function ($x) { return A::inst($x); }, 'static hid' => function ($x) { return static::hid($x); }, 'self hid' => function ($x) { return self::hid($x); },
    'arrow' => fn($x) => self::pub($x) . '+' . static::over($x), 'nested' => function ($x) { $f = fn($y) => self::priv($y) . static::over($y); return $f($x); },
    'default' => function ($x) { return self::dflt(); }, 'variadic' => function ($x) { return self::va($x, $x + 1, ...[7, 8]); }, 'ref' => function ($x) { self::ref($x); return $x; }, 'named arg' => function ($x) { return self::two(b: $x, a: 1); },
    'computed' => function ($x) { return self::pub(self::num($x) + self::num(1)); }, 'magic' => function ($x) { return self::nope($x); }, 'thrower' => function ($x) { return self::boom($x); }, 'trace' => function ($x) { return self::tr($x); },
    'gen' => function ($x) { foreach ((function ($y) { yield self::priv($y); yield static::over($y); })($x) as $v) $o[] = $v; return implode(',', $o); },
    'type' => function ($x) { return self::typed($x . 'z'); }, 'const' => function ($x) { return self::K . static::K; },
  ]; }
  const K = 'KA';
  public static function smk() { return [
    's self' => static function ($x) { return self::pub($x); }, 's static' => static function ($x) { return static::over($x); }, 's priv' => static fn($x) => self::priv($x), 's inst' => static function ($x) { return self::inst($x); }, 's named inst' => static function ($x) { return A::inst($x); },
  ]; }
  public static function dflt($a = 3, $b = [1]) { return json_encode([$a, $b, static::class, func_num_args()]); }
  public static function va($a, ...$r) { return json_encode([$a, $r]); }
  public static function ref(&$r) { $r .= 'R'; }
  public static function two($a, $b) { return "$a-$b"; }
  public static function num($x) { return (int) $x; }
  public static function boom($x) { throw new Exception("boom$x"); }
  public static function typed(int $x) { return $x; }
  public static function tr($x) { $o = ''; foreach (debug_backtrace() as $f) $o .= ($f['class'] ?? '') . ($f['type'] ?? '') . $f['function'] . ':' . ($f['line'] ?? '') . ' '; return $o; }
  public static function __callStatic($n, $a) { return "A::__callStatic $n " . static::class; }
}
class B extends A { const K = 'KB'; public static function over($x) { return 'B::over/' . static::class . "/$x"; } private static function priv($x) { return 'B::priv/' . static::class . "/$x"; } public function inst($x) { return 'B::inst'; } 
  public function pmk() { return ['parent pub' => function ($x) { return parent::pub($x); }, 'parent over' => fn($x) => parent::over($x), 'parent inst' => function ($x) { return parent::inst($x); }, 'parent prot' => static fn($x) => parent::prot($x)]; } }
class C extends B { public static function over($x) { return 'C::over/' . static::class . "/$x"; } private static function priv($x) { return 'C::priv'; } }
class Z { public static function pub($x) { return 'Z::pub/' . static::class; } private static function priv($x) { return 'Z::priv/' . static::class; } public static function over($x) { return 'Z::over'; } public function inst($x) { return 'Z::inst'; } const K = 'KZ'; }
trait T { public static function who($x) { return self::class . '/' . static::class . "/$x"; } private static function tp($x) { return 'T::tp ' . self::class; } public function tmk() { return function ($x) { return self::who($x) . static::who($x) . self::tp($x); }; } }
class U { use T; } class V { use T; } class W extends U { }
set_error_handler(function ($n, $m) { echo "{E:$m} "; return true; });
function run($name, $f, $x) { echo str_pad($name, 28); for ($k = 0; $k < 3; $k++) { try { $r = $f($x); } catch (Throwable $e) { $r = get_class($e) . ': ' . preg_replace('~ (called|passed)? ?in /\S+~', '', $e->getMessage()) . ' @' . $e->getLine() . ' ' . count($e->getTrace()); } if ($k === 0 || $r !== $last) echo $r, $k ? " <$k> " : ' '; $last = $r; } echo "\n"; }
$objs = ['A' => new A, 'B' => new B, 'C' => new C];
foreach ([1] as $round) {
  foreach ($objs as $n => $o) foreach ($o->mk() as $name => $f) run("$round $n $name", $f, $round);
  foreach (['A', 'B', 'C'] as $c) foreach ($c::smk() as $name => $f) run("$round $c $name", $f, $round);
  foreach (['B', 'C'] as $c) foreach ($objs[$c]->pmk() as $name => $f) run("$round $c $name", $f, $round);
  // the same closure bound to others: one site, other scopes
  foreach ((new A)->mk() as $name => $f) {
    foreach ([['B obj', $objs['B'], A::class], ['B scope', $objs['B'], B::class], ['C in A', $objs['C'], A::class], ['C in B', $objs['C'], B::class], ['Z', new Z, Z::class], ['Z in A', new Z, A::class], ['A in Z', $objs['A'], Z::class]] as [$w, $o, $s])
      run("$round $name -> $w", @Closure::bind($f, $o, $s), $round);
    run("$round $name again", $f, $round);
  }
  foreach (A::smk() as $name => $f) foreach ([A::class, B::class, C::class, Z::class] as $s) run("$round $name => $s", @Closure::bind($f, null, $s), $round);
  foreach ([new U, new V, new W] as $o) run("$round trait " . get_class($o), $o->tmk(), $round);
}
// no scope at all, then one
$free = function ($x) { return A::pub($x); }; $freep = function ($x) { return A::priv($x); }; $frees = function ($x) { return self::pub($x); }; $freel = fn($x) => static::over($x);
foreach (['free' => $free, 'freep' => $freep, 'frees' => $frees, 'freel' => $freel] as $n => $f) foreach ([null, A::class, Z::class, B::class] as $s) { run("$n in " . ($s ?? '-'), $s ? Closure::bind($f, null, $s) : $f, 1); run("$n plain", $f, 2); }
// called class changes at one site in a loop
$g = Closure::bind(static fn($x) => static::over($x) . self::pub($x), null, A::class); $h = [Closure::bind($g, null, A::class), Closure::bind($g, new B, A::class), Closure::bind($g, null, B::class), Closure::bind($g, null, C::class)];
for ($i = 0; $i < 12; $i++) echo $h[$i % 4] ? $h[$i % 4]($i) : 'null', ' '; echo "\n";
$call = function ($x) { return static::over($x) . self::over($x); }; foreach ([new A, new B, new C, new A, new Z] as $o) echo $call->call($o, 5), ' '; echo "\n";
$cs = array_map(fn($c) => $c::pub(...), ['A', 'B', 'C']); foreach ($cs as $c) echo $c(1), ' ';
echo implode(' ', array_map(Closure::bind(fn($x) => self::priv($x), null, B::class), [1, 2, 3])), "\n";
usort($objs, Closure::bind(fn($a, $b) => self::num(1) <=> self::num(2), null, A::class)); echo count($objs), "\n";
--EXPECT--
1 A self pub                A::pub/A/1 
1 A self prot               A::prot/A/1 
1 A self priv               A::priv/A/1 
1 A static pub              A::pub/A/1 
1 A static priv             A::priv/A/1 
1 A static over             A::over/A/1 
1 A named pub               A::pub/A/1 
1 A named priv              A::priv/A/1 
1 A named B                 B::over/B/1 
1 A named prot              A::prot/B/1 
1 A self inst               A::inst/A/A/1 
1 A named inst              A::inst/A/A/1 
1 A static hid              A::hid/A/1 
1 A self hid                A::hid/A/1 
1 A arrow                   A::pub/A/1+A::over/A/1 
1 A nested                  A::priv/A/1A::over/A/1 
1 A default                 [3,[1],"A",0] 
1 A variadic                [1,[2,7,8]] 
1 A ref                     1R 
1 A named arg               1-1 
1 A computed                A::pub/A/2 
1 A magic                   A::__callStatic nope A 
1 A thrower                 Exception: boom1 @30 3 
1 A trace                   A::tr:17 A->{closure:A::mk():17}:42 run:45  
1 A gen                     A::priv/A/1,A::over/A/1 
1 A type                    TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 A const                   KAKA 
1 B self pub                A::pub/B/1 
1 B self prot               A::prot/B/1 
1 B self priv               A::priv/B/1 
1 B static pub              A::pub/B/1 
1 B static priv             A::__callStatic priv B 
1 B static over             B::over/B/1 
1 B named pub               A::pub/A/1 
1 B named priv              A::priv/A/1 
1 B named B                 B::over/B/1 
1 B named prot              A::prot/B/1 
1 B self inst               A::inst/B/B/1 
1 B named inst              A::inst/B/B/1 
1 B static hid              A::hid/B/1 
1 B self hid                A::hid/B/1 
1 B arrow                   A::pub/B/1+B::over/B/1 
1 B nested                  A::priv/B/1B::over/B/1 
1 B default                 [3,[1],"B",0] 
1 B variadic                [1,[2,7,8]] 
1 B ref                     1R 
1 B named arg               1-1 
1 B computed                A::pub/B/2 
1 B magic                   A::__callStatic nope B 
1 B thrower                 Exception: boom1 @30 3 
1 B trace                   A::tr:17 A->{closure:A::mk():17}:42 run:45  
1 B gen                     A::priv/B/1,B::over/B/1 
1 B type                    TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 B const                   KAKB 
1 C self pub                A::pub/C/1 
1 C self prot               A::prot/C/1 
1 C self priv               A::priv/C/1 
1 C static pub              A::pub/C/1 
1 C static priv             A::__callStatic priv C 
1 C static over             C::over/C/1 
1 C named pub               A::pub/A/1 
1 C named priv              A::priv/A/1 
1 C named B                 B::over/B/1 
1 C named prot              A::prot/B/1 
1 C self inst               A::inst/C/C/1 
1 C named inst              A::inst/C/C/1 
1 C static hid              A::hid/C/1 
1 C self hid                A::hid/C/1 
1 C arrow                   A::pub/C/1+C::over/C/1 
1 C nested                  A::priv/C/1C::over/C/1 
1 C default                 [3,[1],"C",0] 
1 C variadic                [1,[2,7,8]] 
1 C ref                     1R 
1 C named arg               1-1 
1 C computed                A::pub/C/2 
1 C magic                   A::__callStatic nope C 
1 C thrower                 Exception: boom1 @30 3 
1 C trace                   A::tr:17 A->{closure:A::mk():17}:42 run:45  
1 C gen                     A::priv/C/1,C::over/C/1 
1 C type                    TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 C const                   KAKB 
1 A s self                  A::pub/A/1 
1 A s static                A::over/A/1 
1 A s priv                  A::priv/A/1 
1 A s inst                  Error: Non-static method A::inst() cannot be called statically @23 2 
1 A s named inst            Error: Non-static method A::inst() cannot be called statically @23 2 
1 B s self                  A::pub/B/1 
1 B s static                B::over/B/1 
1 B s priv                  A::priv/B/1 
1 B s inst                  Error: Non-static method A::inst() cannot be called statically @23 2 
1 B s named inst            Error: Non-static method A::inst() cannot be called statically @23 2 
1 C s self                  A::pub/C/1 
1 C s static                C::over/C/1 
1 C s priv                  A::priv/C/1 
1 C s inst                  Error: Non-static method A::inst() cannot be called statically @23 2 
1 C s named inst            Error: Non-static method A::inst() cannot be called statically @23 2 
1 B parent pub              A::pub/B/1 
1 B parent over             A::over/B/1 
1 B parent inst             A::inst/B/B/1 
1 B parent prot             A::prot/B/1 
1 C parent pub              A::pub/C/1 
1 C parent over             A::over/C/1 
1 C parent inst             A::inst/C/C/1 
1 C parent prot             A::prot/C/1 
1 self pub -> B obj         A::pub/B/1 
1 self pub -> B scope       A::pub/B/1 
1 self pub -> C in A        A::pub/C/1 
1 self pub -> C in B        A::pub/C/1 
1 self pub -> Z             Z::pub/Z 
1 self pub -> Z in A        A::pub/Z/1 
1 self pub -> A in Z        Z::pub/A 
1 self pub again            A::pub/A/1 
1 self prot -> B obj        A::prot/B/1 
1 self prot -> B scope      A::prot/B/1 
1 self prot -> C in A       A::prot/C/1 
1 self prot -> C in B       A::prot/C/1 
1 self prot -> Z            Error: Call to undefined method Z::prot() @11 2 
1 self prot -> Z in A       A::prot/Z/1 
1 self prot -> A in Z       Error: Call to undefined method Z::prot() @11 2 
1 self prot again           A::prot/A/1 
1 self priv -> B obj        A::priv/B/1 
1 self priv -> B scope      B::priv/B/1 
1 self priv -> C in A       A::priv/C/1 
1 self priv -> C in B       B::priv/C/1 
1 self priv -> Z            Z::priv/Z 
1 self priv -> Z in A       A::priv/Z/1 
1 self priv -> A in Z       Z::priv/A 
1 self priv again           A::priv/A/1 
1 static pub -> B obj       A::pub/B/1 
1 static pub -> B scope     A::pub/B/1 
1 static pub -> C in A      A::pub/C/1 
1 static pub -> C in B      A::pub/C/1 
1 static pub -> Z           Z::pub/Z 
1 static pub -> Z in A      Z::pub/Z 
1 static pub -> A in Z      A::pub/A/1 
1 static pub again          A::pub/A/1 
1 static priv -> B obj      A::__callStatic priv B 
1 static priv -> B scope    B::priv/B/1 
1 static priv -> C in A     A::__callStatic priv C 
1 static priv -> C in B     A::__callStatic priv C 
1 static priv -> Z          Z::priv/Z 
1 static priv -> Z in A     Error: Call to private method Z::priv() from scope A @12 2 
1 static priv -> A in Z     A::__callStatic priv A 
1 static priv again         A::priv/A/1 
1 static over -> B obj      B::over/B/1 
1 static over -> B scope    B::over/B/1 
1 static over -> C in A     C::over/C/1 
1 static over -> C in B     C::over/C/1 
1 static over -> Z          Z::over 
1 static over -> Z in A     Z::over 
1 static over -> A in Z     A::over/A/1 
1 static over again         A::over/A/1 
1 named pub -> B obj        A::pub/A/1 
1 named pub -> B scope      A::pub/A/1 
1 named pub -> C in A       A::pub/A/1 
1 named pub -> C in B       A::pub/A/1 
1 named pub -> Z            A::pub/A/1 
1 named pub -> Z in A       A::pub/A/1 
1 named pub -> A in Z       A::pub/A/1 
1 named pub again           A::pub/A/1 
1 named priv -> B obj       A::priv/A/1 
1 named priv -> B scope     A::__callStatic priv A 
1 named priv -> C in A      A::priv/A/1 
1 named priv -> C in B      A::__callStatic priv A 
1 named priv -> Z           A::__callStatic priv A 
1 named priv -> Z in A      A::priv/A/1 
1 named priv -> A in Z      A::__callStatic priv A 
1 named priv again          A::priv/A/1 
1 named B -> B obj          B::over/B/1 
1 named B -> B scope        B::over/B/1 
1 named B -> C in A         B::over/B/1 
1 named B -> C in B         B::over/B/1 
1 named B -> Z              B::over/B/1 
1 named B -> Z in A         B::over/B/1 
1 named B -> A in Z         B::over/B/1 
1 named B again             B::over/B/1 
1 named prot -> B obj       A::prot/B/1 
1 named prot -> B scope     A::prot/B/1 
1 named prot -> C in A      A::prot/B/1 
1 named prot -> C in B      A::prot/B/1 
1 named prot -> Z           A::__callStatic prot B 
1 named prot -> Z in A      A::prot/B/1 
1 named prot -> A in Z      A::__callStatic prot B 
1 named prot again          A::prot/B/1 
1 self inst -> B obj        A::inst/B/B/1 
1 self inst -> B scope      B::inst 
1 self inst -> C in A       A::inst/C/C/1 
1 self inst -> C in B       B::inst 
1 self inst -> Z            Z::inst 
1 self inst -> Z in A       Error: Non-static method A::inst() cannot be called statically @14 2 
1 self inst -> A in Z       Error: Non-static method Z::inst() cannot be called statically @14 2 
1 self inst again           A::inst/A/A/1 
1 named inst -> B obj       A::inst/B/B/1 
1 named inst -> B scope     A::inst/B/B/1 
1 named inst -> C in A      A::inst/C/C/1 
1 named inst -> C in B      A::inst/C/C/1 
1 named inst -> Z           Error: Non-static method A::inst() cannot be called statically @14 2 
1 named inst -> Z in A      Error: Non-static method A::inst() cannot be called statically @14 2 
1 named inst -> A in Z      A::inst/A/A/1 
1 named inst again          A::inst/A/A/1 
1 static hid -> B obj       A::hid/B/1 
1 static hid -> B scope     A::__callStatic hid B 
1 static hid -> C in A      A::hid/C/1 
1 static hid -> C in B      A::__callStatic hid C 
1 static hid -> Z           Error: Call to undefined method Z::hid() @14 2 
1 static hid -> Z in A      Error: Call to undefined method Z::hid() @14 2 
1 static hid -> A in Z      A::__callStatic hid A 
1 static hid again          A::hid/A/1 
1 self hid -> B obj         A::hid/B/1 
1 self hid -> B scope       A::__callStatic hid B 
1 self hid -> C in A        A::hid/C/1 
1 self hid -> C in B        A::__callStatic hid C 
1 self hid -> Z             Error: Call to undefined method Z::hid() @14 2 
1 self hid -> Z in A        Error: Non-static method A::hid() cannot be called statically @14 2 
1 self hid -> A in Z        Error: Call to undefined method Z::hid() @14 2 
1 self hid again            A::hid/A/1 
1 arrow -> B obj            A::pub/B/1+B::over/B/1 
1 arrow -> B scope          A::pub/B/1+B::over/B/1 
1 arrow -> C in A           A::pub/C/1+C::over/C/1 
1 arrow -> C in B           A::pub/C/1+C::over/C/1 
1 arrow -> Z                Z::pub/Z+Z::over 
1 arrow -> Z in A           A::pub/Z/1+Z::over 
1 arrow -> A in Z           Z::pub/A+A::over/A/1 
1 arrow again               A::pub/A/1+A::over/A/1 
1 nested -> B obj           A::priv/B/1B::over/B/1 
1 nested -> B scope         B::priv/B/1B::over/B/1 
1 nested -> C in A          A::priv/C/1C::over/C/1 
1 nested -> C in B          B::priv/C/1C::over/C/1 
1 nested -> Z               Z::priv/ZZ::over 
1 nested -> Z in A          A::priv/Z/1Z::over 
1 nested -> A in Z          Z::priv/AA::over/A/1 
1 nested again              A::priv/A/1A::over/A/1 
1 default -> B obj          [3,[1],"B",0] 
1 default -> B scope        [3,[1],"B",0] 
1 default -> C in A         [3,[1],"C",0] 
1 default -> C in B         [3,[1],"C",0] 
1 default -> Z              Error: Call to undefined method Z::dflt() @16 2 
1 default -> Z in A         [3,[1],"Z",0] 
1 default -> A in Z         Error: Call to undefined method Z::dflt() @16 2 
1 default again             [3,[1],"A",0] 
1 variadic -> B obj         [1,[2,7,8]] 
1 variadic -> B scope       [1,[2,7,8]] 
1 variadic -> C in A        [1,[2,7,8]] 
1 variadic -> C in B        [1,[2,7,8]] 
1 variadic -> Z             Error: Call to undefined method Z::va() @16 2 
1 variadic -> Z in A        [1,[2,7,8]] 
1 variadic -> A in Z        Error: Call to undefined method Z::va() @16 2 
1 variadic again            [1,[2,7,8]] 
1 ref -> B obj              1R 
1 ref -> B scope            1R 
1 ref -> C in A             1R 
1 ref -> C in B             1R 
1 ref -> Z                  Error: Call to undefined method Z::ref() @16 2 
1 ref -> Z in A             1R 
1 ref -> A in Z             Error: Call to undefined method Z::ref() @16 2 
1 ref again                 1R 
1 named arg -> B obj        1-1 
1 named arg -> B scope      1-1 
1 named arg -> C in A       1-1 
1 named arg -> C in B       1-1 
1 named arg -> Z            Error: Call to undefined method Z::two() @16 2 
1 named arg -> Z in A       1-1 
1 named arg -> A in Z       Error: Call to undefined method Z::two() @16 2 
1 named arg again           1-1 
1 computed -> B obj         A::pub/B/2 
1 computed -> B scope       A::pub/B/2 
1 computed -> C in A        A::pub/C/2 
1 computed -> C in B        A::pub/C/2 
1 computed -> Z             Error: Call to undefined method Z::num() @17 2 
1 computed -> Z in A        A::pub/Z/2 
1 computed -> A in Z        Error: Call to undefined method Z::num() @17 2 
1 computed again            A::pub/A/2 
1 magic -> B obj            A::__callStatic nope B 
1 magic -> B scope          A::__callStatic nope B 
1 magic -> C in A           A::__callStatic nope C 
1 magic -> C in B           A::__callStatic nope C 
1 magic -> Z                Error: Call to undefined method Z::nope() @17 2 
1 magic -> Z in A           A::__callStatic nope Z 
1 magic -> A in Z           Error: Call to undefined method Z::nope() @17 2 
1 magic again               A::__callStatic nope A 
1 thrower -> B obj          Exception: boom1 @30 3 
1 thrower -> B scope        Exception: boom1 @30 3 
1 thrower -> C in A         Exception: boom1 @30 3 
1 thrower -> C in B         Exception: boom1 @30 3 
1 thrower -> Z              Error: Call to undefined method Z::boom() @17 2 
1 thrower -> Z in A         Exception: boom1 @30 3 
1 thrower -> A in Z         Error: Call to undefined method Z::boom() @17 2 
1 thrower again             Exception: boom1 @30 3 
1 trace -> B obj            A::tr:17 A->{closure:A::mk():17}:42 run:51  
1 trace -> B scope          A::tr:17 B->{closure:A::mk():17}:42 run:51  
1 trace -> C in A           A::tr:17 A->{closure:A::mk():17}:42 run:51  
1 trace -> C in B           A::tr:17 B->{closure:A::mk():17}:42 run:51  
1 trace -> Z                Error: Call to undefined method Z::tr() @17 2 
1 trace -> Z in A           A::tr:17 A->{closure:A::mk():17}:42 run:51  
1 trace -> A in Z           Error: Call to undefined method Z::tr() @17 2 
1 trace again               A::tr:17 A->{closure:A::mk():17}:42 run:52  
1 gen -> B obj              A::priv/B/1,B::over/B/1 
1 gen -> B scope            B::priv/B/1,B::over/B/1 
1 gen -> C in A             A::priv/C/1,C::over/C/1 
1 gen -> C in B             B::priv/C/1,C::over/C/1 
1 gen -> Z                  Z::priv/Z,Z::over 
1 gen -> Z in A             A::priv/Z/1,Z::over 
1 gen -> A in Z             Z::priv/A,A::over/A/1 
1 gen again                 A::priv/A/1,A::over/A/1 
1 type -> B obj             TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 type -> B scope           TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 type -> C in A            TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 type -> C in B            TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 type -> Z                 Error: Call to undefined method Z::typed() @19 2 
1 type -> Z in A            TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 type -> A in Z            Error: Call to undefined method Z::typed() @19 2 
1 type again                TypeError: A::typed(): Argument #1 ($x) must be of type int, string given, on line 19 @31 3 
1 const -> B obj            KAKB 
1 const -> B scope          KBKB 
1 const -> C in A           KAKB 
1 const -> C in B           KBKB 
1 const -> Z                KZKZ 
1 const -> Z in A           KAKZ 
1 const -> A in Z           KZKA 
1 const again               KAKA 
1 s self => A               A::pub/A/1 
1 s self => B               A::pub/B/1 
1 s self => C               A::pub/C/1 
1 s self => Z               Z::pub/Z 
1 s static => A             A::over/A/1 
1 s static => B             B::over/B/1 
1 s static => C             C::over/C/1 
1 s static => Z             Z::over 
1 s priv => A               A::priv/A/1 
1 s priv => B               B::priv/B/1 
1 s priv => C               C::priv 
1 s priv => Z               Z::priv/Z 
1 s inst => A               Error: Non-static method A::inst() cannot be called statically @23 2 
1 s inst => B               Error: Non-static method B::inst() cannot be called statically @23 2 
1 s inst => C               Error: Non-static method B::inst() cannot be called statically @23 2 
1 s inst => Z               Error: Non-static method Z::inst() cannot be called statically @23 2 
1 s named inst => A         Error: Non-static method A::inst() cannot be called statically @23 2 
1 s named inst => B         Error: Non-static method A::inst() cannot be called statically @23 2 
1 s named inst => C         Error: Non-static method A::inst() cannot be called statically @23 2 
1 s named inst => Z         Error: Non-static method A::inst() cannot be called statically @23 2 
1 trait U                   U/U/1U/U/1T::tp U 
1 trait V                   V/V/1V/V/1T::tp V 
1 trait W                   U/W/1U/W/1T::tp U 
free in -                   A::pub/A/1 
free plain                  A::pub/A/2 
free in A                   A::pub/A/1 
free plain                  A::pub/A/2 
free in Z                   A::pub/A/1 
free plain                  A::pub/A/2 
free in B                   A::pub/A/1 
free plain                  A::pub/A/2 
freep in -                  A::__callStatic priv A 
freep plain                 A::__callStatic priv A 
freep in A                  A::priv/A/1 
freep plain                 A::__callStatic priv A 
freep in Z                  A::__callStatic priv A 
freep plain                 A::__callStatic priv A 
freep in B                  A::__callStatic priv A 
freep plain                 A::__callStatic priv A 
frees in -                  Error: Cannot access "self" when no class scope is active @58 2 
frees plain                 Error: Cannot access "self" when no class scope is active @58 2 
frees in A                  A::pub/A/1 
frees plain                 Error: Cannot access "self" when no class scope is active @58 2 
frees in Z                  Z::pub/Z 
frees plain                 Error: Cannot access "self" when no class scope is active @58 2 
frees in B                  A::pub/B/1 
frees plain                 Error: Cannot access "self" when no class scope is active @58 2 
freel in -                  Error: Cannot access "static" when no class scope is active @58 2 
freel plain                 Error: Cannot access "static" when no class scope is active @58 2 
freel in A                  A::over/A/1 
freel plain                 Error: Cannot access "static" when no class scope is active @58 2 
freel in Z                  Z::over 
freel plain                 Error: Cannot access "static" when no class scope is active @58 2 
freel in B                  B::over/B/1 
freel plain                 Error: Cannot access "static" when no class scope is active @58 2 
{E:Cannot bind an instance to a static closure, this will be an error in PHP 9} A::over/A/0A::pub/A/0 null B::over/B/2A::pub/B/2 C::over/C/3A::pub/C/3 A::over/A/4A::pub/A/4 null B::over/B/6A::pub/B/6 C::over/C/7A::pub/C/7 A::over/A/8A::pub/A/8 null B::over/B/10A::pub/B/10 C::over/C/11A::pub/C/11 
A::over/A/5A::over/A/5 B::over/B/5B::over/B/5 C::over/C/5C::over/C/5 A::over/A/5A::over/A/5 Z::overZ::over 
A::pub/A/1 A::pub/B/1 A::pub/C/1 B::priv/B/1 B::priv/B/2 B::priv/B/3
3
