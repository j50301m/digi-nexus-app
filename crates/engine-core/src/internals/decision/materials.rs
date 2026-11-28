//! A physical-card selection and its legal top-to-bottom orders.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MaterialLimit {
    #[serde(default)]
    pub min: usize,
    pub indices: Vec<usize>,
    pub max: usize,
}

/// Costs are indexed by selected count, computed by the same pricing rule as settlement.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MaterialPreview {
    pub costs: Vec<Option<i32>>,
    pub destination: crate::Zone,
}

/// Card identity stays at the producer; consumers receive only the same finite constraints.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MaterialConstraints {
    pub eligible: Vec<Vec<usize>>,
    pub capacities: Vec<usize>,
    pub wildcards: Vec<usize>,
    pub conflicts: Vec<[usize; 2]>,
    pub limits: Vec<MaterialLimit>,
}

impl MaterialConstraints {
    pub fn accepts(&self, selected: &[usize]) -> bool {
        self.complete_order(selected, &[]).is_some()
    }

    pub fn selection_complete(&self, selected: &[usize], min: usize) -> bool {
        selected.len() >= min
            && self.accepts(selected)
            && self.limits.iter().all(|limit| {
                selected
                    .iter()
                    .filter(|index| limit.indices.contains(index))
                    .count()
                    >= limit.min
            })
    }

    /// Extend a partial selection without locking its current requirement assignment.
    pub fn complete_selection(&self, selected: &[usize], min: usize) -> Option<Vec<usize>> {
        if !self.accepts(selected) {
            return None;
        }
        if self.selection_complete(selected, min) {
            return Some(selected.to_vec());
        }
        if min > self.capacities.iter().sum::<usize>() || min > self.eligible.len() {
            return None;
        }
        let clashes = |a: usize, b: usize| {
            self.conflicts
                .iter()
                .any(|pair| pair.contains(&a) && pair.contains(&b))
        };
        // Swapping twins preserves every constraint; only sibling search branches are equivalent.
        let classes: Vec<usize> = (0..self.eligible.len())
            .map(|i| {
                (0..i)
                    .find(|&j| {
                        self.eligible[i] == self.eligible[j]
                            && self.wildcards.contains(&i) == self.wildcards.contains(&j)
                            && self
                                .limits
                                .iter()
                                .all(|l| l.indices.contains(&i) == l.indices.contains(&j))
                            && (0..self.eligible.len())
                                .filter(|&k| k != i && k != j)
                                .all(|k| clashes(i, k) == clashes(j, k))
                    })
                    .unwrap_or(i)
            })
            .collect();
        fn extend(
            c: &MaterialConstraints,
            classes: &[usize],
            picked: &mut Vec<usize>,
            start: usize,
            min: usize,
        ) -> bool {
            #[cfg(test)]
            SELECTION_BRANCHES.with(|n| n.set(n.get() + 1));
            if c.selection_complete(picked, min) {
                return true;
            }
            if picked.len() + c.eligible.len().saturating_sub(start) < min {
                return false;
            }
            let mut tried = Vec::new();
            for i in start..c.eligible.len() {
                if picked.contains(&i) || tried.contains(&classes[i]) {
                    continue;
                }
                tried.push(classes[i]);
                picked.push(i);
                if c.accepts(picked) && extend(c, classes, picked, i + 1, min) {
                    return true;
                }
                picked.pop();
            }
            false
        }
        let mut picked = selected.to_vec();
        extend(self, &classes, &mut picked, 0, min).then_some(picked)
    }

