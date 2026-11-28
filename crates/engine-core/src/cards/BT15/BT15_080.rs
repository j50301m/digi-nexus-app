//! BT15-080 VenomMyotismon（ヴェノムヴァンデモン） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / digivolve Purple 4 from
//!   Lv.5 / Mega / Virus / [Dark Animal].
//! Effect: ＜Blocker＞
//!         [On Play] [When Digivolving] [On Deletion] Delete 1 of your opponent's level 5 or lower
//!           Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Blocker＞: printed `Property::Blocker`.
//! - effect[0]/[1]/[2] the SAME body on all three timings (`[On Play]` + `[When Digivolving]` +
//!   `[On Deletion]`): delete 1 of the opponent's level-5-or-lower Digimon (forced pick when any
//!   eligible exists, `Filter::opponent_digimon().max_level(5)`). "Level 5 or lower" reads the printed
//!   top level; a no-level card (§2-9) never qualifies (it has no level ≤ 5).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_080::DELETE_PICK;

fn delete_lv5_or_lower(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete { iid: target }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-080",
    name: "ヴェノムヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1, 2],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving] [On Deletion]",
            "【登場時】【進化時】【消滅時】",
            "【登場時】【進化時】【消滅時】",
            "【登场时】【进化时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] [On Deletion] Delete 1 of your opponent's level 5 or lower Digimon.",
            "【登場時】【進化時】【消滅時】Lv.5以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】【消滅時】消滅對方1隻Lv.5以下的數碼寶貝。",
            "【登场时】【进化时】【消灭时】消灭对方1只等级不高于Lv.5的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lv5_or_lower(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lv5_or_lower(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lv5_or_lower(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LV5: CardDef = CardDef {
        number: "T-O5",
        name: "OppLv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000), // ≤ Lv.5 → deletable
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LV6: CardDef = CardDef {
        number: "T-O6",
        name: "OppLv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000), // Lv.6 → NOT deletable
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-080"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [On Play]: delete a Lv≤5 opponent Digimon; a Lv.6 is not a legal target.
    #[test]
    fn on_play_deletes_lv5_or_lower_only() {
        let reg = Registry::new(vec![&CARD, &OPP_LV5, &OPP_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-080".into()];
        g.players[1].battle.push(inst(10, &["T-O5"])); // Lv.5 → targetable
        g.players[1].battle.push(inst(11, &["T-O6"])); // Lv.6 → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the Lv≤5 opponent is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 opponent survives"
        );
    }

    // [When Digivolving]: the same delete fires when VenomMyotismon digivolves onto a source.
    #[test]
    fn when_digivolving_deletes_lv5_or_lower() {
        static SOURCE: CardDef = CardDef {
            number: "T-SRC80",
            name: "Sourcemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &OPP_LV5, &OPP_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC80"]));
        g.players[0].hand = vec!["BT15-080".into()];
        g.players[0].deck = vec!["T-SRC80".into()]; // §8-1-3 draw on digivolve
        g.players[1].battle.push(inst(10, &["T-O5"])); // Lv.5 → targetable
        g.players[1].battle.push(inst(11, &["T-O6"])); // Lv.6 → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the Lv≤5 opponent is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent deleted on digivolve"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 opponent survives"
        );
    }

    // [On Deletion]: the same delete fires when VenomMyotismon is deleted.
    #[test]
    fn on_deletion_deletes_lv5_or_lower() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_LV5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts, deleting p0's VenomMyotismon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-080"]));
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-O5"])); // a Lv.5 the [On Deletion] can hit
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "VenomMyotismon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Deletion] deleted a Lv≤5 opponent"
        );
    }
}
