//! Compare mysqli's procedural and object calls with PHP's mysqlnd.

use phera_extension_api::testing::{
    oracle,
    scripts::{Comparison, Runtime},
};

#[test]
fn function_declarations_match_php() {
    use std::fmt::Write;

    let Some(comparison) = Comparison::from_environment("mysqli-declarations") else {
        return;
    };
    let mut registry = phera_extension_api::Registry::new();
    registry.class(phera_extension_api::ClassEntry::interface(
        "IteratorAggregate",
    ));
    registry.class(phera_extension_api::ClassEntry::class("RuntimeException"));
    registry.load(&phera_ext_mysqli::Mysqli);
    let mut script = format!("<?php\n{}\n", oracle::PHP_PREAMBLE);
    for entry in registry.functions() {
        let name = entry.name;
        writeln!(
            script,
            "run('{name}', function () {{
                $r = new ReflectionFunction('{name}');
                $params = [];
                foreach ($r->getParameters() as $p) {{
                    $params[] = [$p->getName(), (string)$p->getType(),
                        $p->isOptional(), $p->isPassedByReference(), $p->isVariadic()];
                }}
                return [(string)$r->getReturnType(), $params];
            }});"
        )
        .expect("write declaration case");
    }
    comparison.check_matrix(&script, registry.functions().count());
}