    /// Complete a top-to-bottom prefix. Each permitted copy can replace one requirement (Q2040).
    pub fn complete_order(&self, selected: &[usize], prefix: &[usize]) -> Option<Vec<usize>> {
        let unique = |xs: &[usize]| xs.iter().enumerate().all(|(i, x)| !xs[..i].contains(x));
        if !unique(selected)
            || !unique(prefix)
            || selected.iter().any(|&i| i >= self.eligible.len())
            || prefix.iter().any(|i| !selected.contains(i))
            || self
                .conflicts
                .iter()
                .any(|[a, b]| selected.contains(a) && selected.contains(b))
            || self.limits.iter().any(|limit| {
                selected
                    .iter()
                    .filter(|i| limit.indices.contains(i))
                    .count()
                    > limit.max
            })
        {
            return None;
        }
        let mut remaining: Vec<usize> = self
            .capacities
            .iter()
            .map(|&n| n.min(selected.len()))
            .collect();
        let fits = |card: usize, group: usize| {
            self.wildcards.contains(&card)
                || self
                    .eligible
                    .get(card)
                    .is_some_and(|slots| slots.contains(&group))
        };
        let mut floor = 0;
        for &card in prefix {
            let group = (floor..remaining.len()).find(|&g| remaining[g] > 0 && fits(card, g))?;
            remaining[group] -= 1;
            floor = group;
        }
        let slots: Vec<usize> = remaining
            .iter()
            .enumerate()
            .skip(floor)
            .flat_map(|(group, &n)| std::iter::repeat_n(group, n))
            .collect();
        let mut owners = vec![None; slots.len()];
        let rest: Vec<usize> = selected
            .iter()
            .copied()
            .filter(|i| !prefix.contains(i))
            .collect();
        for &card in &rest {
            if !augment(
                card,
                &slots,
                &mut owners,
                &mut vec![false; slots.len()],
                &fits,
            ) {
                return None;
            }
        }
        let mut order = prefix.to_vec();
        let mut assigned: Vec<_> = rest
            .iter()
            .filter_map(|&card| {
                owners
                    .iter()
                    .position(|owner| *owner == Some(card))
                    .map(|i| (slots[i], card))
            })
            .collect();
        assigned.sort_by_key(|&(group, _)| group);
        order.extend(assigned.into_iter().map(|(_, card)| card));
        Some(order)
    }

    pub fn needs_order(&self, selected: &[usize]) -> bool {
        let Some(order) = self.complete_order(selected, &[]) else {
            return false;
        };
        (0..order.len()).any(|n| {
            order[n + 1..].iter().any(|&other| {
                let mut prefix = order[..n].to_vec();
                prefix.push(other);
                self.complete_order(selected, &prefix).is_some()
            })
        })
    }
}

fn augment(
    card: usize,
    slots: &[usize],
    owners: &mut [Option<usize>],
    visited: &mut [bool],
    fits: &impl Fn(usize, usize) -> bool,
) -> bool {
    for (i, &group) in slots.iter().enumerate() {
        if !fits(card, group) || visited.get(i).copied().unwrap_or(true) {
            continue;
        }
        if let Some(seen) = visited.get_mut(i) {
            *seen = true;
        }
        let Some(owner) = owners.get(i).copied() else {
            continue;
        };
        if owner.is_none_or(|other| augment(other, slots, owners, visited, fits)) {
            if let Some(owner) = owners.get_mut(i) {
                *owner = Some(card);
            }
            return true;
        }
    }
    false
}

