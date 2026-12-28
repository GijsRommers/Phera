//! Exact listings make register, call-order, and path-table changes reviewable.

#[test]
fn loop_listing() {
    let unit = phera_compiler::compile("<?php $index=0;while($index<3){$index++;}", "golden.php")
        .expect("valid PHP");
    assert_eq!(unit.to_string(), include_str!("golden/loop.txt"));
}

#[test]
fn call_listing() {
    let unit = phera_compiler::compile(
        "<?php function identity($value){return $value;} $number=3;identity($number);",
        "golden.php",
    )
    .expect("valid PHP");
    assert_eq!(unit.to_string(), include_str!("golden/call.txt"));
}

#[test]
fn nested_listing() {
    let unit =
        phera_compiler::compile("<?php $grid=[];$grid[1][2]=3;", "golden.php").expect("valid PHP");
    assert_eq!(unit.to_string(), include_str!("golden/nested.txt"));
}

/// Nested exception edges remain innermost-first after IR target relocation.
#[test]
fn exception_handler_listing() {
    let unit = phera_compiler::compile(r#"<?php try { try { throw new Exception("x"); } catch (Error $error) { echo "error"; } finally { echo "inner"; } } catch (Throwable $error) { echo $error->getMessage(); } finally { echo "outer"; }"#, "golden.php").unwrap();
    assert_eq!(unit.to_string(), include_str!("golden/exceptions.txt"));
}

/// Every part of an argument is appended to one string, in the register that
/// the call takes it from.
#[test]
fn concatenated_argument_is_built_in_place() {
    let unit = phera_compiler::compile(
        "<?php function show($text) { return $text; } function run($x) { return show('a' . $x . 'b' . $x); }",
        "golden.php",
    )
    .expect("valid PHP");
    let listing = unit.to_string();
    let run = listing.split("function run").nth(1).expect("run is listed");
    let register = |line: &str, name: &str| {
        let value = line.split(&format!("{name}: ")).nth(1).unwrap();
        value.split([',', ' ']).next().unwrap().to_owned()
    };
    let joins: Vec<_> = run.lines().filter(|line| line.contains("Concat")).collect();
    let call = run
        .lines()
        .find(|line| line.contains("CallDirect"))
        .unwrap();
    assert_eq!(joins.len(), 3, "{run}");
    for join in joins {
        assert_eq!(register(join, "dst"), register(call, "args"), "{run}");
        assert_eq!(register(join, "lhs"), register(call, "args"), "{run}");
    }
}

#[test]
fn interpolation_seeds_the_accumulator_with_its_literal_prefix() {
    let unit = phera_compiler::compile(
        r#"<?php function label($value) { return "id=$value!"; }"#,
        "prefix.php",
    )
    .expect("valid PHP");
    assert_eq!(unit.to_string().matches("op: Concat").count(), 2);
}
