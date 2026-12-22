<?php
// `$stmt->execute([$uuid])`: PHP runs __toString() while it registers a parameter.
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
class S { public function __construct(public string $t) {} public function __toString(): string { echo "[$this->t]"; return $this->t; } }
class N {}
class T { public function __toString(): string { throw new LogicException('boom'); } }
$db = new PDO('sqlite::memory:');
$q = $db->prepare('SELECT ? AS a, ? AS b, typeof(?) AS c');
$q->execute([new S('x'), 1.5, new S('y')]); echo "\n"; var_dump($q->fetch(PDO::FETCH_ASSOC));
$n = $db->prepare('SELECT :a AS a, :b AS b');
$n->execute(['b' => new S('B'), ':a' => new S('A')]); echo "\n"; var_dump($n->fetch(PDO::FETCH_NUM));
$v = 5; $w = new S('ref'); $q->execute([&$v, &$w, null]); var_dump($v, $w);
foreach ([new N, new T] as $bad) {
  $q->execute([1,2,3]);
  try { var_dump($q->execute([new S('first'), $bad, 'z'])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
  var_dump($q->errorCode());
  var_dump($q->fetch(PDO::FETCH_NUM));
  try { var_dump($q->execute(), $q->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
}
$one = $db->prepare('SELECT ?, typeof(?1)');
foreach ([PDO::PARAM_STR, PDO::PARAM_LOB, PDO::PARAM_INT, PDO::PARAM_BOOL, PDO::PARAM_NULL] as $type) {
  echo "type $type\n";
  try { var_dump($one->bindValue(1, new S('bv'), $type)); echo "bound\n"; $one->execute(); var_dump($one->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
  $x = new S('bp');
  try { var_dump($one->bindParam(1, $x, $type)); echo gettype($x), "\n"; $x = new S('later'); $one->execute(); echo gettype($x), "\n"; var_dump($one->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
foreach ([new N, new T] as $bad) {
  try { var_dump($one->bindValue(1, $bad)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
  $x = 1; $one->bindParam(1, $x); $x = $bad;
  try { var_dump($one->execute()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
// the statement runs again while its parameters are read
class R { public $q; public function __toString(): string { $this->q->execute(['in', 'ner']); return 'outer'; } }
$two = $db->prepare('SELECT ?, ?'); $r = new R; $r->q = $two;
try { var_dump($two->execute(['a', $r]), $two->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
$x = 'ok'; $two->bindParam(2, $x); $two->bindValue(1, 'one'); $x = new S('late'); var_dump($two->execute(), $two->fetch(PDO::FETCH_NUM), $x);
