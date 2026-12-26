<?php
$zone = new DateTimeZone('Asia/Kathmandu');
foreach (['@0', '@-0', '@-0001', '@0007', '@2147483648', '@-62167219200',
          '@9223372036854775807', '@-9223372036854775808', '@1.25', '@-0.500000',
          '@+1', '@', '@9223372036854775808', '@0 tomorrow'] as $input) {
    DateTime::createFromFormat('Y', 'bad');
    $date = date_create_immutable($input, $zone);
    echo $input, ' ', $date ? $date->format('U.u P e T Y-m-d H:i:s') : 'invalid', "\n";
    var_dump(DateTime::getLastErrors());
}
