//! [Fujitsumon]（フジツモン） Token — created by EX5-058 Octomon:
//!   "play 1 [Fujitsumon] Token … (Digimon/Purple/3000 DP/"[All Turns] This Digimon can't unsuspend.
//!    [On Deletion] Trash 1 card in your hand.")"
//! Digimon / Purple / DP 3000 / no printed level or play cost (token stats only).
//!
//! Q&A references: Q3651.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_fujitsumontoken::TRASH_PICK;

/// `[On Deletion]`: the token controller trashes 1 card from their own hand (mandatory; no-op with an
/// empty hand).
fn on_deletion_trash_own_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.own_hand().is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(&idx) = ctx
        .pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &TRASH_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: p,
        indices: vec![idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-FujitsumonToken",
    name: "フジツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    dp: CardNumber::new(3000),
    token: true,
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Trash 1 card in your hand.",
            "【消滅時】自分の手札を1枚破棄する。",
            "【消滅時】廢除我方手牌1張。",
            "【消灭时】丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_trash_own_hand(ctx),
        },
    )],
    // [All Turns] This Digimon can't unsuspend.
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Unsuspend)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn token_registry_lookup() {
        let reg = Registry::new(vec![&CARD]);
        assert!(reg.get("EX5-FujitsumonToken").is_some());
    }

    // [All Turns] the token can't unsuspend — the restriction is live on both turns.
    #[test]
    fn cant_unsuspend_all_turns() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[1]
            .battle
            .push(inst(1, &["EX5-FujitsumonToken"], true));
        for turn in [0, 1] {
            g.turn = turn;
            assert!(
                crate::collect_modifiers(&g, &reg, 1)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "can't unsuspend regardless of whose turn it is"
            );
        }
    }

    // [On Deletion]: when the token leaves the field, its controller trashes 1 card from their hand.
    #[test]
    fn on_deletion_trashes_controllers_hand() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // p0 deletes p1's token; p1 (the token controller) trashes 1 of their own hand cards.
        g.players[0].battle.push(inst(1, &["T-DEL"], false));
        g.players[1]
            .battle
            .push(inst(2, &["EX5-FujitsumonToken"], true));
        g.players[1].hand = vec!["T-DEL".into(), "T-DEL".into()];
        let hand_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "token left the game"
        );
        assert_eq!(
            c.players[1].hand.len(),
            hand_before - 1,
            "the token controller trashed 1 of their own hand cards on deletion"
        );
    }
}
