//! Small sources are compiled on the stack of the script, where an overflow
//! would end the process: `stack_for()` has to be enough for the worst code.

/// What opens a level, what is in the middle, and what closes the level.
const SHAPES: &[(&str, &str, &str)] = &[
    ("$", "x", ""),
    ("[", "1", "]"),
    ("~", "1", ""),
    ("@", "1", ""),
    ("!", "1", ""),
    ("-(", "1", ")"),
    ("{", "1;", "}"),
    ("(", "1", ")"),
    ("f(", "1", ")"),
    ("${", "x", "}"),
    ("[$a,", "$b", "]"),
    ("$x=[", "1", "]"),
    ("$x[", "1", "]"),
    ("$a=", "1", ""),
    ("$a??", "1", ""),
    ("1?:(", "1", ")"),
    ("1**", "1", ""),
    ("fn()=>", "1", ""),
    ("new A(", "1", ")"),
    ("(int)", "1", ""),
    ("clone ", "$a", ""),
    ("print ", "1", ""),
    ("if(1)", "1;", ""),
    ("if(1){", "1;", "}"),
    ("for(;;)", "1;", ""),
    ("match(1){1=>", "1", "}"),
    ("match(1){f(1)=>", "f(1)", "}"),
    ("f(1)?(", "f(1)", "):f(2)"),
    ("f(1)?f(2):(", "f(1)", ")"),
    ("$a??f(", "$b", ")"),
    ("f(1)&&f(", "1", ")"),
    ("function(){", "1;", "};"),
    ("new class(", "1", "){}"),
];

#[test]
fn nested_code_fits_the_stack_it_is_given() {
    for &(open, middle, close) in SHAPES {
        for levels in [1, 60, 400] {
            let source = format!("{}{middle}{};", open.repeat(levels), close.repeat(levels));
            // The room is measured above the call, and a thread has a little
            // of its own below.
            let stack = phera_compiler::stack_for(source.len());
            std::thread::Builder::new()
                .stack_size(stack)
                .spawn(move || {
                    // Whether PHP accepts the code does not matter here.
                    let _ =
                        phera_compiler::compile_eval_on_stack(source.as_bytes(), "eval", 0, None);
                })
                .unwrap()
                .join()
                .unwrap();
        }
    }
}
