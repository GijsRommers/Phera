//! A direct built-in call whose arguments are locals or literals reads them
//! itself: one `CallNativeSite` instead of a `Move` or a literal load per
//! argument and the `CallNativeDirect`.
//!
//! ```php
//! namespace App;
//! $char = mb_substr($format, $i, 1);
//! ```
//!
//! ```text
//! before                                  after
//! GuardBuiltin App\mb_substr, @g          GuardedNativeSite native#0 -> $char, @g
//! Move r19, $format                           (mb_substr($format, $i, 1), after @d+1,
//! Move r20, $i                                 guard App\mb_substr)
//! LoadInt r21, 1                          Jump @d+1
//! CallNativeDirect mb_substr r19.. -> r9
//! Jump @d
//! g: InitCall ...; Call r9                g: InitCall ...; Call r9
//! d: AssignTake $char, r9                 d: AssignTake $char, r9
//! ```
//!
//! A `GuardBuiltin` that falls straight into the site is checked by the
//! site itself (`GuardedNativeSite`): nothing runs between the two.
//!
//! The loads folded into the site are the ones right before the call, on its
//! line, with no way into them but their first instruction, so nothing a program could
//! see happens between them and the call: reading a local or a literal there
//! or at the call is the same. A local's `Move` warns when the local is
//! undefined; the site warns at the call, in the same order. An argument
//! computed some other way, or loaded before one that is, stays where it is
//! (`InPlace`).
//!
//! When the interpreter loop makes the call, it goes on at `after`: past the
//! `Jump` that skips the general call of a guarded built-in, and past an
//! `AssignTake` of the result into a variable that can never hold a
//! reference (see `direct_destinations`), which the site then writes
//! itself; the `Jump` is retargeted to land there too. Everything else (the
//! VM's general handler, a call that resumes later, an error) goes on at
//! the next instruction as after `CallNativeDirect`, with the site's own
//! position for its line and its `try` range: that `Jump` leads to the same
//! place. The general call still writes its temporary and assigns it, as a
//! namespaced function may return a reference.

use std::collections::HashSet;

use phera_bytecode::{
    CallResult, Function, Instruction, NativeArgument, NativeSite, NativeSiteId, PathBase, Reg,
    SiteBranch, SymbolId, Target,
};

use crate::passes::direct_destinations::plain_locals;

/// Give the direct built-in calls of one function a site, after the takes
/// and direct destination passes.
pub(crate) fn rewrite(function: &mut Function) {
    if !function
        .instructions
        .iter()
        .any(|instruction| matches!(instruction, Instruction::CallNativeDirect { .. }))
    {
        return;
    }
    let entries = entries(function);
    let plain = plain_locals(function);
    let locals = function.locals.len();
    let mut changed = false;
    for call in 0..function.instructions.len() {
        let Instruction::CallNativeDirect {
            function: native,
            args,
            count,
            dst,
            result,
        } = function.instructions[call]
        else {
            continue;
        };
        let Some(found) = find(
            function,
            (call, native, args, count),
            (dst, result),
            &entries,
            |local| local.index() < locals && plain.as_ref().is_some_and(|set| set.contains(local)),
        ) else {
            continue;
        };
        let site = NativeSiteId(function.native_sites.len() as u32);
        let first_argument = function.native_arguments.len() as u32;
        function
            .native_arguments
            .extend(found.arguments.iter().copied());
        function.native_sites.push(NativeSite {
            function: native,
            args,
            first_argument,
            arguments: count,
            result,
            after: Target(found.after as u32),
            guard: found.guard.map(|(_, symbol, _)| symbol),
            branch: (found.dst == dst && dst.index() >= locals)
                .then(|| branch(function, found.after, dst))
                .flatten(),
        });
        for load in found.loads {
            function.instructions[load] = Instruction::Nop;
        }
        if let Some(jump) = found.jump {
            function.instructions[jump] = Instruction::Jump {
                target: Target(found.after as u32),
            };
        }
        function.instructions[call] = match found.guard {
            Some((guard, _, general)) => {
                function.instructions[guard] = Instruction::Nop;
                Instruction::GuardedNativeSite {
                    site,
                    dst: found.dst,
                    call: general,
                }
            }
            None => Instruction::CallNativeSite {
                site,
                dst: found.dst,
            },
        };
        changed = true;
    }
    if changed {
        crate::passes::takes::remove_nops(function);
    }
}

