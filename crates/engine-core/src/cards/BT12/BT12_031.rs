//! BT12-031 Imperialdramon: Fighter Mode（インペリアルドラモン：ファイターモード） — Blue/Green Digimon, Lv.6, DP 13000, play cost 13, Mega,
//!          [Ancient Dragonkin], Free.
//! Digivolve: Blue/Green Lv.5: Cost 5.
//! Special Digivolution Condition: [Digivolve] 2 from [Imperialdramon: Dragon Mode]
//! Effect: [When Digivolving] Suspend all of your opponent's Digimon with no digivolution cards. Then,
//!         return 1 of your opponent's suspended Digimon to its owner's hand. By returning 1
//!         [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to its owner's hand,
//!         place all of your opponent's suspended Digimon at the bottom of their owners' decks instead.
//!         [All Turns] This Digimon gets +1000 DP for each color in its digivolution cards. While it
//!         has 2 or more colors in its digivolution cards, it gains ＜Security Attack +1＞ and ＜Blocker＞.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q2168.

use crate::card_query::catalog::bt12_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_031::ALT_COST_PICK;
use crate::decision::prompt::catalog::bt12_031::MODE_DECK_BOTTOM_ALL;
use crate::decision::prompt::catalog::bt12_031::RETURN_PICK;

/// The alternative's cost card: a card named exactly [Imperialdramon: Dragon Mode].
fn is_imp_dragon_mode(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

static WHEN_DIGIVOLVING: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::Then {
        run: |ctx, _| {
            Ok(Simultaneous::Suspend {
                targets: ctx
                    .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
                    .into_iter()
                    .filter(|iid| !is_suspended(ctx.game, iid))
                    .collect(),
            }
            .into_ops())
        },
        next: &RETURN_SUSPENDED,
    },
};

/// "Then, return 1 of your opponent's suspended Digimon to its owner's hand. By returning 1
/// [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to its owner's hand, place
/// all of your opponent's suspended Digimon at the bottom of their owners' decks instead." — the
/// suspended set is READ on the board the suspends left. §15-15-5-3: a Digimon that "isn't affected
/// by your effects" can be chosen by the suspend and never become suspended.
static RETURN_SUSPENDED: EffectStage = EffectStage::Instead {
    clause: CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MODE_DECK_BOTTOM_ALL),
        payment: CostPlan::One(CostPart::ReturnDigivolution {
            host: CostPlacementHost::This,
            accept: is_imp_dragon_mode,
            prompt: &ALT_COST_PICK,
            to_deck_bottom: false,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(ops_or_nothing(
                Simultaneous::ReturnToDeck {
                    targets: ctx.all_digimons(Filter::opponent_digimon().suspended(true)),
                    top: false,
                }
                .into_ops(),
            ))
        }),
    },
    otherwise: &EffectStage::Process(|ctx, _| return_one_suspended(ctx)),
};

