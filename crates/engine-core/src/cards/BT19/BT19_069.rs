//! BT19-069 Deltamon（デルタモン） — Digimon / Purple·Black / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Composite].
//! Digivolve: Purple·Black Lv.3: Cost 3 (two single-colour OR lines, §4-24). PLUS
//!   [Special Digivolution Condition] [Digivolve] [Gazimon]/[Gizamon]: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] [On Deletion] By trashing 1 card in your hand, delete 1 of your
//!     opponent's level 4 or lower Digimon.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)
//! Q&A: none.
//!
//! Q&A references: Q2258.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_069::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_069::PAY_GATE;
use crate::decision::prompt::catalog::bt19_069::TRASH_PICK;

// Shared [On Play]/[When Digivolving]/[On Deletion]: by trashing 1 hand card, delete 1 opp Lv≤4.
static TRASH_HAND_DELETE_OPP_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand_len = ctx.game.own_hand().len();
        if hand_len == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // Then delete 1 opp Lv≤4 (may find no target — the cost is already paid).
            if let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-069",
    name: "デルタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gazimon]/[Gizamon]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガジモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 2,
            name_exact: Some("ギザモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1, 2],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving] [On Deletion]",
            "【登場時】【進化時】【消滅時】",
            "【登場時】【進化時】【消滅時】",
            "【登场时】【进化时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] [On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower Digimon.",
            "【登場時】【進化時】【消滅時】自分の手札1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】【消滅時】廢除我方手牌1張，並消滅對方1隻Lv.4以下的數碼寶貝。",
            "【登场时】【进化时】【消灭时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_HAND_DELETE_OPP_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_HAND_DELETE_OPP_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_HAND_DELETE_OPP_STAGES,
            },
        ),
    ],
    // inherited ＜Blocker＞ (live only as a digivolution card under a Digimon).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_and_special_name_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "single-colour OR lines only"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガジモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ギザモン") && r.cost == 2)
        );
    }

    // [On Play]: pay (trash 1 from hand) → delete an opp Lv.4 (a Lv.5 is NOT a legal target).
    #[test]
    fn on_play_trash_then_delete_le4() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5; // hard-play Deltamon (cost 5) → 5-5=0
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-069".into(), "T-TOP".into()]; // a 2nd card to pay the cost
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // Lv.4 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤4 are legal targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opp Lv.5 survived"
        );
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "paid the cost (Deltamon played + the 2nd card trashed)"
        );
    }

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Source3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same trash-then-delete body, driven by a real digivolve action.
    #[test]
    fn when_digivolving_trash_then_delete_le4() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"])); // Lv.3 purple digivolve source
        g.players[0].hand = vec!["BT19-069".into(), "T-TOP".into()]; // a 2nd card to pay the cost
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // Lv.4 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤4 are legal targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.4 was deleted via [When Digivolving]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opp Lv.5 survived"
        );
    }

    // effect[2] [On Deletion]: same trash-then-delete body, driven by Deltamon's own deletion.
    #[test]
    fn on_deletion_trash_then_delete_le4() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5, &DELETER, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1's DELETER deletes p0's Deltamon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-069"])); // the deletion target
        g.players[0].hand = vec!["T-TOP".into()]; // a hand card to pay the cost
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // Lv.4 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5 → not a target
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤4 are legal targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Deltamon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.4 was deleted via [On Deletion]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opp Lv.5 survived"
        );
    }

    // Inherited ＜Blocker＞ granted only as a digivolution card under a top.
    #[test]
    fn inherited_blocker() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-069", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["BT19-069"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "inherited ＜Blocker＞ on the carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "not printed on the top card"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
