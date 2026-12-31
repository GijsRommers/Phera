//! A worker owns the only references to its executable bodies. The entry
//! table holds indices, never pointers into movable or executable storage.
use super::{Body, Code, MAX_BODIES, MAX_BYTES, MAX_FUNCTION};

const SITES: usize = 4 * MAX_BODIES;
const _: () = assert!(SITES.is_power_of_two() && SITES < u16::MAX as usize);
const _: () = assert!(MAX_FUNCTION <= u16::MAX as usize);

#[derive(Clone, Copy, Default)]
struct Site {
    address: usize,
    ip: u16,
    body: u16, // one-based dense index, zero while warming
    heat: u8,
    recent: bool,
    expression: bool,
    misses: u8,
}

impl Site {
    #[inline]
    fn matches(self, code: &Code, ip: usize) -> bool {
        self.address == code.as_ptr() as usize && usize::from(self.ip) == ip
    }

    fn threshold(self) -> u8 {
        if self.ip == 0 { 16 } else { 2 }
    }
}

/// A short-lived hint, checked against the pinned bytecode before invocation.
/// A package or iterator still needs the ordinary VM entry protocol.
#[derive(Clone, Copy, Default)]
pub struct Dispatch {
    site: Option<u16>,
    pub expression: bool,
}

impl Dispatch {
    /// Skip request construction and register reads until an entry is hot.
    #[inline]
    pub fn probe(code: &Code, ip: usize) -> Option<Self> {
        #[cfg(target_os = "linux")]
        if super::aot::installed() {
            return Some(Self::default());
        }
        super::CACHE
            .try_with(|cell| {
                let mut worker = cell.try_borrow_mut().ok()?;
                let cache = worker.as_mut()?;
                let index = cache.probe(code, ip)?;
                Some(Self {
                    site: Some(index as u16),
                    expression: cache.sites[index].expression,
                })
            })
            .ok()?
    }
}

pub(super) struct Cache {
    bodies: Vec<Body>,
    sites: Box<[Site]>,
    bytes: usize,
    limit: usize,
    byte_limit: usize,
    hand: usize,
    cooldown: usize,
    pub(super) trace: bool,
}

impl Cache {
    pub(super) fn for_worker() -> Option<Self> {
        super::runtime_enabled().then(|| Self::new(MAX_BODIES, MAX_BYTES))
    }

    fn new(limit: usize, byte_limit: usize) -> Self {
        assert!((1..=MAX_BODIES).contains(&limit));
        Self {
            bodies: Vec::new(),
            sites: vec![Site::default(); SITES].into_boxed_slice(),
            bytes: 0,
            limit,
            byte_limit,
            hand: 0,
            cooldown: 0,
            trace: std::env::var_os("PHERA_JIT_TRACE").is_some(),
        }
    }

    fn bucket(address: usize, ip: usize) -> usize {
        let key = address.rotate_right(4) ^ ip.wrapping_mul(0x9e3779b1);
        key.wrapping_mul(0x9e3779b97f4a7c15) >> (usize::BITS - SITES.trailing_zeros())
    }

    // Only cold counters can be overwritten by collisions. Occupied sites
    // are never cleared, so an empty cell ends the search. A full probe
    // range of resident bodies simply declines new entries.
    #[inline]
    fn locate(&mut self, code: &Code, ip: usize) -> Option<usize> {
        let address = code.as_ptr() as usize;
        let first = Self::bucket(address, ip);
        let mut replace = None;
        let mut n = 0;
        let index = loop {
            let i = (first + n) & (SITES - 1);
            let site = self.sites[i];
            if site.matches(code, ip) {
                return Some(i);
            }
            if site.address == 0 {
                break i;
            }
            if site.body == 0 && replace.is_none() {
                replace = Some(i);
            }
            n += 1;
            if n == 16 {
                break replace?;
            }
        };
        self.sites[index] = Site {
            address,
            ip: ip as u16,
            ..Site::default()
        };
        Some(index)
    }

    #[inline]
    pub(super) fn probe(&mut self, code: &Code, ip: usize) -> Option<usize> {
        if code.len() > MAX_FUNCTION || ip >= code.len() {
            return None;
        }
        let index = self.locate(code, ip)?;
        let site = &mut self.sites[index];
        let threshold = site.threshold();
        if site.heat > threshold {
            site.heat -= 1;
            return None;
        }
        if site.heat < threshold {
            site.heat += 1;
            if site.heat < threshold {
                return None;
            }
        }
        if site.body == 0 && self.cooldown != 0 {
            self.cooldown -= 1;
            return None;
        }
        Some(index)
    }

    pub(super) fn index(&mut self, dispatch: Dispatch, code: &Code, ip: usize) -> Option<usize> {
        match dispatch.site {
            None => self.probe(code, ip),
            Some(i) => self.sites[usize::from(i)]
                .matches(code, ip)
                .then_some(usize::from(i)),
        }
    }

