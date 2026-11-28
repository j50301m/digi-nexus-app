//! BT15-098 Mist Barrier（霧の結界） — Option / Purple / play 4
//! [Effect]
//!   [Main] By deleting 1 of your Digimon, you may play 1 [Myotismon] from your trash without paying
//!     the cost. Then, place this card in the battle area.
//!   [All Turns] When one of your [Myotismon] is deleted, ＜Delay＞.
//!     ・ You may play 1 [VenomMyotismon] from your trash without paying the cost.
//! [Inherited] (none)
//! [Security] Place this card in the battle area.
//! Q&A: Q2595 — the "by deleting 1 of your Digimon" is the §15-7 cost for the WHOLE rest of the [Main]:
//!   if you don't (or can't) delete, neither the optional Myotismon play NOR "place this card in the
//!   battle area" happens. The Myotismon play itself is "you may" (optional even after the delete).
//!
//! Whole-card ownership. Boxes:
//!
//! - `[Security]`: place this card in the battle area (no delete/play — the box differs from `[Main]`).
//!
//! References: §15-7-5, §16-17, §9-1-5.

use crate::card_query::catalog::bt15_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_098::DELETE_GATE;
use crate::decision::prompt::catalog::bt15_098::DELETE_PICK;

use crate::decision::prompt::catalog::bt15_098::DELAY_GATE;
use crate::decision::prompt::catalog::bt15_098::DELAY_PICK;

/// A [Myotismon] (alias-aware, exact-name bracket — the [Main] trash play candidate).
fn myotismon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}
/// A [VenomMyotismon] (alias-aware, exact-name bracket — the ＜Delay＞ trash play candidate).
fn venom_myotismon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

const MAIN_DELETE_PLAY_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // §15-7-2 fail-closed: need a friendly Digimon to delete (the cost).
            let your_digimon = ctx.all_digimons(Filter::your_digimon());
            if your_digimon.is_empty() {
                return Vec::new(); // no cost payable ⇒ nothing (Q2595); Option §9-1-5 trashes
            }
            // The §15-7 cost gate (decline ⇒ no effect at all, Q2595 — incl. NO place-in-battle).
            your_digimon
        },
        prompt: &DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        match pick_free_play_from_zones_step(ctx, &[Zone::Trash], myotismon)? {
            Some(play) => Ok(Outcome::then_sequence(vec![play], |_, _| {
                Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
            })),
            None => Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
        }
    }),
});

