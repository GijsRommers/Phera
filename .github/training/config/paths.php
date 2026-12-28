<?php
$storage = getenv('TRAINING_STORAGE') ?: sys_get_temp_dir() . '/phera-training';
if (!is_dir($storage)) {
    mkdir($storage, 0o700, true);
}
return ['storage' => $storage, 'database' => "$storage/shop.sqlite", 'templates' => dirname(__DIR__) . '/templates', 'theme' => dirname(__DIR__) . '/theme'];