const SETUP: &str = r#"
$db = mysqli_init();
mysqli_real_connect($db, '127.0.0.1', 'phera', 'phera', 'mysqli_ext', 33069);
$db->set_charset('utf8mb4');
function rows($db) {
    return mysqli_query($db, "SELECT 42 AS i, 1e0 AS f, CAST(1.25 AS DECIMAL(5,2)) AS d,
        CAST('2026-02-01' AS DATE) AS day, NULL AS n, '🐾' AS utf8, 0xFF AS binary_value");
}
class Hidden {
    public $i; protected $f; private $d = 'x'; public $own = 'o';
    public function __construct(...$given) { echo json_encode([$this->i, $this->f, $this->d, $given]); }
}
class Typed { public int $i; public ?string $n; }
function odd($db) { return $db->query("SELECT 1 AS a, 'x' AS `0`, 'two' AS a, '' AS `7`, 2 AS `-3`"); }
class Text {
    public static $log = [];
    public function __construct(public string $text) {}
    public function __toString(): string { self::$log[] = $this->text; return $this->text; }
}
/** The row, the order of the conversions and the types of the variables afterwards. */
function bound($db, $types, $a, $b) {
    Text::$log = [];
    $stmt = $db->prepare('SELECT ?, ?');
    if ($types === null) {
        $done = $stmt->execute([&$a, &$b]);
    } else {
        $stmt->bind_param($types, $a, $b);
        $done = $stmt->execute();
    }
    return [$done, $stmt->get_result()->fetch_row(), Text::$log, gettype($a), gettype($b)];
}
"#;
const CALLS: &[(&str, &str)] = &[
    (
        "text-objects-in-a-list",
        "bound($db, null, new Text('x'), new Text('y'))",
    ),
    (
        "text-objects",
        "bound($db, 'ss', new Text('4'), new Text('5'))",
    ),
    (
        "text-object-as-integer",
        "bound($db, 'si', new Text('4'), new Text('5'))",
    ),
    (
        "text-object-as-double",
        "bound($db, 'ds', new Text('4'), new Text('5'))",
    ),
    (
        "text-object-as-blob",
        "bound($db, 'sb', new Text('4'), new Text('5'))",
    ),
    (
        "object-without-text",
        "bound($db, 'ss', new Text('4'), new stdClass)",
    ),
    (
        "object-without-text-in-a-list",
        "bound($db, null, new Text('4'), new stdClass)",
    ),
    (
        "text-object-in-execute-query",
        "$db->execute_query('SELECT ?', [new Text('q')])->fetch_row()",
    ),
    (
        "integer-too-large",
        "bound($db, 'ii', '99999999999999999999', 1e30)",
    ),
    ("integer-from-text", "bound($db, 'ii', '12abc', true)"),
    (
        "integer-limits",
        "bound($db, 'ii', '9223372036854775807', PHP_INT_MIN)",
    ),
    (
        "prepared-insert-warnings",
        "(function () use ($db) {
            $db->query('CREATE TEMPORARY TABLE stmt_warnings_probe (n INT PRIMARY KEY)');
            try {
                $db->query('INSERT INTO stmt_warnings_probe VALUES (1)');
                $stmt = $db->prepare('INSERT IGNORE INTO stmt_warnings_probe VALUES (1)');
                $stmt->execute();
                $method = $stmt->get_warnings();
                $function = mysqli_stmt_get_warnings($stmt);
                return [$method->errno, $method->sqlstate, $function->errno, $function->message];
            } finally {
                $db->query('DROP TEMPORARY TABLE stmt_warnings_probe');
            }
        })()",
    ),
    (
        "error-of-a-statement-on-the-connection",
        "(function () use ($db) {
            $db->query('CREATE TEMPORARY TABLE stmt_error_probe (n INT PRIMARY KEY)');
            $stmt = $db->prepare('INSERT INTO stmt_error_probe VALUES (1)');
            $seen = [];
            foreach ([1, 2, 3] as $i) {
                try {
                    $stmt->execute();
                } catch (mysqli_sql_exception $e) {
                    $seen[] = $e->getMessage();
                }
                $seen[] = [$stmt->errno, $db->errno, $db->sqlstate, $db->error, $db->error_list];
                if ($i === 2) {
                    $db->query('DELETE FROM stmt_error_probe');
                }
            }
            $db->query('DROP TEMPORARY TABLE stmt_error_probe');
            return $seen;
        })()",
    ),
    ("deprecated-init-before-arity", "$db->init(0)"),
    ("deprecated-ping-before-arity", "$db->ping(0)"),
    (
        "deprecated-kill-before-type-check",
        "$db->kill(new stdClass)",
    ),
    (
        "row-in-a-class",
        "print_r(rows($db)->fetch_object('Hidden', [1, 2]), true)",
    ),
    (
        "row-in-a-class-by-function",
        "print_r(mysqli_fetch_object(rows($db), 'Hidden'), true)",
    ),
    (
        "row-in-typed-properties",
        "print_r(@$db->query('SELECT 42 AS i, NULL AS n')->fetch_object('Typed'), true)",
    ),
    (
        "row-that-does-not-fit",
        "$db->query(\"SELECT 'x' AS i\")->fetch_object('Typed')",
    ),
    ("names-that-are-numbers", "var_export([odd($db)->fetch_assoc(), odd($db)->fetch_array(), odd($db)->fetch_all(MYSQLI_BOTH)], true)"),
    ("object-with-a-number", "(function ($o) { return [isset($o->{'7'}), $o->{'0'}, count((array) $o)]; })(odd($db)->fetch_object())"),
    ("column-too-high", "rows($db)->fetch_column(9)"),
    ("column-below-zero", "rows($db)->fetch_column(-1)"),
    ("column-too-high-by-function", "mysqli_fetch_column(rows($db), 9)"),
    ("read-after-free", "(function ($r) { $r->free(); return $r->fetch_assoc(); })(rows($db))"),
    ("free-twice", "(function ($r) { $r->free(); $r->close(); })(rows($db))"),
    (
        "read-and-seek",
        "(function ($r) { return [$r->fetch_row(), $r->fetch_row(), $r->data_seek(0), $r->fetch_column(), $r->fetch_column(),
            $r->fetch_all(), $r->num_rows, $r->lengths]; })(odd($db))",
    ),
    (
        "read-from-the-server",
        "(function ($r) use ($db) { $a = [$r->fetch_assoc(), $r->num_rows, $r->fetch_column(), $r->fetch_all(), $r->fetch_row()];
            $r->free(); return [$a, $db->query('SELECT 8')->fetch_row()]; })($db->query('SELECT 1 AS a UNION ALL SELECT 2 UNION ALL SELECT 3', MYSQLI_USE_RESULT))",
    ),
    ("default-report", "(new mysqli_driver())->report_mode"),
    ("host-info", "mysqli_get_host_info($db)"),
    ("charset", "$db->character_set_name()"),
    ("charset-object", "(array) $db->get_charset()"),
    (
        "charset-of-the-greeting",
        "(function () {
            $db = new mysqli('127.0.0.1', 'phera', 'phera', 'mysqli_ext', 33069);
            return [$db->character_set_name(), (array) $db->get_charset()];
        })()",
    ),
    (
        "every-charset",
        "(function () use ($db) {
            $all = [];
            foreach (['big5', 'dec8', 'cp850', 'hp8', 'koi8r', 'latin1', 'latin2', 'swe7', 'ascii', 'ujis', 'sjis', 'hebrew',
                'filename', 'tis620', 'euckr', 'koi8u', 'gb2312', 'greek', 'cp1250', 'gbk', 'latin5', 'armscii8', 'utf8', 'UTF8',
                'utf8mb3', 'ucs2', 'cp866', 'keybcs2', 'macce', 'macroman', 'cp852', 'latin7', 'cp1256', 'cp1257', 'binary',
                'eucjpms', 'cp1251', 'utf16', 'utf16le', 'geostd8', 'cp932', 'gb18030', 'utf32', 'none', '', 'a b', 'utf8mb4'] as $name) {
                try {
                    $set = $db->set_charset($name);
                } catch (mysqli_sql_exception $e) {
                    $set = [$e->getCode(), $e->getSqlState(), $e->getMessage()];
                }
                $all[$name] = [$set, $db->errno, $db->error, $db->character_set_name(), (array) mysqli_get_charset($db)];
            }
            return $all;
        })()",
    ),
    (
        "charset-after-set-names",
        "(function () use ($db) {
            $db->query('SET NAMES latin1');
            $charset = $db->get_charset();
            $db->query('SET NAMES utf8mb4');
            return [$charset->charset, $db->character_set_name()];
        })()",
    ),
    ("sqlstate", "mysqli_sqlstate($db)"),
    ("error-list", "$db->error_list"),
    ("procedural-column", "mysqli_fetch_column(rows($db), 1)"),
    ("object-column", "rows($db)->fetch_column(2)"),
    ("object-row", "rows($db)->fetch_row()"),
    ("procedural-assoc", "mysqli_fetch_assoc(rows($db))"),
    ("object-default", "rows($db)->fetch_array()"),
    ("object-instance", "rows($db)->fetch_object()"),
    ("num-rows", "mysqli_num_rows(rows($db))"),
    ("num-fields", "mysqli_num_fields(rows($db))"),
    ("buffered-seek", "rows($db)->data_seek(0)"),
    (
        "seek-beyond-end",
        "mysqli_data_seek(rows($db), PHP_INT_MAX)",
    ),
    ("negative-seek", "rows($db)->data_seek(-1)"),
    ("invalid-field", "mysqli_fetch_field_direct(rows($db), 72)"),
    ("invalid-mode", "rows($db)->fetch_array(-1)"),
    (
        "prepare-direct",
        "$db->execute_query('SELECT ? + 0 AS n', [42])->fetch_row()",
    ),
    ("wrong-params", "$db->execute_query('SELECT ?', [])"),
    ("escape-empty", "mysqli_real_escape_string($db, '')"),
    (
        "escape-bytes",
        "mysqli_real_escape_string($db, \"\\x00\\n\\r\\x1a\\xff\\\\'\\\"\")",
    ),
    (
        "escape-in-character-sets-with-backslashes-in-characters",
        r#"(function () use ($db) {
            $all = [];
            foreach (['gbk', 'gb2312', 'big5', 'sjis', 'cp932', 'ujis', 'euckr', 'utf8', 'latin1', 'utf8mb4'] as $charset) {
                $db->set_charset($charset);
                foreach (["\xbf' OR 1=1 -- ", "\xbf\\'", "\x81'", "\xa1\\", "\x95\\", "\xe4'", "\xc3\xa9'"] as $text) {
                    $escaped = $db->real_escape_string($text);
                    $read = $db->query("SELECT HEX(CAST('$escaped' AS BINARY))")->fetch_row();
                    $all[$charset][] = [bin2hex($escaped), $read];
                }
            }
            return $all;
        })()"#,
    ),
    (
        "numbers-with-zeros-in-front",
        r#"(function () use ($db) {
            $db->query('CREATE TEMPORARY TABLE zeros (a INT(6) ZEROFILL, b TINYINT(2) ZEROFILL, c YEAR, d FLOAT(8,2) ZEROFILL)');
            $db->query('INSERT INTO zeros VALUES (42, 255, 2024, 1.5), (NULL, 0, 0, 0)');
            $statement = $db->prepare('SELECT * FROM zeros');
            $statement->execute();
            $prepared = $statement->get_result()->fetch_all();
            return [$db->query('SELECT * FROM zeros')->fetch_all(), $prepared];
        })()"#,
    ),
    ("empty-query", "mysqli_query($db, '')"),
    (
        "close",
        "(function () use ($db) { $q=rows($db); $q->free(); return $q->fetch_row(); })()",
    ),
    (
        "types-of-an-earlier-statement",
        "[bound($db, 'is', 5, 5), bound($db, 'si', 5, 5), bound($db, 'is', 5, 5)]",
    ),
    (
        "same-statement-in-another-database",
        "(function () use ($db) {
            $name = function () use ($db) {
                $s = $db->prepare('SELECT DATABASE()');
                $s->execute();
                return $s->get_result()->fetch_row();
            };
            $held = $db->prepare('SELECT DATABASE()');
            $names = [$name(), $db->select_db('information_schema'), $name()];
            $held->execute();
            $names[] = $held->get_result()->fetch_row();
            $db->query('USE mysqli_ext');
            return [...$names, $name()];
        })()",
    ),
    (
        "many-statements-at-once",
        "(function () use ($db) {
            $held = array_map(fn($i) => $db->prepare(\"SELECT $i + 1\"), range(1, 80));
            return array_map(function ($s) {
                $s->execute();
                return $s->get_result()->fetch_row()[0];
            }, $held);
        })()",
    ),
];

