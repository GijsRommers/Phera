<?php
#[Attribute]
class ProbeModelAttribute {}

class ProbePlainModel {}

#[ProbeModelAttribute]
class ProbeAttributedModel {}

function runReflectionAttributesProbe(object $model): int
{
    $count = 0;
    for ($i = 0; $i < 100000; $i++) {
        $count += count((new ReflectionClass($model))->getAttributes(ProbeModelAttribute::class));
    }
    return $count;
}

$case = $argv[1] ?? '';
if ($case !== 'attributed') {
    echo runReflectionAttributesProbe(new ProbePlainModel()), "\n";
}
if ($case !== 'empty') {
    echo runReflectionAttributesProbe(new ProbeAttributedModel()), "\n";
}
