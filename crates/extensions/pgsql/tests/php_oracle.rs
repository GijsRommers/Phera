//! Compare pgsql's simple, prepared and asynchronous result paths with PHP.

use phera_extension_api::testing::{
    oracle,
    scripts::{Comparison, Runtime},
};

#[test]
fn function_declarations_match_php() {
    use std::fmt::Write;

    let Some(comparison) = Comparison::from_environment("pgsql-declarations") else {
        return;
    };
    let mut registry = phera_extension_api::Registry::new();
    registry.load(&phera_ext_pgsql::Pgsql);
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
$db = pg_connect('host=127.0.0.1 port=54329 dbname=pgsql_ext user=phera password=phera');
function rows($db) {
    return pg_query($db, "SELECT 42::int4 AS i, TRUE AS b, 1.25::numeric AS d,
        '{a,b}'::text[] AS a, '2026-02-01'::date AS day, NULL AS n, '🐾' AS utf8");
}
class Hidden {
    public $i; protected $b; private $d = 'x'; public $own = 'o';
    public function __construct(...$given) { echo json_encode([$this->i, $this->b, $this->d, $given]); }
}
class Typed { public int $i; public ?string $n; }
function odd($db) { return pg_query($db, "SELECT 1 AS a, 'x' AS \"0\", 'two' AS a, '' AS \"7\", 2 AS \"-3\""); }
"#;
const CALLS: &[(&str, &str)] = &[
    (
        "unknown-overload-defaults",
        "array_map(fn($name) => array_map(fn($p) => $p->isDefaultValueAvailable(),
            (new ReflectionFunction($name))->getParameters()),
            ['pg_query', 'pg_execute', 'pg_escape_string', 'pg_fetch_result'])",
    ),
    ("connection-status", "pg_connection_status($db)"),
    ("database", "pg_dbname($db)"),
    ("host", "pg_host($db)"),
    ("port", "pg_port($db)"),
    ("options", "pg_options($db)"),
    ("encoding", "pg_client_encoding($db)"),
    ("parameter", "pg_parameter_status($db, 'client_encoding')"),
    (
        "unknown-parameter",
        "pg_parameter_status($db, 'dsds_no_setting')",
    ),
    ("transaction", "pg_transaction_status($db)"),
    ("ping", "pg_ping($db)"),
    (
        "pid",
        "pg_get_pid($db) === (int)pg_fetch_result(pg_query($db, 'SELECT pg_backend_pid()'), 0, 0)",
    ),
    (
        "syntax-error",
        "(function () use ($db) {
        $value = pg_query($db, 'SELECT FROM'); return [$value, pg_last_error($db)]; })()",
    ),
    (
        "row-in-a-class",
        "print_r(pg_fetch_object(rows($db), null, 'Hidden', [1]), true)",
    ),
    (
        "row-in-typed-properties",
        "print_r(pg_fetch_object(pg_query($db, 'SELECT 42 AS i, NULL AS n'), null, 'Typed'), true)",
    ),
    (
        "row-that-does-not-fit",
        "pg_fetch_object(pg_query($db, \"SELECT 'x' AS i\"), null, 'Typed')",
    ),
    (
        "names-that-are-numbers",
        "var_export([pg_fetch_assoc(odd($db)), pg_fetch_array(odd($db)), pg_fetch_all(odd($db)), pg_fetch_all(odd($db), PGSQL_NUM), pg_fetch_all(odd($db), PGSQL_BOTH)], true)",
    ),
    (
        "rows-without-columns",
        "(fn($r) => [pg_num_rows($r), pg_num_fields($r), pg_fetch_row($r), pg_fetch_all($r)])(pg_query($db, 'SELECT FROM generate_series(1, 3)'))",
    ),
    (
        "empty-text-and-null",
        "pg_fetch_row(pg_query($db, \"SELECT '', NULL, ' ', repeat('ab', 40000) = '', 'é'\"))",
    ),
    ("rows", "pg_num_rows(rows($db))"),
    ("fields", "pg_num_fields(rows($db))"),
    ("affected", "pg_affected_rows(rows($db))"),
    ("object", "pg_fetch_object(rows($db))"),
    ("assoc", "pg_fetch_assoc(rows($db))"),
    ("one-column", "pg_fetch_all_columns(rows($db), 2)"),
    ("field-name", "pg_field_name(rows($db), 2)"),
    ("field-type", "pg_field_type(rows($db), 2)"),
    ("field-type-oid", "pg_field_type_oid(rows($db), 2)"),
    ("field-size", "pg_field_size(rows($db), 0)"),
    ("field-table", "pg_field_table(rows($db), 0)"),
    ("field-number", "pg_field_num(rows($db), 'day')"),
    ("field-length", "pg_field_prtlen(rows($db), 0, 'utf8')"),
    ("field-null", "pg_field_is_null(rows($db), 0, 'n')"),
    ("fetch-cell", "pg_fetch_result(rows($db), 0, 'd')"),
    (
        "result-status",
        "pg_result_status(rows($db), PGSQL_STATUS_STRING)",
    ),
    ("result-error", "pg_result_error(rows($db))"),
    (
        "error-field",
        "pg_result_error_field(rows($db), PGSQL_DIAG_SQLSTATE)",
    ),
    ("result-oid", "pg_last_oid(rows($db))"),
    ("last-notice", "pg_last_notice($db, PGSQL_NOTICE_ALL)"),
    ("notify-idle", "pg_get_notify($db)"),
    (
        "escape-string",
        "pg_escape_string($db, \"Hello\\x27 \\\\ there\")",
    ),
    (
        "escape-literal",
        "pg_escape_literal($db, \"Hello\\x27 \\\\ there\")",
    ),
    (
        "escape-identifier",
        "pg_escape_identifier($db, \"a\\x22b\")",
    ),
    ("escape-bytea", "pg_escape_bytea($db, \"a\\x00\\xff\")"),
    ("unescape-bytea", "pg_unescape_bytea('\\x5c00ff')"),
    (
        "query-nul-terminates-sql",
        "pg_fetch_row(pg_query($db, \"SELECT 7\\x00; SELECT 8\"))",
    ),
    (
        "prepare-name-nul",
        "(function () use ($db) {
            $pid = pg_get_pid($db);
            pg_prepare($db, \"nul_oracle\\x00suffix\", 'SELECT 9');
            $row = pg_fetch_row(pg_execute($db, 'nul_oracle', []));
            $next = pg_fetch_result(pg_query($db, 'SELECT 11'), 0, 0);
            return [$row, $next, pg_get_pid($db) === $pid];
        })()",
    ),
    (
        "unescape-bytea-octal",
        "bin2hex(pg_unescape_bytea('\\000\\200\\377'))",
    ),
    (
        "query-params",
        "pg_fetch_assoc(pg_query_params($db, 'SELECT $1::integer AS a, $2::boolean AS b', [1, true]))",
    ),
    (
        "prepare-execute",
        "(function () use ($db) { pg_prepare($db, 'q1', 'SELECT $1::text AS a');
        return pg_fetch_row(pg_execute($db, 'q1', ['hello'])); })()",
    ),
    (
        "text-result-groups",
        r#"(function () use ($db) {
            pg_query($db, "SET extra_float_digits TO 0; SET IntervalStyle TO 'iso_8601'");
            $result = pg_query_params($db, "SELECT n, CASE WHEN n % 2 = 0 THEN TRUE END AS b,
                CASE WHEN n % 3 = 0 THEN 'x'::character(4) END AS padded,
                CASE WHEN n % 5 = 0 THEN '192.0.2.1'::inet END AS address,
                CASE WHEN n % 7 = 0 THEN ARRAY[n, NULL] END AS a,
                1.2345678901234567::float8 AS f, 12.50::numeric AS d, 12.50::money AS m,
                '2 months -4 days 05:06:07'::interval AS i, decode('00ff', 'hex') AS bytes
                FROM generate_series(1, $1::int) n ORDER BY n DESC", [130]);
            $rows = pg_fetch_all($result);
            return [count($rows), $rows[63], $rows[64], hash('sha256', serialize($rows))]; })()"#,
    ),
    (
        "send-query",
        "(function () use ($db) { $sent = pg_send_query($db, 'SELECT 1; SELECT 2');
        return [$sent, pg_fetch_row(pg_get_result($db)), pg_fetch_row(pg_get_result($db)),
            pg_get_result($db), pg_connection_busy($db)]; })()",
    ),
    (
        "positional-fetch-cursor",
        "(function () use ($db) { $q = pg_query($db, 'SELECT generate_series(1, 3) AS num');
            $explicit = pg_fetch_row($q, 1);
            $length = pg_field_prtlen($q, null, 0);
            return [$explicit, $length, pg_fetch_result($q, null, 'num'), pg_fetch_row($q)]; })()",
    ),
    (
        "poll-a-send",
        "(function () use ($db) { pg_send_query($db, 'SELECT 1 FROM pg_sleep(0.01)');
            $start = hrtime(true);
            while (pg_connection_busy($db) && hrtime(true) - $start < 2000000000) {
                pg_consume_input($db);
            }
            $busy = pg_connection_busy($db);
            return [$busy, pg_fetch_row(pg_get_result($db)), pg_get_result($db)]; })()",
    ),
    (
        "freed",
        "(function () use ($db) { $q = rows($db); pg_free_result($q);
        return pg_num_rows($q); })()",
    ),
];

