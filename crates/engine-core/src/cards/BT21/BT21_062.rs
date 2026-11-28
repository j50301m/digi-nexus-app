//! BT21-062 Galacticmon（ラグナモン） — Digimon / Black / Lv.6 / DP 14000 / play 14 / Mega / Unknown / [Unknown]·
//!   [LIBERATOR].
//! Digivolve: Black Lv.5: Cost 6. PLUS [Special Digivolution Condition] [Digivolve] [Snatchmon]: Cost 9.
//! [Effect]
//!   [When Digivolving] By placing 4 cards with [Vemmon] in their texts from your trash as this
//!     Digimon's bottom digivolution cards, you may use 1 [Ragnarok Cannon] from your hand or trash
//!     without paying the cost.
//!   [Start of Your Main Phase] Delete 1 of your opponent's Digimon.
//!   [All Turns] When this Digimon would leave the battle area, by returning 4 [Vemmon] from its
//!     digivolution cards to the bottom of the deck, it doesn't leave.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4569, Q4570, Q4571, §15-7, §15-7-2, §15-7-3, §15-7-5, §15-8-3-7.

use crate::card_query::catalog::bt21_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_062::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_062::PLACE_PICK;
use crate::decision::prompt::catalog::bt21_062::PREVENT_GATE;
use crate::decision::prompt::catalog::bt21_062::USE_GATE;
use crate::decision::prompt::catalog::bt21_062::USE_PICK;

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // The "place 4" candidate set: [Vemmon]-text trash cards.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&USE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::This,
            accept: |card| crate::card_query::catalog::bt21_062::TEXT_VEMMON.matches(&card),
            count: CostCardCount::Exact(4),
            auto_all: true,
            prompt: &PLACE_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            let mut candidates = Vec::new();
            for (zone, cards) in [
                (CardZone::Hand, ctx.game.own_hand()),
                (CardZone::Trash, ctx.game.trash(p)),
            ] {
                for (index, card) in cards.iter().enumerate() {
                    if ctx
                        .registry
                        .get(card)
                        .is_some_and(|def| query::NAME_EXACT_1.matches(&def))
                    {
                        candidates.push((zone, index, card.clone()));
                    }
                }
            }
            if candidates.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Payment does not remove the printed right to decline the subsequent "you may use".
            let pick = ctx.pick_from_cards_zoned_prompt(
                candidates.iter().map(|(_, _, card)| card.clone()).collect(),
                candidates.iter().map(|(zone, _, _)| *zone).collect(),
                0,
                1,
                &USE_PICK,
            )?;
            let Some(&(zone, index, _)) = pick.first().and_then(|&i| candidates.get(i)) else {
                return Ok(Outcome::Nothing);
            };
            let source = match zone {
                CardZone::Hand => OptionUseSource::Hand(index),
                _ => OptionUseSource::Trash(index),
            };
            Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                player: p,
                source,
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            }]))
        }),
    }),
};

