<?php
class Made { static function here(...$all) { return new RuntimeException('made'); } }
return Made::here(1, named: 'x');
