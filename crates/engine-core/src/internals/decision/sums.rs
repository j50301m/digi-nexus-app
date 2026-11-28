//! Shared bounds for finite card-value selections.
use std::collections::BTreeMap;

pub fn card_sum_accepts(values: &[i32], selected: &[usize], min_total: i32, cap: i32) -> bool {
    let total = selected.iter().enumerate().try_fold(0i32, |sum, (at, &i)| {
        if selected[..at].contains(&i) {
            return None;
        }
        sum.checked_add(*values.get(i)?)
    });
    total.is_some_and(|total| (min_total..=cap).contains(&total))
}

/// Keep one witness per reachable sum, rather than enumerating subsets.
pub fn find_card_sum_selection(values: &[i32], min_total: i32, cap: i32) -> Option<Vec<usize>> {
    find_card_sum_count_selection(values, min_total, cap, 0, None)
}

pub fn card_sum_count_accepts(
    values: &[i32],
    selected: &[usize],
    min_total: i32,
    cap: i32,
    min_count: usize,
    max_count: Option<usize>,
) -> bool {
    selected.len() >= min_count
        && max_count.is_none_or(|max| selected.len() <= max)
        && card_sum_accepts(values, selected, min_total, cap)
}

/// Count is part of the reachable state: a zero-cost card can satisfy a count requirement.
pub fn find_card_sum_count_selection(
    values: &[i32],
    min_total: i32,
    cap: i32,
    min_count: usize,
    max_count: Option<usize>,
) -> Option<Vec<usize>> {
    let max_count = max_count.unwrap_or(values.len()).min(values.len());
    if min_total > cap || min_count > max_count {
        return None;
    }
    if min_count == 0 && (min_total..=cap).contains(&0) {
        return Some(Vec::new());
    }
    let nonnegative = values.iter().all(|&value| value >= 0);
    let mut reachable = BTreeMap::from([((0i32, 0usize), Vec::new())]);
    for (index, &value) in values.iter().enumerate() {
        let additions: Vec<_> = reachable
            .iter()
            .filter_map(|(&(sum, count), selected)| {
                let next = sum.checked_add(value)?;
                if count >= max_count
                    || nonnegative && next > cap
                    || reachable.contains_key(&(next, count + 1))
                {
                    return None;
                }
                let mut selected = selected.clone();
                selected.push(index);
                Some(((next, count + 1), selected))
            })
            .collect();
        for ((sum, count), selected) in additions {
            if count >= min_count && (min_total..=cap).contains(&sum) {
                return Some(selected);
            }
            reachable.entry((sum, count)).or_insert(selected);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_is_part_of_reachability_and_validation() {
        for values in [vec![0, 3, 5], vec![3, 3, 5], vec![8, 6, 3]] {
            for min in 0..=4 {
                for max in min..=4 {
                    for cap in 0..=10 {
                        let brute = (0..1usize << values.len()).find_map(|mask| {
                            let set: Vec<_> =
                                (0..values.len()).filter(|i| mask & (1 << i) != 0).collect();
                            card_sum_count_accepts(&values, &set, cap, cap, min, Some(max))
                                .then_some(set)
                        });
                        let found =
                            find_card_sum_count_selection(&values, cap, cap, min, Some(max));
                        assert_eq!(found.is_some(), brute.is_some());
                        if let Some(set) = found {
                            assert!(card_sum_count_accepts(
                                &values,
                                &set,
                                cap,
                                cap,
                                min,
                                Some(max)
                            ));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn exact_sum_finds_a_non_greedy_subset_and_rejects_short_payment() {
        let values = [8, 6, 3];
        let chosen = find_card_sum_selection(&values, 9, 9).unwrap();
        assert_eq!(chosen, vec![1, 2]);
        assert!(card_sum_accepts(&values, &chosen, 9, 9));
        for invalid in [vec![], vec![0], vec![0, 1], vec![2, 2, 2], vec![3]] {
            assert!(!card_sum_accepts(&values, &invalid, 9, 9));
        }
        assert_eq!(find_card_sum_selection(&[8, 6], 9, 9), None);
        assert_eq!(find_card_sum_selection(&values, 0, 9), Some(vec![]));
    }

    #[test]
    fn bounds_and_overflow_preserve_the_same_validation_contract() {
        for values in [vec![0, 4, 6], vec![-2, 6, 3], vec![i32::MAX, 1]] {
            for (min, cap) in [(0, 0), (5, 7), (9, 9), (i32::MAX, i32::MAX)] {
                if let Some(selected) = find_card_sum_selection(&values, min, cap) {
                    assert!(card_sum_accepts(&values, &selected, min, cap));
                }
            }
        }
        assert!(!card_sum_accepts(&[i32::MAX, 1], &[0, 1], 0, i32::MAX));
        assert_eq!(find_card_sum_selection(&[1], 2, 1), None);
    }
}