fn start_of_main_delete(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: |d| query::PRINTED_1.matches(&d),
            count: CostCardCount::Exact(4),
            distinct_names: false,
            auto_all: false,
            prompt: &UNDER_RETURN_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-062",
    name: "ラグナモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Snatchmon]: Cost 9.
        DigivolveReq {
            name_exact: Some("スナッチモン"),
            cost: 9,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNKNOWN, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Delete 1 of your opponent's Digimon.",
                "【自分のメインフェイズ開始時】相手のデジモン1体を消滅させる。",
                "【我方主要階段開始時】消滅對方1隻的數碼寶貝。",
                "【我方的主要阶段开始时】消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By placing 4 cards with [Vemmon] in their texts from your trash as this Digimon's bottom digivolution cards, you may use 1 [Ragnarok Cannon] from your hand or trash without paying the cost.",
                "【進化時】自分のトラッシュから、「ベムモン」の記述があるカード4枚をこのデジモンの進化元の下に置くことで、自分の手札/トラッシュから、「ラグナロク・キャノン」1枚をコストを支払わずに使用できる。",
                "【進化時】從我方廢卡區中，將4張有記載「異眼獸」的卡片放置在此數碼寶貝的進化元下面，並從我方手牌/廢卡區中，1張「末日浩劫炮」不需耗費消耗值即可使用。",
                "【进化时】可从我方的废弃区中，将4张记述有“贝姆兽”的卡牌置于此数码宝贝的进化源最下方，并可以从我方的手牌/废弃区中，不支付费用使用1张“诸神黄昏炮”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by returning 4 [Vemmon] from its digivolution cards to the bottom of the deck, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、「ベムモン」4枚をデッキの下に戻すことで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，將4張「異眼獸」放回卡組下面，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可从此数码宝贝的进化源中，将4张“贝姆兽”放回到卡组最下方，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_delete(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEM: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SNATCH: CardDef = CardDef {
        number: "T-SN",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    /// A test [Ragnarok Cannon] Option whose [Main] gains 1 memory (proves it was used).
    fn ragnarok_main(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: 0,
                delta: 1,
            },
        ]))
    }
    static RAGNAROK: CardDef = CardDef {
        number: "T-RAG",
        name: "ラグナロク・キャノン",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(6),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| ragnarok_main(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: place 4 [Vemmon] from trash, then use [Ragnarok Cannon] from hand for free.
    #[test]
    fn digivolving_places_4_vemmon_and_uses_ragnarok() {
        let reg = Registry::new(vec![&CARD, &VEM, &SNATCH, &RAGNAROK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SN"], false)); // [Snatchmon] source (cost 9)
        g.players[0].hand = vec!["BT21-062".into(), "T-RAG".into()];
        g.players[0].deck = vec!["T-VEM".into()];
        g.players[0].trash = vec![
            "T-VEM".into(),
            "T-VEM".into(),
            "T-VEM".into(),
            "T-VEM".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { min, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..usize::from(min.max(1))).collect()),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let gal = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            gal.stack().iter().filter(|x| *x == "T-VEM").count(),
            4,
            "4 [Vemmon] placed under self"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-RAG"),
            "[Ragnarok Cannon] used (in trash)"
        );
    }

    // §15-7-5: with no [Ragnarok Cannon] anywhere the gate is still offered, and saying yes really
    // places the 4 [Vemmon] under this Digimon.
    #[test]
    fn the_place_gate_is_offered_with_no_ragnarok_cannon() {
        for extra in [0, 1] {
            let reg = Registry::new(vec![&CARD, &VEM, &SNATCH, &RAGNAROK]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 9;
            g.memory = 9;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-SN"], false));
            g.players[0].hand = vec!["BT21-062".into()]; // no [Ragnarok Cannon] in hand
            g.players[0].deck = vec!["T-VEM".into()];
            g.players[0].trash = vec![
                "T-VEM".into(),
                "T-VEM".into(),
                "T-VEM".into(),
                "T-VEM".into(),
            ]; // …nor in the trash
            g.players[0]
                .trash
                .extend(std::iter::repeat_n("T-VEM".into(), extra));
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            let mut saw_gate = false;
            let mut selections = 0;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d").clone();
                saw_gate |= d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(USE_GATE.text())
                    && d.prompt.intent == PickIntent::MayActivate;
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseMode { .. } => {
                        crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                    }
                    kind @ DecisionKind::ChooseMaterials { .. } => {
                        saw_gate = d
                            .prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(USE_GATE.text());
                        selections += 1;
                        let answer = crate::card_test_choices::first_complete_selection(&kind);
                        crate::cards::common::resume_with_placement_order(&mut e, answer)
                    }
                    DecisionKind::ChooseCards { min, .. } => {
                        selections += 1;
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices((0..usize::from(min)).collect()),
                        )
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Number(options.len() as i32),
                        )
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&USE_GATE)
                            && d.prompt.intent == PickIntent::MayActivate
                        {
                            saw_gate = true;
                        }
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Bool(true),
                        )
                    }
                    _ => crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Bool(true),
                    ),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                selections, 1,
                "payment is an explicit selection even with one complete set"
            );
            assert!(saw_gate, "the place gate was offered with an empty benefit");
            let c = e.committed();
            let gal = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
            assert_eq!(
                gal.stack().iter().filter(|x| *x == "T-VEM").count(),
                4,
                "the cost was really paid (4 [Vemmon] placed under self)"
            );
            assert!(
                c.players[0].trash.len() == extra,
                "the 4 [Vemmon] left the trash"
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
                "the cost was paid, so no processing-condition-unmet"
            );
        }
    }

    // [Start of Your Main Phase]: delete 1 opponent Digimon.
    #[test]
    fn start_of_main_deletes_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 9;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-062"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent was deleted at start of main"
        );
    }

    // [All Turns] WouldLeave: returning 4 [Vemmon] prevents the leave.
    #[test]
    fn would_leave_prevented_by_four_vemmon() {
        // A p1 Option that bounces 1 of p0's Digimon (an effect leave).
        fn bounce(ctx: &Ctx) -> RunResult {
            Ok(
                match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                    Some(t) => crate::OutcomeData::Sequence(vec![crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(t),
                    }]),
                    None => crate::OutcomeData::Nothing,
                },
            )
        }
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncer",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| bounce(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEM, &FOE, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(
            1,
            &["T-VEM", "T-VEM", "T-VEM", "T-VEM", "BT21-062"],
            false,
        ));
        g.players[1].battle.push(inst(20, &["T-FOE"], false)); // §4-22 Red colour source
        g.players[1].hand = vec!["T-BNC".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseCards { min, .. } => {
                    assert_eq!(min, 4);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Galacticmon did NOT leave (prevent paid)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 4,
            "4 [Vemmon] placed at the deck bottom"
        );
    }

    // §15-7-2: the prevent's `cost` is the REAL deck-bottom return of exactly 4 [Vemmon]
    // under-cards (the engine's cost gate reads that op's report; an empty / stand-in cost would be
    // vacuously "paid"). Pure run on the effect-leave; a fifth [Vemmon] and a non-Vemmon under-card
    // are NOT in the cost (Q4571 all-or-nothing, exactly 4).
    #[test]
    fn prevent_cost_is_the_real_four_vemmon_return() {
        let reg = Registry::new(vec![&CARD, &VEM, &SNATCH]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = -3;
        g.next_iid = 30;
        // Stack (bottom→top): Snatchmon (idx 0), 5 Vemmon (idx 1..=5), Galacticmon (top).
        g.players[0].battle.push(inst(
            1,
            &[
                "T-SN", "T-VEM", "T-VEM", "T-VEM", "T-VEM", "T-VEM", "BT21-062",
            ],
            false,
        ));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![1, 2, 3, 4])))),
            Answer::Indices(vec![0, 1, 2, 3]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT21-062".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::ReturnedToHandOrDeck,
            },
            When::WouldLeave,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let effect = CARD
            .effects
            .iter()
            .find(|effect| effect.timing() == When::WouldLeave)
            .expect("registered prevent");
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            effect.test_run(&ctx).expect("no pause")
        else {
            panic!("expected a prevent");
        };
        let (outcome, _) =
            crate::sim::Sim::test_cost_body(effect, &ctx, &answers).expect("payment resolves");
        assert!(matches!(
            outcome,
            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                replace: crate::ReplaceData::PreventLeave,
                ..
            })
        ));
        assert!(
            matches!(
                           cost.as_slice(),
                           [crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                               host: 1,
            cards: crate::UnderCardSetData::Chosen(stack_indices),
                            .. }] if stack_indices == &vec![crate::SelectedUnderCardData::test_selected(1, 2), crate::SelectedUnderCardData::test_selected(1, 3), crate::SelectedUnderCardData::test_selected(1, 4), crate::SelectedUnderCardData::test_selected(1, 5)]
                       ),
            "the cost names exactly 4 [Vemmon] under-cards (not the Snatchmon, not the unselected first Vemmon): {cost:?}"
        );
    }
    #[test]
    fn owned_real_ragnarok_hand_trash_landing_and_paid_decline() {
        let reg = Registry::new(
            [
                "BT21-062", "BT21-098", "BT11-061", "ST5-10", "ST1-02", "ST1-03",
            ]
            .into_iter()
            .map(|card| crate::cards::card(card).unwrap())
            .collect(),
        );
        for from_trash in [false, true] {
            for decline in [false, true] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.turn_count = 4;
                game.memory = 10;
                game.next_iid = 20;
                game.players[0].battle = vec![inst(1, &["ST5-10"], false)];
                game.players[0].hand = vec!["BT21-062".into()];
                game.players[0].trash = vec!["BT11-061".into(); 4];
                if from_trash {
                    game.players[0].trash.push("BT21-098".into());
                } else {
                    game.players[0].hand.push("BT21-098".into());
                }
                game.players[0].deck = vec!["ST1-02".into(); 4];
                game.players[1].battle = vec![inst(2, &["ST1-03"], false)];
                let mut engine = Engine::new(game, &reg);
                let action = Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                };
                assert!(
                    legal_actions(engine.committed(), &reg)
                        .expect("board query settles")
                        .contains(&action)
                );
                let mut result =
                    crate::cards::common::act_with_placement_order(&mut engine, action);
                let mut saw_use = false;
                for _ in 0..10 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let answer = match engine.decision().unwrap().kind.selection_kind() {
                        DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                        DecisionKind::ChooseCards {
                            options, min: 4, ..
                        } => Answer::Indices(
                            options
                                .iter()
                                .enumerate()
                                .filter(|(_, c)| c.as_str() == "BT11-061")
                                .map(|(i, _)| i)
                                .take(4)
                                .collect(),
                        ),
                        DecisionKind::ChooseCards {
                            options, min: 0, ..
                        } => {
                            saw_use = true;
                            assert_eq!(options, &["BT21-098"]);
                            assert_eq!(
                                engine.game().players[0].battle[0]
                                    .stack()
                                    .iter()
                                    .filter(|c| c.as_str() == "BT11-061")
                                    .count(),
                                4
                            );
                            Answer::Indices(if decline { vec![] } else { vec![0] })
                        }
                        DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![2]),
                        other => panic!("unexpected decision {other:?}"),
                    };
                    result = crate::cards::common::resume_with_placement_order(&mut engine, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert!(saw_use);
                let board = engine.committed();
                assert_eq!(
                    board.players[0]
                        .battle
                        .iter()
                        .filter(|i| i.stack_top().is_some_and(|c| c == "BT21-098"))
                        .count(),
                    usize::from(!decline)
                );
                assert_eq!(board.players[1].battle.len(), usize::from(decline));
                assert_eq!(
                    board.players[0]
                        .trash
                        .iter()
                        .filter(|c| c.as_str() == "BT21-098")
                        .count(),
                    usize::from(decline && from_trash)
                );
                assert_eq!(
                    board.players[0]
                        .hand
                        .iter()
                        .filter(|c| c.as_str() == "BT21-098")
                        .count(),
                    usize::from(decline && !from_trash)
                );
            }
        }
    }
}
