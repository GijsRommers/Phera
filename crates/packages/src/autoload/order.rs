//! Composer's dependency-weight ordering for eager files.
//!
//! If `app` needs `framework` which needs `polyfill`, polyfill files load first.

use crate::Package;

pub(super) fn packages(packages: &[Package]) -> Vec<&Package> {
    // Lock::packages returns name-sorted entries. Keep only edges to installed
    // packages (platform requirements and virtual names have no files here).
    let mut users = vec![Vec::new(); packages.len()];
    for (id, package) in packages.iter().enumerate() {
        if let Some(requires) = package.field("require").as_object() {
            for name in requires.keys() {
                if let Ok(dep) = packages.binary_search_by(|p| p.name.cmp(name)) {
                    users[dep].push(id);
                }
            }
        }
    }
    let weights = weights(&users);
    let mut ordered: Vec<_> = (0..packages.len()).collect();
    ordered.sort_by(|&left, &right| {
        weights[left]
            .cmp(&weights[right])
            .then_with(|| natural_compare(&packages[left].name, &packages[right].name))
    });
    ordered.into_iter().map(|id| &packages[id]).collect()
}

fn weights(users: &[Vec<usize>]) -> Vec<i64> {
    // Finish nodes in depth-first order without recursing on lockfile input.
    // Back edges see the initial zero weight, as in Composer's cycle guard.
    let mut weights = vec![0i64; users.len()];
    let mut seen = vec![0u64; users.len().div_ceil(64)];
    let mut stack = Vec::new();
    for root in 0..users.len() {
        stack.push((root, false));
        while let Some((id, finish)) = stack.pop() {
            if finish {
                weights[id] = users[id].iter().fold(0i64, |sum, &user| {
                    sum.saturating_add(weights[user]).saturating_sub(1)
                });
                continue;
            }
            let bit = 1u64 << (id % 64);
            if seen[id / 64] & bit == 0 {
                seen[id / 64] |= bit;
                stack.push((id, true));
                stack.extend(users[id].iter().rev().map(|&user| (user, false)));
            }
        }
    }
    weights
}

fn natural_compare(left: &str, right: &str) -> std::cmp::Ordering {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    let (mut a, mut b) = (0, 0);
    while a < left.len() && b < right.len() {
        if left[a].is_ascii_digit() && right[b].is_ascii_digit() {
            let end_a = a + left[a..]
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            let end_b = b + right[b..]
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            let digits = left[a..end_a].cmp(&right[b..end_b]);
            let order = if left[a] == b'0' || right[b] == b'0' {
                digits
            } else {
                (end_a - a).cmp(&(end_b - b)).then(digits)
            };
            if !order.is_eq() {
                return order;
            }
            (a, b) = (end_a, end_b);
        } else {
            let order = left[a]
                .to_ascii_lowercase()
                .cmp(&right[b].to_ascii_lowercase());
            if !order.is_eq() {
                return order;
            }
            a += 1;
            b += 1;
        }
    }
    left.len().cmp(&right.len())
}

#[cfg(test)]
mod tests {
    #[test]
    fn dependency_weights_handle_cycles_shared_users_and_deep_chains() {
        assert_eq!(
            super::weights(&[vec![1, 2], vec![0, 2], vec![]]),
            [-4, -2, 0]
        );
        let mut chain: Vec<_> = (1..20_000).map(|id| vec![id]).collect();
        chain.push(vec![]);
        assert_eq!(super::weights(&chain)[0], -19_999);
        let dense: Vec<_> = (0..70).map(|id| (id + 1..70).collect()).collect();
        assert_eq!(super::weights(&dense)[0], i64::MIN);
    }

    #[test]
    fn composer_natural_name_order_breaks_dependency_weight_ties() {
        // Observed from PHP 8.5.12 strnatcasecmp, used by Composer PackageSorter.
        assert!(super::natural_compare("acme/lib10", "acme/lib2").is_gt());
        assert!(super::natural_compare("acme/lib02", "acme/lib2").is_lt());
        assert!(super::natural_compare("acme/lib002", "acme/lib02").is_lt());
    }
}
