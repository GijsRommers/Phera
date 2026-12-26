--TEST--
http_response_code() on the command line: no status until the script sets one
--FILE--
<?php ob_start();
var_dump(http_response_code());
var_dump(http_response_code(404));
var_dump(http_response_code());
var_dump(http_response_code(0));
var_dump(http_response_code(503));
var_dump(http_response_code());
--EXPECT--
bool(false)
bool(true)
int(404)
int(404)
int(404)
int(503)
