//! Which functions are worth a native body.
//!
//! A body that does not fit in the instruction cache next to the others is a
//! loss, however fast it is alone. So the generator has one budget for all
//! generated code, and it counts the shared helpers that code calls: the first
//! body that needs `concat` pays for `concat`, the next one gets it for free.

/// What the bodies and their helpers may take together.
pub const DEFAULT_BUDGET: u32 = 128 * 1024;
/// The same for a build with a profile, which says what is worth the room.
/// The functions a request spends its time in call each other, so half of them
/// gain less than half: on Laravel, 128 KiB were slower than none, and beyond
/// 200 KiB, with 95% of the work, more room changed little.
pub const PROFILED_BUDGET: u32 = 256 * 1024;

/// A shared helper: its name in generated code, roughly how many bytes its
/// machine code takes, and the helpers it calls itself.
type Helper = (&'static str, u32, &'static [&'static str]);

/// In one table, so that a set of helpers is two words.
///
/// The sizes are estimates for the budget's first run. A build that has
/// linked once passes the sizes it measured.
const HELPERS: &[Helper] = &[
    ("inc_ref", 24, &[]),
    ("dec_ref", 120, &[]),
    ("release_rc_mask", 120, &["dec_ref"]),
    ("box_wide_int", 64, &[]),
    ("wide_int", 24, &[]),
    ("take_wide_int", 64, &["dec_ref"]),
    ("type_mask", 64, &[]),
    ("class_of", 32, &[]),
    ("instance_of", 160, &["class_of"]),
    ("catch_matches", 16, &["instance_of"]),
    ("type_matches", 240, &["type_mask", "class_of"]),
    ("constant", 24, &[]),
    ("named_constant", 160, &[]),
    ("assertions_off", 30, &[]),
    ("collect", 200, &[]),
    ("class_constant", 200, &[]),
    ("class_name", 24, &[]),
    ("this_value", 24, &[]),
    ("read_prop_slot", 80, &["inc_ref"]),
    ("peek_prop_slot", 56, &[]),
    ("write_prop_slot", 160, &["inc_ref", "dec_ref"]),
    ("append_prop_slot", 240, &["append"]),
    ("change_prop_slot", 280, &[]),
    ("write_prop_path", 320, &["write_dims"]),
    ("unset_prop_path", 240, &["unset_dims"]),
    ("peek_prop", 320, &[]),
    ("write_prop", 400, &["write_prop_slot"]),
    ("static_prop", 200, &[]),
    ("write_static_prop", 280, &[]),
    ("dim", 120, &["peek_dim", "inc_ref"]),
    ("peek_dim", 320, &[]),
    ("new_array", 80, &[]),
    ("array_push", 160, &["inc_ref"]),
    ("array_set", 240, &["inc_ref"]),
    ("array_fill", 120, &["inc_ref"]),
    ("write_dims", 560, &["array_push", "array_set"]),
    ("unset_dims", 320, &[]),
    ("iter_start", 120, &["inc_ref"]),
    ("iter_next", 120, &["inc_ref"]),
    ("iter_key", 64, &[]),
    ("binary", 560, &[]),
    ("unary", 160, &[]),
    ("cast", 400, &[]),
    ("inc_dec", 80, &[]),
    ("compare", 480, &[]),
    ("identical", 240, &[]),
    ("truthy", 80, &[]),
    ("concat", 280, &[]),
    ("append", 240, &["concat"]),
    ("add", 48, &["binary"]),
    ("subtract", 48, &["binary"]),
    ("multiply", 48, &["binary"]),
    ("equal", 32, &["compare"]),
    ("not_equal", 32, &["compare"]),
    ("less", 32, &["compare"]),
    ("less_equal", 32, &["compare"]),
    ("greater", 32, &["compare"]),
    ("greater_equal", 32, &["compare"]),
    ("builtin_unary", 320, &[]),
    ("is_builtin", 40, &[]),
    ("call_frameless_0", 80, &[]),
    ("call_frameless_1", 120, &["dec_ref"]),
    ("call_frameless_2", 140, &["dec_ref"]),
    ("call_frameless_3", 160, &["dec_ref"]),
    ("can_call_method", 160, &[]),
    ("can_call_function", 120, &[]),
    ("can_call_static", 160, &[]),
    ("class_loaded", 24, &[]),
    ("can_call_value", 160, &[]),
    ("instantiate", 280, &[]),
    ("constructor_failed", 40, &[]),
    ("pop_shadow", 16, &[]),
    ("throw", 80, &[]),
    ("take_exception", 32, &[]),
    ("echo", 160, &[]),
    ("enter", 160, &[]),
    ("return_int", 48, &["box_wide_int"]),
    ("deopt", 480, &["box_wide_int", "dec_ref"]),
    ("leave", 160, &["deopt", "release_rc_mask"]),
    ("slow_method", 400, &["enter", "pop_shadow"]),
    ("slow_function", 320, &["enter", "pop_shadow"]),
    ("slow_body", 320, &["enter", "pop_shadow"]),
    ("slow_static", 360, &["enter", "pop_shadow"]),
    ("slow_value", 360, &["enter", "pop_shadow"]),
    ("slow_construct", 320, &["enter", "pop_shadow"]),
    ("slow_refs", 360, &["enter", "pop_shadow"]),
    ("slow_named", 400, &["enter", "pop_shadow"]),
    ("bridge", 900, &["enter", "pop_shadow"]),
    ("spread", 240, &[]),
    ("drop_spread", 48, &["dec_ref"]),
    ("can_call_named", 200, &[]),
    ("key_exists", 160, &[]),
    ("in_literal", 200, &[]),
    ("instance_of_value", 160, &[]),
    ("class_constant_of", 200, &[]),
    ("static_variable", 160, &[]),
    ("joined", 80, &[]),
    ("join", 160, &[]),
    ("symbol_name", 80, &[]),
    ("peek_prop_of", 320, &[]),
    ("peek_static_prop", 200, &[]),
    ("slow_clone", 480, &["enter", "pop_shadow"]),
];

const WORDS: usize = 2;
const _: () = assert!(HELPERS.len() <= WORDS * 64);

/// A set of shared helpers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HelperSet([u64; WORDS]);

impl HelperSet {
    /// The helpers a generated body calls, and the ones those call.
    pub fn used_by(source: &str) -> Self {
        let mut set = Self::default();
        let mut name_start = None;
        for (at, byte) in source.bytes().enumerate() {
            match (name_start, byte) {
                (None, b'a'..=b'z' | b'_') => name_start = Some(at),
                (Some(_), b'a'..=b'z' | b'0'..=b'9' | b'_') => {}
                (Some(start), byte) => {
                    if byte == b'(' {
                        set.require(&source[start..at]);
                    }
                    name_start = None;
                }
                (None, _) => {}
            }
        }
        set
    }

    fn require(&mut self, name: &str) {
        let Some(index) = HELPERS.iter().position(|helper| helper.0 == name) else {
            return;
        };
        let (word, bit) = (index / 64, 1 << (index % 64));
        if self.0[word] & bit == 0 {
            self.0[word] |= bit;
            for needed in HELPERS[index].2 {
                self.require(needed);
            }
        }
    }

    pub const fn union(self, other: Self) -> Self {
        Self([self.0[0] | other.0[0], self.0[1] | other.0[1]])
    }

    const fn without(self, other: Self) -> Self {
        Self([self.0[0] & !other.0[0], self.0[1] & !other.0[1]])
    }

    fn indices(self) -> impl Iterator<Item = usize> {
        self.0.into_iter().enumerate().flat_map(|(word, bits)| {
            (0..64)
                .filter(move |bit| bits >> bit & 1 != 0)
                .map(move |bit| word * 64 + bit)
        })
    }

    pub fn names(self) -> impl Iterator<Item = &'static str> {
        self.indices().map(|index| HELPERS[index].0)
    }
}

/// The size of every helper, by its place in the table.
#[derive(Debug, Clone)]
pub struct HelperSizes(Vec<u32>);

impl HelperSizes {
    /// `measured` answers with a helper's size in the previous link.
    pub fn new(measured: impl Fn(&str) -> Option<u32>) -> Self {
        Self(
            HELPERS
                .iter()
                .map(|&(name, estimate, _)| measured(name).unwrap_or(estimate))
                .collect(),
        )
    }

    pub fn total(&self, set: HelperSet) -> u32 {
        set.indices().map(|index| self.0[index]).sum()
    }
}

/// The size of a body before anyone has measured it.
pub const fn estimated_bytes(word_ops: usize) -> u32 {
    128 + 18 * word_ops as u32
}

/// What the selection knows about each candidate, one array per fact.
#[derive(Debug, Clone, Default)]
pub struct Candidates {
    /// Cycles its body is expected to save.
    gains: Vec<u64>,
    bytes: Vec<u32>,
    helpers: Vec<HelperSet>,
}

impl Candidates {
    pub fn push(&mut self, gain: u64, bytes: u32, helpers: HelperSet) {
        self.gains.push(gain);
        self.bytes.push(bytes);
        self.helpers.push(helpers);
    }

    pub fn len(&self) -> usize {
        self.gains.len()
    }

    pub fn is_empty(&self) -> bool {
        self.gains.is_empty()
    }
}

/// The chosen candidates and what they take together.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    /// Candidate numbers, best first.
    pub chosen: Vec<usize>,
    pub body_bytes: u32,
    pub helper_bytes: u32,
    pub helpers: HelperSet,
}

