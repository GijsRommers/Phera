<?php

function plaintextGreeting(): string
{
    return 'Hello, World!';
}

function jsonGreeting(): array
{
    return ['message' => plaintextGreeting()];
}
