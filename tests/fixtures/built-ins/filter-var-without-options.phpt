--TEST--
filter_var() validates strings and integers
--FILE--
<?php
$values = ['12', ' 12 ', '012', '0x1A', '-0', '9223372036854775808', '1.5', '1,234.5', '', 'yes', 'maybe', 'user@example.com', '"a b"@example.com',
    'user@', '127.0.0.1', '192.168.1.1', '::1', 'example.com', 'exa_mple.com', 'https://example.com/p?q', 'http://', 12, -3, 1.5, true, null, [1]];
$filters = [[FILTER_VALIDATE_INT], [FILTER_VALIDATE_INT, FILTER_FLAG_ALLOW_HEX | FILTER_FLAG_ALLOW_OCTAL], [FILTER_VALIDATE_BOOL, FILTER_NULL_ON_FAILURE],
    [FILTER_VALIDATE_FLOAT], [FILTER_VALIDATE_FLOAT, FILTER_FLAG_ALLOW_THOUSAND], [FILTER_VALIDATE_EMAIL], [FILTER_VALIDATE_IP, FILTER_FLAG_NO_PRIV_RANGE],
    [FILTER_VALIDATE_IP, FILTER_FLAG_IPV6], [FILTER_VALIDATE_DOMAIN, FILTER_FLAG_HOSTNAME], [FILTER_VALIDATE_URL], [FILTER_VALIDATE_URL, FILTER_FLAG_QUERY_REQUIRED],
    [FILTER_VALIDATE_INT, FILTER_FORCE_ARRAY], [FILTER_VALIDATE_INT, FILTER_REQUIRE_ARRAY]];
foreach ($values as $value) {
    echo json_encode($value), ':';
    foreach ($filters as $filter) { echo ' ', json_encode(filter_var($value, ...$filter)); }
    echo ' ', json_encode(filter_var($value, FILTER_VALIDATE_INT)), ' ', json_encode(filter_var($value, FILTER_VALIDATE_EMAIL, FILTER_NULL_ON_FAILURE)), "\n";
}
try { filter_var('x', FILTER_VALIDATE_INT, FILTER_THROW_ON_FAILURE); } catch (Exception $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
--EXPECT--
"12": 12 12 null 12 12 false false false "12" false false [12] false 12 null
" 12 ": 12 12 null 12 12 false false false false false false [12] false 12 null
"012": false 10 null 12 12 false false false "012" false false [false] false false null
"0x1A": false 26 null false false false false false "0x1A" false false [false] false false null
"-0": 0 0 null 0 0 false false false false false false [0] false 0 null
"9223372036854775808": false false null 9.223372036854776e+18 9.223372036854776e+18 false false false "9223372036854775808" false false [false] false false null
"1.5": false false null 1.5 1.5 false false false "1.5" false false [false] false false null
"1,234.5": false false null false 1234.5 false false false false false false [false] false false null
"": false false false false false false false false false false false [false] false false null
"yes": false false true false false false false false "yes" false false [false] false false null
"maybe": false false null false false false false false "maybe" false false [false] false false null
"user@example.com": false false null false false "user@example.com" false false false false false [false] false false "user@example.com"
"\"a b\"@example.com": false false null false false false false false false false false [false] false false null
"user@": false false null false false false false false false false false [false] false false null
"127.0.0.1": false false null false false false "127.0.0.1" false "127.0.0.1" false false [false] false false null
"192.168.1.1": false false null false false false false false "192.168.1.1" false false [false] false false null
"::1": false false null false false false "::1" "::1" false false false [false] false false null
"example.com": false false null false false false false false "example.com" false false [false] false false null
"exa_mple.com": false false null false false false false false false false false [false] false false null
"https:\/\/example.com\/p?q": false false null false false false false false false "https:\/\/example.com\/p?q" "https:\/\/example.com\/p?q" [false] false false null
"http:\/\/": false false null false false false false false false false false [false] false false null
12: 12 12 null 12 12 false false false "12" false false [12] false 12 null
-3: -3 -3 null -3 -3 false false false false false false [-3] false -3 null
1.5: false false null 1.5 1.5 false false false "1.5" false false [false] false false null
true: 1 1 true 1 1 false false false "1" false false [1] false 1 null
null: false false false false false false false false false false false [false] false false null
[1]: false false null false false false false false false false false [1] [1] false null
Filter\FilterFailedException: filter validation failed: filter int not satisfied by 'x'
