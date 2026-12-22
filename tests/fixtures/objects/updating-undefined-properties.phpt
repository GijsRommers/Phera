--TEST--
An update creates an undefined property before it warns, and leaves an empty typed one alone
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
class Plain { public int $i = 1; }
#[AllowDynamicProperties] class Open {}
class Setter { function __set($name, $value) { echo "set $name "; } }
class Getter { function __get($name) { echo "get $name "; return null; } }
class Typed { public int $n; public ?array $list; public ?Plain $child; public $gone; function __construct() { unset($this->gone); } }
final readonly class Fixed { public int $z; }
$updates = [
    '++' => function ($o) { $o->x++; },
    '--' => function ($o) { --$o->x; },
    '+=' => function ($o) { $o->x += 1; },
    '.=' => function ($o) { $name = 'x'; $o->$name .= 'a'; },
    '[k]++' => function ($o) { $o->x['k']++; },
    '[k][l] .=' => function ($o) { $o->x['k']['l'] .= 'a'; },
    '[] .=' => function ($o) { $o->x[] .= 'a'; },
    '->y++' => function ($o) { $o->x->y++; },
    '->y->z += 1' => function ($o) { $o->x->y->z += 1; },
    'unset ->y' => function ($o) { unset($o->x->y); },
    'unset ->y->z' => function ($o) { unset($o->x->y->z); },
];
$typed = [
    'n++' => function ($o) { $o->n++; },
    'n[k]++' => function ($o) { $o->n['k']++; },
    'list[k]++' => function ($o) { $o->list['k']++; },
    'list[k] =' => function ($o) { $o->list['k'] = 1; },
    'child->i =' => function ($o) { $o->child->i = 1; },
    'child->i->j =' => function ($o) { $o->child->i->j = 1; },
    '&child->i' => function ($o) { $r = &$o->child->i; },
    'unset child->i' => function ($o) { unset($o->child->i); },
    'gone[k]++' => function ($o) { $o->gone['k']++; },
    'unset gone[k]' => function ($o) { unset($o->gone['k']); },
];
$run = function ($class, $updates) {
    foreach ($updates as $name => $update) {
        echo "$class $name: ";
        $object = new $class;
        try { $update($object); } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), ' '; }
        echo json_encode((array) $object), "\n";
    }
};
foreach (['Plain', 'Open', 'Setter', 'Getter', 'Fixed'] as $class) $run($class, $updates);
$run('Typed', $typed);
--EXPECT--
Plain ++: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] {"i":1,"x":1}
Plain --: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] [Decrement on type null has no effect, this will change in the next major version of PHP] {"i":1,"x":null}
Plain +=: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] {"i":1,"x":1}
Plain .=: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] {"i":1,"x":"a"}
Plain [k]++: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] [Undefined array key "k"] {"i":1,"x":{"k":1}}
Plain [k][l] .=: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] [Undefined array key "k"] [Undefined array key "l"] {"i":1,"x":{"k":{"l":"a"}}}
Plain [] .=: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] {"i":1,"x":["a"]}
Plain ->y++: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] Error Attempt to increment/decrement property "y" on null {"i":1,"x":null}
Plain ->y->z += 1: [Creation of dynamic property Plain::$x is deprecated] [Undefined property: Plain::$x] Error Attempt to modify property "y" on null {"i":1,"x":null}
Plain unset ->y: [Creation of dynamic property Plain::$x is deprecated] {"i":1,"x":null}
Plain unset ->y->z: [Creation of dynamic property Plain::$x is deprecated] {"i":1,"x":null}
Open ++: [Undefined property: Open::$x] {"x":1}
Open --: [Undefined property: Open::$x] [Decrement on type null has no effect, this will change in the next major version of PHP] {"x":null}
Open +=: [Undefined property: Open::$x] {"x":1}
Open .=: [Undefined property: Open::$x] {"x":"a"}
Open [k]++: [Undefined property: Open::$x] [Undefined array key "k"] {"x":{"k":1}}
Open [k][l] .=: [Undefined property: Open::$x] [Undefined array key "k"] [Undefined array key "l"] {"x":{"k":{"l":"a"}}}
Open [] .=: [Undefined property: Open::$x] {"x":["a"]}
Open ->y++: [Undefined property: Open::$x] Error Attempt to increment/decrement property "y" on null {"x":null}
Open ->y->z += 1: [Undefined property: Open::$x] Error Attempt to modify property "y" on null {"x":null}
Open unset ->y: {"x":null}
Open unset ->y->z: {"x":null}
Setter ++: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] {"x":1}
Setter --: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] [Decrement on type null has no effect, this will change in the next major version of PHP] {"x":null}
Setter +=: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] {"x":1}
Setter .=: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] {"x":"a"}
Setter [k]++: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] [Undefined array key "k"] {"x":{"k":1}}
Setter [k][l] .=: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] [Undefined array key "k"] [Undefined array key "l"] {"x":{"k":{"l":"a"}}}
Setter [] .=: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] {"x":["a"]}
Setter ->y++: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] Error Attempt to increment/decrement property "y" on null {"x":null}
Setter ->y->z += 1: [Creation of dynamic property Setter::$x is deprecated] [Undefined property: Setter::$x] Error Attempt to modify property "y" on null {"x":null}
Setter unset ->y: [Creation of dynamic property Setter::$x is deprecated] {"x":null}
Setter unset ->y->z: [Creation of dynamic property Setter::$x is deprecated] {"x":null}
Getter ++: get x [Creation of dynamic property Getter::$x is deprecated] {"x":1}
Getter --: get x [Decrement on type null has no effect, this will change in the next major version of PHP] [Creation of dynamic property Getter::$x is deprecated] {"x":null}
Getter +=: get x [Creation of dynamic property Getter::$x is deprecated] {"x":1}
Getter .=: get x [Creation of dynamic property Getter::$x is deprecated] {"x":"a"}
Getter [k]++: get x [Indirect modification of overloaded property Getter::$x has no effect] [Undefined array key "k"] []
Getter [k][l] .=: get x [Indirect modification of overloaded property Getter::$x has no effect] [Undefined array key "k"] [Undefined array key "l"] []
Getter [] .=: get x [Indirect modification of overloaded property Getter::$x has no effect] []
Getter ->y++: get x [Indirect modification of overloaded property Getter::$x has no effect] Error Attempt to increment/decrement property "y" on null []
Getter ->y->z += 1: get x [Indirect modification of overloaded property Getter::$x has no effect] Error Attempt to modify property "y" on null []
Getter unset ->y: get x [Indirect modification of overloaded property Getter::$x has no effect] []
Getter unset ->y->z: get x [Indirect modification of overloaded property Getter::$x has no effect] []
Fixed ++: Error Cannot create dynamic property Fixed::$x []
Fixed --: Error Cannot create dynamic property Fixed::$x []
Fixed +=: Error Cannot create dynamic property Fixed::$x []
Fixed .=: Error Cannot create dynamic property Fixed::$x []
Fixed [k]++: Error Cannot create dynamic property Fixed::$x []
Fixed [k][l] .=: Error Cannot create dynamic property Fixed::$x []
Fixed [] .=: Error Cannot create dynamic property Fixed::$x []
Fixed ->y++: Error Cannot create dynamic property Fixed::$x []
Fixed ->y->z += 1: Error Cannot create dynamic property Fixed::$x []
Fixed unset ->y: Error Cannot create dynamic property Fixed::$x []
Fixed unset ->y->z: Error Cannot create dynamic property Fixed::$x []
Typed n++: Error Typed property Typed::$n must not be accessed before initialization []
Typed n[k]++: Error Typed property Typed::$n must not be accessed before initialization []
Typed list[k]++: Error Typed property Typed::$list must not be accessed before initialization []
Typed list[k] =: {"list":{"k":1}}
Typed child->i =: Error Attempt to assign property "i" on null []
Typed child->i->j =: Error Attempt to modify property "i" on null []
Typed &child->i: Error Attempt to modify property "i" on null []
Typed unset child->i: []
Typed gone[k]++: [Undefined property: Typed::$gone] [Undefined array key "k"] {"gone":{"k":1}}
Typed unset gone[k]: {"gone":null}
