use crate::*;
use serde::{Deserialize, Serialize};

/// A live negative contribution. Only presentation consumes this projection.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DpReduction {
    pub source: CardId,
    pub source_owner: Pid,
    pub effect_ref: Option<EffectRef>,
    pub invoked_from: Option<CardId>,
    pub when: Option<When>,
    pub inherited: bool,
    pub link: bool,
    pub granted: bool,
    pub persistent_index: Option<usize>,
    pub delta: i32,
    pub count: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DpExplanation {
    pub card: CardRef,
    pub before: i32,
    pub after: i32,
    pub reductions: Vec<DpReduction>,
}

pub(in crate::internals) fn dp_explanation(
    board: Board<'_>,
    registry: &Registry,
    iid: Iid,
) -> DpExplanation {
    let mut reductions: Vec<DpReduction> = Vec::new();
    for item in crate::state::live_dp_reductions(board, registry, iid) {
        let same = reductions.iter_mut().find(|r| {
            (item.effect_ref.is_some() || item.persistent_index.is_some())
                && r.source == item.source
                && r.source_owner == item.source_owner
                && r.effect_ref == item.effect_ref
                && r.invoked_from == item.invoked_from
                && r.inherited == item.inherited
                && r.link == item.link
                && r.granted == item.granted
                && r.persistent_index == item.persistent_index
        });
        if let Some(same) = same {
            if same.when != item.when {
                same.when = None;
            }
            match (
                same.delta.checked_add(item.delta),
                same.count.checked_add(item.count),
            ) {
                (Some(delta), Some(count)) => {
                    same.delta = delta;
                    same.count = count;
                }
                _ => board.reject_persistent_output(iid),
            }
        } else {
            reductions.push(item);
        }
    }
    let printed = board
        .live_field_top(registry, iid)
        .and_then(|c| c.printed_dp().raw());
    let mut mods = board.modifiers(registry, iid);
    let after = board.dp_from_modifiers(iid, printed, &mods).unwrap_or(0);
    mods.retain(|m| !matches!(m, Modifier::Dp(delta) if *delta < 0));
    let before = board.dp_from_modifiers(iid, printed, &mods).unwrap_or(0);
    DpExplanation {
        card: CardRef {
            iid: Some(iid),
            card: crate::state::field_instance(board.raw(), iid).and_then(|i| i.top().cloned()),
        },
        before,
        after,
        reductions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_dependency_dp_explanation_rejects_unrepresentable_group_totals() {
        static NORMAL: CardDef = CardDef {
            number: "T-NORMAL-DP-CAUSE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Dp(-1000), Modifier::Dp(-1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        static LARGE: CardDef = CardDef {
            number: "T-LARGE-DP-CAUSE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Dp(i32::MIN), Modifier::Dp(i32::MIN)],
                },
            }],
            ..CardDef::EMPTY
        };
        for (card, large) in [(&NORMAL, false), (&LARGE, true)] {
            let registry = Registry::new(vec![card]);
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(80, vec![card.number.into()]));
            let before = serde_json::to_value(&game).unwrap();
            let restored: Game = serde_json::from_value(before.clone()).unwrap();
            for snapshot in [&game, &restored] {
                for viewer in [0, 1] {
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                        Ok(CardNumber::new(if large { 0 } else { 3000 }))
                    );
                    let result = query_board(snapshot, viewer, |board| {
                        dp_explanation(board, &registry, 80)
                    });
                    if large {
                        assert_eq!(
                            result,
                            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
                        );
                    } else {
                        let result = result.unwrap();
                        assert_eq!((result.before, result.after), (5000, 3000));
                        assert_eq!(result.reductions.len(), 1);
                        assert_eq!(
                            (result.reductions[0].delta, result.reductions[0].count),
                            (-2000, 2)
                        );
                    }
                }
                assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
            }
        }
    }
}
