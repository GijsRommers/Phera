--TEST--
A namespace guard resolves before nested arguments and evaluates one arm
--FILE--
<?php
namespace First {
    function install(): string {
        echo "argument\n";
        if (!\function_exists('First\\strlen')) {
            eval('namespace First; function strlen($s) { echo "shadow\n"; return 99; }');
        }
        return 'abc';
    }

    class Source {
        public function get(string $value): string { echo "$value\n"; return $value; }
        public static function create(): self { return new self(); }
    }

    function cached($source, $name, $flag) {
        return strlen($source?->{$name}($flag ? install() : 'no') ?? 'empty');
    }

    echo cached(Source::create(), 'get', true), "\n";
    echo cached(null, 'get', false), "\n";
    echo cached(Source::create(), 'get', false), "\n";
    echo strlen(Source::create()->get('fresh')), "\n";
}
namespace ReferenceArgument {
    function strlen(&$value): int { $value .= '!'; return 91; }
    function &argument(): string {
        static $state = 'start';
        echo $state, "\n";
        return $state;
    }
    echo strlen(argument()), "\n";
    argument();
}
namespace ReferenceResult {
    function &strlen($value): string {
        static $state = 'original';
        return $state;
    }
    function argument(): string { return 'input'; }
    function update(&$reference): void { $reference = 'changed'; }
    update(strlen(argument()));
    echo strlen(argument()), "\n";
}
namespace Lifetimes {
    class Token {
        function __destruct() { echo "freed\n"; }
    }
    function token(): Token { echo "created\n"; return new Token(); }
    function fail(): never { throw new \RuntimeException('failed'); }
    var_dump(is_object(token()) && \printf("next\n"));
    try {
        echo str_starts_with(token(), fail());
    } catch (\RuntimeException $error) {
        echo $error->getMessage(), "\n";
    } finally {
        echo "finally\n";
    }
}
?>
--EXPECT--
argument
abc
3
5
no
2
fresh
shadow
99
start
91
start!
changed
created
freed
next
bool(true)
created
freed
failed
finally