impl Selection {
    pub const fn total(&self) -> u32 {
        self.body_bytes + self.helper_bytes
    }

    /// Replaces the expected helpers by the ones the written code calls.
    pub fn charge(&mut self, helpers: HelperSet, sizes: &HelperSizes) {
        self.helpers = helpers;
        self.helper_bytes = sizes.total(helpers);
    }

    pub fn retain(&mut self, candidates: &Candidates, keep: impl Fn(usize) -> bool) {
        self.chosen.retain(|&index| keep(index));
        self.body_bytes = self
            .chosen
            .iter()
            .map(|&index| candidates.bytes[index])
            .sum();
    }

    /// Gives up the candidate that was worth the least.
    pub fn drop_last(&mut self, candidates: &Candidates) {
        if let Some(index) = self.chosen.pop() {
            self.body_bytes -= candidates.bytes[index];
        }
    }
}

/// Takes, again and again, the candidate that gains the most per byte
/// it adds, until nothing more fits.
///
/// A candidate gets cheaper once another has brought a helper it needs, so
/// every round looks at all of them again. A budget holds tens of bodies,
/// which keeps that cheap.
pub fn select(candidates: &Candidates, sizes: &HelperSizes, budget: u32) -> Selection {
    let mut selection = Selection::default();
    let mut open: Vec<usize> = (0..candidates.len())
        .filter(|&index| candidates.gains[index] > 0)
        .collect();
    loop {
        let mut best: Option<(usize, u32)> = None;
        for (position, &index) in open.iter().enumerate() {
            let new = candidates.helpers[index].without(selection.helpers);
            let cost = candidates.bytes[index] + sizes.total(new);
            if selection.total().saturating_add(cost) > budget {
                continue;
            }
            let better = best.is_none_or(|(other, other_cost)| {
                // gain / cost > other gain / other cost, exactly.
                let mine = u128::from(candidates.gains[index]) * u128::from(other_cost);
                let theirs = u128::from(candidates.gains[open[other]]) * u128::from(cost);
                mine > theirs
            });
            if better {
                best = Some((position, cost));
            }
        }
        let Some((position, cost)) = best else {
            return selection;
        };
        let index = open.remove(position);
        selection.chosen.push(index);
        selection.body_bytes += candidates.bytes[index];
        selection.helper_bytes += cost - candidates.bytes[index];
        selection.helpers = selection.helpers.union(candidates.helpers[index]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes() -> HelperSizes {
        HelperSizes::new(|name| (name == "concat").then_some(1000))
    }

    #[test]
    fn helpers_come_with_the_ones_they_call() {
        let set = HelperSet::used_by("let t1 = rt.append(r1, t2); unrelated(3); concat");
        assert_eq!(set.names().collect::<Vec<_>>(), ["concat", "append"]);
        assert_eq!(sizes().total(set), 1240);
    }

    #[test]
    fn every_dependency_is_in_the_table() {
        for (name, _, needs) in HELPERS {
            for needed in *needs {
                assert!(
                    HELPERS.iter().any(|helper| helper.0 == *needed),
                    "{name} needs {needed}"
                );
            }
        }
    }

    #[test]
    fn the_second_user_of_a_helper_gets_it_for_free() {
        let concat = HelperSet::used_by("rt.concat(");
        let mut candidates = Candidates::default();
        candidates.push(900, 200, concat);
        candidates.push(1000, 200, concat);
        candidates.push(300, 100, HelperSet::default());
        let selection = select(&candidates, &sizes(), 2000);
        // Alone, the third is the best by density; then a gain of 1000 for
        // 1200 bytes; after that the first costs only its own 200.
        assert_eq!(selection.chosen, [2, 1, 0]);
        assert_eq!((selection.body_bytes, selection.helper_bytes), (500, 1000));
    }

    #[test]
    fn helper_bytes_count_against_the_budget() {
        let concat = HelperSet::used_by("rt.concat(");
        let mut candidates = Candidates::default();
        candidates.push(1_000_000, 200, concat);
        candidates.push(10, 300, HelperSet::default());
        let selection = select(&candidates, &sizes(), 1199);
        assert_eq!(selection.chosen, [1]);
        assert!(selection.total() <= 1199);
    }

    #[test]
    fn a_function_that_never_ran_gets_no_body() {
        let mut candidates = Candidates::default();
        candidates.push(0, 10, HelperSet::default());
        assert!(select(&candidates, &sizes(), 5000).chosen.is_empty());
    }
}
