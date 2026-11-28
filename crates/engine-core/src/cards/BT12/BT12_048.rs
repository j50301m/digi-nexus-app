//! BT12-048 Dracmon（ドラクモン） — Digimon / Green / Lv.3 / DP 1000 / play 4
//! digivolve: Green Lv.2: cost 0 · [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/＜Save＞ in text
//! Form: Rookie · Attribute: Virus · Traits: [Undead]
//! [Effect] [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/＜Save＞ in text
//!          [On Play] By revealing up to 3 Tamer cards in your hand and placing them at the bottom of
//!          your deck in any order, ＜Draw 1＞ for each card placed.
//!          [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text
//! [Inherited] [Your Turn] While this Digimon has ＜Save＞ in its text, it gets +2000 DP.
//! [Security] (none)
//! Q&A: Q2180 — the [On Play] cost is "by revealing up to 3 Tamers AND placing them at the deck bottom";
//!      you can't perform only PART of it. Whatever you reveal, you must return ALL of it (so the
//!      "draw N" matches the number revealed=placed). Modelled as ONE "up to 3" pick whose chosen
//!      Tamers are placed at the deck bottom, then ＜Draw N＞.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_048::REVEAL_TAMERS_PICK;

static REVEAL_TAMERS_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::RevealHandToDeckBottom {
        accept: |d| d.printed_card_type() == CardType::Tamer,
        count: CostCardCount::UpTo(3),
        prompt: &REVEAL_TAMERS_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let n = paid.applied().count(0).min(u8::MAX as usize) as u8;
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n,
        }]))
    }),
});

