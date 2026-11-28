//! Building a **guaranteed-legal** [`Answer`] for any [`DecisionKind`].
//!
//! The engine attaches each `DecisionKind` its own legal candidate set (options / groups /
//! bounds), computed from the live board at the pause point. This module only **picks from
//! that set** — it never re-derives legality. So a brain answering through here can never emit
//! an illegal answer that would stall the auto-drive loop. Every path is total and panic-free
//! (no indexing, no underflow): out-of-range indices are filtered, not indexed.

use std::collections::BTreeSet;

use engine_core::{
    Answer, CardZone, ChoiceWarning, DecisionKind, Iid, NumberSense, PickGroup, PickZoneLimit,
    WarningKind,
};

use crate::rng::SplitMix64;

/// Ranks field-instance candidates so a smarter brain can prefer some picks. `HeuristicBot`
/// passes one (prefer higher effective DP); `RandomBot` passes `None` (pick at random).
/// Higher score = more preferred.
pub trait Scorer {
    fn iid_score(&self, iid: Iid) -> i64;
}

/// Preserve original option indices while excluding server-proven unpayable source cards.
pub fn construct_decision_answer(
    decision: &engine_core::Decision,
    rng: &mut SplitMix64,
    scorer: Option<&dyn Scorer>,
) -> Option<Answer> {
    if let DecisionKind::Optional { selection } = &decision.kind {
        let can_decline = decision.prompt.unavailable_bool_answer != Some(false);
        if can_decline && scorer.is_none() && rng.bool() {
            return Some(Answer::Optional(None));
        }
        let mut required = decision.clone();
        required.kind = *selection.clone();
        return match construct_decision_answer(&required, rng, scorer) {
            Some(answer) => Some(Answer::Optional(Some(Box::new(answer)))),
            None => can_decline.then_some(Answer::Optional(None)),
        };
    }
    if matches!(decision.kind, DecisionKind::YesNo)
        && let Some(unavailable) = decision.prompt.unavailable_bool_answer
    {
        return Some(Answer::Bool(!unavailable));
    }
    let mut kind = decision.kind.clone();
    let mut mapping = Vec::new();
    if let DecisionKind::ChooseCards {
        options, name_keys, ..
    } = &mut kind
    {
        mapping = (0..options.len())
            .filter(|i| !decision.prompt.untrashable_options.contains(i))
            .collect();
        let keys = name_keys.len() == options.len();
        *options = mapping
            .iter()
            .filter_map(|&i| options.get(i).cloned())
            .collect();
        if keys {
            *name_keys = mapping
                .iter()
                .filter_map(|&i| name_keys.get(i).cloned())
                .collect();
        }
    }
    let answer = construct_answer(&kind, &decision.prompt.warnings, rng, scorer)?;
    Some(match answer {
        Answer::Indices(indices) if matches!(kind, DecisionKind::ChooseCards { .. }) => {
            Answer::Indices(
                indices
                    .into_iter()
                    .filter_map(|i| mapping.get(i).copied())
                    .collect(),
            )
        }
        answer => answer,
    })
}

