<?php
// `$stmt->execute([$uuid])`: PHP runs __toString() while it registers a parameter.
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
class S
{
    public function __construct(public string $t) {}
    public function __toString(): string { echo "[$this->t]"; return $this->t; }
}
class N {}
function row($q)
{
    try { return json_encode($q->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { return $e->getMessage(); }
}
$try = function (string $what, callable $f) {
    echo "$what: ";
    try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
};
foreach ([false, true] as $emulated) {
    echo $emulated ? "== emulated\n" : "== native\n";
    $db = new PDO('pgsql:host=127.0.0.1;port=54329;dbname=phera_test', 'phera', 'phera', [PDO::ATTR_EMULATE_PREPARES => $emulated]);
    $two = 'SELECT ?::text, ?::text';
    $named = 'SELECT :a::text, :b::text, :a::text';
    $q = $db->prepare($two); $n = $db->prepare($named);
    $try('execute', fn () => [$q->execute([new S('x'), 1.5]), row($q)]);
    $try('named', fn () => [$n->execute(['b' => new S('B'), ':a' => new S('A')]), row($n)]);
    $v = 5; $w = new S('ref');
    $try('reference', function () use ($q, &$v, &$w) { return [$q->execute([&$v, &$w]), row($q), gettype($v), gettype($w)]; });
    $try('no __toString', fn () => $q->execute([new S('first'), new N]));
    $try('after that', fn () => [$q->errorCode(), row($q)]);
    $q = $db->prepare($two);
    foreach (['STR' => 2, 'LOB' => 3, 'INT' => 1, 'BOOL' => 5, 'NULL' => 0] as $t => $type) {
      $q = $db->prepare($two);
      $try("bindValue $t", fn () => [$q->bindValue(1, new S('v'), $type), $q->bindValue(2, 'z')]);
      $try("  run", fn () => [$q->execute(), row($q)]);
      $x = new S('p');
      $try("bindParam $t", function () use ($q, &$x, $type) { return [$q->bindParam(1, $x, $type), gettype($x)]; });
      if ($t === 'STR' || $t === 'LOB') {
        $x = new S('later');
        $try("  run", function () use ($q, &$x) { return [$q->execute(), row($q), gettype($x)]; });
      }
    }
    $x = true; $y = 7;
    $q = $db->prepare($two);
    $q->bindParam(1, $x, PDO::PARAM_INT); $q->bindParam(2, $y); var_dump($x, $y);
    $y = 7; $q->bindParam(2, $y, PDO::PARAM_BOOL); var_dump($y);
    $n = $db->prepare($named); $x = 1; $n->bindParam(':a', $x); $n->bindValue('b', new S('bb')); $x = new S('late');
    $try('named late', function () use ($n, &$x) { return [$n->execute(), row($n), gettype($x)]; });
}
