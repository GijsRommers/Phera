--TEST--
A matching constructor proves its result only for the same declared class
--FILE--
<?php
declare(strict_types=1);
class ParentBox {
    function __construct(public int $value) {
        if ($value < 0) throw new Exception("negative");
    }
    function scale(int $factor): static { return new static($this->value * $factor); }
    function base(): self { return new self(2); }
    function mismatch(): static { return new self(3); }
    function bad(): self { return new stdClass; }
    function reflect(): string { return (string) (new ReflectionMethod($this, 'scale'))->getReturnType(); }
}
class ChildBox extends ParentBox {}
$box = new ChildBox(4);
$scaled = $box->scale(3);
echo get_class($scaled), " ", $scaled->value, "\n";
echo get_class($box->base()), " ", $box->reflect(), "\n";
try { $box->mismatch(); } catch (TypeError $e) { echo "wrong called class\n"; }
try { $box->bad(); } catch (TypeError $e) { echo "wrong class\n"; }
try { $box->scale(-1); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
ChildBox 12
ParentBox static
wrong called class
wrong class
negative
