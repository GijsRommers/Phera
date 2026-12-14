//! A run of `Clear`s becomes one `ClearSet`.
//!
//! ```text
//! before                          after
//! Call r13                        Call r13
//! Clear r13                       ClearSet [r13, r14, r15]
//! Clear r14
//! Clear r15
//! JumpIfNot r12, @45              JumpIfNot r12, @45
//! ```
//!
//! The end of a statement, and every way out of a condition, releases the
//! temporaries one `Clear` at a time, and each `Clear` costs a dispatch of
//! the interpreter loop. A `ClearSet` releases the same registers in the
//! same order in one dispatch, and its handlers stop between two registers
//! whenever a destructor is due, as the loop does between two `Clear`s.
//!
//! Only `Clear`s that follow each other in rising register order, on the
//! same source line, and with no way into the run but its first instruction
//! are merged: a jump, a `catch` or `finally`, a `try` range or a method
//! site's return point must not land inside a merged run, and a destructor
//! a release calls must see the same line in its backtrace. A `Clear`
//! that stays alone stays a `Clear`, which the loop's fusions recognise.
//!
//! This is the last pass: the passes before it look for single `Clear`s.

use phera_bytecode::{Function, Instruction, RegisterSet};

use crate::passes::optimize::target;

/// Merge the runs of `Clear` in `function`.
pub(crate) fn merge(function: &mut Function) {
    let entries = entries(function);
    let mut merged = false;
    let mut index = 0;
    while index < function.instructions.len() {
        let Instruction::Clear { reg } = function.instructions[index] else {
            index += 1;
            continue;
        };
        let line = function.lines.get(index).copied();
        let mut registers = RegisterSet::new(reg);
        let mut next = index + 1;
        while let Some(&Instruction::Clear { reg }) = function.instructions.get(next) {
            if entries[next] || function.lines.get(next).copied() != line || !registers.push(reg) {
                break;
            }
            next += 1;
        }
        if next > index + 1 {
            function.instructions[index] = Instruction::ClearSet { registers };
            for instruction in &mut function.instructions[index + 1..next] {
                *instruction = Instruction::Nop;
            }
            merged = true;
        }
        index = next;
    }
    if merged {
        crate::passes::takes::remove_nops(function);
    }
}

/// Every position execution can reach other than from the instruction
/// before it: a jump target, a `catch` or `finally` entry, either end of a
/// `try` range, and the return point of a method site.
fn entries(function: &Function) -> Vec<bool> {
    let mut entries = vec![false; function.instructions.len() + 1];
    let mut mark = |position: usize| {
        if let Some(entry) = entries.get_mut(position) {
            *entry = true;
        }
    };
    for instruction in function.instructions.iter() {
        if let Some(target) = target(instruction) {
            mark(target.index());
        }
    }
    for handler in &function.handlers {
        mark(handler.start.index());
        mark(handler.end.index());
        for target in [handler.catch, handler.finally].into_iter().flatten() {
            mark(target.index());
        }
    }
    for site in &function.method_sites {
        mark(site.after.index());
    }
    for site in &function.native_sites {
        mark(site.after.index());
        if let Some(branch) = site.branch {
            mark(branch.taken.index());
            mark(branch.otherwise.index());
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use phera_bytecode::{Handler, Reg, Target};

    fn function(instructions: Vec<Instruction>, lines: Vec<u32>) -> Function {
        Function {
            lines,
            instructions: instructions.into(),
            registers: 40,
            ..Function::default()
        }
    }

    fn clear(register: u16) -> Instruction {
        Instruction::Clear { reg: Reg(register) }
    }

    fn set(registers: &[u16]) -> Instruction {
        let mut set = RegisterSet::new(Reg(registers[0]));
        for &register in &registers[1..] {
            assert!(set.push(Reg(register)));
        }
        Instruction::ClearSet { registers: set }
    }

    #[test]
    fn a_rising_run_becomes_one_set_and_jumps_are_renumbered() {
        let mut code = function(
            vec![
                Instruction::Jump { target: Target(5) },
                clear(3),
                clear(4),
                clear(7),
                Instruction::Nop,
                Instruction::ReturnNull,
            ],
            vec![1, 2, 2, 2, 2, 3],
        );
        merge(&mut code);
        assert_eq!(
            code.instructions.to_vec(),
            vec![
                Instruction::Jump { target: Target(2) },
                set(&[3, 4, 7]),
                Instruction::ReturnNull,
            ]
        );
        assert_eq!(code.lines, vec![1, 2, 3]);
    }

    #[test]
    fn a_falling_register_starts_a_new_run() {
        let mut code = function(vec![clear(5), clear(6), clear(2), clear(3)], vec![1; 4]);
        merge(&mut code);
        assert_eq!(code.instructions.to_vec(), vec![set(&[5, 6]), set(&[2, 3])]);
    }

    #[test]
    fn a_register_too_far_above_the_first_starts_a_new_run() {
        let mut code = function(vec![clear(1), clear(33), clear(34)], vec![1; 3]);
        merge(&mut code);
        assert_eq!(code.instructions.to_vec(), vec![set(&[1, 33]), clear(34)]);
    }

    #[test]
    fn no_run_spans_an_entry_or_a_new_line() {
        let mut code = function(
            vec![
                clear(1),
                clear(2),
                clear(3),
                clear(4),
                Instruction::JumpIfNot {
                    condition: Reg(0),
                    target: Target(2),
                },
            ],
            vec![1, 1, 1, 2, 2],
        );
        merge(&mut code);
        assert_eq!(
            code.instructions.to_vec(),
            vec![
                set(&[1, 2]),
                clear(3),
                clear(4),
                Instruction::JumpIfNot {
                    condition: Reg(0),
                    target: Target(1),
                },
            ]
        );
    }

    #[test]
    fn no_run_spans_the_end_of_a_try_range() {
        let mut code = function(vec![clear(1), clear(2), clear(3)], vec![1; 3]);
        code.handlers.push(Handler {
            start: Target(0),
            end: Target(2),
            catch: None,
            finally: None,
            exception: Reg(0),
            cleanup: Vec::new(),
        });
        merge(&mut code);
        assert_eq!(code.instructions.to_vec(), vec![set(&[1, 2]), clear(3)]);
        assert_eq!(code.handlers[0].end, Target(1));
    }

    #[test]
    fn the_set_visits_its_registers_in_rising_order() {
        let Instruction::ClearSet { registers } = set(&[4, 5, 9, 36]) else {
            unreachable!();
        };
        assert_eq!(
            registers.iter().collect::<Vec<_>>(),
            vec![Reg(4), Reg(5), Reg(9), Reg(36)]
        );
        assert_eq!(registers.last(), Reg(36));
        let Instruction::ClearSet { registers: top } = set(&[65_510, 65_534]) else {
            unreachable!();
        };
        assert_eq!(top.last(), Reg(65_534));
        assert!(registers.contains(Reg(9)));
        assert!(!registers.contains(Reg(6)));
        assert!(!registers.contains(Reg(3)));
        assert!(!registers.contains(Reg(37)));
    }
}
