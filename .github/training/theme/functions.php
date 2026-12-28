<?php
/*
 * A journal in the older style of PHP: functions, arrays by reference,
 * callbacks by name, and HTML with PHP in between.
 */

namespace Training\Theme;

$hooks = array();
$options = array('columns' => 2, 'date' => 'F jS, Y', 'smileys' => array(':)' => '☺', ':(' => '☹'));

function listen($name, $callback, $order = 10, $count = 1)
{
    global $hooks;
    $hooks[$name][$order][] = array('call' => $callback, 'count' => $count);
    return true;
}

function change($name, $value)
{
    global $hooks;
    if (empty($hooks[$name])) {
        return $value;
    }
    $arguments = func_get_args();
    array_shift($arguments);
    ksort($hooks[$name]);
    reset($hooks[$name]);
    do {
        foreach ((array) current($hooks[$name]) as $hook) {
            $arguments[0] = $value;
            if ($hook['count'] >= count($arguments)) {
                $value = call_user_func_array($hook['call'], $arguments);
            } else {
                $value = call_user_func_array($hook['call'], array_slice($arguments, 0, (int) $hook['count']));
            }
        }
    } while (next($hooks[$name]) !== false);
    return $value;
}

function option($name, $otherwise = false)
{
    static $asked = array();
    if (!isset($asked[$name])) {
        $asked[$name] = isset($GLOBALS['options'][$name]) ? $GLOBALS['options'][$name] : $otherwise;
    }
    return $asked[$name];
}

function settings($given, $usual)
{
    if (is_object($given)) {
        $given = get_object_vars($given);
    } elseif (!is_array($given)) {
        parse_str((string) $given, $parsed);
        $given = $parsed;
    }
    $result = array();
    foreach ($usual as $name => $value) {
        $result[$name] = array_key_exists($name, $given) ? $given[$name] : $value;
    }
    return $result;
}

function escape($text)
{
    if (0 === strlen((string) $text) || !preg_match('/[&<>"\']/', $text)) {
        return (string) $text;
    }
    return htmlspecialchars($text, ENT_QUOTES, 'UTF-8', false);
}

/** Quotes, dashes and dots as a printer would set them, but not inside tags. */
function quotes($text)
{
    static $from = null, $to = null, $patterns, $changes;
    if ($from === null) {
        $from = array('...', ' -- ', '--', '(c)');
        $to = array('…', ' — ', '–', '©');
        $patterns = array('/(\d)\s?x\s?(\d)/', '/(^|[\s(\[>])"(?=\S)/', '/"/', "/(\\w)'(\\w)/", "/(^|\\s)'/", "/'/");
        $changes = array('$1×$2', '$1“', '”', '$1’$2', '$1‘', '’');
    }
    $parts = preg_split('/(<[^>]*>|\[[^\]]*\])/', $text, -1, PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_NO_EMPTY);
    $quiet = 0;
    foreach ($parts as &$part) {
        $first = $part[0];
        if ('<' === $first || '[' === $first) {
            if (preg_match('#^<(/?)(code|pre|script)\b#i', $part, $tag)) {
                $quiet += $tag[1] === '/' ? -1 : 1;
            }
            continue;
        }
        if ($quiet > 0 || trim($part) === '') {
            continue;
        }
        $part = str_replace($from, $to, $part);
        $part = preg_replace($patterns, $changes, $part);
    }
    unset($part);
    return implode('', $parts);
}

/** Paragraphs of text that has only empty lines in it. */
function paragraphs($text)
{
    $blocks = '(?:p|div|ul|ol|li|table|h[1-6]|blockquote|pre|section)';
    $text = str_replace(array("\r\n", "\r"), "\n", trim($text)) . "\n";
    $text = preg_replace('!(<' . $blocks . '[\s/>])!', "\n\n$1", $text);
    $text = preg_replace('!(</' . $blocks . '>)!', "$1\n\n", $text);
    $text = preg_replace("/\n\n+/", "\n\n", $text);
    $result = '';
    foreach (preg_split('/\n\s*\n/', $text, -1, PREG_SPLIT_NO_EMPTY) as $piece) {
        $piece = trim($piece, "\n");
        if ($piece === '') {
            continue;
        }
        if (preg_match('!^</?' . $blocks . '[\s/>]!', $piece)) {
            $result .= $piece . "\n";
        } else {
            $result .= '<p>' . preg_replace('|(?<!<br />)\s*\n|', "<br />\n", $piece) . "</p>\n";
        }
    }
    return $result;
}