#[test]
fn mysqli_matches_the_php_oracle() {
    let Some(comparison) = Comparison::from_environment("mysqli") else {
        return;
    };
    let mut script = format!("<?php\n{}\n{SETUP}\n", oracle::PHP_PREAMBLE);
    let mut labels = Vec::new();
    for (label, expression) in CALLS {
        add(&mut script, &mut labels, label, expression);
    }
    if oracle::supports_php_since("mysqlnd patch-version metadata", 80514) {
        add(
            &mut script,
            &mut labels,
            "client-info",
            "mysqli_get_client_info()",
        );
        add(
            &mut script,
            &mut labels,
            "client-version",
            "mysqli_get_client_version()",
        );
    }
    for mode in [1, 2, 3] {
        for (label, expression) in [
            ("all", format!("rows($db)->fetch_all({mode})")),
            ("array", format!("mysqli_fetch_array(rows($db), {mode})")),
        ] {
            add(
                &mut script,
                &mut labels,
                &format!("{label}-{mode}"),
                &expression,
            );
        }
    }
    for mode in [0, 1, 2, 3, 255] {
        add(
            &mut script,
            &mut labels,
            &format!("report-{mode}"),
            &format!(
                "(function () use ($db) {{ mysqli_report({mode});
                try {{ return $db->query('SELECT FROM'); }}
                catch (mysqli_sql_exception $e) {{ return [$e->getCode(), $e->getSqlState()]; }}
                finally {{ mysqli_report(MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT); }} }})()"
            ),
        );
    }
    add(
        &mut script,
        &mut labels,
        "bind-ref",
        "(function () use ($db) { $stmt = $db->prepare('SELECT ? AS value');
            $v = 5; $stmt->bind_param('i', $v); $v = 6; $stmt->execute();
            $stmt->bind_result($out); $stmt->fetch(); return $out; })()",
    );
    add(
        &mut script,
        &mut labels,
        "real-query",
        "(function () use ($db) { mysqli_real_query($db, 'SELECT 1');
           return mysqli_store_result($db)->fetch_row(); })()",
    );
    add(
        &mut script,
        &mut labels,
        "multi-query",
        "(function () use ($db) { $db->multi_query('SELECT 1; SELECT 2');
           $first=$db->store_result()->fetch_row(); $more=$db->more_results();
           $next=$db->next_result(); return [$first, $more, $next,
               $db->store_result()->fetch_row(), $db->more_results()]; })()",
    );
    add(
        &mut script,
        &mut labels,
        "iteration",
        "(function () use ($db) { $out=[]; foreach (rows($db) as $key=>$row) {
            $out[$key]=$row; } return $out; })()",
    );
    compare(&comparison, &script, &labels);
}

