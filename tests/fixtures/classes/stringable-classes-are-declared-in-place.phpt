--TEST--
A class with __toString() is declared where it stands
--FILE--
<?php
// PHP declares a class of the file's top level before the code runs only if
// the class implements no interface and uses no trait. `__toString()` makes
// a class implement Stringable.
if (true) {
    class Money { const FROM = 'the branch'; function __toString() { return 'a'; } }
    echo Money::FROM, "\n";
} else {
    class Money { const FROM = 'the other branch'; }
}
eval('if (true) { class Label { const FROM = "the branch"; function __toString(): string { return ""; } } echo Label::FROM, "\n"; return; }
      class Label { const FROM = "after it"; function __toString(): string { return ""; } }');
eval('if (true) { interface Text { const FROM = "the branch"; function __toString(): string; } echo Text::FROM, "\n"; return; }
      interface Text { function __toString(): string; }');
eval('class Base { function __toString(): string { return ""; } }
      if (true) { class Child extends Base { const FROM = "the branch"; } echo Child::FROM, "\n"; return; }
      class Child extends Base { const FROM = "after it"; }');
eval('var_dump(class_exists("Early", false), class_exists("Late", false), class_exists("LateChild", false), trait_exists("EarlyTrait", false), interface_exists("LateInterface", false), interface_exists("EarlyInterface", false));
      class Early { function toString() { return ""; } }
      class Late { function __TOSTRING(): string { return ""; } }
      class LateChild extends Late {}
      trait EarlyTrait { function __toString(): string { return ""; } }
      interface LateInterface { function __toString(): string; }
      interface EarlyInterface {}
      var_dump(class_exists("Late", false), (string) new LateChild);');
// Bare braces do not end the top level.
eval('{ var_dump(class_exists("Braced", false), function_exists("braced")); { class Braced {} function braced() {} } }');
eval('if (true) { var_dump(class_exists("Conditional", false), function_exists("conditional")); class Conditional {} function conditional() {} }');
eval('function outer() { { function inner() {} } } var_dump(function_exists("inner")); outer(); var_dump(function_exists("inner"));');
// Without `__toString()` the class after the branch comes first.
if (true) { class Plain { const FROM = 'the branch'; } return; }
class Plain { const FROM = 'after it'; }
?>
--EXPECTF--
the branch
the branch
the branch
the branch
bool(true)
bool(false)
bool(false)
bool(true)
bool(false)
bool(true)
bool(true)
string(0) ""
bool(true)
bool(true)
bool(false)
bool(false)
bool(false)
bool(true)

Fatal error: Cannot redeclare class Plain (previously declared in %s:32) in %s on line 31
