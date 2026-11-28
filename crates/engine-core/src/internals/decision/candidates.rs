//! Exhaustive candidate tapes, validated by the original question parser.
use crate::*;

/// Candidate tapes are validated by the same question parser as real execution.
/// No warning/AI sampling limit is used to prove an action unpayable.
pub(in crate::internals) fn visit_answers(
    kind: &DecisionKind,
    unordered: bool,
    visit: &mut dyn FnMut(Answer) -> bool,
) -> bool {
    match kind {
        DecisionKind::Confirm => {
            visit(Answer::Bool(true));
        }
        // A processing cycle is outside payment feasibility; do not turn a sample into a proof.
        DecisionKind::DeclareLoopCount => return false,
        DecisionKind::Optional { selection } => {
            if !visit(Answer::Optional(None)) {
                return visit_answers(selection, unordered, &mut |answer| {
                    visit(Answer::Optional(Some(Box::new(answer))))
                });
            }
        }
        DecisionKind::YesNo => {
            if !visit(Answer::Bool(false)) {
                visit(Answer::Bool(true));
            }
        }
        DecisionKind::ChooseNumber { min, max, .. } => {
            for value in *min..=*max {
                if visit(Answer::Number(value)) {
                    break;
                }
            }
        }
        DecisionKind::ChooseMode { labels, .. } => {
            for value in 0..labels.len() {
                if visit(Answer::Number(value as i32)) {
                    break;
                }
            }
        }
        DecisionKind::ChooseReaction { options } => {
            for value in (0..=options.len()).rev() {
                if visit(Answer::Number(value as i32)) {
                    break;
                }
            }
        }
        DecisionKind::ChooseDigimon {
            options,
            min,
            max,
            allow_none,
        } => {
            if *allow_none && *min > 0 && visit(Answer::Iids(Vec::new())) {
                return true;
            }
            selections(
                options.len(),
                *min as usize,
                *max as usize,
                &mut |indices| {
                    visit(Answer::Iids(
                        indices
                            .iter()
                            .filter_map(|&i| options.get(i).copied())
                            .collect(),
                    ))
                },
            );
        }
        DecisionKind::ChooseCards {
            options,
            min,
            max,
            allow_none,
            ..
        } => {
            if *allow_none && *min > 0 && visit(Answer::Indices(Vec::new())) {
                return true;
            }
            let mut answer = |indices: &[usize]| visit(Answer::Indices(indices.to_vec()));
            if unordered {
                sets(
                    options.len(),
                    *min as usize,
                    *max as usize,
                    &mut |_| true,
                    &mut answer,
                );
            } else {
                selections(options.len(), *min as usize, *max as usize, &mut answer);
            }
        }
        DecisionKind::ChoosePendingEffect { .. } => return false,
        DecisionKind::ChooseDigimonSumCapped { options, .. } => {
            selections(options.len(), 1, options.len(), &mut |indices| {
                visit(Answer::Iids(
                    indices
                        .iter()
                        .filter_map(|&i| options.get(i).copied())
                        .collect(),
                ))
            });
        }
        DecisionKind::ChooseMaterials {
            options,
            constraints,
            min,
            optional,
            ..
        } => {
            let max = constraints
                .capacities
                .iter()
                .fold(0usize, |n, cap| n.saturating_add(*cap))
                .min(options.len());
            if *optional && *min > 0 && visit(Answer::Indices(vec![])) {
                return true;
            }
            sets(
                options.len(),
                *min,
                max,
                &mut |ix| constraints.accepts(ix),
                &mut |ix| selection_orders(ix, unordered, visit),
            );
        }
        DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        } => {
            fn orders(
                constraints: &MaterialConstraints,
                selected: &[usize],
                prefix: &mut Vec<usize>,
                visit: &mut dyn FnMut(Answer) -> bool,
            ) -> bool {
                if prefix.len() == selected.len() {
                    return visit(Answer::Indices(prefix.clone()));
                }
                for &i in selected {
                    if prefix.contains(&i) {
                        continue;
                    }
                    prefix.push(i);
                    let done = constraints.complete_order(selected, prefix).is_some()
                        && orders(constraints, selected, prefix, visit);
                    prefix.pop();
                    if done {
                        return true;
                    }
                }
                false
            }
            orders(constraints, selected, &mut Vec::new(), visit);
        }
        DecisionKind::ChooseGrouped {
            options,
            zones,
            zone_limits,
            combos,
            allow_none,
            ..
        } => {
            if *allow_none && visit(Answer::Indices(Vec::new())) {
                return true;
            }
            let mut candidate = |indices: &[usize]| {
                zone_limits
                    .iter()
                    .all(|limit| limit.accepts(indices, zones))
                    && visit(Answer::Indices(indices.to_vec()))
            };
            if combos.is_empty() {
                selections(options.len(), 0, options.len(), &mut candidate);
            } else {
                for indices in combos {
                    if selection_orders(indices, unordered, &mut |answer| match answer {
                        Answer::Indices(indices) => candidate(&indices),
                        _ => false,
                    }) {
                        break;
                    }
                }
            }
        }
        DecisionKind::ChooseCardsSumCapped {
            options,
            values,
            min_total,
            cap,
            min_count,
            max_count,
            ..
        } => {
            if options.len() == values.len()
                && let Some(first) =
                    find_card_sum_count_selection(values, *min_total, *cap, *min_count, *max_count)
                && !visit(Answer::Indices(first.clone()))
            {
                // Positive values bound the number of cards before exploring other payments.
                let positive_min = values.iter().copied().min().filter(|&value| value > 0);
                let max = positive_min.map_or(options.len(), |min| {
                    options.len().min(((*cap).max(0) / min) as usize)
                });
                let max = max.min(max_count.unwrap_or(options.len()));
                let mut candidate = |indices: &[usize]| {
                    indices != first
                        && card_sum_count_accepts(
                            values, indices, *min_total, *cap, *min_count, *max_count,
                        )
                        && visit(Answer::Indices(indices.to_vec()))
                };
                if unordered {
                    sets(
                        options.len(),
                        0,
                        max,
                        &mut |indices| {
                            positive_min.is_none() || card_sum_accepts(values, indices, 0, *cap)
                        },
                        &mut candidate,
                    );
                } else {
                    selections(options.len(), 0, max, &mut candidate);
                }
            }
        }
        DecisionKind::ChooseDigimonMulti {
            options,
            count,
            caps,
        } => {
            fn multiset(
                options: &[Iid],
                caps: &[u8],
                count: usize,
                selected: &mut Vec<Iid>,
                visit: &mut dyn FnMut(Answer) -> bool,
            ) -> bool {
                if selected.len() == count {
                    return visit(Answer::Iids(selected.clone()));
                }
                for (i, &iid) in options.iter().enumerate() {
                    if selected.iter().filter(|&&selected| selected == iid).count()
                        < usize::from(caps.get(i).copied().unwrap_or(0))
                    {
                        selected.push(iid);
                        let done = multiset(options, caps, count, selected, visit);
                        selected.pop();
                        if done {
                            return true;
                        }
                    }
                }
                false
            }
            multiset(options, caps, usize::from(*count), &mut Vec::new(), visit);
        }
        DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
            fn role(
                count: usize,
                remaining: usize,
                picked: &mut Vec<Vec<usize>>,
                visit: &mut dyn FnMut(Answer) -> bool,
            ) -> bool {
                if remaining == 0 {
                    return visit(Answer::RoleIndices(picked.clone()));
                }
                selections(count, 0, count, &mut |indices| {
                    if indices
                        .iter()
                        .any(|index| picked.iter().any(|set| set.contains(index)))
                    {
                        return false;
                    }
                    picked.push(indices.to_vec());
                    let done = role(count, remaining - 1, picked, visit);
                    picked.pop();
                    done
                })
            }
            role(options.len(), roles.len(), &mut Vec::new(), visit);
        }
    }
    true
}