#[test]
fn pgsql_matches_the_php_oracle() {
    let Some(comparison) = Comparison::from_environment("pgsql") else {
        return;
    };
    let mut script = format!("<?php\n{}\n{SETUP}\n", oracle::PHP_PREAMBLE);
    let mut labels = Vec::new();
    for (label, call) in CALLS {
        add(&mut script, &mut labels, label, call);
    }
    for mode in [1, 2, 3, 255] {
        for (label, expression) in [
            ("fetch-all", format!("pg_fetch_all(rows($db), {mode})")),
            (
                "fetch-array",
                format!("pg_fetch_array(rows($db), null, {mode})"),
            ),
        ] {
            add(
                &mut script,
                &mut labels,
                &format!("{label}-{mode}"),
                &expression,
            );
        }
    }
    compare(&comparison, &script, &labels);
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
    oracle::compare("pgsql", labels, &lines(&php.stdout), &lines(&phera.stdout));
    assert!(php.status.success() && phera.status.success());
    assert_eq!(php.stderr, phera.stderr);
}

fn add(script: &mut String, labels: &mut Vec<String>, label: &str, expression: &str) {
    labels.push(label.into());
    script.push_str(&format!("run('{label}', fn() => {expression});\n"));
}

/// `pg_fetch_*` with every form of the row argument. Each case runs three
/// times from the same place in the script, since the second call of a
/// built-in goes through what the first one remembered.
#[test]
fn fetched_rows_match_php() {
    let Some(comparison) = Comparison::from_environment("pgsql-fetched-rows") else {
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
function some($db) {
    return pg_query($db, "SELECT 1 AS id, 'one' AS name, NULL AS n UNION ALL SELECT 2, '', 'x' UNION ALL SELECT 3, 'three', 'y'");
}
function tried($f) { try { return $f(); } catch (Throwable $e) { return get_class($e) . ': ' . $e->getMessage(); } }
class Row { public $id; public ?string $name = 'before'; public $extra = 'own'; }
"#;

const ROWS: &[(&str, &str)] = &[
    (
        "object",
        "$r = some($db); $out = []; while ($o = pg_fetch_object($r)) { $o->added = $o->id; $out[] = $o; } $out[] = pg_fetch_object($r); return $out;",
    ),
    (
        "object-row",
        "$r = some($db); return [pg_fetch_object($r, 2), pg_fetch_object($r, 0), pg_fetch_object($r), pg_fetch_object($r, null), pg_fetch_object($r, null)];",
    ),
    (
        "object-row-outside",
        "$r = some($db); return [tried(fn() => pg_fetch_object($r, -1)), tried(fn() => pg_fetch_row($r, -1)), tried(fn() => pg_fetch_assoc($r, PHP_INT_MIN)), pg_fetch_object($r)];",
    ),
    (
        "object-row-converted",
        "$r = some($db); return [pg_fetch_object($r, '1'), tried(fn() => pg_fetch_object($r, 'x')), pg_fetch_object($r, 2.0)];",
    ),
    (
        "object-class",
        "$r = some($db); return [print_r(pg_fetch_object($r, null, 'Row'), true), print_r(pg_fetch_object($r, 2, 'Row'), true), print_r(pg_fetch_object($r, class: 'Row'), true)];",
    ),
    (
        "object-class-given-as-row",
        "$r = some($db); return tried(fn() => pg_fetch_object($r, 'Row'));",
    ),
    (
        "object-plain-class",
        "$r = some($db); return [pg_fetch_object($r, null, 'stdClass'), tried(fn() => pg_fetch_object($r, null, 'stdClass', [1])), tried(fn() => pg_fetch_object($r, null, 'Missing'))];",
    ),
    (
        "object-same-names",
        "return [print_r(pg_fetch_object(odd($db)), true), print_r(pg_fetch_object(odd($db), 0), true), print_r(pg_fetch_object(odd($db), 0, 'stdClass'), true)];",
    ),
    (
        "object-number-names",
        "$o = pg_fetch_object(odd($db)); $o->a .= '!'; return [isset($o->{'0'}), property_exists($o, '7'), @$o->{'-3'}, array_keys((array) $o), json_encode($o), serialize($o), $o == clone $o];",
    ),
    (
        "object-number-names-class",
        "return print_r((array) pg_fetch_object(odd($db), null, 'Row'), true);",
    ),
    (
        "object-named",
        "$r = some($db); return [pg_fetch_object(result: $r), pg_fetch_object(row: 2, result: $r), pg_fetch_object(...[$r]), ('pg_fetch_object')($r), call_user_func('pg_fetch_object', $r, 0)];",
    ),
    (
        "object-wrong",
        "return [tried(fn() => pg_fetch_object($db)), tried(fn() => pg_fetch_object(null)), tried(fn() => pg_fetch_object()), tried(fn() => pg_fetch_object('x'))];",
    ),
    (
        "object-after-free",
        "$r = some($db); $free = pg_free_result($r); return [$free, tried(fn() => pg_fetch_object($r)), tried(fn() => pg_fetch_object($r, 0)), tried(fn() => pg_fetch_assoc($r)), tried(fn() => pg_num_rows($r))];",
    ),
    (
        "object-then-array",
        "$r = some($db); return [pg_fetch_object($r), pg_fetch_assoc($r), pg_fetch_row($r), pg_fetch_object($r)];",
    ),
    (
        "object-seek",
        "$r = some($db); return [pg_result_seek($r, 2), pg_fetch_object($r), pg_result_seek($r, 0), pg_fetch_object($r), pg_result_seek($r, 9)];",
    ),
    (
        "object-types",
        "return pg_fetch_object(pg_query($db, \"SELECT true AS t, 1.50::numeric AS d, '{1,2}'::int[] AS a, '\\x00ff'::bytea AS b, 1.5::float8 AS f, '' AS e\"));",
    ),
    (
        "object-no-columns",
        "return var_export(pg_fetch_object(pg_query($db, 'SELECT FROM generate_series(1, 2)')), true);",
    ),
    (
        "arrays",
        "$r = some($db); $out = []; while ($row = pg_fetch_assoc($r)) { $out[] = $row; } $out[] = pg_fetch_array($r, 0); $out[] = pg_fetch_row($r, 1); $out[] = pg_fetch_all($r); $out[] = pg_fetch_result($r, 2, 'name'); return $out;",
    ),
];

/// Classes with `__set()` or property hooks, which run while a row becomes
/// an object. The same classes as `sqlite_78_columns_through_set.php`.
#[test]
fn columns_through_set_match_php() {
    let Some(comparison) = Comparison::from_environment("pgsql-columns-through-set") else {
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
        "function filled($r, $class) { ob_start(); try { print_r(pg_fetch_object($r, null, $class)); print_r(pg_fetch_object($r, null, $class)); }
            catch (Throwable $e) { echo get_class($e), preg_replace('/, called in .*/', '', $e->getMessage()); }
            return [ob_get_clean(), pg_fetch_row($r)]; }\n",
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