    #[inline]
    pub(super) fn resident(&self, index: usize) -> bool {
        self.sites[index].body != 0
    }

    #[inline]
    pub(super) fn get(&self, index: usize, code: &Code, ip: usize) -> Option<&Body> {
        let id = self.sites[index].body.checked_sub(1)?;
        let b = self.bodies.get(usize::from(id))?;
        (b.start == ip && b.code.as_ptr() == code.as_ptr()).then_some(b)
    }

    pub(super) fn defer(&mut self, index: usize, short: bool) {
        let site = &mut self.sites[index];
        site.heat = if short { site.threshold() + 8 } else { u8::MAX };
    }

    #[inline]
    pub(super) fn hit(&mut self, index: usize) {
        let site = &mut self.sites[index];
        site.recent = true;
        site.misses = 0;
    }

    // A polymorphic site can alternate success and failure. Back off
    // only after a streak of misses, never cache a receiver or a value.
    pub(super) fn miss(&mut self, index: usize) {
        let site = &mut self.sites[index];
        site.misses += 1;
        if site.misses == 4 {
            site.misses = 0;
            self.defer(index, true);
        }
    }

    fn take(&mut self, id: usize) -> Body {
        let old = self.bodies.swap_remove(id);
        self.sites[old.site].body = 0;
        if let Some(moved) = self.bodies.get(id) {
            self.sites[moved.site].body = id as u16 + 1;
        }
        self.bytes -= old.native.bytes();
        old
    }

    /// Drops the code of a site, so that other code can come in its place.
    pub(super) fn remove(&mut self, index: usize) {
        if let Some(id) = self.sites[index].body.checked_sub(1) {
            self.take(id.into());
        }
    }

    fn evict(&mut self) {
        loop {
            if self.hand >= self.bodies.len() {
                self.hand = 0;
            }
            let index = self.bodies[self.hand].site;
            let victim = &mut self.sites[index];
            if std::mem::take(&mut victim.recent) {
                self.hand += 1;
                continue;
            }
            victim.heat = 0;
            victim.expression = false;
            victim.misses = 0;
            let old = self.take(self.hand);
            // Advance even if no entry needed a second chance. Otherwise
            // swap_remove would keep cycling between the two newest bodies.
            self.hand += 1;
            if self.trace {
                eprintln!("jit evict @{} {} bytes", old.start, old.native.bytes());
            }
            break;
        }
    }