/** Only the tags and attributes that a reader may use. */
function clean($html, $allowed = array('a' => array('href', 'title'), 'b' => array(), 'em' => array(), 'code' => array(), 'p' => array('class')))
{
    return preg_replace_callback('%<(/?)([a-zA-Z][a-zA-Z0-9]*)([^>]*)>%', function ($match) use ($allowed) {
        list(, $slash, $tag, $rest) = $match;
        $tag = strtolower($tag);
        if (!isset($allowed[$tag])) {
            return '';
        }
        if ($slash) {
            return "</$tag>";
        }
        $kept = '';
        if (preg_match_all('/([a-z-]+)\s*=\s*(?:"([^"]*)"|\'([^\']*)\'|(\S+))/i', $rest, $found, PREG_SET_ORDER)) {
            foreach ($found as $attribute) {
                $name = strtolower($attribute[1]);
                $value = end($attribute);
                if (in_array($name, $allowed[$tag]) && ($name != 'href' || preg_match('#^(https?:|/|\#)#', $value))) {
                    $kept .= ' ' . $name . '="' . escape($value) . '"';
                }
            }
        }
        return "<$tag$kept>";
    }, preg_replace('@<(script|style)[^>]*?>.*?</\\1>@si', '', $html));
}

/** `[note by="An"]text[/note]` */
function codes($text)
{
    global $codes;
    if (strpos($text, '[') === false || empty($codes)) {
        return $text;
    }
    $names = implode('|', array_map('preg_quote', array_keys($codes)));
    return preg_replace_callback("/\\[($names)\\b([^\\]]*)\\](?:(.*?)\\[\\/\\1\\])?/s", function ($match) {
        global $codes;
        $given = array();
        preg_match_all('/(\w+)\s*=\s*"([^"]*)"|(\S+)/', $match[2], $parts, PREG_SET_ORDER);
        foreach ($parts as $part) {
            if (!empty($part[1])) {
                $given[strtolower($part[1])] = stripcslashes($part[2]);
            } else {
                $given[] = $part[3];
            }
        }
        return call_user_func($codes[$match[1]], $given, isset($match[3]) ? codes($match[3]) : null, $match[1]);
    }, $text);
}

function rich($text)
{
    $text = escape($text);
    $text = preg_replace('/\*(\w[^*]*)\*/', '<em>$1</em>', $text);
    return nl2br(strtr($text, option('smileys', array())));
}

/** A nested list of rows that name their parent. */
function tree(&$rows, $parent = 0, $depth = 0)
{
    $html = '';
    foreach ($rows as $key => $row) {
        if ($row['parent'] != $parent) {
            continue;
        }
        unset($rows[$key]);
        $inside = tree($rows, $row['id'], $depth + 1);
        $html .= str_repeat("\t", $depth) . '<li id="c' . $row['id'] . '">' . escape($row['name']) . ($inside ? "\n<ul>\n$inside</ul>\n" : '') . "</li>\n";
    }
    return $html;
}

function add_class($classes, $post)
{
    $classes[] = 'post-' . $post->id;
    $classes[] = $post->id % 2 ? 'odd' : 'even';
    return array_unique(array_map('strtolower', $classes));
}

$codes = array(
    'note' => function ($given, $content) {
        $given = settings($given, array('by' => 'someone', 'tone' => 'calm'));
        extract($given);
        return "<p class=\"$tone\">" . $content . ' <em>' . escape($by) . '</em></p>';
    },
    'year' => 'Training\Theme\year',
);

function year()
{
    return date('Y', 1798761600);
}

listen('content', 'Training\Theme\quotes');
listen('content', 'Training\Theme\paragraphs', 11);
listen('content', 'Training\Theme\clean', 12);
listen('content', 'Training\Theme\codes', 20);
listen('title', 'trim');
listen('title', 'Training\Theme\escape', 5);
listen('title', 'ucfirst', 15);
listen('classes', 'Training\Theme\add_class', 10, 2);
