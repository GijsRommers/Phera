--TEST--
Operators with an integer literal on the right take every value
--EXTENSIONS--
gmp
bcmath
--FILE--
<?php
set_error_handler(function (int $level, string $message) { echo "[$level: $message] "; return true; });
class Text { function __toString(): string { echo '(text) '; return '12'; } }
class Refuses { function __toString(): string { throw new Exception('no text'); } }
class Plain { public $p = 1; }
enum Suit { case Hearts; }
class Lazy { public $p = 5; function __toString(): string { return "lazy $this->p"; } }
function show($v) { return $v instanceof BcMath\Number || $v instanceof GMP ? $v::class . '(' . $v . ')' : var_export($v, true); }
function values() {
    yield 'Text' => new Text;
    yield 'Refuses' => new Refuses;
    yield 'Plain' => new Plain;
    yield 'enum' => Suit::Hearts;
    yield 'GMP' => gmp_init(12);
    yield 'Number' => new BcMath\Number('1.5');
    yield 'lazy ghost' => (new ReflectionClass('Lazy'))->newLazyGhost(function () { echo '(init) '; });
    yield 'array' => [1];
    yield 'null' => null;
    yield 'true' => true;
    yield 'float' => 2.5;
    yield 'NAN' => NAN;
    yield 'digits' => '12abc';
    yield 'letters' => 'abc';
    yield 'resource' => STDIN;
}

$tests = [
    '. 1' => function ($v) { return $v . 1; },
    '.= 1' => function ($v) { $v .= 1; return $v; },
    '+ 1' => function ($v) { return $v + 1; },
    '+= 1' => function ($v) { $v += 1; return $v; },
    '- 1' => function ($v) { return $v - 1; },
    '-= 1' => function ($v) { $v -= 1; return $v; },
    '* 1' => function ($v) { return $v * 1; },
    '*= 1' => function ($v) { $v *= 1; return $v; },
    '/ 1' => function ($v) { return $v / 1; },
    '/= 1' => function ($v) { $v /= 1; return $v; },
    '% 1' => function ($v) { return $v % 1; },
    '%= 1' => function ($v) { $v %= 1; return $v; },
    '** 1' => function ($v) { return $v ** 1; },
    '**= 1' => function ($v) { $v **= 1; return $v; },
    '<< 1' => function ($v) { return $v << 1; },
    '<<= 1' => function ($v) { $v <<= 1; return $v; },
    '>> 1' => function ($v) { return $v >> 1; },
    '>>= 1' => function ($v) { $v >>= 1; return $v; },
    '| 1' => function ($v) { return $v | 1; },
    '|= 1' => function ($v) { $v |= 1; return $v; },
    '& 1' => function ($v) { return $v & 1; },
    '&= 1' => function ($v) { $v &= 1; return $v; },
    '^ 1' => function ($v) { return $v ^ 1; },
    '^= 1' => function ($v) { $v ^= 1; return $v; },
    '<=> 1' => function ($v) { return $v <=> 1; },
    '== 1' => function ($v) { return $v == 1; },
    'if == 1' => function ($v) { if ($v == 1) return 'yes'; return 'no'; },
    'unless == 1' => function ($v) { return !($v == 1) ? 'no' : 'yes'; },
    '!= 1' => function ($v) { return $v != 1; },
    'if != 1' => function ($v) { if ($v != 1) return 'yes'; return 'no'; },
    'unless != 1' => function ($v) { return !($v != 1) ? 'no' : 'yes'; },
    '=== 1' => function ($v) { return $v === 1; },
    'if === 1' => function ($v) { if ($v === 1) return 'yes'; return 'no'; },
    'unless === 1' => function ($v) { return !($v === 1) ? 'no' : 'yes'; },
    '< 1' => function ($v) { return $v < 1; },
    'if < 1' => function ($v) { if ($v < 1) return 'yes'; return 'no'; },
    'unless < 1' => function ($v) { return !($v < 1) ? 'no' : 'yes'; },
    '<= 1' => function ($v) { return $v <= 1; },
    'if <= 1' => function ($v) { if ($v <= 1) return 'yes'; return 'no'; },
    'unless <= 1' => function ($v) { return !($v <= 1) ? 'no' : 'yes'; },
    '> 1' => function ($v) { return $v > 1; },
    'if > 1' => function ($v) { if ($v > 1) return 'yes'; return 'no'; },
    'unless > 1' => function ($v) { return !($v > 1) ? 'no' : 'yes'; },
    '>= 1' => function ($v) { return $v >= 1; },
    'if >= 1' => function ($v) { if ($v >= 1) return 'yes'; return 'no'; },
    'unless >= 1' => function ($v) { return !($v >= 1) ? 'no' : 'yes'; },
];
foreach ($tests as $name => $test) {
    echo "--- $name\n";
    foreach (values() as $kind => $value) {
        try {
            echo "$kind: ";
            echo show($test($value)), "\n";
        } catch (Throwable $error) {
            echo $error::class, ': ', $error->getMessage(), "\n";
        }
    }
}

