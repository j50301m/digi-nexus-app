//! Card-rule scenarios submit concrete choices; optional envelopes are added at the boundary.
//! Protocol tests use Engine::resume directly; this driver never fabricates a decision.
use crate::{Answer, DecisionKind, Engine, StepResult};

#[track_caller]
fn answer(engine: &mut Engine<'_>, requested: Answer) -> StepResult {
    let Some(decision) = engine.decision() else {
        return engine.resume(requested);
    };
    let kind = &decision.kind;
    if let DecisionKind::Optional { selection } = kind {
        let answer = match requested {
            Answer::Optional(_) => requested,
            Answer::Bool(false) => Answer::Optional(None),
            Answer::Bool(true)
                if !matches!(**selection, DecisionKind::Confirm | DecisionKind::YesNo) =>
            {
                panic!(
                    "submit a concrete selection instead of a separate acceptance: {selection:?}"
                )
            }
            chosen => Answer::Optional(Some(Box::new(chosen))),
        };
        return engine.resume(answer);
    }
    engine.resume(requested)
}

pub trait CardTestChoices {
    #[track_caller]
    fn answer_choice(&mut self, requested: Answer) -> StepResult;
}

impl CardTestChoices for Engine<'_> {
    #[track_caller]
    fn answer_choice(&mut self, requested: Answer) -> StepResult {
        answer(self, requested)
    }
}

/// Observe the optional action before dispatching its card/target selection.
pub fn has_offered_selection(engine: &Engine<'_>) -> bool {
    engine.decision().is_some_and(|question| {
        matches!(question.kind, DecisionKind::Optional { .. })
            && !matches!(
                question.kind.selection_kind(),
                DecisionKind::Confirm | DecisionKind::YesNo
            )
    })
}

/// A scenario that accepts an arbitrary complete set still submits a concrete answer.
pub(crate) fn first_complete_selection(kind: &DecisionKind) -> Answer {
    match kind.selection_kind() {
        DecisionKind::ChooseMaterials {
            constraints, min, ..
        } => Answer::Indices(
            constraints
                .complete_selection(&[], *min)
                .expect("a complete offered material set"),
        ),
        DecisionKind::ChooseGrouped {
            options,
            groups,
            min_total,
            combos,
            color_sets,
            zones,
            zone_limits,
            ..
        } => {
            let valid = |indices: &[usize]| {
                crate::ctx::valid_grouped(
                    indices,
                    groups,
                    options.len(),
                    *min_total,
                    combos,
                    color_sets,
                ) && zone_limits
                    .iter()
                    .all(|limit| limit.accepts(indices, zones))
            };
            if let Some(indices) = combos.iter().find(|indices| valid(indices)) {
                return Answer::Indices(indices.clone());
            }
            fn search(
                start: usize,
                len: usize,
                count: usize,
                indices: &mut Vec<usize>,
                valid: &impl Fn(&[usize]) -> bool,
            ) -> Option<Vec<usize>> {
                if indices.len() == count {
                    return valid(indices).then(|| indices.clone());
                }
                for index in start..len {
                    indices.push(index);
                    if let Some(result) = search(index + 1, len, count, indices, valid) {
                        return Some(result);
                    }
                    indices.pop();
                }
                None
            }
            for count in usize::from(*min_total)
                ..=groups
                    .iter()
                    .map(|g| usize::from(g.max))
                    .sum::<usize>()
                    .min(options.len())
            {
                if let Some(indices) = search(0, options.len(), count, &mut Vec::new(), &valid) {
                    return Answer::Indices(indices);
                }
            }
            panic!("no complete offered group: {kind:?}")
        }
        DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
        DecisionKind::ChooseCards {
            options,
            min,
            max,
            name_keys,
            ..
        } => {
            if *max == 0 {
                return Answer::Indices(Vec::new());
            }
            let mut chosen = Vec::new();
            let mut names = Vec::new();
            for index in 0..options.len() {
                if let Some(name) = name_keys.get(index) {
                    if names.contains(name) {
                        continue;
                    }
                    names.push(name.clone());
                }
                chosen.push(index);
                if chosen.len() == usize::from((*min).max(1).min(*max)) {
                    break;
                }
            }
            Answer::Indices(chosen)
        }
        DecisionKind::ChooseDigimon {
            options, min, max, ..
        } => Answer::Iids(
            options
                .iter()
                .copied()
                .take(usize::from((*min).max(1).min(*max)))
                .collect(),
        ),
        DecisionKind::ChooseMode { .. } => Answer::Number(0),
        DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
        DecisionKind::DeclareLoopCount => Answer::LoopCount("0".into()),
        other => panic!("scenario must name this selection: {other:?}"),
    }
}
