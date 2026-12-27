//! Every register that generated code names is one it has.
//!
//! A variable that is never assigned has no local in the generated code. Code
//! that names it anyway does not compile, and one such function breaks the
//! build of the whole program.
//!
//! ```php
//! function f($k) { foreach ([1, 2] as $x) { unset($w[$x]); } return $k; }
//! ```

#[allow(dead_code)] // `aot2_codegen` uses the rest.
#[path = "aot2/program.rs"]
mod program;

use std::collections::BTreeSet;
use std::fmt::Write as _;

use phera_native_gen::{HotFilter, generate_units};
use phera_runtime::image::native_abi;
use regex::Regex;

/// What PHP code can do with `$w`, which has no value.
const USES: &[&str] = &[
    "unset($w[$k]);",
    "unset($w['a']);",
    "unset($w[$k][1]);",
    "unset($w[$k]['b'][$k]);",
    "unset($w->p);",
    "unset($w->p[$k]);",
    "unset($w->$k);",
    "unset($w);",
    "unset($w, $w);",
    "unset($k[$w]);",
    "$w[$k] = 1;",
    "$w['a'] = $k;",
    "$w[] = $k;",
    "$w[$k][] = $k;",
    "$w[$w] = $w;",
    "$k[$w] = 1;",
    "$w[$k] .= 'x';",
    "$w[$k] += 1;",
    "$w[$k]++;",
    "--$w[$k];",
    "$w[$k] ??= 5;",
    "$w->p = 1;",
    "$w->p[$k] = 1;",
    "$w->p .= 'x';",
    "$w->p++;",
    "$w->p ??= 2;",
    "$this->q[$w] = 1;",
    "$this->q = $w;",
    "$w .= 'x';",
    "$w .= $k;",
    "$w .= $w;",
    "$w += 1;",
    "$w -= $k;",
    "$w = $w + 1;",
    "$w++;",
    "++$w;",
    "$w--;",
    "$y = $w++;",
    "$w ??= 1;",
    "$w = $w ?? $k;",
    "$y = $w;",
    "$y = [$w];",
    "$y = [$w => $k];",
    "$y = [$k => $w];",
    "$y = [...$w];",
    "$y = isset($w);",
    "$y = isset($w[$k]);",
    "$y = isset($w->p);",
    "$y = isset($w->p[$k]);",
    "$y = empty($w);",
    "$y = empty($w[$k]);",
    "$y = $w ?? 1;",
    "$y = $w[$k] ?? 1;",
    "$y = $w['a']['b'] ?? 1;",
    "$y = $w->p ?? 1;",
    "$y = $w?->p;",
    "$y = $w?->m();",
    "$y = $w[$k];",
    "$y = $k[$w];",
    "$y = $w->p;",
    "$y = $w->$k;",
    "$y = $w->m();",
    "$y = $w->m($w);",
    "$y = $w();",
    "$y = $w::K;",
    "$y = $w::s();",
    "$y = new $w;",
    "$y = clone $w;",
    "$y = $w instanceof Holder;",
    "$y = $k instanceof $w;",
    "$y = $w === null;",
    "$y = $w === $k;",
    "$y = $w !== 'a';",
    "$y = $w == $k;",
    "$y = $w < 1;",
    "$y = $w <=> $k;",
    "$y = -$w;",
    "$y = !$w;",
    "$y = ~$w;",
    "$y = (int) $w;",
    "$y = (float) $w;",
    "$y = (string) $w;",
    "$y = (bool) $w;",
    "$y = (array) $w;",
    "$y = (object) $w;",
    "$y = \"a$w\";",
    "$y = \"a$w b$k\";",
    "$y = 'a' . $w;",
    "$y = $w . $w;",
    "$y = $w ? 1 : 2;",
    "$y = $w ?: 2;",
    "$y = $w && $k;",
    "$y = $w || $k;",
    "if ($w) { $y = 1; }",
    "if (!$w) { $y = 1; }",
    "if ($w === 1) { $y = 1; } else { $y = 2; }",
    "$y = match ($w) { 1 => 2, default => 3 };",
    "switch ($w) { case 1: $y = 1; break; case 'a': $y = 2; }",
    "echo $w;",
    "print $w;",
    "$y = strlen($w);",
    "$y = count($w);",
    "$y = abs($w);",
    "$y = implode(',', $w);",
    "$y = max($w, $k);",
    "$y = is_null($w);",
    "$y = is_array($w);",
    "$y = is_string($w);",
    "$y = preg_match('/a/', $k, $w);",
    "$y = preg_match('/a/', $w);",
    "$y = sort($w);",
    "$y = array_push($w, 1);",
    "$y = array_pop($w);",
    "$y = end($w);",
    "$y = var_export($w, true);",
    "$y = plain($w);",
    "$y = typed($w);",
    "$y = plain(...$w);",
    "$y = plain(a: $w);",
    "$y = small($w);",
    "$y = reference($w);",
    "reference($w[$k]);",
    "reference($w->p);",
    "$y = Holder::s($w);",
    "$y = $this->m($w);",
    "$y = new Holder($w);",
    "$y = call_user_func('plain', $w);",
    "$y = array_map(fn ($it) => $it, $w);",
    "$y = function () use ($w) { return $w; };",
    "$y = function () use (&$w) { return $w; };",
    "$y = fn () => $w;",
    "$y = compact('w');",
    "$y = get_defined_vars();",
    "$y = &$w;",
    "$y = &$w[$k];",
    "$w = &$k;",
    "$w = &$w;",
    "[$y] = $w;",
    "[$w] = $k;",
    "[$w[0], $w[1]] = [1, 2];",
    "['a' => $w] = $k;",
    "[$w, $y] = [$k, $w];",
    "list(, $w) = $k;",
    "foreach ($w as $v) { $y = $v; }",
    "foreach ($w as $j => $v) { $y = $j; }",
    "foreach ($w as &$v) { $v = 1; }",
    "foreach ($k as $w) {}",
    "foreach ($k as $w => $v) {}",
    "foreach ($k as $w[0]) {}",
    "foreach ($k as $w->p) {}",
    "for (; $w < 3; $w++) {}",
    "while ($w) { $w = 0; }",
    "do { $y = $w; } while ($w);",
    "static $w; $w++;",
    "static $w = 1; unset($w);",
    "global $w; unset($w);",
    "global $w; $w[$k] = 1;",
    "try { throw $w; } catch (Error $e) { unset($w[$k]); }",
    "try { $y = plain($k); } catch (Error $w) {} unset($w[$k]);",
    "try { unset($w[$k]); } catch (Error $e) {} finally { unset($w[$k]); }",
    "if ($k) { $w = [$k]; } unset($w[$k]);",
    "if ($k) { $w = 5; } unset($w[$k]);",
    "if ($k) { unset($w); } else { $w = 5; } $y = $w ?? null;",
    "$w = 'lit'; unset($w); unset($w[$k]);",
    "$w = 'lit'; unset($w[$k]);",
    "$w = 'lit'; $y = $w[$k] ?? 1;",
    "$w = 'lit'; $y = isset($w[1]);",
    "$w = 'lit'; $y = $w->p ?? 1;",
    "$w = 'lit'; $w[] = 1;",
    "$w = 1; unset($w[$k]);",
    "$w = 1.5; $w[$k] = 1;",
    "$w = null; unset($w[$k]);",
    "$w = false; $w[$k] = 1;",
    "$w = [$k]; plain($k); unset($w); unset($w[$k]);",
    "$w = new Holder; unset($w); unset($w->p[$k]);",
    "return $w;",
    "return $w ?? $k;",
    "return [$w, $k];",
    "return plain($w);",
    "return $this->m($w);",
];