fn return_one_suspended(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(true),
            false,
            &RETURN_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// Distinct effective colours among `iid`'s digivolution cards (under-cards, strictly below top).
fn under_card_colors(pctx: &PersistentCtx) -> Vec<Color> {
    let Some(inst) = pctx.this_instance() else {
        return Vec::new();
    };
    let mut out: Vec<Color> = Vec::new();
    for (_, d) in inst.under_cards(pctx.registry) {
        for &c in d.printed_colors() {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}
pub static CARD: CardDef = CardDef {
    number: "BT12-031",
    name: "インペリアルドラモン：ファイターモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 2,
            name_exact: Some("インペリアルドラモン：ドラゴンモード"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Suspend all of your opponent's Digimon with no digivolution cards. Then, return 1 of your opponent's suspended Digimon to its owner's hand. By returning 1 [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to its owner's hand, place all of your opponent's suspended Digimon at the bottom of their owners' decks instead.",
            "【進化時】進化元を持たない相手のデジモン全てをレストさせる。その後、レスト状態の相手のデジモン1体を手札に戻す。このデジモンの進化元から、「インペリアルドラモン:ドラゴンモード」1枚を手札に戻すことで、代わりに、レスト状態の相手のデジモン全てをデッキの下に戻す。",
            "【進化時】使對方未持有進化元的數碼寶貝全數休息。之後，將對方1隻休息狀態的數碼寶貝放回手牌。從此數碼寶貝的進化元中，將1張「帝皇龍甲獸：龍型態」放回手牌，則替換成將對方休息狀態的數碼寶貝全數放回卡組下面。",
            "【进化时】将对方所有没有进化源的数码宝贝转换为休息状态。此后，将对方1只处于休息状态的数码宝贝放回到其手牌中。可将此数码宝贝进化源中的1张“帝皇龙甲兽：龙形态”放回到手牌中，并改为将对方所有处于休息状态的数码宝贝放回到其卡组最下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| Some(pctx.count_colors(&under_card_colors(pctx))),
            grants: &[
                CountedModifier::Dp(1000),
                CountedModifier::Keyword {
                    minimum: 2,
                    property: Property::SecurityAttack(1),
                },
                CountedModifier::Keyword {
                    minimum: 2,
                    property: Property::Blocker,
                },
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static IMP_DM: CardDef = CardDef {
        number: "T-IDM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE_NO_UNDER: CardDef = CardDef {
        number: "T-FNU",
        name: "FoeNoUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_UNDER: CardDef = CardDef {
        number: "T-RU",
        name: "RedUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELLOW_UNDER: CardDef = CardDef {
        number: "T-YU",
        name: "YellowUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: +1000 per distinct under-card colour; ≥2 colours → ＜SecA+1＞ + ＜Blocker＞.
    #[test]
    fn color_scaling_dp_and_keywords() {
        let reg = Registry::new(vec![&CARD, &RED_UNDER, &YELLOW_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // IF:FM over [RED_UNDER(red), YELLOW_UNDER(yellow)] → 2 distinct under-card colours.
        g.players[0]
            .battle
            .push(inst(1, &["T-RU", "T-YU", "BT12-031"], false));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            13000 + 2000,
            "+1000 per colour (2 colours = +2000)"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "≥2 colours → ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "≥2 colours → ＜SecA+1＞"
        );
    }

    // 1 distinct under-card colour: +1000, NO keywords.
    #[test]
    fn single_color_no_keywords() {
        let reg = Registry::new(vec![&CARD, &RED_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-RU", "BT12-031"], false));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            13000 + 1000,
            "+1000 for 1 colour"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "1 colour → no ＜Blocker＞"
        );
    }

    // [When Digivolving] default branch: suspend all no-under opp, return 1 suspended opp to hand.
    // §15-15-5-3: a Digimon may be chosen by "suspend all with no digivolution cards" and still not
    // become suspended. The "Then" reads the resolved board, so it is not "a suspended Digimon" and
    // no return is offered. Reverting the two-step split unions it back in and it is bounced anyway.
    #[test]
    fn a_digimon_that_never_suspended_is_not_returned() {
        let reg = Registry::new(vec![&CARD, &IMP_DM, &FOE_NO_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-IDM"], false));
        g.players[0].hand = vec!["BT12-031".into()];
        g.players[0].deck = vec!["T-IDM".into()]; // §8-1-3 digivolve draw
        let mut foe = inst(10, &["T-FNU"], false); // no digivolution cards, but it cannot suspend
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Digimon that never suspended is still on the field"
        );
        assert!(
            c.players[1].hand.is_empty(),
            "and it was not returned to hand"
        );
    }

    // §15-7-5 (ruling 99): the alternative cost ("by returning 1 [Imperialdramon: Dragon Mode] from
    // this Digimon's digivolution cards") is offered whenever it is payable — with no suspended
    // opponent Digimon the deck-bottom half simply has nothing to do. The under-card really returns
    // to hand and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_alternative_cost_is_offered_with_no_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &IMP_DM, &FOE_NO_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-IDM"], false));
        g.players[0].hand = vec!["BT12-031".into()];
        g.players[0].deck = vec!["T-FNU".into()]; // §8-1-3 draw — NOT an [Imp:DM]
        // The opponent has no Digimon at all: nothing is suspended, nothing to deck-bottom.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_mode = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => {
                    let decision = e.decision().unwrap();
                    assert!(matches!(decision.kind, DecisionKind::Optional { .. }));
                    assert_eq!(
                        decision.prompt.processing_label.as_ref(),
                        Some(MODE_DECK_BOTTOM_ALL.text())
                    );
                    saw_mode = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_mode, "the payable alternative cost was offered");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-IDM"),
            "the under-card really returned to hand (the cost was paid)"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("IF:FM");
        assert_eq!(
            me.stack(),
            vec!["BT12-031".to_string()],
            "its digivolution card is gone"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn digivolving_suspends_no_under_and_returns_one() {
        let reg = Registry::new(vec![&CARD, &IMP_DM, &FOE_NO_UNDER, &RED_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Source = Imperialdramon: Dragon Mode (so the special line is available + IF:FM gets an under).
        g.players[0].battle.push(inst(1, &["T-IDM"], false));
        g.players[0].hand = vec!["BT12-031".into()];
        g.players[0].deck = vec!["T-IDM".into()];
        // Opponent: one with NO under-cards (suspendable), one WITH an under-card (not suspended).
        g.players[1].battle.push(inst(10, &["T-FNU"], false)); // no under → suspended → returnable
        g.players[1]
            .battle
            .push(inst(11, &["T-RU", "T-FNU"], false)); // has under → not suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // digivolve line OR mode 0
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Optional(None)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 10 was suspended (no under) then returned to hand.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "no-under opp returned to hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FNU".to_string()),
            "to owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the with-under opp untouched"
        );
    }

    // A SECOND [Imperialdramon: Dragon Mode] printing — so a test can tell which one was returned.
    static IMP_DM2: CardDef = CardDef {
        number: "T-IDM2",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [Imperialdramon: Dragon Mode] digivolution cards, WHICH one pays
    // the alternative is the player's choice. Slot 0 is a non-qualifying card, so the second
    // candidate is the THIRD slot — an answer read as a slot index would return the wrong card.
    #[test]
    fn the_player_chooses_which_dragon_mode_pays_the_alternative() {
        let reg = Registry::new(vec![&CARD, &IMP_DM, &IMP_DM2, &RED_UNDER, &FOE_NO_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-RU", "T-IDM", "T-IDM2"], false));
        g.players[0].hand = vec!["BT12-031".into()];
        g.players[0].deck = vec!["T-FNU".into()];
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    candidates = options.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [Imp:DM]
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-IDM".to_string(), "T-IDM2".to_string()],
            "both [Imperialdramon: Dragon Mode] digivolution cards were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-IDM2"),
            "the [Imp:DM] the player chose returned to hand"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            me.stack().contains(&"T-IDM".to_string()),
            "the candidate the player did NOT choose stayed under it"
        );
    }
    // Exercise the continuation contract without inventing a card that blocks this return cost.
    #[test]
    fn an_unpaid_alternative_keeps_the_base_return() {
        let reg = Registry::new(vec![&CARD, &IMP_DM, &FOE_NO_UNDER]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(inst(1, &["T-IDM", "BT12-031"], false));
        g.players[1].battle.push(inst(10, &["T-FNU"], true));
        g.players[1].battle.push(inst(11, &["T-FNU"], true));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT12-031".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,
                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let ctx = ctx.test_activation();
        let effect = Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_SUSPENDED,
            },
        );
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
            cost: ops, then, ..
        }) = effect.test_run(&ctx).expect("cost selected")
        else {
            panic!("expected payment followed by its result");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::ReturnDigivolutionCardToHand {
                card,
                to_deck_bottom: false,
            }] if card.host() == 1 && card.position() == 0
        ));
        let failed = crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed]);
        let decision =
            then(&ctx, &failed).expect_err("the mandatory base target must still be chosen");
        assert!(matches!(decision.0.kind, DecisionKind::ChooseDigimon {
            options, min: 1, max: 1, ..
        } if options == vec![10, 11]));
    }
}