fn inherited_dp_while_save_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| crate::card_query::catalog::bt12_048::SAVE_TEXT.matches(&card))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-048",
    prints_save: true,
    name: "ドラクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD],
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
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By revealing up to 3 Tamer cards in your hand and placing them at the bottom of your deck in any order, ＜Draw 1＞ for each card placed.",
                "【登場時】自分の手札から、テイマーカード3枚までをオープンし、オープンしたカード全てを好きな順番でデッキの下に戻すことで、戻した1枚ごとに≪1ドロー≫。",
                "【登場時】從我方手牌中，公開至多3張馴獸師卡，將公開的卡片全數依任意順序放回卡組下面，每放回1張即《1抽》。",
                "【登场时】可从我方的手牌中，翻开最多3张驯兽师卡牌，且将翻开的所有卡牌自选顺序放回到卡组最下方，每放回1张《抽1张卡》。",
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
                stages: &REVEAL_TAMERS_STAGES,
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
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_dp_while_save_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_LV2: CardDef = CardDef {
        number: "T-SE",
        name: "SaveEgg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Green],
        form: Form::InTraining,
        level: CardNumber::new(2),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_MAT: CardDef = CardDef {
        number: "T-SM",
        name: "SaveMatmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        prints_save: true,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn prints_save_lines_and_digixros() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(CARD.digivolve[1].prints_save);
        assert!(CARD.digixros[0].materials[0].prints_save);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
    }

    // [On Play]: reveal 2 Tamers from hand → place at deck bottom → ＜Draw 2＞.
    #[test]
    fn on_play_reveals_tamers_and_draws() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        // Hand: Dracmon + 2 Tamers; deck has draw fuel.
        g.players[0].hand = vec!["BT12-048".into(), "T-TAM".into(), "T-TAM".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // reveal both Tamers (positions 0,1 in the candidate list).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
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
        // Two Tamers left the hand (Dracmon is now on the field, so only drawn FILLER + nothing else).
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TAM"),
            "the 2 Tamers left the hand"
        );
        // The two Tamers are at the deck bottom (front of Vec).
        assert!(
            c.players[0].deck.iter().take(2).all(|x| x == "T-TAM"),
            "Tamers placed at deck bottom"
        );
        // Drew 2 (the 3 fillers minus 2 placed-Tamers-deep, +2 drawn from the top) → hand holds 2 fillers.
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "＜Draw 2＞"
        );
    }

    // [On Play] with no Tamer in hand → no draw (nothing to reveal).
    #[test]
    fn on_play_no_tamer_no_draw() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-048".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].deck.len(),
            before,
            "no reveal → no draw"
        );
    }

    // [On Deletion]: ＜Save＞ Dracmon under a Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-048"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-048"),
            "Dracmon Saved under the Tamer"
        );
    }

    // inherited [Your Turn]: a ＜Save＞-text carrier gets +2000 DP on your turn (off on opp turn).
    #[test]
    fn inherited_plus_2000_while_save() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-048", "BT12-048"])); // Save top over a buried Dracmon
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "1000 base + 2000 inherited on your turn"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            1000,
            "off on the opponent's turn"
        );
    }

    // DigiXros -2: a ＜Save＞-text material reduces the cost by 2 (and is accepted by the prints_save slot).
    #[test]
    fn digixros_save_material() {
        let reg = Registry::new(vec![&CARD, &SAVE_MAT, &SAVE_LV2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-048".into()];
        g.players[0].battle.push(inst(1, &["T-SM"])); // a ＜Save＞-text Digimon material on the field
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Battle(1)],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // [On Play] reveal: no Tamer in hand → no pick (auto-resolve).
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            before - c.memory,
            2,
            "DigiXros -2: cost 4 − 2 = 2 memory paid"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-048")
                    && i.stack().contains(&"T-SM".to_string())),
            "the ＜Save＞ material placed under Dracmon"
        );
    }

    // Q2180: "by revealing … and placing them" is not performed in part — a placement that fell
    // short draws nothing; one that went through draws per card PLACED, off its report.
    #[test]
    fn the_draw_follows_only_a_placement_that_went_through() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["BT12-048"]));
        g.players[0].hand = vec!["T-TAM".into(), "T-TAM".into()];
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = || {
            Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("BT12-048".into()),
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 1 },
                When::OnPlay,
                None,
                None,
                None,
                &answers,
                0,
            )
        };
        let crate::OutcomeData::PaidSequence(_) = CARD.effects[0]
            .test_run(&ctx().test_activation())
            .expect("no pause")
        else {
            panic!("expected the two-step place-then-draw shape");
        };
        // One of two placed: the cost report is incomplete, and the engine ends a `Paid` effect
        // before its continuation — nothing is drawn.
        assert!(
            !crate::Applied::test_from_reports(vec![crate::OpReportData::counted(
                crate::CountSubjectData::Cards,
                1,
                false
            )])
            .cost_paid(),
            "one of two placed: the condition is unmet, nothing is drawn"
        );
        let whole = ctx();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { then, .. }) = CARD
            .effects[0]
            .test_run(&ctx().test_activation())
            .expect("no pause")
        else {
            panic!("expected the two-step place-then-draw shape");
        };
        let outcome = then(
            &whole,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                crate::CountSubjectData::Cards,
                2,
                true,
            )]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(), [crate::OpData::Draw { player: 0, n: 2 }])),
            "both placed ⇒ ＜Draw 2＞, got {outcome:?}"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let granted = |top: &str| {
            let reg = Registry::new(vec![&CARD, &SAVE_TOP, &SAVE_TOP_INHERITED, &NO_SAVE_TOP]);
            let mut g = Game::new();
            g.turn = 0;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-048".to_string(),
                    top.to_string(),
                ],
            ));
            let base = reg
                .get("T-NOSAVE")
                .map_or(CardNumber::ABSENT, |d| d.dp)
                .test_value();
            let _ = base;
            crate::effective_dp(&g, &reg, 1) > base
        };
        assert!(
            !granted("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(
            granted("T-SAVETOP"),
            "the top prints ＜Save＞ in its own box"
        );
        assert!(
            granted("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
