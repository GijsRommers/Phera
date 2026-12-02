<?php
// Request settings that natives keep in fixed state slots: set by the boot,
// changed by one fork, as the boot left them in the next.
mb_internal_encoding('ISO-8859-1');
ini_set('pcre.backtrack_limit', '10');
date_default_timezone_set('Asia/Tokyo');
json_decode('{');
preg_match('/(a+)+b/', str_repeat('a', 30) . 'c');
$startedWithRequest = isset($_GET['probe']);
Phera\snapshot();

if ($startedWithRequest || !isset($_GET['probe'])) {
    echo "classic\n";
    return;
}
printf("%s %s %s %d %d\n", mb_internal_encoding(), ini_get('pcre.backtrack_limit'),
    date_default_timezone_get(), json_last_error(), preg_last_error());
if (isset($_GET['mutate'])) {
    mb_internal_encoding('UTF-8');
    ini_set('pcre.backtrack_limit', '1000000');
    date_default_timezone_set('Europe/Amsterdam');
    json_decode('[');
    preg_match('/(a+)+b/', str_repeat('a', 30) . 'c');
    printf("%s %s %s %d %d %d\n", mb_internal_encoding(), ini_get('pcre.backtrack_limit'),
        date_default_timezone_get(), json_last_error(), preg_last_error(), mb_strlen('é'));
}
