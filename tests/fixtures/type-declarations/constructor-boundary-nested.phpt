--TEST--
A nested constructor keeps a heap argument alive and never repeats a failing send
--FILE--
<?php
declare(strict_types=1);
class Token {
    public function __construct(public int $id) {}
    public function __destruct() { echo "drop ", $this->id, "\n"; }
}
class Message {
    public function __construct(public Token $token, public float $weight, public string $text = "ok") {}
}
function makeMessage($weight) {
    static $id = 0;
    return new Message(new Token(++$id), $weight);
}
$message = makeMessage(1);
var_dump($message->token->id, $message->weight, $message->text);
try {
    makeMessage([]);
} catch (TypeError $e) {
    unset($e);
    echo "bad weight\n";
}
unset($message);
$message = makeMessage(3);
var_dump($message->token->id);
unset($message);
--EXPECT--
int(1)
float(1)
string(2) "ok"
drop 2
bad weight
drop 1
int(3)
drop 3