/// The way a site whose result `dst` only decides the `JumpIf` or
/// `JumpIfNot` at `after` goes on: the result is read nowhere after the
/// jump, so the site may test it and let it go itself, skipping the jump
/// and a `Clear` of the result that starts either way. Only a forward
/// jump, which spends no work.
fn branch(function: &Function, after: usize, dst: Reg) -> Option<SiteBranch> {
    let (when, target) = match *function.instructions.get(after)? {
        Instruction::JumpIf { condition, target } if condition == dst => (true, target),
        Instruction::JumpIfNot { condition, target } if condition == dst => (false, target),
        _ => return None,
    };
    if target.index() <= after + 1
        || !crate::passes::integer_operands::dead_after_jump(function, after, dst, target)
    {
        return None;
    }
    let past_clear = |at: usize| {
        let cleared = matches!(
            function.instructions.get(at),
            Some(&Instruction::Clear { reg }) if reg == dst
        );
        Target((at + usize::from(cleared)) as u32)
    };
    Some(SiteBranch {
        when,
        taken: past_clear(target.index()),
        otherwise: past_clear(after + 1),
    })
}

/// A call that gets a site.
struct Found {
    arguments: Vec<NativeArgument>,
    /// The folded loads, now part of the site.
    loads: Vec<usize>,
    /// The `Jump` over a guarded built-in's general call, to retarget to
    /// `after` past an assignment the site makes itself.
    jump: Option<usize>,
    after: usize,
    dst: Reg,
    /// The `GuardBuiltin` right before the site's first instruction, which
    /// it checks itself: its position, its name and its general call.
    guard: Option<(usize, SymbolId, Target)>,
}

/// The site of the call at `call`, when it saves an instruction.
fn find(
    function: &Function,
    (call, native, args, count): (usize, SymbolId, Reg, u16),
    (dst, result): (Reg, CallResult),
    entries: &HashSet<usize>,
    plain: impl Fn(Reg) -> bool,
) -> Option<Found> {
    let _ = (native, result);
    let locals = function.locals.len();
    let mut arguments = vec![NativeArgument::InPlace; usize::from(count)];
    let mut loads = Vec::new();
    // Scanning back, each folded load fills an earlier argument than the
    // one after it, so the site puts them in the order they ran.
    let mut next_position = usize::from(count);
    let mut cursor = call;
    while let Some(load) = cursor.checked_sub(1) {
        // A load on another line of a call written over several lines
        // warns with its own line.
        if entries.contains(&cursor) || function.lines.get(load) != function.lines.get(call) {
            break;
        }
        let Some((register, argument)) = folded_load(function, function.instructions[load], locals)
        else {
            break;
        };
        let Some(position) = register
            .index()
            .checked_sub(args.index())
            .filter(|&position| position < next_position)
        else {
            break;
        };
        arguments[position] = argument;
        loads.push(load);
        next_position = position;
        cursor = load;
    }
    let mut after = call + 1;
    let mut jump = None;
    let mut destination = dst;
    if let Some(&Instruction::Jump { target }) = function.instructions.get(call + 1)
        && target.index() > call + 1
    {
        after = target.index();
        // The assignment after the join, made by the site itself: only
        // where the `Jump` is the one way to it from the call.
        if let Some(&Instruction::AssignTake { local, src }) = function.instructions.get(after)
            && !entries.contains(&(call + 1))
            && src == dst
            && dst.index() >= locals
            && plain(local)
            && function.lines.get(after) == function.lines.get(call)
        {
            destination = local;
            after += 1;
            jump = Some(call + 1);
        }
    }
    // The guard falls through into the site's first instruction (its
    // first folded load, or the call), which nothing else enters.
    let first = loads.last().copied().unwrap_or(call);
    let guard = match first
        .checked_sub(1)
        .map(|at| (at, function.instructions[at]))
    {
        Some((
            at,
            Instruction::GuardBuiltin {
                function: symbol,
                call: general,
            },
        )) if !entries.contains(&first) && function.lines.get(at) == function.lines.get(call) => {
            Some((at, symbol, general))
        }
        _ => None,
    };
    if loads.is_empty() && after == call + 1 && guard.is_none() {
        return None;
    }
    Some(Found {
        arguments,
        loads,
        jump,
        after,
        dst: destination,
        guard,
    })
}