    pub(super) fn insert(&mut self, body: Body) -> Option<&Body> {
        let bytes = body.native.bytes();
        if bytes > self.byte_limit {
            return None;
        }
        while self.bodies.len() >= self.limit || self.bytes + bytes > self.byte_limit {
            // Rate-limit actual compilation under sustained pressure,
            // including when the byte cap binds before the body cap.
            self.cooldown = self.limit;
            self.evict();
        }
        self.bytes += bytes;
        let site = &mut self.sites[body.site];
        site.body = self.bodies.len() as u16 + 1;
        site.expression = body.layout.expression.is_some();
        site.heat = site.threshold();
        self.bodies.push(body);
        self.bodies.last()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{I, Request};
    use phera_bytecode::{BinaryOp, Reg};
    use phera_value::Value;

    /// A loop of one round, because only loops are compiled.
    fn code(rhs: i32) -> Code {
        vec![
            I::BinaryInt {
                dst: Reg(1),
                lhs: Reg(0),
                op: BinaryOp::Add,
                rhs,
            },
            I::BinaryIntBranchIf {
                op: BinaryOp::Less,
                lhs: Reg(1),
                rhs: 0,
                target: phera_bytecode::Target(0),
            },
            I::Return { src: Reg(1) },
        ]
        .into()
    }

    fn execute(cache: &mut Cache, code: &Code) -> Option<i64> {
        let slots = [Some(Value::Int(100)), None];
        let result = cache.run(
            Dispatch::default(),
            Request {
                loops: None,
                function: None,
                code,
                ip: 0,
                slots: &slots,
                budget: 64,
                constants: &[],
                name: "test",
                resolve: &|_| None,
                snapshot: None,
            },
            |_, _, _| None,
            |_| None,
            |_| None,
        )?;
        let Value::Int(n) = result.window.value(1)? else {
            panic!("expected integer")
        };
        Some(n)
    }

    fn warm(cache: &mut Cache, code: &Code, rhs: i64) {
        for _ in 0..15 {
            assert_eq!(execute(cache, code), None);
        }
        assert_eq!(execute(cache, code), Some(100 + rhs));
    }

    #[test]
    fn eviction_releases_live_code() {
        // Process counters also include other tests' workers.
        if std::env::var_os("PHERA_TEST_EVICTION_CHILD").is_none() {
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("eviction_releases_live_code")
                .env("PHERA_TEST_EVICTION_CHILD", "1")
                .status()
                .unwrap();
            assert!(child.success());
            return;
        }
        let mut cache = Cache::new(1, MAX_BYTES);
        for n in 1..=2 {
            warm(&mut cache, &code(n), n.into());
            assert_eq!(crate::live_code(), (1, cache.bytes));
        }
        cache.evict();
        assert_eq!(crate::live_code(), (0, 0));
    }

    #[test]
    fn only_four_consecutive_misses_defer_eight_probes() {
        let mut cache = Cache::new(1, MAX_BYTES);
        let code = code(3);
        warm(&mut cache, &code, 3);
        let site = cache.locate(&code, 0).unwrap();
        for _ in 0..3 {
            cache.miss(site);
        }
        assert_eq!(execute(&mut cache, &code), Some(103));
        for _ in 0..4 {
            cache.miss(site);
        }
        for _ in 0..8 {
            assert_eq!(execute(&mut cache, &code), None);
        }
        assert_eq!(execute(&mut cache, &code), Some(103));
    }

    #[test]
    fn alternating_calls_in_the_same_bucket_can_both_tier_up() {
        let mut cache = Cache::new(4, MAX_BYTES);
        let mut codes = std::collections::HashMap::new();
        let (a, b) = (0..=SITES)
            .find_map(|i| {
                let code = code(i as i32);
                let bucket = Cache::bucket(code.as_ptr() as usize, 0);
                codes.insert(bucket, code.clone()).map(|old| (old, code))
            })
            .unwrap();
        for _ in 0..15 {
            assert!(execute(&mut cache, &a).is_none());
            assert!(execute(&mut cache, &b).is_none());
        }
        let first = execute(&mut cache, &a).unwrap();
        let second = execute(&mut cache, &b).unwrap();
        assert_ne!(first, second);
        assert_eq!(execute(&mut cache, &a), Some(first));
        assert_eq!(execute(&mut cache, &b), Some(second));
        assert_eq!(cache.bodies.len(), 2);
    }

    #[test]
    fn clock_protects_reused_code_and_limits_admission() {
        let mut cache = Cache::new(2, MAX_BYTES);
        let [a, b, c] = [code(1), code(2), code(3)];
        warm(&mut cache, &a, 1);
        warm(&mut cache, &b, 2);
        assert_eq!(execute(&mut cache, &a), Some(101));
        let stale = Dispatch {
            site: Some(cache.probe(&b, 0).unwrap() as u16),
            expression: false,
        };
        warm(&mut cache, &c, 3);
        assert_eq!(cache.bodies.len(), 2);
        assert_eq!(cache.cooldown, 2);
        assert!(cache.index(stale, &c, 0).is_none());
        assert_eq!(execute(&mut cache, &a), Some(101));
        for _ in 0..17 {
            assert!(execute(&mut cache, &b).is_none());
        }
        assert_eq!(execute(&mut cache, &b), Some(102));
        assert_eq!(execute(&mut cache, &a), Some(101));
        assert_eq!(cache.bodies.len(), 2);
    }

    #[test]
    fn byte_limit_reindexes_the_moved_body_and_declines_oversize_code() {
        let mut cache = Cache::new(8, MAX_BYTES);
        let [a, b, c] = [code(11), code(12), code(13)];
        warm(&mut cache, &a, 11);
        warm(&mut cache, &b, 12);
        cache.byte_limit = cache.bytes;
        warm(&mut cache, &c, 13);
        assert!(cache.bytes <= cache.byte_limit);
        assert_eq!(cache.bodies.len(), 2);
        assert_eq!(execute(&mut cache, &b), Some(112));
        let mut tiny = Cache::new(1, 1);
        for _ in 0..16 {
            assert!(execute(&mut tiny, &a).is_none());
        }
        assert_eq!(tiny.bytes, 0);
        assert!(tiny.bodies.is_empty());
    }

    #[test]
    fn over_capacity_scan_cannot_compile_on_every_miss() {
        let codes: Vec<_> = (0..12).map(code).collect();
        let mut cache = Cache::new(8, MAX_BYTES);
        let mut admitted = 0;
        for _ in 0..50 {
            for (i, code) in codes.iter().enumerate() {
                let index = cache.locate(code, 0).unwrap();
                let was_present = cache.resident(index);
                if let Some(value) = execute(&mut cache, code) {
                    assert_eq!(value, 100 + i as i64);
                    if !was_present {
                        admitted += 1;
                    }
                }
                assert!(cache.bodies.len() <= cache.limit);
                assert!(cache.bytes <= cache.byte_limit);
            }
        }
        assert!(admitted > cache.limit);
        assert!(admitted <= cache.limit + 1 + (50 * codes.len() - cache.limit) / (cache.limit + 1));
    }
}
