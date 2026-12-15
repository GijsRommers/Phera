<?php
// With a return type, PHP looks at the returned variable to check it, inside
// the `try`. So the function itself catches what an error handler throws.

set_error_handler(function (int $level, string $message): never {
    throw new ErrorException($message);
});

function checked(): ?string
{
    try {
        return $missing;
    } catch (Throwable $error) {
        return 'caught inside: ' . $error->getMessage();
    }
}

echo checked(), "\n";
