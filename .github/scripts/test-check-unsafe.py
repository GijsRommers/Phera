"""Regression cases for the Rust source policy, including disabled code."""

from pathlib import Path
import runpy
import unittest

violations = runpy.run_path(str(Path(__file__).with_name('check-unsafe.py')))['violations']


class Policy(unittest.TestCase):
    def check(self, crate, src, count):
        self.assertEqual(len(list(violations(Path('crates') / crate / 'lib.rs', src))), count)

    def test_exact_crate(self):
        src = '#[cfg(any())]\n// SAFETY: immutable borrow\nunsafe { f() }'
        self.check('jit', src, 0)
        self.check('value-repr', src, 0)
        for crate in ('jit2', 'vm', 'vm/jit', 'jit-extra', 'value', 'value-repr2', 'vm/value-repr'):
            self.check(crate, src, 1)

    def test_only_documented_blocks(self):
        for src in ('unsafe {}', '// SAFETY:   \nunsafe {}',
                    '// SAFETY: reason\nunsafe fn f() {}',
                    '/*\n// SAFETY: fake\n*/ unsafe {}',
                    '// SAFETY: one\nunsafe {} unsafe {}'):
            self.check('jit', src, 1)
            self.check('value-repr', src, 1)

    def test_literals_comments_and_lifetimes(self):
        self.check('vm', '/* unsafe /* unsafe */ */ r#"unsafe"# "unsafe" // unsafe', 0)
        self.check('vm', "fn f<'a>(s: &'a str) { unsafe { f(s) } }", 1)


if __name__ == '__main__':
    unittest.main()
