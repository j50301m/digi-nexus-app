//! EX10-015 Psychemon（サイケモン） — Digimon / Green·Purple / Lv.3 / DP 1000 / play 4 / Rookie / Data / [Reptile].
//! Digivolve: Green·Purple Lv.2: Cost 1.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/＜Save＞ in text: Cost 0
//!   [Start of Your Main Phase] By trashing 1 card with ＜Save＞ in its text from your hand,
//!     ＜Draw 1＞ and suspend 1 of your opponent's Digimon.
//!   [On Deletion] ＜Save＞
//!   [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text
//! [Inherited] ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in
//!   battle, it checks security before the attack ends.)
//!
//! Q&A references: Q5044, Q5045, Q2965.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_015::COST_GATE;
use crate::decision::prompt::catalog::ex10_015::COST_PICK;
use crate::decision::prompt::catalog::ex10_015::SUSPEND_PICK;

/// `[Start of Your Main Phase]`: by trashing 1 ＜Save＞-text hand card, ＜Draw 1＞ and suspend 1
/// opponent Digimon (Q5045 — cannot resolve without the cost).
static START_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::ex10_015::SAVE_TEXT.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            Ok(Outcome::then_sequence(
                vec![Op::Draw { player: p, n: 1 }],
                |ctx, _applied| {
                    // The mandatory suspend pick reads the post-draw board.
                    Ok(
                        match ctx.pick_digimon_prompt(
                            Filter::opponent_digimon(),
                            false,
                            &SUSPEND_PICK,
                        )? {
                            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
                            None => Outcome::Nothing,
                        },
                    )
                },
            ))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-015",
    prints_save: true,
    name: "サイケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed Green·Purple Lv.2 line: green OR purple (Q2965,).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/＜Save＞ in text: Cost 0 (colourless).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            prints_save: true,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with ＜Save＞ in its text from your hand, ＜Draw 1＞ and suspend 1 of your opponent's Digimon.",
                "【自分のメインフェイズ開始時】自分の手札から、≪セーブ≫の記述があるカード1枚を破棄することで、≪1ドロー≫し、相手のデジモン1体をレストさせる。",
                "【我方主要階段開始時】從我方手牌中，廢除1張有記載《儲存》的卡片，《1抽》、使對方1隻數碼寶貝休息。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张记述有《保存》的卡牌，并《抽1张卡》，且将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_STAGES,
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
    // Inherited ＜Piercing＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Save＞-text card usable both as the [Start Main] cost and as a DigiXros material.
    static SAVECARD: CardDef = CardDef {
        number: "T-SAVE",
        prints_save: true,
        name: "Savemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert!(CARD.prints_save, "prints ＜Save＞ ([On Deletion]＜Save＞)");
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert!(
            CARD.digixros[0].materials[0].prints_save,
            "DigiXros material w/＜Save＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.colors.is_empty() && r.cost == 0),
            "SDC ＜Save＞ Lv.2 cost-0 line"
        );
        // Printed Green/Purple Lv.2 cost-1 line — a colour list in ONE slot is an OR (Q2965,
        // ), so two single-colour lines.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 1),
            "printed Green Lv.2 cost-1 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 1),
            "printed Purple Lv.2 cost-1 line"
        );
    }

    // Inherited ＜Piercing＞: live while Psychemon is a digivolution card under the attacker.
    #[test]
    fn inherited_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        // Psychemon buried as a digivolution card (index 0), T-OPP the active top — its inherited
        // ＜Piercing＞ is live only while it is a digivolution card.
        g.players[0].battle.push(inst(1, &["EX10-015", "T-OPP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    // [Start of Your Main Phase]: trash a ＜Save＞ hand card → draw 1 + suspend an opponent Digimon
    // (pure-run, pre-supplied answers — the EX9-006 idiom).
    #[test]
    fn start_main_trashes_save_draws_and_suspends() {
        let reg = Registry::new(vec![&CARD, &SAVECARD, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-015"]));
        g.players[0].hand = vec!["T-SAVE".into()];
        g.players[0].deck = vec!["T-SAVE".into(), "T-SAVE".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-015".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[0].test_run(&ctx).expect("no pause"));
        assert!(matches!(
            ops.first(),
            Some(crate::OpData::TrashFromHand { .. })
        ));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Draw { player: 0, n: 1 }))
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Suspend { iid: 10 }))
        );
    }

    // box #0 [Start of Your Main Phase] (real drive): trash a ＜Save＞ hand card → draw 1 + suspend an
    // opponent Digimon.
    #[test]
    fn start_main_real_trashes_save_draws_and_suspends() {
        let reg = Registry::new(vec![&CARD, &SAVECARD, &OPP]);
        let mut g = base();
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.players[0].battle.push(inst(1, &["EX10-015"]));
        g.players[0].hand = vec!["T-SAVE".into()];
        g.players[0].deck = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_suspend = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    saw_suspend = true;
                    assert!(
                        !e.game().players[0].hand.iter().any(|c| c == "T-SAVE")
                            && e.game().players[0].hand.iter().any(|c| c == "T-OPP"),
                        "the cost is trashed and the draw is in hand before suspend"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert!(saw_suspend, "the mandatory suspend question was reached");
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-SAVE"),
            "the Save card was trashed as the cost"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OPP"),
            "＜Draw 1＞ happened"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
    }

    // [On Deletion] ＜Save＞: a deleted Psychemon is placed under one of the controller's Tamers.
    // Driven through the engine (a p0 [Main] Option deletes Psychemon) so the real `Event::Deleted`
    // is emitted and the pending `[On Deletion]` resolves.
    #[test]
    fn on_deletion_saves_under_tamer() {
        // A p0 [Main] Option that deletes battle iid 1 (Psychemon), opening the ＜Save＞ window.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletemon",
            card_type: CardType::Option,
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &DEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-015"])); // Psychemon to be deleted
        g.players[0].battle.push(inst(2, &["T-TMR"])); // the Tamer to save under
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ), // accept ＜Save＞
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().contains(&"EX10-015".to_string()),
            "Psychemon was saved under the Tamer"
        );
    }

    // Q5045: no ＜Save＞-text hand card → the whole clause is skipped (no draw, no suspend).
    #[test]
    fn start_main_no_save_card_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-015"]));
        g.players[0].hand = vec!["T-OPP".into()]; // not a ＜Save＞ card
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let answers: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-015".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[0].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }
}
