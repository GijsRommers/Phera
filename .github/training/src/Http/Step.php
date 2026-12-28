<?php
declare(strict_types=1);

namespace Training\Http;

use Closure;

/** One layer around the pages. */
interface Step
{
    /** @param Closure(Input): Output $next */
    public function through(Input $input, Closure $next): Output;
}