echo "--- in a loop\n";
function repeated($v) { $all = []; for ($i = 0; $i < 3; $i++) { $all[] = $v . 1; if ($v == 12) $all[] = 'twelve'; } return implode(',', $all); }
echo repeated(5), ' ', repeated(new Text), ' ', repeated(new BcMath\Number('12.0')), "\n";
function mixed(array $values) { $out = ''; foreach ($values as $v) { $out = $out . ($v . 1) . ' '; } return $out; }
echo mixed([1, 2, 3, 'a', new Text, 4]), "\n";
echo implode(' ', array_map(fn($v) => $v . 1, [1, new Text, 'b'])), "\n";
class Holder { public $inner; function all() { echo $this->inner . 1, ' '; return $this . 2; } function __toString(): string { return 'holder'; } }
$holder = new Holder; $holder->inner = new Text;
echo $holder->all(), "\n";
print $holder . 1;
?>
--EXPECT--
--- . 1
Text: (text) '121'
Refuses: Exception: no text
Plain: Error: Object of class Plain could not be converted to string
enum: Error: Object of class Suit could not be converted to string
GMP: '121'
Number: '1.51'
lazy ghost: (init) 'lazy 51'
array: [2: Array to string conversion] 'Array1'
null: '1'
true: '11'
float: '2.51'
NAN: [2: unexpected NAN value was coerced to string] 'NAN1'
digits: '12abc1'
letters: 'abc1'
resource: 'Resource id #11'
--- .= 1
Text: (text) '121'
Refuses: Exception: no text
Plain: Error: Object of class Plain could not be converted to string
enum: Error: Object of class Suit could not be converted to string
GMP: '121'
Number: '1.51'
lazy ghost: (init) 'lazy 51'
array: [2: Array to string conversion] 'Array1'
null: '1'
true: '11'
float: '2.51'
NAN: [2: unexpected NAN value was coerced to string] 'NAN1'
digits: '12abc1'
letters: 'abc1'
resource: 'Resource id #11'
--- + 1
Text: TypeError: Unsupported operand types: Text + int
Refuses: TypeError: Unsupported operand types: Refuses + int
Plain: TypeError: Unsupported operand types: Plain + int
enum: TypeError: Unsupported operand types: Suit + int
GMP: GMP(13)
Number: BcMath\Number(2.5)
lazy ghost: TypeError: Unsupported operand types: Lazy + int
array: TypeError: Unsupported operand types: array + int
null: 1
true: 2
float: 3.5
NAN: NAN
digits: [2: A non-numeric value encountered] 13
letters: TypeError: Unsupported operand types: string + int
resource: TypeError: Unsupported operand types: resource + int
--- += 1
Text: TypeError: Unsupported operand types: Text + int
Refuses: TypeError: Unsupported operand types: Refuses + int
Plain: TypeError: Unsupported operand types: Plain + int
enum: TypeError: Unsupported operand types: Suit + int
GMP: GMP(13)
Number: BcMath\Number(2.5)
lazy ghost: TypeError: Unsupported operand types: Lazy + int
array: TypeError: Unsupported operand types: array + int
null: 1
true: 2
float: 3.5
NAN: NAN
digits: [2: A non-numeric value encountered] 13
letters: TypeError: Unsupported operand types: string + int
resource: TypeError: Unsupported operand types: resource + int
--- - 1
Text: TypeError: Unsupported operand types: Text - int
Refuses: TypeError: Unsupported operand types: Refuses - int
Plain: TypeError: Unsupported operand types: Plain - int
enum: TypeError: Unsupported operand types: Suit - int
GMP: GMP(11)
Number: BcMath\Number(0.5)
lazy ghost: TypeError: Unsupported operand types: Lazy - int
array: TypeError: Unsupported operand types: array - int
null: -1
true: 0
float: 1.5
NAN: NAN
digits: [2: A non-numeric value encountered] 11
letters: TypeError: Unsupported operand types: string - int
resource: TypeError: Unsupported operand types: resource - int
--- -= 1
Text: TypeError: Unsupported operand types: Text - int
Refuses: TypeError: Unsupported operand types: Refuses - int
Plain: TypeError: Unsupported operand types: Plain - int
enum: TypeError: Unsupported operand types: Suit - int
GMP: GMP(11)
Number: BcMath\Number(0.5)
lazy ghost: TypeError: Unsupported operand types: Lazy - int
array: TypeError: Unsupported operand types: array - int
null: -1
true: 0
float: 1.5
NAN: NAN
digits: [2: A non-numeric value encountered] 11
letters: TypeError: Unsupported operand types: string - int
resource: TypeError: Unsupported operand types: resource - int
--- * 1
Text: TypeError: Unsupported operand types: Text * int
Refuses: TypeError: Unsupported operand types: Refuses * int
Plain: TypeError: Unsupported operand types: Plain * int
enum: TypeError: Unsupported operand types: Suit * int
GMP: GMP(12)
Number: BcMath\Number(1.5)
lazy ghost: TypeError: Unsupported operand types: Lazy * int
array: TypeError: Unsupported operand types: array * int
null: 0
true: 1
float: 2.5
NAN: NAN
digits: [2: A non-numeric value encountered] 12
letters: TypeError: Unsupported operand types: string * int
resource: TypeError: Unsupported operand types: resource * int
--- *= 1
Text: TypeError: Unsupported operand types: Text * int
Refuses: TypeError: Unsupported operand types: Refuses * int
Plain: TypeError: Unsupported operand types: Plain * int
enum: TypeError: Unsupported operand types: Suit * int
GMP: GMP(12)
Number: BcMath\Number(1.5)
lazy ghost: TypeError: Unsupported operand types: Lazy * int
array: TypeError: Unsupported operand types: array * int
null: 0
true: 1
float: 2.5
NAN: NAN
digits: [2: A non-numeric value encountered] 12
letters: TypeError: Unsupported operand types: string * int
resource: TypeError: Unsupported operand types: resource * int
--- / 1
Text: TypeError: Unsupported operand types: Text / int
Refuses: TypeError: Unsupported operand types: Refuses / int
Plain: TypeError: Unsupported operand types: Plain / int
enum: TypeError: Unsupported operand types: Suit / int
GMP: GMP(12)
Number: BcMath\Number(1.5)
lazy ghost: TypeError: Unsupported operand types: Lazy / int
array: TypeError: Unsupported operand types: array / int
null: 0
true: 1
float: 2.5
NAN: NAN
digits: [2: A non-numeric value encountered] 12
letters: TypeError: Unsupported operand types: string / int
resource: TypeError: Unsupported operand types: resource / int
--- /= 1
Text: TypeError: Unsupported operand types: Text / int
Refuses: TypeError: Unsupported operand types: Refuses / int
Plain: TypeError: Unsupported operand types: Plain / int
enum: TypeError: Unsupported operand types: Suit / int
GMP: GMP(12)
Number: BcMath\Number(1.5)
lazy ghost: TypeError: Unsupported operand types: Lazy / int
array: TypeError: Unsupported operand types: array / int
null: 0
true: 1
float: 2.5
NAN: NAN
digits: [2: A non-numeric value encountered] 12
letters: TypeError: Unsupported operand types: string / int
resource: TypeError: Unsupported operand types: resource / int
--- % 1
Text: TypeError: Unsupported operand types: Text % int
Refuses: TypeError: Unsupported operand types: Refuses % int
Plain: TypeError: Unsupported operand types: Plain % int
enum: TypeError: Unsupported operand types: Suit % int
GMP: GMP(0)
Number: BcMath\Number(0.5)
lazy ghost: TypeError: Unsupported operand types: Lazy % int
array: TypeError: Unsupported operand types: array % int
null: 0
true: 0
float: [8192: Implicit conversion from float 2.5 to int loses precision] 0
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 0
letters: TypeError: Unsupported operand types: string % int
resource: TypeError: Unsupported operand types: resource % int
--- %= 1
Text: TypeError: Unsupported operand types: Text % int
Refuses: TypeError: Unsupported operand types: Refuses % int
Plain: TypeError: Unsupported operand types: Plain % int
enum: TypeError: Unsupported operand types: Suit % int
GMP: GMP(0)
Number: BcMath\Number(0.5)
lazy ghost: TypeError: Unsupported operand types: Lazy % int
array: TypeError: Unsupported operand types: array % int
null: 0
true: 0
float: [8192: Implicit conversion from float 2.5 to int loses precision] 0
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 0
letters: TypeError: Unsupported operand types: string % int
resource: TypeError: Unsupported operand types: resource % int
--- ** 1
Text: TypeError: Unsupported operand types: Text ** int
Refuses: TypeError: Unsupported operand types: Refuses ** int
Plain: TypeError: Unsupported operand types: Plain ** int
enum: TypeError: Unsupported operand types: Suit ** int
GMP: GMP(12)
Number: BcMath\Number(1.5)
lazy ghost: TypeError: Unsupported operand types: Lazy ** int
array: TypeError: Unsupported operand types: array ** int
null: 0
true: 1
float: 2.5
NAN: NAN
digits: [2: A non-numeric value encountered] 12
letters: TypeError: Unsupported operand types: string ** int
resource: TypeError: Unsupported operand types: resource ** int
--- **= 1
Text: TypeError: Unsupported operand types: Text ** int
Refuses: TypeError: Unsupported operand types: Refuses ** int
Plain: TypeError: Unsupported operand types: Plain ** int
enum: TypeError: Unsupported operand types: Suit ** int
GMP: GMP(12)
Number: BcMath\Number(1.5)
lazy ghost: TypeError: Unsupported operand types: Lazy ** int
array: TypeError: Unsupported operand types: array ** int
null: 0
true: 1
float: 2.5
NAN: NAN
digits: [2: A non-numeric value encountered] 12
letters: TypeError: Unsupported operand types: string ** int
resource: TypeError: Unsupported operand types: resource ** int
--- << 1
Text: TypeError: Unsupported operand types: Text << int
Refuses: TypeError: Unsupported operand types: Refuses << int
Plain: TypeError: Unsupported operand types: Plain << int
enum: TypeError: Unsupported operand types: Suit << int
GMP: GMP(24)
Number: TypeError: Unsupported operand types: BcMath\Number << int
lazy ghost: TypeError: Unsupported operand types: Lazy << int
array: TypeError: Unsupported operand types: array << int
null: 0
true: 2
float: [8192: Implicit conversion from float 2.5 to int loses precision] 4
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 24
letters: TypeError: Unsupported operand types: string << int
resource: TypeError: Unsupported operand types: resource << int
--- <<= 1
Text: TypeError: Unsupported operand types: Text << int
Refuses: TypeError: Unsupported operand types: Refuses << int
Plain: TypeError: Unsupported operand types: Plain << int
enum: TypeError: Unsupported operand types: Suit << int
GMP: GMP(24)
Number: TypeError: Unsupported operand types: BcMath\Number << int
lazy ghost: TypeError: Unsupported operand types: Lazy << int
array: TypeError: Unsupported operand types: array << int
null: 0
true: 2
float: [8192: Implicit conversion from float 2.5 to int loses precision] 4
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 24
letters: TypeError: Unsupported operand types: string << int
resource: TypeError: Unsupported operand types: resource << int
--- >> 1
Text: TypeError: Unsupported operand types: Text >> int
Refuses: TypeError: Unsupported operand types: Refuses >> int
Plain: TypeError: Unsupported operand types: Plain >> int
enum: TypeError: Unsupported operand types: Suit >> int
GMP: GMP(6)
Number: TypeError: Unsupported operand types: BcMath\Number >> int
lazy ghost: TypeError: Unsupported operand types: Lazy >> int
array: TypeError: Unsupported operand types: array >> int
null: 0
true: 0
float: [8192: Implicit conversion from float 2.5 to int loses precision] 1
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 6
letters: TypeError: Unsupported operand types: string >> int
resource: TypeError: Unsupported operand types: resource >> int
--- >>= 1
Text: TypeError: Unsupported operand types: Text >> int
Refuses: TypeError: Unsupported operand types: Refuses >> int
Plain: TypeError: Unsupported operand types: Plain >> int
enum: TypeError: Unsupported operand types: Suit >> int
GMP: GMP(6)
Number: TypeError: Unsupported operand types: BcMath\Number >> int
lazy ghost: TypeError: Unsupported operand types: Lazy >> int
array: TypeError: Unsupported operand types: array >> int
null: 0
true: 0
float: [8192: Implicit conversion from float 2.5 to int loses precision] 1
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 6
letters: TypeError: Unsupported operand types: string >> int
resource: TypeError: Unsupported operand types: resource >> int
--- | 1
Text: TypeError: Unsupported operand types: Text | int
Refuses: TypeError: Unsupported operand types: Refuses | int
Plain: TypeError: Unsupported operand types: Plain | int
enum: TypeError: Unsupported operand types: Suit | int
GMP: GMP(13)
Number: TypeError: Unsupported operand types: BcMath\Number | int
lazy ghost: TypeError: Unsupported operand types: Lazy | int
array: TypeError: Unsupported operand types: array | int
null: 1
true: 1
float: [8192: Implicit conversion from float 2.5 to int loses precision] 3
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 1
digits: [2: A non-numeric value encountered] 13
letters: TypeError: Unsupported operand types: string | int
resource: TypeError: Unsupported operand types: resource | int
--- |= 1
Text: TypeError: Unsupported operand types: Text | int
Refuses: TypeError: Unsupported operand types: Refuses | int
Plain: TypeError: Unsupported operand types: Plain | int
enum: TypeError: Unsupported operand types: Suit | int
GMP: GMP(13)
Number: TypeError: Unsupported operand types: BcMath\Number | int
lazy ghost: TypeError: Unsupported operand types: Lazy | int
array: TypeError: Unsupported operand types: array | int
null: 1
true: 1
float: [8192: Implicit conversion from float 2.5 to int loses precision] 3
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 1
digits: [2: A non-numeric value encountered] 13
letters: TypeError: Unsupported operand types: string | int
resource: TypeError: Unsupported operand types: resource | int
--- & 1
Text: TypeError: Unsupported operand types: Text & int
Refuses: TypeError: Unsupported operand types: Refuses & int
Plain: TypeError: Unsupported operand types: Plain & int
enum: TypeError: Unsupported operand types: Suit & int
GMP: GMP(0)
Number: TypeError: Unsupported operand types: BcMath\Number & int
lazy ghost: TypeError: Unsupported operand types: Lazy & int
array: TypeError: Unsupported operand types: array & int
null: 0
true: 1
float: [8192: Implicit conversion from float 2.5 to int loses precision] 0
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 0
letters: TypeError: Unsupported operand types: string & int
resource: TypeError: Unsupported operand types: resource & int
--- &= 1
Text: TypeError: Unsupported operand types: Text & int
Refuses: TypeError: Unsupported operand types: Refuses & int
Plain: TypeError: Unsupported operand types: Plain & int
enum: TypeError: Unsupported operand types: Suit & int
GMP: GMP(0)
Number: TypeError: Unsupported operand types: BcMath\Number & int
lazy ghost: TypeError: Unsupported operand types: Lazy & int
array: TypeError: Unsupported operand types: array & int
null: 0
true: 1
float: [8192: Implicit conversion from float 2.5 to int loses precision] 0
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 0
digits: [2: A non-numeric value encountered] 0
letters: TypeError: Unsupported operand types: string & int
resource: TypeError: Unsupported operand types: resource & int
--- ^ 1
Text: TypeError: Unsupported operand types: Text ^ int
Refuses: TypeError: Unsupported operand types: Refuses ^ int
Plain: TypeError: Unsupported operand types: Plain ^ int
enum: TypeError: Unsupported operand types: Suit ^ int
GMP: GMP(13)
Number: TypeError: Unsupported operand types: BcMath\Number ^ int
lazy ghost: TypeError: Unsupported operand types: Lazy ^ int
array: TypeError: Unsupported operand types: array ^ int
null: 1
true: 0
float: [8192: Implicit conversion from float 2.5 to int loses precision] 3
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 1
digits: [2: A non-numeric value encountered] 13
letters: TypeError: Unsupported operand types: string ^ int
resource: TypeError: Unsupported operand types: resource ^ int
--- ^= 1
Text: TypeError: Unsupported operand types: Text ^ int
Refuses: TypeError: Unsupported operand types: Refuses ^ int
Plain: TypeError: Unsupported operand types: Plain ^ int
enum: TypeError: Unsupported operand types: Suit ^ int
GMP: GMP(13)
Number: TypeError: Unsupported operand types: BcMath\Number ^ int
lazy ghost: TypeError: Unsupported operand types: Lazy ^ int
array: TypeError: Unsupported operand types: array ^ int
null: 1
true: 0
float: [8192: Implicit conversion from float 2.5 to int loses precision] 3
NAN: [2: The float NAN is not representable as an int, cast occurred] [8192: Implicit conversion from float NAN to int loses precision] 1
digits: [2: A non-numeric value encountered] 13
letters: TypeError: Unsupported operand types: string ^ int
resource: TypeError: Unsupported operand types: resource ^ int
--- <=> 1
Text: [8: Object of class Text could not be converted to int] 0
Refuses: [8: Object of class Refuses could not be converted to int] 0
Plain: [8: Object of class Plain could not be converted to int] 0
enum: 1
GMP: 1
Number: 1
lazy ghost: [8: Object of class Lazy could not be converted to int] 0
array: 1
null: -1
true: 0
float: 1
NAN: 1
digits: 1
letters: 1
resource: 0
--- == 1
Text: [8: Object of class Text could not be converted to int] true
Refuses: [8: Object of class Refuses could not be converted to int] true
Plain: [8: Object of class Plain could not be converted to int] true
enum: false
GMP: false
Number: false
lazy ghost: [8: Object of class Lazy could not be converted to int] true
array: false
null: false
true: true
float: false
NAN: false
digits: false
letters: false
resource: true
--- if == 1
Text: [8: Object of class Text could not be converted to int] 'yes'
Refuses: [8: Object of class Refuses could not be converted to int] 'yes'
Plain: [8: Object of class Plain could not be converted to int] 'yes'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'yes'
array: 'no'
null: 'no'
true: 'yes'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'yes'
--- unless == 1
Text: [8: Object of class Text could not be converted to int] 'yes'
Refuses: [8: Object of class Refuses could not be converted to int] 'yes'
Plain: [8: Object of class Plain could not be converted to int] 'yes'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'yes'
array: 'no'
null: 'no'
true: 'yes'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'yes'
--- != 1
Text: [8: Object of class Text could not be converted to int] false
Refuses: [8: Object of class Refuses could not be converted to int] false
Plain: [8: Object of class Plain could not be converted to int] false
enum: true
GMP: true
Number: true
lazy ghost: [8: Object of class Lazy could not be converted to int] false
array: true
null: true
true: false
float: true
NAN: true
digits: true
letters: true
resource: false
--- if != 1
Text: [8: Object of class Text could not be converted to int] 'no'
Refuses: [8: Object of class Refuses could not be converted to int] 'no'
Plain: [8: Object of class Plain could not be converted to int] 'no'
enum: 'yes'
GMP: 'yes'
Number: 'yes'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'no'
array: 'yes'
null: 'yes'
true: 'no'
float: 'yes'
NAN: 'yes'
digits: 'yes'
letters: 'yes'
resource: 'no'
--- unless != 1
Text: [8: Object of class Text could not be converted to int] 'no'
Refuses: [8: Object of class Refuses could not be converted to int] 'no'
Plain: [8: Object of class Plain could not be converted to int] 'no'
enum: 'yes'
GMP: 'yes'
Number: 'yes'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'no'
array: 'yes'
null: 'yes'
true: 'no'
float: 'yes'
NAN: 'yes'
digits: 'yes'
letters: 'yes'
resource: 'no'
--- === 1
Text: false
Refuses: false
Plain: false
enum: false
GMP: false
Number: false
lazy ghost: false
array: false
null: false
true: false
float: false
NAN: false
digits: false
letters: false
resource: false
--- if === 1
Text: 'no'
Refuses: 'no'
Plain: 'no'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: 'no'
array: 'no'
null: 'no'
true: 'no'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'no'
--- unless === 1
Text: 'no'
Refuses: 'no'
Plain: 'no'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: 'no'
array: 'no'
null: 'no'
true: 'no'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'no'
--- < 1
Text: [8: Object of class Text could not be converted to int] false
Refuses: [8: Object of class Refuses could not be converted to int] false
Plain: [8: Object of class Plain could not be converted to int] false
enum: false
GMP: false
Number: false
lazy ghost: [8: Object of class Lazy could not be converted to int] false
array: false
null: true
true: false
float: false
NAN: false
digits: false
letters: false
resource: false
--- if < 1
Text: [8: Object of class Text could not be converted to int] 'no'
Refuses: [8: Object of class Refuses could not be converted to int] 'no'
Plain: [8: Object of class Plain could not be converted to int] 'no'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'no'
array: 'no'
null: 'yes'
true: 'no'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'no'
--- unless < 1
Text: [8: Object of class Text could not be converted to int] 'no'
Refuses: [8: Object of class Refuses could not be converted to int] 'no'
Plain: [8: Object of class Plain could not be converted to int] 'no'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'no'
array: 'no'
null: 'yes'
true: 'no'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'no'
--- <= 1
Text: [8: Object of class Text could not be converted to int] true
Refuses: [8: Object of class Refuses could not be converted to int] true
Plain: [8: Object of class Plain could not be converted to int] true
enum: false
GMP: false
Number: false
lazy ghost: [8: Object of class Lazy could not be converted to int] true
array: false
null: true
true: true
float: false
NAN: false
digits: false
letters: false
resource: true
--- if <= 1
Text: [8: Object of class Text could not be converted to int] 'yes'
Refuses: [8: Object of class Refuses could not be converted to int] 'yes'
Plain: [8: Object of class Plain could not be converted to int] 'yes'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'yes'
array: 'no'
null: 'yes'
true: 'yes'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'yes'
--- unless <= 1
Text: [8: Object of class Text could not be converted to int] 'yes'
Refuses: [8: Object of class Refuses could not be converted to int] 'yes'
Plain: [8: Object of class Plain could not be converted to int] 'yes'
enum: 'no'
GMP: 'no'
Number: 'no'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'yes'
array: 'no'
null: 'yes'
true: 'yes'
float: 'no'
NAN: 'no'
digits: 'no'
letters: 'no'
resource: 'yes'
--- > 1
Text: [8: Object of class Text could not be converted to int] false
Refuses: [8: Object of class Refuses could not be converted to int] false
Plain: [8: Object of class Plain could not be converted to int] false
enum: false
GMP: true
Number: true
lazy ghost: [8: Object of class Lazy could not be converted to int] false
array: true
null: false
true: false
float: true
NAN: false
digits: true
letters: true
resource: false
--- if > 1
Text: [8: Object of class Text could not be converted to int] 'no'
Refuses: [8: Object of class Refuses could not be converted to int] 'no'
Plain: [8: Object of class Plain could not be converted to int] 'no'
enum: 'no'
GMP: 'yes'
Number: 'yes'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'no'
array: 'yes'
null: 'no'
true: 'no'
float: 'yes'
NAN: 'no'
digits: 'yes'
letters: 'yes'
resource: 'no'
--- unless > 1
Text: [8: Object of class Text could not be converted to int] 'no'
Refuses: [8: Object of class Refuses could not be converted to int] 'no'
Plain: [8: Object of class Plain could not be converted to int] 'no'
enum: 'no'
GMP: 'yes'
Number: 'yes'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'no'
array: 'yes'
null: 'no'
true: 'no'
float: 'yes'
NAN: 'no'
digits: 'yes'
letters: 'yes'
resource: 'no'
--- >= 1
Text: [8: Object of class Text could not be converted to int] true
Refuses: [8: Object of class Refuses could not be converted to int] true
Plain: [8: Object of class Plain could not be converted to int] true
enum: false
GMP: true
Number: true
lazy ghost: [8: Object of class Lazy could not be converted to int] true
array: true
null: false
true: true
float: true
NAN: false
digits: true
letters: true
resource: true
--- if >= 1
Text: [8: Object of class Text could not be converted to int] 'yes'
Refuses: [8: Object of class Refuses could not be converted to int] 'yes'
Plain: [8: Object of class Plain could not be converted to int] 'yes'
enum: 'no'
GMP: 'yes'
Number: 'yes'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'yes'
array: 'yes'
null: 'no'
true: 'yes'
float: 'yes'
NAN: 'no'
digits: 'yes'
letters: 'yes'
resource: 'yes'
--- unless >= 1
Text: [8: Object of class Text could not be converted to int] 'yes'
Refuses: [8: Object of class Refuses could not be converted to int] 'yes'
Plain: [8: Object of class Plain could not be converted to int] 'yes'
enum: 'no'
GMP: 'yes'
Number: 'yes'
lazy ghost: [8: Object of class Lazy could not be converted to int] 'yes'
array: 'yes'
null: 'no'
true: 'yes'
float: 'yes'
NAN: 'no'
digits: 'yes'
letters: 'yes'
resource: 'yes'
--- in a loop
51,51,51 (text) [8: Object of class Text could not be converted to int] (text) [8: Object of class Text could not be converted to int] (text) [8: Object of class Text could not be converted to int] 121,121,121 12.01,twelve,12.01,twelve,12.01,twelve
(text) 11 21 31 a1 121 41 
(text) 11 121 b1
(text) 121 holder2
holder1
