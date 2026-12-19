<?php
namespace Phera {
    if (!\function_exists('Phera\snapshot')) {
        function snapshot(): bool { return true; }
    }
}

namespace Rules {
    interface Words { public const TEXT = '(blue|red)'; }
    class Invalid { public const TEXT = '('; }
    trait Matcher {
        public static function matchFromTrait($text, &$output) {
            return preg_match('/^'.Words::TEXT.'$/', $text, $output);
        }
        public static function relative($text, &$output) {
            return preg_match('/^'.static::TEXT.'$/', $text, $output);
        }
    }
    class Red {
        use Matcher;
        public const TEXT = 'red';
    }
    class Blue extends Red { public const TEXT = 'blue'; }
    class Secret { private const TEXT = 'red'; }
    class PreviousMatch {
        function __destruct() { echo "released\n"; }
    }

    function hidden($text, &$output) {
        return preg_match('/^'.Secret::TEXT.'$/', $text, $output);
    }
    function sameCell(&$subject) {
        return preg_match('/^'.Words::TEXT.'$/', $subject, $subject);
    }
    function both($text, &$output) {
        $first = preg_match('/^'.Words::TEXT.'$/', $text, $output);
        $second = preg_match('/'.Words::TEXT.'/', $text, $output);
        return [$first, $second, $output];
    }

    function matchWord($text, &$output) {
        return preg_match('/^'.Words::TEXT.'$/', $text, $output);
    }
    function bad($text, &$output) {
        return preg_match('/^'.Invalid::TEXT.'$/', $text, $output);
    }
    function late($text, &$output) {
        return preg_match('/^'.Later::TEXT.'$/', $text, $output);
    }
    function shadow($text, &$output) {
        return preg_match('/^'.Words::TEXT.'$/', $text, $output);
    }

    // Warm several sites and leave shadow() unbound until after the fork.
    $warm = [];
    matchWord('red', $warm);
    Red::matchFromTrait('red', $warm);
    Red::relative('red', $warm);
    $ignored = Invalid::TEXT;
    \Phera\snapshot();
    $change = isset($_GET['mutate']) || getenv('MUTATE') === '1';
    if ($change) {
        class Later { public const TEXT = 'red'; }
    } else {
        class Later { public const TEXT = 'blue'; }
    }
    $out = ['old'];
    $alias =& $out;
    foreach (['blue', 'green', 'red'] as $text) {
        echo matchWord($text, $alias), ':', implode(',', $out), "\n";
        echo Blue::matchFromTrait($text, $alias), ':', implode(',', $out), "\n";
        echo Red::relative($text, $alias), '/', Blue::relative($text, $alias), "\n";
    }
    echo late('blue', $alias), ':', implode(',', $out), "\n";
    $out = 'red';
    echo sameCell($alias), ':', implode(',', $out), "\n";
    $out = new PreviousMatch;
    echo matchWord('red', $alias), ':', implode(',', $out), "\n";
    echo json_encode(both('dark blue', $alias)), "\n";
    try {
        hidden('red', $alias);
    } catch (\Error $error) {
        echo $error->getMessage(), ':', implode(',', $out), "\n";
    }
    set_error_handler(function ($level, $message) {
        $inner = [];
        echo 'warning:', matchWord('red', $inner), ':', $inner[1], "\n";
        return true;
    });
    $out = ['unchanged'];
    var_dump(bad('blue', $alias), $out);
    restore_error_handler();
    if ($change) {
        function preg_match($pattern, $text, &$output) {
            $output = ['user', $pattern];
            return 7;
        }
    }
    echo shadow('red', $alias), ':', implode(',', $out), "\n";
    echo matchWord('red', $alias), ':', implode(',', $out), "\n";
}