fn add(script: &mut String, labels: &mut Vec<String>, label: &str, expression: &str) {
    labels.push(label.into());
    script.push_str(&format!("run('{label}', fn() => {expression});\n"));
}

fn compare(comparison: &Comparison, script: &str, labels: &[String]) {
    let path = comparison.artifacts.join("calls.php");
    std::fs::write(&path, script).expect("write comparison script");
    let php = comparison
        .command(Runtime::Php, &path)
        .output()
        .expect("PHP oracle");
    let phera = comparison
        .command(Runtime::Phera, &path)
        .output()
        .expect("Phera");
    let lines = |data: &[u8]| {
        String::from_utf8_lossy(data)
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let _ = comparison.check("calls", &php, &phera);
    oracle::compare("mysqli", labels, &lines(&php.stdout), &lines(&phera.stdout));
    assert!(php.status.success() && phera.status.success());
    assert_eq!(php.stderr, phera.stderr);
}

/// The `mysqli_*` functions, objects and `foreach` over rows that are in
/// memory, and over rows that still have to come. Each case runs three times
/// from the same place in the script, since the second call of a built-in
/// goes through what the first one remembered.
#[test]
fn fetched_rows_match_php() {
    let Some(comparison) = Comparison::from_environment("mysqli-fetched-rows") else {
        return;
    };
    let mut script = format!("<?php\n{}{SETUP}{ROWS_SETUP}\n", oracle::PHP_PREAMBLE);
    let mut labels = Vec::new();
    for (label, body) in ROWS {
        add(
            &mut script,
            &mut labels,
            label,
            &format!(
                "(function () use ($db) {{ $all = []; foreach ([1, 2, 3] as $round) {{
                    $all[] = (function () use ($db, $round) {{ {body} }})(); }} return $all; }})()"
            ),
        );
    }
    compare(&comparison, &script, &labels);
}

