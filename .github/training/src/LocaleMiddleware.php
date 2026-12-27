<?php
declare(strict_types=1);

namespace Training;

use Closure;

final class LocaleMiddleware implements Middleware
{
    private const array KNOWN = ['en' => 'English', 'nl' => 'Nederlands', 'fr' => 'Français'];

    public function process(Request $request, Closure $next): Response
    {
        $locale = 'en';
        foreach (explode(',', $_SERVER['HTTP_ACCEPT_LANGUAGE'] ?? 'nl-BE,nl;q=0.9,en;q=0.8') as $part) {
            $code = strtolower(substr(trim($part), 0, 2));
            if (isset(self::KNOWN[$code])) {
                $locale = $code;
                break;
            }
        }
        return $next($request->with('locale', $locale));
    }
}