/// Where that can stand: `$w` never assigned, given up before, or a
/// parameter, in the body itself and in loops, which have bodies of their
/// own.
const PLACES: &[&str] = &[
    "function {}($k) { {} return $k; }",
    "function {}($k) { foreach ([1, 2] as $x) { {} } return $k; }",
    "function {}($k) { for ($i = 0; $i < 3; $i++) { plain($i); {} } return $k; }",
    "function {}($k) { while (plain($k)) { try { {} } catch (Throwable $t) { echo 1; } } return $k; }",
    "function {}($k) { $w = [$k, [1]]; plain($w); unset($w); {} return $k; }",
    "function {}($k) { $w = [$k]; foreach ([1, 2] as $x) { unset($w); {} } return $k; }",
    "function {}($w, $k) { unset($w); {} return $k; }",
    "function {}($w, $k) { unset($w); foreach ([1, 2] as $x) { {} plain($x); } return $k; }",
    "function {}(int $w, $k) { unset($w); for ($i = 0; $i < 3; $i++) { plain($i); {} } return $k; }",
    "function {}($k, $w = null) { plain($k); foreach ([1, 2] as $x) { {} unset($w); } return $k; }",
    "function {}(&$w, $k) { unset($w); foreach ([1, 2] as $x) { {} plain($x); } return $k; }",
    "function {}($k) { $r = function () use (&$w) { return $w; }; unset($w); {} $r(); return $k; }",
];

const WORLD: &str = "
class Holder {
    const K = 1; public $p; public array $q = [];
    function __construct($a = null) {}
    function m($a = null) { return $a; }
    static function s($a = null) { return $a; }
}
function plain($a) { if ($a) { echo $a; } return $a; }
function typed(?int $a) { return $a; }
function small($a) { return $a; }
function reference(&$a) { $a = 1; return $a; }
";