/// Build a guaranteed-legal [`Answer`] for `kind`. Returns `None` only when no legal answer
/// exists (a `min > 0` requirement over an empty candidate set — which the engine should never
/// raise, but we refuse rather than emit an illegal answer). `scorer` ranks field picks;
/// `None` ⇒ random. The returned `Answer` variant always matches `kind`.
///
/// `warnings` is the pausing decision's display-only [`ChoiceWarning`] list (`&[]` where the
/// caller has only a bare kind). It never changes what is LEGAL — the kind alone decides that —
/// only which of the legal answers a RANKED brain prefers: see [`pick_iids`].
pub fn construct_answer(
    kind: &DecisionKind,
    warnings: &[ChoiceWarning],
    rng: &mut SplitMix64,
    scorer: Option<&dyn Scorer>,
) -> Option<Answer> {
    match kind {
        DecisionKind::Confirm => Some(Answer::Bool(true)),
        DecisionKind::Optional { selection } => {
            if scorer.is_none() && rng.bool() {
                return Some(Answer::Optional(None));
            }
            Some(Answer::Optional(
                construct_answer(selection, warnings, rng, scorer).map(Box::new),
            ))
        }
        DecisionKind::ChooseDigimon {
            options,
            min,
            max,
            allow_none,
        } => {
            if *allow_none && scorer.is_none() && rng.bool() {
                return Some(Answer::Iids(Vec::new()));
            }
            pick_iids(options, *min, *max, warnings, rng, scorer).map(Answer::Iids)
        }
        // Multiset pick (ST24-06 under-Tamer trash): fill `count` greedily from the options, each
        // up to its cap — always a legal multiset (the engine only offers the cost when the stored
        // total ≥ count). MVP order-agnostic; a smarter bot would weigh which stored cards to keep.
        DecisionKind::ChooseDigimonMulti {
            options,
            count,
            caps,
        } => {
            let mut chosen = Vec::new();
            'fill: for (opt, &cap) in options.iter().zip(caps) {
                for _ in 0..cap {
                    if chosen.len() >= *count as usize {
                        break 'fill;
                    }
                    chosen.push(*opt);
                }
            }
            Some(Answer::Iids(chosen))
        }
        DecisionKind::ChooseDigimonSumCapped {
            options,
            values,
            dp_cap,
            ..
        } => {
            if options.len() != values.len() {
                return None;
            }
            engine_core::find_card_sum_count_selection(values, i32::MIN, *dp_cap, 1, None).map(
                |selected| {
                    Answer::Iids(
                        selected
                            .iter()
                            .filter_map(|&index| options.get(index).copied())
                            .collect(),
                    )
                },
            )
        }
        DecisionKind::ChooseCardsSumCapped {
            options,
            values,
            min_total,
            min_count,
            max_count,
            cap,
            ..
        } => {
            if options.len() != values.len() {
                return None;
            }
            engine_core::find_card_sum_count_selection(
                values, *min_total, *cap, *min_count, *max_count,
            )
            .map(Answer::Indices)
        }
        DecisionKind::ChooseCards {
            options,
            min,
            max,
            name_keys,
            allow_none,
            ..
        } => {
            if *allow_none && scorer.is_none() && rng.bool() {
                return Some(Answer::Indices(Vec::new()));
            }
            if name_keys.is_empty() {
                // Same conservative/random split as `pick_iids`: a scorer-backed brain
                // takes exactly `min` (it cannot value optional extras), the random path
                // samples the count.
                pick_indices(options.len(), *min, *max, rng, scorer.is_some()).map(Answer::Indices)
            } else {
                // A distinct-names pick — take the first index per name key so the
                // answer is always legal (the engine re-raises otherwise and a random retry
                // could loop).
                let mut seen: Vec<&str> = Vec::new();
                let mut ix: Vec<usize> = Vec::new();
                for (i, k) in name_keys.iter().enumerate() {
                    if ix.len() >= *min as usize {
                        break;
                    }
                    if !seen.contains(&k.as_str()) {
                        seen.push(k.as_str());
                        ix.push(i);
                    }
                }
                (ix.len() >= *min as usize).then_some(Answer::Indices(ix))
            }
        }
        DecisionKind::ChooseMaterials {
            options,
            constraints,
            min,
            optional,
            ..
        } => {
            let Some(mut selected) = constraints.complete_selection(&[], *min) else {
                return optional.then(|| Answer::Indices(Vec::new()));
            };
            for i in 0..options.len() {
                if selected.contains(&i) {
                    continue;
                }
                selected.push(i);
                if !constraints.accepts(&selected) {
                    selected.pop();
                }
            }
            Some(Answer::Indices(selected))
        }
        DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        } => constraints
            .complete_order(selected, &[])
            .map(Answer::Indices),
        DecisionKind::ChooseGrouped {
            options,
            allow_none,
            groups,
            min_total,
            combos,
            color_sets,
            zones,
            zone_limits,
            ..
        } => {
            if *allow_none && scorer.is_none() && rng.bool() {
                return Some(Answer::Indices(Vec::new()));
            }
            // An explicit combo list (cross-group dependencies, the DNA window) —
            // every listed set is engine-built and legal, so the first one is a safe answer.
            if let Some(c) = combos
                .iter()
                .find(|c| zone_limits.iter().all(|limit| limit.accepts(c, zones)))
            {
                return Some(Answer::Indices(c.clone()));
            }
            let ix = pick_grouped(options.len(), groups, *min_total, zones, zone_limits)?;
            if color_sets.is_empty() {
                return Some(Answer::Indices(ix));
            }
            // A "different colors" pick — greedily drop any pick that CANNOT differ
            // from an earlier kept one, so the answer is always legal (the engine re-raises
            // otherwise and the deterministic greedy would loop). §4-25 / Q6099, the engine's
            // yardstick: a pair is illegal ONLY when both cards are mono-colour of the same
            // colour. Today's only colour-constrained window (BT12-086) has every bound at 0,
            // so dropping can never fall below a group's min.
            //
            // Dropping is only min-safe while every colour-constrained group is optional: a
            // future min>0 colour window would need a BACKTRACKING pick (fill the min from
            // pairwise-legal combinations) — fail loudly in dev instead of stranding the
            // drive on a deterministically re-computed illegal answer.
            debug_assert!(
                groups.iter().all(|g| g.min == 0),
                "colour-constrained grouped pick with a min>0 group needs a backtracking answer"
            );
            let mut kept: Vec<usize> = Vec::new();
            for i in ix {
                let colors = |k: usize| color_sets.get(k).map_or(&[][..], |v| v.as_slice());
                let can_differ = |a: usize, b: usize| match (colors(a), colors(b)) {
                    ([x], [y]) => x != y,
                    _ => true,
                };
                if kept.iter().all(|&k| can_differ(i, k)) {
                    kept.push(i);
                }
            }
            Some(Answer::Indices(kept))
        }
        // Declare a number: which END of the range is good is not something the bounds can say, so
        // the engine states it (`NumberSense`) and we follow. Taking `min` everywhere used
        // to be "conservative", but the §16-12 ＜De-Digivolve＞ declaration is spent on the OPPONENT
        // — there `min` is simply the weakest play available. The engine auto-resolves a
        // `min == max` range without raising a decision, so any `ChooseNumber` reaching us has
        // `min < max`, and both ends are legal.
        DecisionKind::ChooseNumber { min, max, sense } => Some(Answer::Number(match sense {
            // Costs us nothing, all of it lands on the opponent (＜De-Digivolve x＞): take it all.
            NumberSense::AgainstOpponent => *max,
            // Our own resources, nothing here scales with it (a "mill up to N of YOUR deck").
            NumberSense::SelfCost => *min,
            // A cost that buys a proportional benefit (＜Digi-Burst up to 4＞, "pay up to 5 memory
            // for +1000 DP each", "trash security for memory"): the trade needs an evaluation this
            // brain does not have, so it deliberately stays at the conservative end. `SearchBot`
            // does evaluate it — `enumerate_answers` expands both ends and scores them.
            NumberSense::Tradeoff => *min,
            // An index naming WHICH card, not how much: any answer is as good as any other, so the
            // first one keeps the drive deterministic.
            NumberSense::Position => *min,
        })),
        DecisionKind::DeclareLoopCount => Some(Answer::LoopCount("0".into())),
        DecisionKind::ChooseMode { labels, .. } => {
            (!labels.is_empty()).then(|| Answer::Number(rng.below(labels.len()) as i32))
        }
        // An optional "you may / by X, …" cost — decline by default (never pay an optional cost
        // blindly). A brain may override per `prompt.intent`.
        DecisionKind::YesNo => Some(Answer::Bool(false)),
        // The pending-effect picker — answer "resolve in default order, asking each
        // gate as usual" (the `options.len()` sentinel). That is bit-for-bit the pre-picker
        // behaviour, so every difficulty keeps its exact strength; enumerating the individual
        // picks is a SearchBot backlog item.
        DecisionKind::ChoosePendingEffect { options } => Some(Answer::Number(options.len() as i32)),
        // The leave-reaction menu — a uniform pick over every option INCLUDING
        // "activate none" (the `options.len()` sentinel). `HeuristicBot` intercepts this
        // kind before reaching here (prefer the first non-futile option), so this arm is
        // the RandomBot behaviour.
        DecisionKind::ChooseReaction { options } => {
            Some(Answer::Number(rng.below(options.len() + 1) as i32))
        }
        // The merged reveal window — fill each role in order with the grouped greedy,
        // dropping what earlier roles already took. The engine validates the roles serially with
        // exactly that filter (cross-role exclusivity + the do-what-you-can cap), so the
        // assembled answer is always legal.
        DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
            let mut sets: Vec<Vec<usize>> = Vec::new();
            let mut taken: Vec<usize> = Vec::new();
            for role in roles {
                let remaining: Vec<PickGroup> = role
                    .groups
                    .iter()
                    .map(|g| PickGroup {
                        label: g.label.clone(),
                        eligible: g
                            .eligible
                            .iter()
                            .copied()
                            .filter(|i| !taken.contains(i))
                            .collect(),
                        min: g.min,
                        max: g.max,
                    })
                    .collect();
                let set = pick_grouped(options.len(), &remaining, 0, &[], &[])?;
                taken.extend(set.iter().copied());
                sets.push(set);
            }
            Some(Answer::RoleIndices(sets))
        }
    }
}