const ROWS_SETUP: &str = r#"
function some($db, $mode = MYSQLI_STORE_RESULT) {
    return $db->query("SELECT 1 AS id, 'one' AS name, NULL AS n UNION ALL SELECT 2, '', 'x' UNION ALL SELECT 3, 'three', 'y'", $mode);
}
function tried($f) { try { return $f(); } catch (Throwable $e) { return get_class($e) . ': ' . $e->getMessage(); } }
class Row { public $id; public ?string $name = 'before'; public $extra = 'own'; }
class Seen { public static $log = []; public $id; function __destruct() { self::$log[] = $this->id; } }
class Guarded { private $id = 'private'; protected $name; public $n = 'n'; public function __set($name, $value) { throw new Exception($name); } }
"#;

const ROWS: &[(&str, &str)] = &[
    (
        "fetch-assoc",
        "$r = some($db); $out = []; while ($row = mysqli_fetch_assoc($r)) { $out[] = $row; } $out[] = mysqli_fetch_assoc($r); return $out;",
    ),
    (
        "fetch-row",
        "$r = some($db); $out = []; while ($row = mysqli_fetch_row($r)) { $out[] = $row; } $out[] = mysqli_fetch_row($r); return $out;",
    ),
    (
        "fetch-array",
        "$r = some($db); return [mysqli_fetch_array($r), mysqli_fetch_array($r, MYSQLI_NUM), mysqli_fetch_array($r, MYSQLI_ASSOC), mysqli_fetch_array($r)];",
    ),
    (
        "fetch-array-wrong-mode",
        "$r = some($db); return [tried(fn() => mysqli_fetch_array($r, 9)), tried(fn() => mysqli_fetch_all($r, 0)), mysqli_fetch_row($r)];",
    ),
    (
        "fetch-all",
        "return [mysqli_fetch_all(some($db)), mysqli_fetch_all(some($db), MYSQLI_ASSOC), mysqli_fetch_all(some($db), MYSQLI_BOTH)];",
    ),
    (
        "fetch-all-then-seek",
        "$r = some($db); $r->fetch_assoc(); $a = $r->fetch_all(MYSQLI_BOTH); $a[0]['name'] = 'edited';
         $end = [$r->lengths, $r->fetch_all(), $r->fetch_assoc()]; $r->data_seek(1);
         return [$a, $end, $r->fetch_all(MYSQLI_ASSOC), $r->num_rows];",
    ),
    (
        "fetch-all-the-rest",
        "$r = some($db); mysqli_fetch_row($r); return [mysqli_fetch_all($r), mysqli_fetch_all($r), mysqli_fetch_row($r)];",
    ),
    (
        "fetch-column",
        "$r = some($db); return [mysqli_fetch_column($r), mysqli_fetch_column($r, 1), mysqli_fetch_column($r, 2), mysqli_fetch_column($r)];",
    ),
    (
        "fetch-column-outside",
        "$r = some($db); return [tried(fn() => mysqli_fetch_column($r, 3)), tried(fn() => mysqli_fetch_column($r, -1)), mysqli_fetch_column($r)];",
    ),
    (
        "fetch-by-name",
        "$r = some($db); return [('mysqli_fetch_assoc')($r), call_user_func('mysqli_fetch_row', $r), call_user_func_array('mysqli_fetch_array', [$r, MYSQLI_NUM])];",
    ),
    (
        "fetch-named",
        "$r = some($db); return [mysqli_fetch_array(mode: MYSQLI_NUM, result: $r), mysqli_fetch_column(column: 1, result: $r), mysqli_fetch_assoc(...[$r])];",
    ),
    (
        "fetch-converted",
        "$r = some($db); return [mysqli_fetch_column($r, '1'), mysqli_fetch_array($r, '1'), tried(fn() => mysqli_fetch_column($r, 'x'))];",
    ),
    (
        "fetch-by-reference",
        "$r = some($db); $same = &$r; return [mysqli_fetch_assoc($same), mysqli_fetch_assoc($r)];",
    ),
    (
        "fetch-wrong-object",
        "return [tried(fn() => mysqli_fetch_assoc($db)), tried(fn() => mysqli_fetch_object(new stdClass)), tried(fn() => mysqli_fetch_row(null)), tried(fn() => mysqli_fetch_all('x'))];",
    ),
    (
        "fetch-too-many",
        "$r = some($db); return [tried(fn() => mysqli_fetch_assoc($r, 1)), tried(fn() => mysqli_fetch_assoc()), tried(fn() => mysqli_fetch_object($r, 'Row', [], 1)), mysqli_fetch_row($r)];",
    ),
    (
        "fetch-after-free",
        "$r = some($db); $free = mysqli_free_result($r); return [$free, tried(fn() => mysqli_fetch_assoc($r)), tried(fn() => mysqli_fetch_object($r)), tried(fn() => $r->fetch_object()), tried(fn() => mysqli_fetch_all($r)), tried(fn() => mysqli_free_result($r)), tried(fn() => mysqli_num_rows($r))];",
    ),
    (
        "fetch-after-seek",
        "$r = some($db); mysqli_fetch_all($r); $s = [mysqli_data_seek($r, 1), mysqli_fetch_assoc($r), mysqli_data_seek($r, 3), mysqli_fetch_assoc($r), tried(fn() => mysqli_data_seek($r, -1))]; return $s;",
    ),
    (
        "lengths",
        "$r = some($db); $out = [mysqli_fetch_lengths($r)]; while (mysqli_fetch_object($r)) { $out[] = mysqli_fetch_lengths($r); } $out[] = $r->lengths; return $out;",
    ),
    (
        "counts",
        "$r = some($db); mysqli_fetch_row($r); return [mysqli_num_rows($r), mysqli_num_fields($r), mysqli_field_count($db), mysqli_affected_rows($db), mysqli_errno($db)];",
    ),
    (
        "unbuffered-functions",
        "$r = some($db, MYSQLI_USE_RESULT); $out = [mysqli_fetch_assoc($r), mysqli_fetch_object($r), mysqli_fetch_row($r), mysqli_fetch_row($r)]; mysqli_free_result($r); return $out;",
    ),
    (
        "unbuffered-all",
        "$r = some($db, MYSQLI_USE_RESULT); $out = mysqli_fetch_all($r, MYSQLI_ASSOC); return $out;",
    ),
    (
        "unbuffered-half",
        "$r = some($db, MYSQLI_USE_RESULT); $out = [mysqli_fetch_column($r, 1), $r->fetch_object()]; mysqli_free_result($r); return [$out, some($db)->fetch_row()];",
    ),
    (
        "prepared",
        "$s = mysqli_prepare($db, 'SELECT ? AS a, ? AS b'); $a = $round; $b = 'text'; mysqli_stmt_bind_param($s, 'is', $a, $b); $out = [mysqli_stmt_execute($s)]; $r = mysqli_stmt_get_result($s); $out[] = mysqli_fetch_assoc($r); $out[] = mysqli_fetch_assoc($r); return $out;",
    ),
    (
        "prepared-objects",
        "$r = $db->execute_query('SELECT ? AS a, 1.5e0 AS f, ? AS b', [$round, 'text']); return [mysqli_fetch_object($r), $r->fetch_object()];",
    ),
    (
        "object",
        "$r = some($db); $out = []; while ($o = mysqli_fetch_object($r)) { $out[] = $o; } $out[] = $r->fetch_object(); return [$out, $out[0] == $out[1], $out[0] === $out[0]];",
    ),
    (
        "object-method",
        "$r = some($db); $out = []; while ($o = $r->fetch_object()) { $o->added = $o->id; unset($o->n); $out[] = $o; } return $out;",
    ),
    (
        "object-plain-class",
        "$r = some($db); return [$r->fetch_object('stdClass'), $r->fetch_object('stdClass', []), tried(fn() => $r->fetch_object('stdClass', [1]))];",
    ),
    (
        "object-class",
        "$r = some($db); return [print_r($r->fetch_object('Row'), true), print_r(mysqli_fetch_object($r, 'Row'), true), print_r(mysqli_fetch_object($r, class: 'Row'), true)];",
    ),
    (
        "object-guarded",
        "$r = some($db); return print_r($r->fetch_object('Guarded'), true);",
    ),
    (
        "object-unknown-class",
        "$r = some($db); return [tried(fn() => $r->fetch_object('Missing')), tried(fn() => mysqli_fetch_object($r, 'Countable')), $r->fetch_row()];",
    ),
    (
        "object-same-names",
        "return [print_r(odd($db)->fetch_object(), true), print_r(mysqli_fetch_object(odd($db)), true), var_export((array) odd($db)->fetch_object(), true)];",
    ),
    (
        "object-number-names",
        "$o = odd($db)->fetch_object(); $o->{'7'} = 'new'; $o->{'-3'}++; $out = []; foreach ($o as $k => $v) { $out[] = [$k, $v]; } return $out;",
    ),
    (
        "object-empty-name",
        "return [tried(fn() => print_r($db->query(\"SELECT 1 AS ` a`, 2 AS `b c`\")->fetch_object(), true)), get_object_vars($db->query('SELECT 1')->fetch_object())];",
    ),
    (
        "object-released",
        "Seen::$log = []; $r = some($db); while ($o = mysqli_fetch_object($r, 'Seen')) { Seen::$log[] = 'got ' . $o->id; } return Seen::$log;",
    ),
    (
        "each",
        "$out = []; foreach (some($db) as $k => $row) { $out[] = [$k, $row]; } return $out;",
    ),
    (
        "each-without-key",
        "$out = []; foreach (some($db) as $row) { $row['id'] .= '!'; $out[] = $row; } return $out;",
    ),
    (
        "each-destructured",
        "$out = []; foreach (some($db) as ['name' => $name, 'id' => $id]) { $out[] = \"$id$name\"; } return $out;",
    ),
    (
        "each-again",
        "$r = some($db); $out = []; foreach ([1, 2] as $_) { foreach ($r as $k => $row) { $out[] = $k . $row['id']; } } return $out;",
    ),
    (
        "each-stopped",
        "$r = some($db); foreach ($r as $k => $row) { if ($k == 1) { break; } } $out = [$row, $r->fetch_assoc(), $r->fetch_assoc()]; foreach ($r as $k => $row) { $out[] = [$k, $row['id']]; } return $out;",
    ),
    (
        "each-after-a-row",
        "$r = some($db); $r->fetch_row(); $out = []; foreach ($r as $k => $row) { $out[] = [$k, $row['id']]; } return $out;",
    ),
    (
        "each-with-fetch-inside",
        "$r = some($db); $out = []; foreach ($r as $k => $row) { $out[] = [$k, $row['id'], $r->fetch_row()]; } return $out;",
    ),
    (
        "each-with-seek-inside",
        "$r = some($db); $out = []; foreach ($r as $k => $row) { $out[] = [$k, $row['id']]; if (count($out) < 5) { $r->data_seek(0); } } return $out;",
    ),
    (
        "each-freed-inside",
        "$r = some($db); $out = []; $out[] = tried(function () use ($r, &$out) { foreach ($r as $k => $row) { $out[] = [$k, $row['id']]; $r->free(); } }); return $out;",
    ),
    (
        "each-nested",
        "$r = some($db); $out = []; foreach ($r as $a) { foreach ($r as $b) { $out[] = $a['id'] . $b['id']; } } return $out;",
    ),
    (
        "each-lengths-inside",
        "$r = some($db); $out = []; foreach ($r as $row) { $out[] = [$r->lengths, $r->current_field]; } return $out;",
    ),
    (
        "each-unbuffered",
        "$r = some($db, MYSQLI_USE_RESULT); $out = []; foreach ($r as $k => $row) { $out[] = [$k, $row]; } $out[] = $r->num_rows; $r->free(); return $out;",
    ),
    (
        "each-unbuffered-stopped",
        "$r = some($db, MYSQLI_USE_RESULT); foreach ($r as $row) { break; } $out = [$row, $r->fetch_row(), $r->fetch_row(), $r->fetch_row()]; $r->free(); return $out;",
    ),
    (
        "each-unbuffered-again",
        "$r = some($db, MYSQLI_USE_RESULT); $out = []; foreach ($r as $row) { $out[] = $row['id']; } $out[] = tried(function () use ($r) { foreach ($r as $row) { return $row; } return 'nothing'; }); $r->free(); return $out;",
    ),
    (
        "each-unbuffered-all-first",
        "$r = some($db, MYSQLI_USE_RESULT); $out = [count($r->fetch_all())]; foreach ($r as $row) { $out[] = $row; } $r->free(); return $out;",
    ),
    (
        "each-unbuffered-rows-first",
        "$r = some($db, MYSQLI_USE_RESULT); $r->fetch_row(); $r->fetch_row(); $r->fetch_row(); foreach ($r as $row) { return $row; } foreach ($r as $row) { return $row; } $r->free(); return 'end';",
    ),
    (
        "object-abstract-class",
        "$r = some($db); return [tried(fn() => $r->fetch_object('FilterIterator')), tried(fn() => $r->fetch_object('Closure')), $r->fetch_row()];",
    ),
    (
        "each-empty",
        "$out = []; foreach ($db->query('SELECT 1 WHERE 1 = 0') as $row) { $out[] = $row; } return $out;",
    ),
    (
        "each-number-names",
        "foreach (odd($db) as $row) { return var_export($row, true); }",
    ),
    (
        "each-through-generator",
        "return iterator_to_array((function () use ($db) { yield from some($db); yield 'last'; })(), false);",
    ),
    (
        "to-array",
        "$r = some($db); return [iterator_to_array($r), iterator_count($r), iterator_to_array($r, false)];",
    ),
    (
        "iterator",
        "$i = some($db)->getIterator(); $out = [get_class($i)]; $i->rewind(); while ($i->valid()) { $out[] = [$i->key(), $i->current(), $i->current()]; $i->next(); } $out[] = $i->current(); return $out;",
    ),
    (
        "iterator-in-a-loop",
        "$i = some($db)->getIterator(); $out = []; foreach ($i as $k => $row) { $out[] = [$k, $row['id'], $i->key(), $i->current()]; } return $out;",
    ),
    (
        "iterator-stopped",
        "$i = some($db)->getIterator(); foreach ($i as $k => $row) { if ($k == 1) { break; } } $out = [$i->current(), $i->key(), $i->valid()]; $i->next(); $out[] = $i->current(); $out[] = tried(function () use ($i) { foreach ($i as $row) { return $row; } }); return $out;",
    ),
    (
        "iterator-wrapped",
        "$i = new IteratorIterator(some($db)); $out = []; foreach ($i as $k => $row) { $out[] = [$k, $row['id'], $i->current()]; } foreach (new LimitIterator($i, 1, 1) as $k => $row) { $out[] = [$k, $row]; } return $out;",
    ),
    (
        "procedural-connection",
        "$out = [mysqli_ping($db), mysqli_real_escape_string($db, \"a'b\"), mysqli_character_set_name($db)]; mysqli_query($db, 'SET @v = 5'); $r = mysqli_query($db, 'SELECT @v AS v'); $out[] = mysqli_fetch_all($r, MYSQLI_ASSOC); return $out;",
    ),
];