/// The registers a generated function names and does not declare, and the
/// marks of one that had to be loaded first, with the PHP function's name.
fn undeclared_registers(source: &str) -> BTreeSet<(String, String)> {
    let register = Regex::new(r"(?:^|[^'\w])([ribfa]\d+)\b").expect("pattern");
    let declared = Regex::new(
        r"\blet (?:mut )?([ribfa]\d+)\b|\b(a\d+): |\blet &\[([^\]]*)\]|\blet Some\(([ribfa]\d+)\)",
    );
    let declared = declared.expect("pattern");
    let mut missing = BTreeSet::new();
    let mut name = String::new();
    let start = Regex::new(r"\n(?:pub(?:\(crate\))? )?fn ").expect("pattern");
    for function in start.split(source) {
        let mut known = BTreeSet::new();
        let code: String = function
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .flat_map(|line| [line, "\n"])
            .collect();
        for found in declared.captures_iter(&code) {
            for names in found.iter().skip(1).flatten() {
                known.extend(names.as_str().split(", "));
            }
        }
        for found in register.captures_iter(&code) {
            // `f64` and `i64` are types.
            if !known.contains(&found[1]) && !found[1].ends_with("64") {
                missing.insert((name.clone(), found[1].to_owned()));
            }
        }
        if code.contains("compile_error!") {
            missing.insert((name.clone(), "compile_error!".to_owned()));
        }
        // The next function's name is the comment before it.
        let is_name = |line: &&str| line.starts_with("/// ") || line.starts_with("// PHP: ");
        if let Some(line) = function.lines().rfind(is_name) {
            name = line.to_owned();
        }
    }
    missing
}

#[test]
fn a_variable_without_a_value_is_never_named() {
    let mut wrong = Vec::new();
    let (mut loops, mut forms) = (0, 0);
    for place in PLACES {
        let (head, rest) = place.split_once("{}").expect("name");
        let (before, after) = rest.split_once(" {} ").expect("body");
        let is_parameter = before
            .split_once(')')
            .is_some_and(|(list, _)| list.contains("$w"));
        let mut script = format!("<?php{WORLD}");
        let mut count = 0;
        for (index, uses) in USES.iter().enumerate() {
            if is_parameter && uses.starts_with("static") {
                continue;
            }
            // A method, so that `$this` is there.
            let _ = writeln!(
                script,
                "class C{index} extends Holder {{ {head}made{index}{before} {uses} {after} }}"
            );
            count += 1;
        }
        let program = program::Program::new(&script);
        let mut missing = BTreeSet::new();
        // As a strict build and as `phera build` settle names.
        for host_checks_names in [false, true] {
            let module = program.generate(|config| {
                config.budget = u32::MAX / 2;
                config.host_checks_names = host_checks_names;
            });
            loops += module.source.matches("from a loop on").count();
            assert!(module.bodies.len() > count / 2, "{place}");
            for (function, start) in &module.broken {
                wrong.push(format!("{place}: {function:?} {start:?} is broken"));
            }
            missing.extend(undeclared_registers(&module.source));
        }
        // The other generator, with its form on Rust locals.
        let direct = generate_units(&[program.unit()], native_abi(), &HotFilter::All);
        forms += direct.units[0].stats.direct_functions;
        missing.extend(undeclared_registers(&direct.units[0].rust_source));
        for (name, register) in missing {
            let index = name.split("made").nth(1).unwrap_or_default();
            let index = index.split(|c: char| !c.is_ascii_digit()).next();
            let uses = index.and_then(|index| index.parse::<usize>().ok());
            let uses = uses.map_or("", |index| USES[index]);
            wrong.push(format!("{register} in {place} with {uses} ({name})"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(loops > 1000, "{loops} loops");
    assert!(forms > 100, "{forms} direct forms");
}

/// A site has a bit for each argument that moves into the call. A longer
/// call is the interpreter's.
#[test]
fn a_call_has_no_more_arguments_than_a_site_has_bits() {
    let sites = Regex::new(r"Aot2Site::new\(\d+, \d+, \d+, (\d+),").expect("pattern");
    for count in [15, 16, 17, 32, 33, 40] {
        let moved = |index| format!("$k . '{index}'");
        let arguments: Vec<String> = (0..count).map(moved).collect();
        let arguments = arguments.join(", ");
        let source = format!(
            "<?php class A {{ function m(...$all) {{ return count($all); }} }}
            function named(...$all) {{ return count($all); }}
            function f($o, $c, $k) {{
                $sum = 0;
                foreach ([1, 2, 3] as $x) {{
                    $sum += $o->m({arguments}) + named({arguments}) + $c({arguments}) + max({arguments});
                }}
                return $sum;
            }}
            echo f(new A, named(...), $argv[0]);"
        );
        let module = program::Program::new(&source).generate(|_| {});
        for site in sites.captures_iter(&module.source) {
            let take = &site[1];
            assert!(take.parse::<u16>().is_ok(), "{count} arguments: {take}");
        }
        if count <= 16 {
            assert!(sites.is_match(&module.source), "{count} arguments: no call");
        }
    }
}