/// Pick field instances from `options`. The SCORER path takes exactly `min` (highest-scoring
/// first): the heuristic cannot value the optional extras, and "up to N" picks can be
/// self-harming ("delete up to N of your Digimon"), so it stays conservative — smarter
/// optional picks are the search's job (it evaluates each candidate answer by simulation).
/// The RANDOM path samples the COUNT uniformly in `[min, max]` (capped by the pool) so a
/// min-0 optional pick is genuinely explorable — taking exactly `min` structurally excluded
/// every optional effect (the "bot never redirects" bug) and starved the engine fuzz driver
/// of those branches. `None` only when `min > 0` but `options` is empty (unsatisfiable).
///
/// A candidate the engine has already PROVED inert (a `WarningKind::NoEffect` naming
/// its option index) ranks below every real one on the scorer path. Until the engine
/// hid such targets — `Filter::dedigivolvable` guaranteed every listed candidate was real — so
/// ranking by DP alone was complete; now that §15-15-5 hands the choice back to the player, a
/// brain that only looks at DP will happily spend a ＜De-Digivolve＞ on the one target it cannot
/// move. Demoted rather than DROPPED: the pick is often mandatory (`min > 0`), and an all-inert
/// window still has to be answered — the engine asks it on purpose.
///
/// The RANDOM path is deliberately left alone: it is the engine fuzz driver, and these are
/// exactly the branches it should keep walking into.
fn pick_iids(
    options: &[Iid],
    min: u8,
    max: u8,
    warnings: &[ChoiceWarning],
    rng: &mut SplitMix64,
    scorer: Option<&dyn Scorer>,
) -> Option<Vec<Iid>> {
    let want = sample_count(options.len(), min, max, rng, scorer.is_some())?;
    if want == 0 {
        return Some(Vec::new());
    }
    let mut order: Vec<usize> = (0..options.len()).collect();
    if let Some(s) = scorer {
        let inert = |i: usize| {
            warnings
                .iter()
                .any(|w| w.option == Some(i) && matches!(w.kind, WarningKind::NoEffect(_)))
        };
        // `false < true`, so every real target sorts ahead of every inert one; DP breaks the
        // tie inside each tier exactly as before.
        order.sort_by_key(|&i| (inert(i), std::cmp::Reverse(score_at(options, i, s))));
    } else {
        shuffle(&mut order, rng);
    }
    Some(
        order
            .into_iter()
            .take(want)
            .filter_map(|i| options.get(i).copied())
            .collect(),
    )
}

/// How many to take out of a `len`-sized pool: the conservative path takes `min`; the
/// random path samples uniformly over every legal count `min..=max` (both capped by the
/// pool). `None` ⇒ unsatisfiable (`min > len`, which the engine should never raise).
fn sample_count(
    len: usize,
    min: u8,
    max: u8,
    rng: &mut SplitMix64,
    conservative: bool,
) -> Option<usize> {
    if min as usize > len {
        return None;
    }
    let lo = min as usize;
    if conservative {
        return Some(lo);
    }
    // `max` is a real upper bound wherever the engine raises a pick; treat a malformed
    // `max < min` defensively as `min`.
    let hi = (max as usize).clamp(lo, len);
    Some(lo + rng.below(hi - lo + 1))
}

fn score_at(options: &[Iid], i: usize, s: &dyn Scorer) -> i64 {
    options.get(i).map_or(i64::MIN, |&iid| s.iid_score(iid))
}

/// Pick positions out of `0..len` (a random subset, returned sorted ascending so the answer
/// is deterministic for a seed). The count follows [`sample_count`]: `conservative` takes
/// exactly `min`, else uniform in `[min, max]`. `None` only when `min > len` (unsatisfiable).
fn pick_indices(
    len: usize,
    min: u8,
    max: u8,
    rng: &mut SplitMix64,
    conservative: bool,
) -> Option<Vec<usize>> {
    let want = sample_count(len, min, max, rng, conservative)?;
    if want == 0 {
        return Some(Vec::new());
    }
    let mut order: Vec<usize> = (0..len).collect();
    shuffle(&mut order, rng);
    order.truncate(want);
    order.sort_unstable();
    Some(order)
}