/// The argument register `instruction` loads and how the site loads it
/// instead, when it reads only a local or a literal.
fn folded_load(
    function: &Function,
    instruction: Instruction,
    locals: usize,
) -> Option<(Reg, NativeArgument)> {
    let folded = match instruction {
        Instruction::Move { dst, src } if src.index() < locals => (dst, NativeArgument::Local(src)),
        Instruction::LoadInt { dst, value } => (dst, NativeArgument::Int(value)),
        Instruction::LoadNull { dst } => (dst, NativeArgument::Null),
        Instruction::LoadBool { dst, value } => (dst, NativeArgument::Bool(value)),
        Instruction::LoadConst { dst, constant } => (dst, NativeArgument::Constant(constant)),
        Instruction::MakeReference { dst, path } => {
            let place = function.paths.get(path.index())?;
            let PathBase::Register(local) = place.base else {
                return None;
            };
            if !place.steps.is_empty() || local.index() >= locals {
                return None;
            }
            (dst, NativeArgument::Reference { local, path })
        }
        _ => return None,
    };
    (folded.0.index() >= locals).then_some(folded)
}

/// Every position a jump, a handler or a method site's return can enter.
pub(crate) fn entries(function: &Function) -> HashSet<usize> {
    let mut entries: HashSet<usize> = function
        .instructions
        .iter()
        .filter_map(crate::passes::optimize::target)
        .map(|target| target.index())
        .collect();
    for handler in &function.handlers {
        entries.extend([handler.start.index(), handler.end.index()]);
        entries.extend(
            [handler.catch, handler.finally]
                .into_iter()
                .flatten()
                .map(|target| target.index()),
        );
    }
    entries.extend(function.method_sites.iter().map(|site| site.after.index()));
    for site in &function.native_sites {
        entries.insert(site.after.index());
        if let Some(branch) = site.branch {
            entries.extend([branch.taken.index(), branch.otherwise.index()]);
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use phera_bytecode::{Function, Instruction, NativeArgument};

    fn function(source: &str, name: &str) -> Function {
        let unit = crate::compile_bytes_with_natives(
            source.as_bytes(),
            "sites.php",
            &crate::NativeFunctions {
                lookup: &|name| match name {
                    "mb_substr" | "strlen" | "str_repeat" => Some(crate::NativeFunction::Direct {
                        positional: 3,
                        by_reference: 0,
                    }),
                    "preg_match" => Some(crate::NativeFunction::Direct {
                        positional: 3,
                        by_reference: 1 << 2,
                    }),
                    _ => None,
                },
                fold_string_call: &|_, _| None,
            },
        )
        .expect("compiles");
        unit.functions
            .into_iter()
            .find(|function| function.name == name)
            .expect("function")
    }

    fn sites(function: &Function) -> Vec<Vec<NativeArgument>> {
        function
            .native_sites
            .iter()
            .map(|site| function.native_arguments[site.argument_range()].to_vec())
            .collect()
    }

    #[test]
    fn locals_and_literals_are_read_by_the_site() {
        let source = "<?php function f($s, $i) { $c = mb_substr($s, $i, 1); return $c; }";
        let function = function(source, "f");
        assert_eq!(
            sites(&function),
            vec![vec![
                NativeArgument::Local(phera_bytecode::Reg(0)),
                NativeArgument::Local(phera_bytecode::Reg(1)),
                NativeArgument::Int(1),
            ]]
        );
        // The site writes `$c` itself: no move, load or assignment is left.
        assert!(!function.instructions.iter().any(|instruction| matches!(
            instruction,
            Instruction::Move { .. } | Instruction::LoadInt { .. } | Instruction::AssignTake { .. }
        )));
    }

    #[test]
    fn a_guarded_call_goes_on_past_its_general_call() {
        let source =
            "<?php namespace App; function f($s, $i) { $c = mb_substr($s, $i, 1); return $c; }";
        let function = function(source, "App\\f");
        let [site] = function.native_sites.as_slice() else {
            panic!("one site: {function:?}");
        };
        let call = function
            .instructions
            .iter()
            .position(|instruction| matches!(instruction, Instruction::GuardedNativeSite { .. }))
            .expect("site");
        // The site checks the guard itself; the general call follows the
        // `Jump` over it.
        let Instruction::GuardedNativeSite { call: general, .. } = function.instructions[call]
        else {
            unreachable!();
        };
        assert_eq!(general.index(), call + 2);
        assert!(site.guard.is_some());
        assert!(
            !function
                .instructions
                .iter()
                .any(|instruction| matches!(instruction, Instruction::GuardBuiltin { .. }))
        );
        assert!(matches!(
            function.instructions[site.after.index()],
            Instruction::Return { .. }
        ));
        // The general handler goes on at the next instruction, which leads
        // to the same place.
        assert_eq!(
            function.instructions[call + 1],
            Instruction::Jump { target: site.after }
        );
    }

    #[test]
    fn a_result_that_only_decides_a_branch_is_tested_by_the_site() {
        let source = r#"<?php function f($s) {
            if (str_repeat($s, 2)) { echo 1; } else { echo 2; }
            if (mb_substr($s, 0, 1)) { echo 3; }
            $r = str_repeat($s, 3);
            if ($r) { echo $r; }
        }"#;
        let function = function(source, "f");
        let branches: Vec<_> = function
            .native_sites
            .iter()
            .map(|site| (site.after, site.branch))
            .collect();
        assert_eq!(branches.len(), 3, "{function:?}");
        for &(after, branch) in &branches[..2] {
            let branch = branch.expect("a branch");
            let Instruction::JumpIfNot { target, .. } = function.instructions[after.index()] else {
                panic!("a JumpIfNot at {after:?}: {function:?}");
            };
            assert!(!branch.when);
            assert!(branch.otherwise.index() > after.index());
            assert!(branch.taken.index() >= target.index());
            for skipped in [
                after.index() + 1..branch.otherwise.index(),
                target.index()..branch.taken.index(),
            ] {
                for at in skipped {
                    assert!(matches!(
                        function.instructions[at],
                        Instruction::Clear { .. }
                    ));
                }
            }
        }
        // The variable is read after its test.
        assert_eq!(branches[2].1, None);
    }

    #[test]
    fn an_argument_computed_after_a_local_keeps_the_local_in_place() {
        let source = "<?php function f($s, $i) { return mb_substr($s, $i + 1, 1); }";
        let function = function(source, "f");
        let arguments = sites(&function);
        assert_eq!(arguments.len(), 1);
        assert_eq!(arguments[0][0], NativeArgument::InPlace);
        assert_eq!(arguments[0][1], NativeArgument::InPlace);
        assert_eq!(arguments[0][2], NativeArgument::Int(1));
    }

    #[test]
    fn a_by_reference_argument_is_made_by_the_site() {
        let source = "<?php function f($p, $s) { return preg_match($p, $s, $m) ? $m : null; }";
        let function = function(source, "f");
        let arguments = sites(&function);
        assert!(matches!(
            arguments[0].as_slice(),
            [
                NativeArgument::Local(_),
                NativeArgument::Local(_),
                NativeArgument::Reference { .. }
            ]
        ));
    }
}
