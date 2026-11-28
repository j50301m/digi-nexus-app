//! EX10-026 SkullKnightmon（スカルナイトモン） — Digimon / Black·Purple / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Undead]/[Bagra Army]/[Twilight].
//! Digivolve: Black·Purple Lv.3: Cost 3 (printed dual-colour → TWO single-colour OR lines, §4-24).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Knightmon] in text: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 of your opponent's Digimon
//!     with a play cost of 4 or less.
//!   [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)
//! Q&A:
//!   Q5080 — "a card with [X] in its text" = a card containing [X] in its name / traits / effects /
//!     inherited / (Rule) / digivolve / DNA / DigiXros / burst / App Fusion / Link / Assembly (e.g.
//!     [DarkKnightmon] counts for "[Knightmon] in its text").
//!
//! Q&A references: Q5846.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_026::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_026::TRASH_GATE;
use crate::decision::prompt::catalog::ex10_026::TRASH_PICK;

/// `[On Play][When Digivolving]`: by trashing 1 hand card, delete 1 opp Digimon with play cost ≤ 4.
const ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let targets = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(4));
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            if let Some(t) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::Delete { iid: t });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "EX10-026",
    prints_save: true,
    name: "スカルナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Knightmon] in text: Cost 2 (`in_text`).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            in_text: Some(TextToken::Knightmon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::BAGRA_ARMY,
        crate::TypeTrait::TWILIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞",
                "【消滅時】≪セーブ≫",
                "【消滅時】《儲存》",
                "【消灭时】《保存》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】廢除我方手牌1張，並消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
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

    static KNIGHT3: CardDef = CardDef {
        number: "T-KN3",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The SDC Lv.3 w/[Knightmon]-in-name line: a Knightmon Lv.3 digivolves into SkullKnightmon for
    // cost 2 (cheaper than the plain Lv.3 line's 3).
    #[test]
    fn knightmon_text_sdc_line_costs_two() {
        let reg = Registry::new(vec![&CARD, &KNIGHT3]);
        let from = reg.get("T-KN3").unwrap();
        let cost = CARD
            .digivolve
            .iter()
            .filter(|req| crate::sim::digivolve_line_ok(req, &&crate::LiveCard::loose(from)))
            .map(|req| req.cost)
            .min();
        assert_eq!(
            cost,
            Some(2),
            "the [Knightmon]-text SDC line (cost 2) is cheapest for a Knightmon source"
        );
    }

    // [On Play]: trash a hand card → delete a ≤4-cost opponent Digimon (NOT the cost-5 one). Real engine.
    #[test]
    fn on_play_trashes_hand_to_delete_le4() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &OPP4, &OPP5, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        // Play SkullKnightmon from hand; a spare hand card is the trash-cost material.
        g.players[0].hand = vec!["EX10-026".into(), "T-HAND".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // cost 4 — deletable
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // cost 5 — NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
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
            "the ≤4-cost opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 opponent Digimon was NOT a target"
        );
    }

    // box #1 [When Digivolving]: trash a hand card → delete a ≤4-cost opponent Digimon, via a real
    // digivolve.
    #[test]
    fn when_digivolving_trashes_hand_to_delete_le4() {
        let reg = Registry::new(vec![&CARD, &BASE3, &HANDCARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // the digivolve source
        g.players[0].hand = vec!["EX10-026".into(), "T-HAND".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4-cost opponent Digimon was deleted by [When Digivolving]"
        );
    }

    // §15-7-5: only a cost-5 opponent Digimon is on the board, so the delete can find nothing — the
    // gate is still offered and saying yes really trashes the hand card.
    #[test]
    fn the_trash_gate_is_offered_with_no_le4_target() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &OPP5, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX10-026".into(), "T-HAND".into()];
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // cost 5 — never a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HAND"),
            "the cost really was paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 opponent Digimon is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [On Deletion] ＜Save＞: when deleted, place SkullKnightmon under a chosen own Tamer.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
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
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts and deletes p0's SkullKnightmon
        g.phase = Phase::Main;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX10-026"]));
        g.players[0].battle.push(inst(2, &["T-TMR"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer on field");
        assert_eq!(
            tamer.stack_bottom().map(String::as_str),
            Some("EX10-026"),
            "saved under the Tamer"
        );
    }

    // Inherited ＜Blocker＞: a buried SkullKnightmon grants its carrier ＜Blocker＞.
    #[test]
    fn inherited_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX10-026", "T-B3"])); // SkullKnightmon buried under a Lv.3
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the carrier gains ＜Blocker＞ from the inherited box"
        );
    }
}
