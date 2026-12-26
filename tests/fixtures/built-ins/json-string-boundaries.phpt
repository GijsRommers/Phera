--TEST--
JSON string scanning stops at escapes, invalid UTF-8 and control bytes across word boundaries
--FILE--
<?php
foreach (range(0, 32) as $length) {
    $prefix = str_repeat('a', $length);
    $suffix = str_repeat('z', 17);
    $text = $prefix . "/\"\\\n\x7fé" . $suffix;
    $escaped = $prefix . '\/\"' . '\\\\' . '\n' . "\x7f" . '\u00e9' . $suffix;
    $json = '"' . $escaped . '"';
    if (json_encode($text) !== $json || json_decode($json) !== $text || !json_validate($json)) {
        echo "escape $length\n";
    }
    $path = $prefix . '/path/to/' . $suffix;
    if (json_encode($path, JSON_UNESCAPED_SLASHES) !== '"' . $path . '"') {
        echo "slash $length\n";
    }
    $bad = '"' . $prefix . "é\xe1\x80/😀\xff" . $suffix . '"';
    if (json_decode($bad, true, 512, JSON_INVALID_UTF8_SUBSTITUTE) !== $prefix . "é\u{fffd}\u{fffd}/😀\u{fffd}" . $suffix ||
        json_decode($bad, true, 512, JSON_INVALID_UTF8_IGNORE) !== $prefix . "é/😀" . $suffix ||
        !json_validate($bad, 512, JSON_INVALID_UTF8_IGNORE)) {
        echo "utf8 $length\n";
    }
    foreach (["\x1f" => JSON_ERROR_CTRL_CHAR, "\xff" => JSON_ERROR_UTF8] as $byte => $error) {
        $bad = '"' . $prefix . $byte . $suffix . '"';
        if (json_validate($bad) || json_last_error() !== $error ||
            json_decode($bad) !== null || json_last_error() !== $error) {
            echo "error $length\n";
        }
    }
}
echo "done\n";
?>
--EXPECT--
done