pub(in crate::internals) fn sets(
    count: usize,
    min: usize,
    max: usize,
    accepts: &mut impl FnMut(&[usize]) -> bool,
    visit: &mut impl FnMut(&[usize]) -> bool,
) -> bool {
    fn extend(
        count: usize,
        size: usize,
        selected: &mut Vec<usize>,
        accepts: &mut impl FnMut(&[usize]) -> bool,
        visit: &mut impl FnMut(&[usize]) -> bool,
    ) -> bool {
        if !accepts(selected) {
            return false;
        }
        if selected.len() == size {
            return visit(selected);
        }
        let start = selected.last().map_or(0, |last| last + 1);
        for index in start..count {
            selected.push(index);
            let done = extend(count, size, selected, accepts, visit);
            selected.pop();
            if done {
                return true;
            }
        }
        false
    }
    for size in min..=max.min(count) {
        if extend(count, size, &mut Vec::new(), accepts, visit) {
            return true;
        }
    }
    false
}

fn selections(
    count: usize,
    min: usize,
    max: usize,
    visit: &mut impl FnMut(&[usize]) -> bool,
) -> bool {
    fn extend(
        count: usize,
        size: usize,
        selected: &mut Vec<usize>,
        visit: &mut impl FnMut(&[usize]) -> bool,
    ) -> bool {
        if selected.len() == size {
            return visit(selected);
        }
        for index in 0..count {
            if !selected.contains(&index) {
                selected.push(index);
                let done = extend(count, size, selected, visit);
                selected.pop();
                if done {
                    return true;
                }
            }
        }
        false
    }
    for size in min..=max.min(count) {
        if extend(count, size, &mut Vec::new(), visit) {
            return true;
        }
    }
    false
}

fn selection_orders(
    indices: &[usize],
    unordered: bool,
    visit: &mut dyn FnMut(Answer) -> bool,
) -> bool {
    if unordered {
        return visit(Answer::Indices(indices.to_vec()));
    }
    selections(indices.len(), indices.len(), indices.len(), &mut |order| {
        visit(Answer::Indices(
            order
                .iter()
                .filter_map(|&i| indices.get(i).copied())
                .collect(),
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_combinations_keep_the_legal_empty_abort() {
        let kind = DecisionKind::ChooseGrouped {
            allow_none: true,
            options: vec!["A".into()],
            groups: Vec::new(),
            locations: Vec::new(),
            zones: vec![CardZone::Hand],
            zone_limits: Vec::new(),
            min_total: 1,
            combos: vec![vec![0]],
            color_sets: Vec::new(),
            headings_always: false,
        };
        let mut answers = Vec::new();
        assert!(visit_answers(&kind, false, &mut |answer| {
            answers.push(answer);
            false
        }));
        assert_eq!(
            answers,
            vec![Answer::Indices(Vec::new()), Answer::Indices(vec![0])]
        );
        let mut called = 0;
        assert!(visit_answers(&kind, false, &mut |_| {
            called += 1;
            true
        }));
        assert_eq!(called, 1);
    }
}
