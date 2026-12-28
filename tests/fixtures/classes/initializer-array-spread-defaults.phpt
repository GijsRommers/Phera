--TEST--
Array unpacking in class constants, property defaults, parameters and static locals
--FILE--
<?php
const EXTRA = [10 => 'ten', 'dup' => 'global', '08' => 'zero', -3 => 'neg'];
class Policy {
    protected const RULES = ['base-uri' => 'baseURI', 'dup' => 'base', '1' => 'one'];
}
class ContentSecurityPolicy extends Policy {
    private const DIRECTIVES = [...parent::RULES, ...EXTRA];
    public array $directives = [...self::DIRECTIVES, 'report-uri' => 'reportURI'];
    public static array $rules = [4 => 'first', ...[], ...[...self::DIRECTIVES], 'dup' => 'last', 'tail'];
    public static function defaults(array $rules = [...parent::RULES, ...EXTRA]) {
        static $local = [...self::DIRECTIVES];
        echo json_encode([$rules, $local]), "\n";
        $local['dup'] = 'edited';
    }
}
$a = new ContentSecurityPolicy;
echo json_encode($a->directives), "\n";
echo json_encode(ContentSecurityPolicy::$rules), "\n";
$a->directives['dup'] = 'changed';
echo (new ContentSecurityPolicy)->directives['dup'], "\n";
ContentSecurityPolicy::defaults();
ContentSecurityPolicy::defaults(['provided']);
--EXPECT--
{"base-uri":"baseURI","dup":"global","0":"one","1":"ten","08":"zero","2":"neg","report-uri":"reportURI"}
{"4":"first","base-uri":"baseURI","dup":"last","5":"one","6":"ten","08":"zero","7":"neg","8":"tail"}
global
[{"base-uri":"baseURI","dup":"global","0":"one","1":"ten","08":"zero","2":"neg"},{"base-uri":"baseURI","dup":"global","0":"one","1":"ten","08":"zero","2":"neg"}]
[["provided"],{"base-uri":"baseURI","dup":"edited","0":"one","1":"ten","08":"zero","2":"neg"}]