#[cfg(test)]
thread_local! { static SELECTION_BRANCHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// Assign one distinct physical card to every required slot.
pub(in crate::internals) fn can_assign_distinct<T: Clone + Eq>(
    admitted: &[Vec<T>],
    taken: &mut Vec<T>,
) -> bool {
    let Some((first, rest)) = admitted.split_first() else {
        return true;
    };
    for i in first {
        if taken.contains(i) {
            continue;
        }
        taken.push(i.clone());
        let ok = can_assign_distinct(rest, taken);
        taken.pop();
        if ok {
            return true;
        }
    }
    false
}

/// §4-25 "with different colors" (色の異なる) — the ONE group criterion for every card that
/// selects "up to N cards with different colors". A selection is legal iff each selected card can
/// be REFERENCED by one of its own printed colours with all referenced colours pairwise distinct
/// (a card-to-colour matching): Q6099/Q6113 — two red/blue duals are legal, one referencing red
/// and the other blue; Q5003–Q5005 — one card per colour, and no card is referenced twice.
///
/// The two shapes this replaces are both wrong:
/// - "colour-sets pairwise DISJOINT" is too strict — it rejects mono-green + green/yellow, where
///   the dual simply references yellow;
/// - "colour-sets pairwise DISTINCT" is wrong both ways — it rejects two red/blue duals (ruled
///   legal) and admits mono-red + mono-blue + red/blue, whose third card has no colour left to
///   reference.
///
/// For two cards this reduces to the AD1-020 pair shape: illegal only when both are mono-colour
/// of the same colour. A card with NO colours passes unconditionally (defensive — real cards
/// always have ≥1 colour; the same permissive fallback as `valid_grouped`'s colourless read).
// Sibling of `ctx.rs::grouped_flow` / match-ai's `try_place` (the same augmenting-matching
// shape over different bipartite graphs); convergence on one primitive is a backlog item.
pub fn colors_can_all_differ(sets: &[&[Color]]) -> bool {
    // Augmenting-path bipartite matching, cards → colours. The palette is at most the 7 card
    // colours and a selection is a handful of cards, so the bounds are tiny; the recursion is
    // bounded by the palette (each level marks one colour visited).
    let mut palette: Vec<Color> = Vec::new();
    for s in sets {
        for c in *s {
            if !palette.contains(c) {
                palette.push(*c);
            }
        }
    }
    fn augment(
        card: usize,
        sets: &[&[Color]],
        palette: &[Color],
        owner: &mut [Option<usize>],
        visited: &mut [bool],
    ) -> bool {
        let Some(colors) = sets.get(card) else {
            return true;
        };
        for (ci, pc) in palette.iter().enumerate() {
            if !colors.contains(pc) || visited.get(ci).copied().unwrap_or(true) {
                continue;
            }
            if let Some(v) = visited.get_mut(ci) {
                *v = true;
            }
            let displaced = owner.get(ci).copied().flatten();
            let takeable = match displaced {
                None => true,
                Some(prev) => augment(prev, sets, palette, owner, visited),
            };
            if takeable {
                if let Some(o) = owner.get_mut(ci) {
                    *o = Some(card);
                }
                return true;
            }
        }
        false
    }
    let mut owner: Vec<Option<usize>> = vec![None; palette.len()];
    (0..sets.len()).all(|card| {
        if sets.get(card).is_some_and(|s| s.is_empty()) {
            return true; // colourless: pairs with everything
        }
        let mut visited = vec![false; palette.len()];
        augment(card, sets, &palette, &mut owner, &mut visited)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn constraints(eligible: Vec<Vec<usize>>, capacities: Vec<usize>) -> MaterialConstraints {
        MaterialConstraints {
            eligible,
            capacities,
            wildcards: vec![],
            conflicts: vec![],
            limits: vec![],
        }
    }

    #[test]
    fn variable_source_count_still_requires_exactly_one_host() {
        let mut c = constraints(
            vec![vec![0], vec![0], vec![0], vec![1], vec![1]],
            vec![2, 1],
        );
        c.limits = vec![
            MaterialLimit {
                indices: vec![0, 1, 2],
                min: 1,
                max: 2,
            },
            MaterialLimit {
                indices: vec![3, 4],
                min: 1,
                max: 1,
            },
        ];
        // The overall minimum is already met by two sources, but the destination is missing.
        assert!(c.accepts(&[0, 1]));
        assert!(!c.selection_complete(&[0, 1], 2));
        assert_eq!(c.complete_selection(&[0, 1], 2), Some(vec![0, 1, 3]));
        assert!(c.selection_complete(&[0, 3], 2));
        assert!(c.selection_complete(&[0, 1, 4], 2));
        assert!(
            !c.selection_complete(&[4], 1),
            "a host alone cannot pay the source cost"
        );
        assert_eq!(c.complete_selection(&[4], 2), Some(vec![4, 0]));
        for malformed in [vec![0, 0, 3], vec![0, 1, 2, 3], vec![0, 3, 4]] {
            assert!(!c.accepts(&malformed));
            assert!(!c.selection_complete(&malformed, 2));
            assert_eq!(c.complete_selection(&malformed, 2), None);
        }
    }

    #[test]
    fn duplicate_candidates_do_not_repeat_equivalent_unsatisfiable_searches() {
        let mut c = constraints(vec![vec![0]; 24], vec![7]);
        c.conflicts = (0..24)
            .flat_map(|i| {
                (i + 1..24)
                    .filter(move |j| i / 4 == j / 4)
                    .map(move |j| [i, j])
            })
            .collect();
        SELECTION_BRANCHES.with(|n| n.set(0));
        assert_eq!(c.complete_selection(&[], 7), None);
        assert!(SELECTION_BRANCHES.with(|n| n.get()) < 100);
        c.conflicts.clear();
        assert_eq!(
            c.complete_selection(&[23], 7),
            Some(vec![23, 0, 1, 2, 3, 4, 5])
        );
    }

    #[test]
    fn complete_selections_agree_with_exhaustive_subsets() {
        for mask in 0..64 {
            for conflict_mask in 0..8 {
                let mut c = constraints(
                    (0..3)
                        .map(|i| (0..2).filter(|g| mask & (1 << (i * 2 + g)) != 0).collect())
                        .collect(),
                    vec![1, 2],
                );
                c.conflicts = [[0, 1], [0, 2], [1, 2]]
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, pair)| (conflict_mask & (1 << i) != 0).then_some(pair))
                    .collect();
                for partial in 0..8 {
                    let picked: Vec<_> = (0..3).filter(|i| partial & (1 << i) != 0).collect();
                    for min in 0..=3 {
                        let expected = (0..8).any(|subset| {
                            let full: Vec<_> = (0..3).filter(|i| subset & (1 << i) != 0).collect();
                            full.len() >= min
                                && picked.iter().all(|i| full.contains(i))
                                && c.accepts(&full)
                        });
                        assert_eq!(c.complete_selection(&picked, min).is_some(), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn full_selection_backtracks_past_identity_conflicts() {
        let mut c = constraints(vec![vec![0], vec![0], vec![1]], vec![1, 1]);
        c.conflicts = vec![[0, 2]];
        assert_eq!(c.complete_selection(&[], 2), Some(vec![1, 2]));
        assert_eq!(c.complete_selection(&[0], 2), None);
        assert_eq!(c.complete_selection(&[2], 2), Some(vec![2, 1]));
    }

    #[test]
    fn overlapping_materials_reassign_without_reusing_a_copy() {
        let mut c = constraints(vec![vec![0, 1], vec![0], vec![1]], vec![1, 1]);
        assert_eq!(c.complete_order(&[0, 1], &[]), Some(vec![1, 0]));
        assert!(!c.needs_order(&[0, 1]));
        assert!(c.accepts(&[0, 2]));
        assert!(!c.accepts(&[0, 1, 2]));
        assert!(!c.accepts(&[0, 0]));
        assert!(!c.accepts(&[9]));
        c.limits.push(MaterialLimit {
            min: 0,
            indices: vec![0, 1],
            max: 1,
        });
        assert!(!c.accepts(&[0, 1]));
        assert!(c.accepts(&[0, 2]));
        c.conflicts.push([0, 2]);
        assert!(!c.accepts(&[0, 2]));
    }

    #[test]
    fn ordering_retains_choices_and_uses_each_permitted_copy_once() {
        let mut c = constraints(vec![vec![0, 1], vec![0, 1], vec![], vec![]], vec![1, 1]);
        assert!(c.needs_order(&[0, 1]));
        assert_eq!(c.complete_order(&[0, 1], &[1, 0]), Some(vec![1, 0]));
        assert_eq!(c.complete_order(&[0, 1], &[0, 1]), Some(vec![0, 1]));
        c.wildcards = vec![2, 3];
        assert!(c.accepts(&[0, 2]));
        assert!(c.accepts(&[2, 3]));
        assert!(!c.accepts(&[2, 2]));
        let cycle = constraints(vec![vec![0, 1], vec![1, 2], vec![0, 2]], vec![1, 1, 1]);
        assert!(cycle.needs_order(&[0, 1, 2]));
        assert!(cycle.complete_order(&[0, 1, 2], &[2, 0, 1]).is_some());
    }
    #[test]
    fn every_small_order_prefix_agrees_with_exhaustive_assignments() {
        let permutations = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        for mask in 0..64 {
            for capacities in [[0, 0], [1, 1], [1, 2], [2, 1], [2, 2]] {
                for wildcard_mask in 0..8 {
                    let mut c = constraints(
                        (0..3)
                            .map(|i| (0..2).filter(|g| mask & (1 << (i * 2 + g)) != 0).collect())
                            .collect(),
                        capacities.to_vec(),
                    );
                    c.wildcards = (0..3).filter(|i| wildcard_mask & (1 << i) != 0).collect();
                    let legal: Vec<_> = permutations
                        .iter()
                        .filter(|order| {
                            (0..8).any(|assignment| {
                                let groups: Vec<_> =
                                    order.iter().map(|i| (assignment >> i) & 1).collect();
                                groups.windows(2).all(|w| w[0] <= w[1])
                                    && (0..2).all(|g| {
                                        groups.iter().filter(|&&x| x == g).count() <= capacities[g]
                                    })
                                    && order.iter().zip(&groups).all(|(&i, &g)| {
                                        c.eligible[i].contains(&g) || c.wildcards.contains(&i)
                                    })
                            })
                        })
                        .collect();
                    assert_eq!(c.accepts(&[0, 1, 2]), !legal.is_empty());
                    assert_eq!(c.needs_order(&[0, 1, 2]), legal.len() > 1);
                    for order in &permutations {
                        for n in 0..=3 {
                            let result = c.complete_order(&[0, 1, 2], &order[..n]);
                            assert_eq!(
                                result.is_some(),
                                legal.iter().any(|o| o.starts_with(&order[..n]))
                            );
                            if let Some(result) = result {
                                assert!(legal.iter().any(|o| o.as_slice() == result));
                            }
                        }
                    }
                }
            }
        }
    }
}