/// Fill the groups' requirement slots (`min` distinct cards each) with a deterministic
/// augmenting matching, then top up to `min_total` within the `max` caps. Overlapping groups
/// made the old per-group greedy wrong twice over: grabbing a shared card for group A starved
/// group B into a `None` (stranding the bot on a decision a human answers fine), and the
/// engine validates a grouped answer against the MAX requirement matching (one card fills one
/// slot, the Q1798-family "add as many as possible"), so a greedy under-fill would be dropped
/// and re-asked forever. On disjoint groups the matching degenerates to the old "first `min`
/// eligible per group" pick — same answers as before.
fn pick_grouped(
    options_len: usize,
    groups: &[PickGroup],
    min_total: u8,
    zones: &[CardZone],
    zone_limits: &[PickZoneLimit],
) -> Option<Vec<usize>> {
    // Distinct in-range eligible pool in first-seen (group, eligible) order — deterministic.
    let mut pool: Vec<usize> = Vec::new();
    for g in groups {
        for &i in &g.eligible {
            if i < options_len && !pool.contains(&i) {
                pool.push(i);
            }
        }
    }
    // Requirement matching (Kuhn with per-group capacity = `min`).
    let req_cap: Vec<usize> = groups.iter().map(|g| g.min as usize).collect();
    let mut assigned: Vec<Vec<usize>> = vec![Vec::new(); groups.len()];
    for &card in &pool {
        let mut visited = vec![false; groups.len()];
        try_place(
            card,
            options_len,
            groups,
            &req_cap,
            &mut assigned,
            &mut visited,
        );
    }
    let mut chosen: BTreeSet<usize> = assigned.iter().flatten().copied().collect();
    let within_limits = |picked: &BTreeSet<usize>| {
        let indices: Vec<_> = picked.iter().copied().collect();
        zone_limits
            .iter()
            .all(|limit| limit.accepts(&indices, zones))
    };
    if !within_limits(&chosen) {
        return None;
    }
    // Top up to `min_total` (capped at the distinct eligible pool, mirroring the engine's
    // validator) without exceeding any group's `max` — extras land in a group with spare room,
    // on top of the requirement assignment above.
    let want_total = (min_total as usize).min(pool.len());
    'top_up: for (gi, g) in groups.iter().enumerate() {
        if chosen.len() >= want_total {
            break;
        }
        let cap = g.max as usize;
        let mut in_group = assigned.get(gi).map_or(0, |a| a.len());
        for &i in &g.eligible {
            if chosen.len() >= want_total {
                break 'top_up;
            }
            if in_group >= cap {
                break;
            }
            if i < options_len && chosen.insert(i) {
                if !within_limits(&chosen) {
                    chosen.remove(&i);
                    continue;
                }
                if let Some(a) = assigned.get_mut(gi) {
                    a.push(i);
                }
                in_group += 1;
            }
        }
    }
    if chosen.len() < want_total {
        return None;
    }
    Some(chosen.into_iter().collect())
}

/// One Kuhn augmentation step: place `card` into a group that lists it, relocating an earlier
/// occupant along an alternating path when every such group is at capacity. Deterministic
/// (group order, occupant order); each group is visited at most once per augmentation, which
/// bounds the recursion by the group count. The engine's `valid_grouped` holds grouped answers
/// to its own max-matching bar (`grouped_flow`, a min-cost-flow sibling of this routine
/// alongside the engine's `colors_can_all_differ`); this construction exists so the bot's
/// answers reach that bar.
fn try_place(
    card: usize,
    options_len: usize,
    groups: &[PickGroup],
    cap: &[usize],
    assigned: &mut Vec<Vec<usize>>,
    visited: &mut [bool],
) -> bool {
    if card >= options_len {
        return false;
    }
    for (gi, g) in groups.iter().enumerate() {
        if visited.get(gi).copied().unwrap_or(true) || !g.eligible.contains(&card) {
            continue;
        }
        if let Some(v) = visited.get_mut(gi) {
            *v = true;
        }
        let cap_g = cap.get(gi).copied().unwrap_or(0);
        if assigned.get(gi).map_or(0, |a| a.len()) < cap_g {
            if let Some(a) = assigned.get_mut(gi) {
                a.push(card);
            }
            return true;
        }
        let occupants: Vec<usize> = assigned.get(gi).cloned().unwrap_or_default();
        for o in occupants {
            if try_place(o, options_len, groups, cap, assigned, visited) {
                if let Some(a) = assigned.get_mut(gi)
                    && let Some(slot) = a.iter().position(|&x| x == o).and_then(|p| a.get_mut(p))
                {
                    *slot = card;
                }
                return true;
            }
        }
    }
    false
}

