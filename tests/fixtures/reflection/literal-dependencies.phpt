--TEST--
Reflected injection checks all arguments, leaves array defaults shared until written and runs effects once
--FILE--
<?php
interface Transport {}
class Client implements Transport {}
class Consumer {
    public ?Transport $fallback;
    public function __construct(
        public readonly Transport $client,
        ?Transport $fallback = null,
        public int $limit = 10,
        string|int $unused = 'fast',
        public array $options = ['tries' => 1]
    ) {
        $this->fallback = $fallback;
    }
}
class Ticket {
    public function __construct() { echo "issued\n"; }
}
class Delivery {
    public function __construct(public Ticket $ticket = new Ticket) {}
}
$client = new Client;
$class = new ReflectionClass(Consumer::class);
for ($i = 0; $i < 2; ++$i) {
    $a = $class->newInstance($client);
    $a->options['tries']++;
    $b = $class->newInstanceArgs(['limit' => 7, 'client' => $client]);
    var_dump($a->client === $b->client, $a->limit, $b->limit, $b->options, $b->fallback);
    try { $class->newInstance($client, unused: []); }
    catch (TypeError $e) { echo "unused checked\n"; }
    $args = [$client, 'limit' => '42'];
    var_dump($class->newInstanceArgs($args)->limit, $args['limit']);
    (new ReflectionClass(Delivery::class))->newInstance();
}
?>
--EXPECT--
bool(true)
int(10)
int(7)
array(1) {
  ["tries"]=>
  int(1)
}
NULL
unused checked
int(42)
string(2) "42"
issued
bool(true)
int(10)
int(7)
array(1) {
  ["tries"]=>
  int(1)
}
NULL
unused checked
int(42)
string(2) "42"
issued
