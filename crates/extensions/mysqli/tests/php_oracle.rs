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