/// In-battle ＜Delay＞ trigger: one of the controller's [Myotismon] is deleted.
const DELAY_ON_MYOTISMON_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.matches_name(&query::PRINTED_1))
        }) {
            return false;
        }

        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: not the turn this Option entered the battle area (ST20-14 idiom; the trigger
        // path bypasses `can_activate_main`, which guards only `[Main]` Delays).
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // Trashing this Option is the §16-17 activation cost, and §15-7-5 makes it the whole offer test:
        // an empty trash of [VenomMyotismon] is the BENEFIT's candidate set and does not withhold the gate.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // The play is optional even after the Delay cost; the candidate itself is a Digimon.
            let p = ctx.controller;
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(venom_myotismon))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            if let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .cloned()
            {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Trash,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-098",
    name: "霧の結界",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By deleting 1 of your Digimon, you may play 1 [Myotismon] from your trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分のデジモン1体を消滅させることで、自分のトラッシュから、「ヴァンデモン」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】消滅我方1隻數碼寶貝，並從我方廢卡區中，1張「吸血魔獸」不需耗費消耗值即可登場。之後，將此卡片放置在戰鬥區。",
                "【主要】可消灭我方的1只数码宝贝，并可以从我方的废弃区中，不支付费用登场1张“吸血魔兽”。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your [Myotismon] is deleted, ＜Delay＞.・ You may play 1 [VenomMyotismon] from your trash without paying the cost.",
                "【お互いのターン】自分の「ヴァンデモン」が消滅したとき、≪ディレイ≫。・自分のトラッシュから、「ヴェノムヴァンデモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方的「吸血魔獸」消滅時，《延遲》。・從我方廢卡區中，1張「究極吸血魔獸」不需耗費消耗值即可登場。",
                "【双方的回合】当我方的“吸血魔兽”被消灭时，《延迟》。\n・可以从我方的废弃区中，不支付费用登场1张“怨毒吸血魔兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_DELETE_PLAY_PLACE_STAGES,
        }),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_ON_MYOTISMON_DELETED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MYOTISMON: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static VENOM: CardDef = CardDef {
        number: "T-VENOM",
        name: "ヴェノムヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        ..CardDef::EMPTY
    };
    static PURP3: CardDef = CardDef {
        number: "T-P3",
        name: "Purpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: delete a friendly Digimon (cost) → play Myotismon from trash → place this card in battle.
    // A purple ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_PURPLE: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2 (Q2595): the chosen Digimon evades ⇒ the "by deleting" cost was not executed
    // ⇒ NO [Myotismon] recur AND this Option is NOT placed in the battle area.
    #[test]
    fn evaded_cost_withholds_the_recur_and_the_placement() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &EVADE_PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-EVA"));
        g.players[0].hand = vec!["BT15-098".into()];
        g.players[0].trash = vec!["T-MYO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    panic!("no recur pick may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the chosen Digimon evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-MYO".to_string()),
            "§15-7-2: the cost was not executed ⇒ no [Myotismon] recur"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-098")),
            "Q2595: the cost was not paid ⇒ the Option is NOT placed in the battle area"
        );
    }

    #[test]
    fn main_deletes_plays_myotismon_and_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &PURP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100; // the placed Option gets a fresh iid
        g.players[0].battle.push(inst(1, "T-P3")); // a friendly Digimon to delete (purple §4-22)
        g.players[0].hand = vec!["BT15-098".into()];
        g.players[0].trash = vec!["T-MYO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&GATED_PLAY_PICK_PROMPT)
                    {
                        let mut declined = Engine::restore(e.snapshot(), &reg);
                        assert_eq!(
                            declined.answer_choice(Answer::Bool(false)),
                            StepResult::Idle
                        );
                        assert!(
                            declined.committed().players[0]
                                .trash
                                .iter()
                                .any(|c| c == PURP3.number)
                        );
                        assert!(
                            declined.committed().players[0]
                                .trash
                                .iter()
                                .any(|c| c == MYOTISMON.number)
                        );
                        assert!(
                            declined.committed().players[0].battle.iter().any(|i| i
                                .stack()
                                .last()
                                .map(String::as_str)
                                == Some(CARD.number))
                        );
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // delete the Purpmon
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play Myotismon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the friendly Digimon was deleted (cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MYO")),
            "Myotismon played from trash for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-098")),
            "the Option placed in the battle area"
        );
    }

    // [Main]: decline the delete gate → NOTHING happens (Q2595: no play, no place; the Option trashes).
    #[test]
    fn main_decline_delete_does_nothing() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &PURP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-P3"));
        g.players[0].hand = vec!["BT15-098".into()];
        g.players[0].trash = vec!["T-MYO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the delete gate
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "no Digimon deleted (declined)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MYO"),
            "Myotismon NOT played (Q2595)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-098")),
            "the Option was NOT placed in battle (Q2595); it trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT15-098"),
            "the Option went to the trash"
        );
    }

    // [All Turns] ＜Delay＞: when a friendly [Myotismon] is deleted (a turn after placement), play a
    // [VenomMyotismon] from trash for free, trashing this Option as the cost.
    #[test]
    fn delay_plays_venom_when_myotismon_deleted() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5; // a turn AFTER placement (lock cleared)
        g.memory = 5;
        g.next_iid = 100;
        let mut opt = inst(1, "BT15-098").with_effect_placement();
        opt.entered_turn = 4; // placed on a prior turn
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, "T-MYO")); // a friendly Myotismon (will be deleted)
        g.players[0].trash = vec!["T-VENOM".into()];
        // A stand-in [Main] on a friendly Digimon that deletes iid 2 (its own Myotismon).
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &VENOM, &PURP3, &DELETER]);
        g.players[0].battle.push(inst(3, "T-DEL"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!((min, max), (0, 1));
                    let mut declined = Engine::restore(e.snapshot(), &reg);
                    assert_eq!(
                        declined.answer_choice(Answer::Indices(vec![])),
                        StepResult::Idle
                    );
                    assert!(
                        declined.committed().players[0]
                            .trash
                            .iter()
                            .any(|c| c == CARD.number)
                    );
                    assert!(
                        declined.committed().players[0]
                            .trash
                            .iter()
                            .any(|c| c == VENOM.number)
                    );
                    assert_eq!(declined.committed().memory, 5);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Myotismon was deleted"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed (＜Delay＞ cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VENOM")),
            "VenomMyotismon played from trash for free"
        );
    }

    // §15-7-5: the ＜Delay＞ trash cost is payable, so the gate is offered with no [VenomMyotismon] in
    // the trash. Opting in really trashes the Option and the play half finds nothing.
    #[test]
    fn the_delay_gate_is_offered_with_no_venommyotismon_in_trash() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &VENOM, &PURP3, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5; // a turn AFTER placement (§16-17 lock cleared)
        g.memory = 5;
        g.next_iid = 100;
        let mut opt = inst(1, "BT15-098").with_effect_placement();
        opt.entered_turn = 4;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, "T-MYO"));
        g.players[0].battle.push(inst(3, "T-DEL"));
        g.players[0].trash = vec!["T-P3".into()]; // no [VenomMyotismon] to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — the Option left the battle area"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VENOM")),
            "nothing was played from the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // §16-17: the ＜Delay＞ trigger does NOT fire the turn the Option entered the battle area.
    #[test]
    fn delay_inert_same_turn_as_placement() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &VENOM, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        let mut opt = inst(1, "BT15-098").with_effect_placement();
        opt.entered_turn = 4; // placed THIS turn (== turn_count)
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, "T-MYO"));
        g.players[0].battle.push(inst(3, "T-DEL"));
        g.players[0].trash = vec!["T-VENOM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays (Delay locked same turn)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VENOM")),
            "no VenomMyotismon played (Delay inert the placing turn)"
        );
    }

    // [Security]: place this card in the battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &PURP3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-P3")); // p1 attacker
        g.players[0].security = vec!["BT15-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-098")),
            "the Option placed in the battle area from security"
        );
    }
}