/// In-place Fisher–Yates shuffle driven by `rng` (only `swap`s valid indices — panic-free).
/// Shared with `determinize` — the one shuffle implementation in this crate.
pub(crate) fn shuffle<T>(v: &mut [T], rng: &mut SplitMix64) {
    let n = v.len();
    for i in (1..n).rev() {
        let j = rng.below(i + 1);
        v.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn card_sum_answer_honors_count_and_zero_cost_cards() {
        let mut kind = DecisionKind::ChooseCardsSumCapped {
            options: vec!["A".into(), "B".into(), "C".into()],
            values: vec![3, 0, 5],
            min_total: 8,
            cap: 8,
            min_count: 3,
            max_count: Some(3),
            axis: engine_core::SumAxis::PrintedPlayCost,
            zones: vec![],
            owners: vec![],
            locations: vec![],
            piles: vec![],
            positions: vec![],
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut SplitMix64::seeded(0), None),
            Some(Answer::Indices(vec![0, 1, 2]))
        );
        if let DecisionKind::ChooseCardsSumCapped {
            min_count,
            max_count,
            ..
        } = &mut kind
        {
            *min_count = 1;
            *max_count = Some(1);
        }
        assert_eq!(
            construct_answer(&kind, &[], &mut SplitMix64::seeded(0), None),
            None
        );
    }

    #[test]
    fn exact_card_sum_finds_non_greedy_payment_and_never_returns_short_payment() {
        let mut kind = DecisionKind::ChooseCardsSumCapped {
            options: vec!["A".into(), "B".into(), "C".into()],
            values: vec![8, 6, 3],
            min_total: 9,
            cap: 9,
            min_count: 0,
            max_count: None,
            owners: Vec::new(),
            locations: Vec::new(),
            axis: engine_core::SumAxis::Level,
            piles: vec![],
            positions: vec![],
            zones: vec![],
        };
        for seed in 0..20 {
            assert_eq!(
                construct_answer(&kind, &[], &mut SplitMix64::seeded(seed), None),
                Some(Answer::Indices(vec![1, 2]))
            );
        }
        if let DecisionKind::ChooseCardsSumCapped { values, .. } = &mut kind {
            *values = vec![8, 6, 4];
        }
        assert_eq!(
            construct_answer(&kind, &[], &mut SplitMix64::seeded(0), None),
            None
        );
    }

    #[test]
    fn source_payment_answers_keep_original_indices_and_never_pick_protected_cards() {
        let mut decision = engine_core::Decision {
            chooser: 0,
            kind: DecisionKind::ChooseCards {
                options: vec!["X".into(), "A".into(), "B".into()],
                min: 2,
                max: 2,
                allow_none: false,
                name_keys: Vec::new(),
                locations: Vec::new(),
                zones: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
            },
            prompt: engine_core::DecisionPrompt::system(engine_core::PickIntent::Choose),
        };
        decision.prompt.untrashable_options = vec![0];
        for seed in 0..20 {
            let Some(Answer::Indices(mut indices)) =
                construct_decision_answer(&decision, &mut SplitMix64::seeded(seed), None)
            else {
                panic!("expected legal answer")
            };
            indices.sort_unstable();
            assert_eq!(indices, vec![1, 2]);
        }
    }

    use super::*;
    use engine_core::NoEffectReason;

    struct HighIid; // prefers larger iids
    impl Scorer for HighIid {
        fn iid_score(&self, iid: Iid) -> i64 {
            iid as i64
        }
    }

    #[test]
    fn grouped_finite_zone_caps_skip_forbidden_sources_and_span_groups() {
        let kind = DecisionKind::ChooseGrouped {
            options: vec!["U1".into(), "U2".into(), "T".into(), "H".into()],
            groups: vec![
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("one")),
                    eligible: vec![0, 2],
                    min: 0,
                    max: 1,
                },
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("two")),
                    eligible: vec![1, 3],
                    min: 0,
                    max: 1,
                },
            ],
            zones: vec![
                CardZone::UnderTamer,
                CardZone::UnderTamer,
                CardZone::Trash,
                CardZone::Hand,
            ],
            locations: Vec::new(),
            zone_limits: vec![
                PickZoneLimit {
                    zone: CardZone::UnderTamer,
                    max: 1,
                },
                PickZoneLimit {
                    zone: CardZone::Trash,
                    max: 0,
                },
            ],
            min_total: 2,
            combos: Vec::new(),
            color_sets: Vec::new(),
            headings_always: false,
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![0, 3]))
        );
    }

    fn rng() -> SplitMix64 {
        SplitMix64::seeded(123)
    }

    // An unsatisfiable group (min 1, zero eligible — the "add as many as possible" shape
    // with one criterion absent) is legally SKIPPED, mirroring the engine validator's
    // `min.min(eligible.len())` clamp. Reverting the clamp in `pick_grouped` → None → fail.
    #[test]
    fn grouped_with_empty_group_skips_it_and_fills_the_rest() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into(), "B".into(), "C".into()],
            groups: vec![
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "present",
                    )),
                    eligible: vec![2],
                    min: 1,
                    max: 1,
                },
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "absent",
                    )),
                    eligible: vec![],
                    min: 1,
                    max: 1,
                },
            ],
            zones: vec![],
            min_total: 0,
            combos: vec![],
            color_sets: vec![],
            headings_always: false,
            allow_none: false,
        };
        let a = construct_answer(&kind, &[], &mut rng(), None)
            .expect("skippable group must not strand");
        assert_eq!(
            a,
            Answer::Indices(vec![2]),
            "the present group is still filled"
        );
    }

    // A "different colors" grouped pick — the min_total top-up would take BOTH
    // mono-red candidates, and the colour filter must drop the clashing second pick so the
    // deterministic answer never assembles an illegal same-colour pair. (Remove the filter
    // and this returns [0, 1] — red.)
    #[test]
    fn grouped_color_sets_drop_a_same_mono_color_pick() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into(), "B".into()],
            groups: vec![PickGroup {
                label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("g")),
                eligible: vec![0, 1],
                min: 0,
                max: 2,
            }],
            zones: vec![],
            min_total: 2,
            combos: vec![],
            color_sets: vec![vec![engine_core::Color::Red], vec![engine_core::Color::Red]],
            headings_always: false,
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![0])),
            "only one of two same-mono-colour picks survives the filter"
        );
    }

    // The merged reveal window — the greedy fill must respect the window's
    // unconditional cross-role exclusivity (a card an earlier role took is dropped from every
    // later role's pool, so a drained mandatory role legally answers empty). Revert the
    // `!taken.contains` filter in the ChooseRevealedRoles arm → role B re-takes index 0 → fail.
    #[test]
    fn revealed_roles_fill_is_disjoint_and_drains_gracefully() {
        let role = |eligible: Vec<usize>| engine_core::RevealRole {
            label: engine_core::PromptText::uniform("r"),
            groups: vec![PickGroup {
                label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("g")),
                eligible,
                min: 1,
                max: 1,
            }],
        };
        let kind = DecisionKind::ChooseRevealedRoles {
            optional: false,
            options: vec!["A".into(), "B".into(), "C".into()],
            // Role A can only take 0; role B prefers 0 too but must fall to 1.
            roles: vec![role(vec![0]), role(vec![0, 1])],
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::RoleIndices(vec![vec![0], vec![1]]))
        );
        // Both roles want the ONE card: the later role is drained and answers empty —
        // exactly the answer the engine's `valid_roles` accepts.
        let kind = DecisionKind::ChooseRevealedRoles {
            optional: false,
            options: vec!["A".into()],
            roles: vec![role(vec![0]), role(vec![0])],
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::RoleIndices(vec![vec![0], vec![]]))
        );
    }

    #[test]
    fn choose_digimon_picks_min_and_honours_scorer() {
        let kind = DecisionKind::ChooseDigimon {
            options: vec![10, 20, 30],
            min: 1,
            max: 2,
            allow_none: false,
        };
        let a = construct_answer(&kind, &[], &mut rng(), Some(&HighIid)).expect("legal");
        assert_eq!(a, Answer::Iids(vec![30]), "scorer prefers the largest iid");
    }

    // The engine LISTS candidates it has proved inert instead of hiding them, so a
    // ranked search skips them when choosing a target,
    // and ranking by DP alone was complete. A ＜De-Digivolve＞ spent on the one target it cannot
    // move is the loss this prevents. (Drop the `inert` tier from `pick_iids`'s sort key and the
    // first assertion takes iid 30 — the highest-scoring option, warning and all.)
    #[test]
    fn choose_digimon_avoids_a_candidate_the_engine_marked_no_effect() {
        let warn = |option: usize, reason| ChoiceWarning {
            blocked: None,
            source_zone: None,
            option: Some(option),
            kind: WarningKind::NoEffect(reason),
            card: None,
        };
        let kind = DecisionKind::ChooseDigimon {
            options: vec![10, 20, 30],
            min: 1,
            max: 1,
            allow_none: false,
        };
        // The best-scoring option is inert; the next best real one is taken instead.
        let a = construct_answer(
            &kind,
            &[warn(2, NoEffectReason::Immune)],
            &mut rng(),
            Some(&HighIid),
        )
        .expect("legal");
        assert_eq!(
            a,
            Answer::Iids(vec![20]),
            "spends the effect on a real target"
        );

        // Every candidate inert: §15-15-5 keeps the pick mandatory and the engine asks it on
        // purpose, so the bot still answers (highest-scoring of a bad lot) rather than stranding
        // the drive on `None`.
        let all_dead = [
            warn(0, NoEffectReason::NothingToPeel),
            warn(1, NoEffectReason::BelowFloor),
            warn(2, NoEffectReason::Immune),
        ];
        assert_eq!(
            construct_answer(&kind, &all_dead, &mut rng(), Some(&HighIid)),
            Some(Answer::Iids(vec![30])),
            "an all-inert window is still answered"
        );

        // The two whole-run warnings are about a card nobody is choosing — they must not demote
        // the candidate that happens to share an option index.
        let not_about_the_pick = [
            ChoiceWarning {
                blocked: None,
                source_zone: None,
                option: Some(2),
                kind: WarningKind::SourceLeaves,
                card: None,
            },
            ChoiceWarning {
                blocked: None,
                source_zone: None,
                option: Some(2),
                kind: WarningKind::EnteredDies,
                card: None,
            },
        ];
        assert_eq!(
            construct_answer(&kind, &not_about_the_pick, &mut rng(), Some(&HighIid)),
            Some(Answer::Iids(vec![30])),
            "only a NoEffect mark demotes a candidate"
        );
    }

    #[test]
    fn choose_digimon_empty_with_min_zero_declines() {
        let kind = DecisionKind::ChooseDigimon {
            options: vec![],
            min: 0,
            max: 2,
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Iids(vec![]))
        );
    }

    #[test]
    fn choose_digimon_empty_with_min_one_is_unsatisfiable() {
        let kind = DecisionKind::ChooseDigimon {
            options: vec![],
            min: 1,
            max: 1,
            allow_none: false,
        };
        assert_eq!(construct_answer(&kind, &[], &mut rng(), None), None);
    }

    #[test]
    fn sum_capped_requires_a_feasible_nonempty_selection() {
        for axis in [
            engine_core::SumAxis::Dp,
            engine_core::SumAxis::PrintedPlayCost,
            engine_core::SumAxis::Level,
        ] {
            for (values, cap, expected) in [
                (vec![1000, 2000, 3000], 5000, Some(vec![1])),
                (vec![0, 8, 10], 0, Some(vec![1])),
                (vec![8, 10, 12], 7, None),
                (vec![-2, -2, 10], -3, Some(vec![1, 2])),
            ] {
                let kind = DecisionKind::ChooseDigimonSumCapped {
                    options: vec![1, 2, 3],
                    values,
                    dp_cap: cap,
                    axis,
                };
                assert_eq!(
                    construct_answer(&kind, &[], &mut rng(), None),
                    expected.map(Answer::Iids)
                );
            }
        }
    }

    #[test]
    fn choose_cards_picks_a_legal_count_in_range() {
        let kind = DecisionKind::ChooseCards {
            locations: Vec::new(),
            hidden: Vec::new(),
            piles: Vec::new(),
            positions: Vec::new(),
            options: vec!["A".into(), "B".into(), "C".into()],
            min: 2,
            max: 3,
            zones: Vec::new(),
            name_keys: Vec::new(),
            allow_none: false,
        };
        match construct_answer(&kind, &[], &mut rng(), None).expect("legal") {
            Answer::Indices(idx) => {
                assert!((2..=3).contains(&idx.len()), "count within [min, max]");
                assert!(idx.iter().all(|&i| i < 3));
                assert!(idx.windows(2).all(|w| w[0] < w[1]), "sorted ascending");
            }
            other => panic!("expected Indices, got {other:?}"),
        }
    }

    // The random path must EXPLORE a min-0 optional pick, not structurally decline it —
    // taking exactly `min` made every optional effect (the defender-side redirect, "you may
    // trash up to N"…) dead for the random bot and the fuzz driver. Deterministic per seed;
    // across a seed sweep both branches must appear.
    #[test]
    fn optional_fixed_count_never_emits_partial_payment() {
        let kinds = [
            DecisionKind::ChooseDigimon {
                options: vec![1, 2, 3],
                min: 2,
                max: 2,
                allow_none: true,
            },
            DecisionKind::ChooseCards {
                locations: Vec::new(),
                options: vec!["A".into(), "B".into(), "C".into()],
                min: 2,
                max: 2,
                allow_none: true,
                zones: vec![],
                name_keys: vec![],
                hidden: vec![],
                piles: vec![],
                positions: vec![],
            },
            DecisionKind::ChooseGrouped {
                options: vec!["A".into(), "B".into()],
                allow_none: true,
                groups: vec![
                    PickGroup {
                        label: engine_core::GroupLabel::Key(engine_core::GroupKey::DnaTarget),
                        eligible: vec![0],
                        min: 1,
                        max: 1,
                    },
                    PickGroup {
                        label: engine_core::GroupLabel::Key(engine_core::GroupKey::DnaMaterials),
                        eligible: vec![1],
                        min: 1,
                        max: 1,
                    },
                ],
                locations: vec![],
                zones: vec![],
                zone_limits: vec![],
                min_total: 2,
                combos: vec![],
                color_sets: vec![],
                headings_always: false,
            },
        ];
        for kind in kinds {
            let mut counts = BTreeSet::new();
            for seed in 0..64 {
                let mut rng = SplitMix64::seeded(seed);
                let count =
                    match construct_answer(&kind, &[], &mut rng, None).expect("legal answer") {
                        Answer::Iids(v) => v.len(),
                        Answer::Indices(v) => v.len(),
                        other => panic!("unexpected {other:?}"),
                    };
                assert!(count == 0 || count == 2);
                counts.insert(count);
            }
            assert_eq!(
                counts,
                BTreeSet::from([0, 2]),
                "both decline and full selection are reachable"
            );
        }
    }

    #[test]
    fn random_min_zero_pick_explores_both_branches() {
        let kind = DecisionKind::ChooseDigimon {
            options: vec![10, 20],
            min: 0,
            max: 1,
            allow_none: false,
        };
        let mut took = 0;
        let mut declined = 0;
        for seed in 0..16 {
            let mut r = SplitMix64::seeded(seed);
            match construct_answer(&kind, &[], &mut r, None) {
                Some(Answer::Iids(ids)) if ids.is_empty() => declined += 1,
                Some(Answer::Iids(ids)) => {
                    assert_eq!(ids.len(), 1, "max caps the take");
                    took += 1;
                }
                other => panic!("expected Iids, got {other:?}"),
            }
        }
        assert!(took > 0, "the pick branch must be reachable");
        assert!(declined > 0, "declining stays a sampled outcome");
    }

    #[test]
    fn choose_cards_empty_min_zero_declines() {
        let kind = DecisionKind::ChooseCards {
            locations: Vec::new(),
            hidden: Vec::new(),
            piles: Vec::new(),
            positions: Vec::new(),
            options: vec![],
            min: 0,
            max: 1,
            zones: Vec::new(),
            name_keys: Vec::new(),
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![]))
        );
    }

    #[test]
    fn grouped_satisfies_each_group_min_and_dedups() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into(), "B".into(), "C".into(), "D".into()],
            groups: vec![
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("g1")),
                    eligible: vec![0, 1],
                    min: 1,
                    max: 1,
                },
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("g2")),
                    eligible: vec![2, 3],
                    min: 1,
                    max: 1,
                },
            ],
            zones: Vec::new(),
            combos: Vec::new(),
            color_sets: Vec::new(),
            headings_always: false,
            min_total: 0,
            allow_none: false,
        };
        match construct_answer(&kind, &[], &mut rng(), None).expect("legal") {
            Answer::Indices(idx) => {
                assert_eq!(idx, vec![0, 2], "first eligible of each group");
            }
            other => panic!("expected Indices, got {other:?}"),
        }
    }

    // "min 2 but only 1 eligible" is NOT unsatisfiable: the engine validator clamps a
    // group's bounds to its eligible pool (add as many as possible), so the one eligible
    // card is the exact legal answer — treating this as None stranded the bot.
    #[test]
    fn grouped_min_above_eligible_clamps_and_answers() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into()],
            groups: vec![PickGroup {
                label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("g")),
                eligible: vec![0],
                min: 2, // clamped to the 1 eligible
                max: 2,
            }],
            zones: Vec::new(),
            combos: Vec::new(),
            color_sets: Vec::new(),
            headings_always: false,
            min_total: 0,
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![0]))
        );
    }

    // Every per-group min is 0 but `min_total` demands one pick overall (the DigiXros
    // material pick) — the answer must top up instead of returning the empty set (which the
    // engine's validator would reject, dead-ending the drive).
    #[test]
    fn grouped_min_total_tops_up_past_zero_mins() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into(), "B".into()],
            groups: vec![
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "group1",
                    )),
                    eligible: vec![0],
                    min: 0,
                    max: 1,
                },
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "group2",
                    )),
                    eligible: vec![1],
                    min: 0,
                    max: 1,
                },
            ],
            zones: Vec::new(),
            combos: Vec::new(),
            color_sets: Vec::new(),
            headings_always: false,
            min_total: 1,
            allow_none: false,
        };
        match construct_answer(&kind, &[], &mut rng(), None).expect("legal") {
            Answer::Indices(idx) => {
                assert_eq!(idx, vec![0], "greedy top-up fills the first slot");
            }
            other => panic!("expected Indices, got {other:?}"),
        }
    }

    // The top-up respects each group's `max` — with group1 capped at 1 and min_total 2,
    // the second pick must come from group2.
    #[test]
    fn grouped_min_total_respects_group_max() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into(), "A2".into(), "B".into()],
            groups: vec![
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "group1",
                    )),
                    eligible: vec![0, 1],
                    min: 0,
                    max: 1,
                },
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "group2",
                    )),
                    eligible: vec![2],
                    min: 0,
                    max: 1,
                },
            ],
            zones: Vec::new(),
            combos: Vec::new(),
            color_sets: Vec::new(),
            headings_always: false,
            min_total: 2,
            allow_none: false,
        };
        match construct_answer(&kind, &[], &mut rng(), None).expect("legal") {
            Answer::Indices(idx) => {
                assert_eq!(
                    idx,
                    vec![0, 2],
                    "one per group, never two from a max-1 group"
                );
            }
            other => panic!("expected Indices, got {other:?}"),
        }
    }

    // The declaration's DIRECTION comes from the engine, not from a single global
    // default. Revert the sense match to a bare `min` and the ＜De-Digivolve＞ case reddens.
    #[test]
    fn choose_number_follows_the_declared_sense() {
        let at = |sense| DecisionKind::ChooseNumber {
            min: 1,
            max: 4,
            sense,
        };
        assert_eq!(
            construct_answer(&at(NumberSense::AgainstOpponent), &[], &mut rng(), None),
            Some(Answer::Number(4)),
            "＜De-Digivolve x＞ is spent on the opponent — peel the most the board allows"
        );
        for conservative in [
            NumberSense::SelfCost,
            NumberSense::Tradeoff,
            NumberSense::Position,
        ] {
            assert_eq!(
                construct_answer(&at(conservative), &[], &mut rng(), None),
                Some(Answer::Number(1)),
                "{conservative:?}: nothing here says more is better, so stay at the floor"
            );
        }
    }

    #[test]
    fn choose_mode_is_in_range() {
        let kind = DecisionKind::ChooseMode {
            labels: ["nothing", "hatch", "move"]
                .map(engine_core::PromptText::uniform)
                .to_vec(),
            target_iids: Vec::new(),
            decline: None,
        };
        for _ in 0..50 {
            match construct_answer(&kind, &[], &mut rng(), None).expect("legal") {
                Answer::Number(n) => assert!((0..3).contains(&n)),
                other => panic!("expected Number, got {other:?}"),
            }
        }
    }

    #[test]
    fn choose_mode_empty_is_none() {
        let kind = DecisionKind::ChooseMode {
            labels: vec![],
            target_iids: Vec::new(),
            decline: None,
        };
        assert_eq!(construct_answer(&kind, &[], &mut rng(), None), None);
    }

    #[test]
    fn yes_no_declines_by_default() {
        assert_eq!(
            construct_answer(&DecisionKind::YesNo, &[], &mut rng(), None),
            Some(Answer::Bool(false))
        );
    }

    #[test]
    fn choose_cards_with_name_keys_picks_distinct_names() {
        // Same-name copies present — the bot must take one card per name key,
        // never a duplicate pair (the engine rejects it and the deterministic strategy
        // would re-produce it forever).
        let kind = DecisionKind::ChooseCards {
            locations: Vec::new(),
            hidden: Vec::new(),
            piles: Vec::new(),
            positions: Vec::new(),
            options: vec!["A1".into(), "A2".into(), "B1".into()],
            min: 2,
            max: 2,
            zones: Vec::new(),
            name_keys: vec!["Partmon A".into(), "Partmon A".into(), "Partmon B".into()],
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![0, 2])),
            "first card of each distinct name, skipping the same-name copy"
        );
    }

    // Overlapping mandatory groups: option 0 is eligible for BOTH, option 1 only for the
    // first. The engine validates against the max requirement matching (one card per slot),
    // so the bot must answer {0, 1} — the old per-group greedy took 0 for the first group
    // and stranded on the second with `None`.
    #[test]
    fn grouped_overlap_fills_the_max_matching() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into(), "B".into(), "C".into()],
            groups: vec![
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("first")),
                    eligible: vec![0, 1],
                    min: 1,
                    max: 1,
                },
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "second",
                    )),
                    eligible: vec![0],
                    min: 1,
                    max: 1,
                },
            ],
            zones: vec![],
            min_total: 0,
            combos: vec![],
            color_sets: vec![],
            headings_always: false,
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![0, 1])),
            "the shared card fills one slot, the exclusive card the other"
        );
    }

    // A single shared candidate serving two mandatory groups: it can only be added once —
    // the bot must answer it (not `None`, which stranded the drive here before).
    #[test]
    fn grouped_overlap_single_shared_card_does_not_strand() {
        let kind = DecisionKind::ChooseGrouped {
            locations: Vec::new(),
            zone_limits: Vec::new(),
            options: vec!["A".into(), "B".into()],
            groups: vec![
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform("first")),
                    eligible: vec![0],
                    min: 1,
                    max: 1,
                },
                PickGroup {
                    label: engine_core::GroupLabel::Text(engine_core::PromptText::uniform(
                        "second",
                    )),
                    eligible: vec![0],
                    min: 1,
                    max: 1,
                },
            ],
            zones: vec![],
            min_total: 0,
            combos: vec![],
            color_sets: vec![],
            headings_always: false,
            allow_none: false,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![0])),
            "one card, one add — the tie-break shape"
        );
    }
    #[test]
    fn material_selection_and_order_use_the_engine_constraints() {
        let constraints = engine_core::MaterialConstraints {
            eligible: vec![vec![0, 1], vec![0], vec![]],
            capacities: vec![1, 1],
            wildcards: vec![2],
            conflicts: vec![],
            limits: vec![],
        };
        let kind = DecisionKind::ChooseMaterials {
            options: vec!["BT10-061".into(), "BT7-058".into(), "BT6-009".into()],
            zones: vec![],
            locations: vec![],
            requirements: vec![],
            constraints: constraints.clone(),
            min: 1,
            optional: false,
            preview: None,
        };
        let Some(Answer::Indices(selected)) = construct_answer(&kind, &[], &mut rng(), None) else {
            panic!("the material decision has a legal answer");
        };
        assert_eq!(selected, [0, 1]);
        let kind = DecisionKind::OrderCards {
            options: vec![],
            zones: vec![],
            locations: vec![],
            constraints,
            selected,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![1, 0]))
        );
    }
    #[test]
    fn assembly_never_gets_stuck_on_a_partial_greedy_selection() {
        let mut kind = DecisionKind::ChooseMaterials {
            options: vec!["a".into(), "b".into(), "c".into()],
            zones: vec![],
            locations: vec![],
            requirements: vec![],
            constraints: engine_core::MaterialConstraints {
                eligible: vec![vec![0], vec![0], vec![1]],
                capacities: vec![1, 1],
                wildcards: vec![],
                conflicts: vec![[0, 2]],
                limits: vec![],
            },
            min: 2,
            optional: true,
            preview: None,
        };
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![1, 2]))
        );
        if let DecisionKind::ChooseMaterials { constraints, .. } = &mut kind {
            constraints.conflicts.push([1, 2]);
        }
        assert_eq!(
            construct_answer(&kind, &[], &mut rng(), None),
            Some(Answer::Indices(vec![]))
        );
    }
}
