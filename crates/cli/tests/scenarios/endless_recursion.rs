//! PHP code that calls itself through native code without an end fails in its
//! own request. The server and its other requests go on.

use super::super::Served;

#[test]
fn endless_recursion_ends_only_its_own_request() {
    let served = Served::start_in(
        "endless-recursion",
        1,
        &[
            (
                "destructors.php",
                r#"<?php
class N {
    function __construct(public $n) {}
    function __destruct() { $x = new N($this->n + 1); }
}
register_shutdown_function(fn () => print "shutdown\n");
$a = new N(1);
$a = null;
"#,
            ),
            (
                "caught.php",
                r#"<?php
function sorted($a, $b) { $values = [2, 1]; usort($values, 'sorted'); return 0; }
try {
    sorted(1, 2);
} catch (Error $error) {
    echo get_class($error), ' on line ', $error->getLine();
}
"#,
            ),
            ("quick.php", "<?php echo 'quick';"),
        ],
        ".",
        &["--dev", "-d", "html_errors=0"],
    );
    for _ in 0..2 {
        let (_, body) = served.get("/destructors.php");
        assert!(
            body.contains("Uncaught Error: Maximum call stack size of "),
            "{body}"
        );
        assert!(body.ends_with("shutdown\n"), "{body}");
        assert_eq!(served.get("/caught.php"), (200, "Error on line 2".into()));
        assert_eq!(served.get("/quick.php"), (200, "quick".into()));
    }
}