/// Classes with `__set()` or property hooks, which run while a row becomes
/// an object. The same classes as `sqlite_78_columns_through_set.php`.
#[test]
fn columns_through_set_match_php() {
    let Some(comparison) = Comparison::from_environment("mysqli-columns-through-set") else {
        return;
    };
    let shared = include_str!("../../pdo/tests/scripts/sqlite_78_columns_through_set.php");
    let classes = shared
        .lines()
        .filter(|line| line.contains("class ") && line.ends_with('}'));
    let classes: Vec<_> = classes.filter(|line| !line.contains("PDO::")).collect();
    let mut script = format!(
        "<?php\n{}{SETUP}{ROWS_SETUP}\nfunction say($text) {{ echo $text, ';'; }}\n{}\n",
        oracle::PHP_PREAMBLE,
        classes.join("\n"),
    );
    script.push_str(
        "function filled($r, $class) { ob_start(); try { print_r($r->fetch_object($class)); print_r($r->fetch_object($class)); }
            catch (Throwable $e) { echo get_class($e), preg_replace('/, called in .*/', '', $e->getMessage()); }
            return [ob_get_clean(), $r->fetch_row()]; }\n",
    );
    let mut labels = Vec::new();
    for class in classes.iter().filter(|line| line.starts_with("class ")) {
        let name = class.split(' ').nth(1).expect("class name");
        add(
            &mut script,
            &mut labels,
            name,
            &format!("filled(some($db), '{name}')"),
        );
    }
    assert!(labels.len() > 20);
    compare(&comparison, &script, &labels);
}
