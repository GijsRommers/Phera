--TEST--
Strict types call path fast paths reject string coercions and allow int-to-float widening
--FILE--
<?php
declare(strict_types=1);

class StrictBox {
    public int $n = 3;
    public function add(int $a, int $b): int { return $a + $b; }
    public function scale(float $x, float $y): float { return $x * $y; }
    public function str(string $s): int { return strlen($s); }
    public function propAdd(int $d): int { return $this->n + $d; }
}
$b = new StrictBox();
for ($i = 0; $i < 3; $i++) {
    echo $b->add(2, 3), ":", $b->scale(2, 1.5), ":", $b->str("abc"), ":", $b->propAdd(4), "\n";
}
try { $b->add("2", 3); echo "FAIL1\n"; } catch (TypeError $e) { echo "strict_int_err\n"; }
try { $b->str(123); echo "FAIL2\n"; } catch (TypeError $e) { echo "strict_str_err\n"; }
try { $b->propAdd("4"); echo "FAIL3\n"; } catch (TypeError $e) { echo "strict_prop_err\n"; }
echo "int_to_float_ok:", $b->scale(4, 5), "\n";
--EXPECT--
5:3:3:7
5:3:3:7
5:3:3:7
strict_int_err
strict_str_err
strict_prop_err
int_to_float_ok:20
