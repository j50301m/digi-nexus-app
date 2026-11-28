//! ST23-05 Habakirimon（ハバキリモン） — Yellow Digimon, Lv.6, DP 12000, play cost 11, Mega,
//! [Shaman]/[Glowing Dawn]/[BEATBREAK], Virus, rarity SR.
//! Digivolve: Yellow Lv.5: Cost 3
//!            [Special Digivolution Condition] [Digivolve] Lv.5 w/[Glowing Dawn] trait: Cost 3
//! Effect: [When Digivolving] [When Attacking] [Once Per Turn] Place 1 of your opponent's
//!         lowest DP Digimon as the top security card. Then, by trashing the top security
//!         card of 1 player with the most security cards, ＜Recovery +1＞.
//!         [All Turns] [Once Per Turn] When any of your [Glowing Dawn] trait Digimon would
//!         leave the battle area, by trashing your top security card, they don't leave.
//! (ja) 【進化時】【アタック時】[ターン1回]最もDPの低い相手のデジモン1体をセキュリティの上に置く。
//!      その後、最もセキュリティ枚数が多いプレイヤー1人のセキュリティを上から1枚破棄することで、
//!      ≪リカバリー+1≫。
//!      【お互いのターン】[ターン1回]特徴「グローイングドーン」を持つ自分のデジモンがバトルエリアを
//!      離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。
//! Inherited / Security: (none)
//!
//! References: §14, §15-14-1, §15-7, §15-7-2, §15-8-3-7, §16-6, §2-5.

use crate::card_query::catalog::st23_05 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_05::PLACE_PICK;
use crate::decision::prompt::catalog::st23_05::RECOVERY_GATE;
use crate::decision::prompt::catalog::st23_05::RECOVERY_WHO;
// Mode labels: index 0 = your stack, 1 = opponent's stack (order preserved).
use crate::decision::prompt::catalog::st23_05::KEEP_GATE;
use crate::decision::prompt::catalog::st23_05::MODE_OPP_SEC;
use crate::decision::prompt::catalog::st23_05::MODE_YOUR_SEC;

// Box 1 — `[When Digivolving] [When Attacking] [Once Per Turn]`: place the opponent's
// lowest-DP Digimon on top of their security, then optionally (§15-7 cost) trash the
// most-security player's top card for ＜Recovery +1＞. A scope-fail / fully-declined run
// returns `Nothing`, so the shared OPT key is not spent.
static PLACE_LOWEST_THEN_RECOVERY_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        // Step 1 — mandatory: "Place 1 of your opponent's lowest DP Digimon as the top security
        // card." Lowest = current EFFECTIVE DP (§2-5); a tie is a real pick. No opponent
        // Digimon → the step is skipped (step 2 still runs — "Then," is sequential, not a gate).
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        let min_dp = CardNumber::lowest(opps.iter().map(|i| ctx.dp(i)));
        if min_dp.exists() {
            let ties: Vec<Iid> = opps.into_iter().filter(|i| ctx.dp(i) == min_dp).collect();
            if let Some(target) = ctx
                .pick_from_iids_prompt(ties, 1, 1, &PLACE_PICK)?
                .first()
                .cloned()
            {
                // The Digimon's top card lands face down on TOP of its OWNER's (the opponent's)
                // security stack (§13 check side); its unders + links are trashed (§4-7-8).
                ops.push(Op::FieldToSecurity {
                    iid: target,
                    top: true,
                    face_up: false,
                });
            }
        }

        Ok(ops)
    },
    next: &EffectStage::Choose {
        choose: |ctx, _| {
            Ok(usize::from(
                ctx.game.security_len(ctx.controller) == ctx.game.security_len(1 - ctx.controller),
            ))
        },
        branches: &[
            &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Optional(&RECOVERY_GATE),
                payment: CostPlan::One(CostPart::TrashMostSecurityTop {
                    may_decline: false,
                    prompt: &RECOVERY_WHO,
                    own_label: &MODE_YOUR_SEC,
                    opponent_label: &MODE_OPP_SEC,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    // ＜Recovery +1＞ (§16-6) is always the CONTROLLER's own security, whoever paid.
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }]))
                }),
            }),
            &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Required,
                payment: CostPlan::One(CostPart::TrashMostSecurityTop {
                    may_decline: true,
                    prompt: &RECOVERY_WHO,
                    own_label: &MODE_YOUR_SEC,
                    opponent_label: &MODE_OPP_SEC,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    // ＜Recovery +1＞ (§16-6) is always the CONTROLLER's own security, whoever paid.
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }]))
                }),
            }),
        ],
    },
};

// Box 2 — `[All Turns] [Once Per Turn]` board-wide leave prevent (A5): when one of the
// controller's [Glowing Dawn] Digimon would leave the battle area (ANY cause — battle
// deletions included), by trashing the controller's top security card, it doesn't leave.
static GD_LEAVE_PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (true)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon && d.matches_trait(&query::TRAIT_EXACT_GLOWING_DAWN))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static GD_LEAVE_PREVENT_STAGES: EffectStage = GD_LEAVE_PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "ST23-05",
    name: "ハバキリモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Place 1 of your opponent's lowest DP Digimon as the top security card. Then, by trashing the top security card of 1 player with the most security cards, ＜Recovery +1＞.",
                "【進化時】【アタック時】[ターン1回]最もDPの低い相手のデジモン1体をセキュリティの上に置く。その後、最もセキュリティ枚数が多いプレイヤー1人のセキュリティを上から1枚破棄することで、≪リカバリー+1≫。",
                "【進化時】【攻擊時】［每回合1次］將對方1隻DP值最低的數碼寶貝放置在安全區上面。之後，從其中一位安全區卡片張數較多的玩家的安全區最上面廢除1張卡片，《復活+1》。",
                "【进化时】【攻击时】[每回合1次]将对方1只DP最低的数码宝贝置于其安防区最上方。此后，可丢弃安防卡牌张数最多的1名玩家安防区最上方的1张卡牌，并《恢复+1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Glowing Dawn] trait Digimon would leave the battle area, by trashing your top security card, they don't leave.",
                "【お互いのターン】[ターン1回]特徴「グローイングドーン」を持つ自分のデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「灼熱黎明」特徵的數碼寶貝即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“光辉黎明”特征的数码宝贝将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PLACE_LOWEST_THEN_RECOVERY_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &GD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellowfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_LOW: CardDef = CardDef {
        number: "T-FLOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_HIGH: CardDef = CardDef {
        number: "T-FHI",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Digimon with no protection of its own.
    static GDV: CardDef = CardDef {
        number: "T-GDV",
        name: "GDVictimmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A colourless opponent Option deleting Habakirimon (iid 5) then the GD victim (iid 6)
    // in ONE box — the effect-deletion + OPT-burn vehicle (no §4-22 requirement to satisfy).
    static DBL: CardDef = CardDef {
        number: "T-DBL",
        name: "Doubledeleter",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    },
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(6),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn sec(n: usize) -> Vec<SecCard> {
        (0..n).map(|_| SecCard::down("T-FILL".into())).collect()
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &Y5, &FOE_LOW, &FOE_HIGH, &BIG, &GDV, &FILL, &DBL,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // "most security cards" is counted on the POST-step-1 board.
    // Pre-op both stacks hold 2; step 1's placement makes the opponent 3 — so after the
    // gate the opponent is the UNIQUE most (no mode pick may appear) and THEIR top — the
    // just-placed Digimon card itself — is trashed. A wrong pre-op read (2 vs 2 tie) would
    // insert a ChooseMode pause and the final resume would not be Idle.
    #[test]
    fn recovery_payment_warns_when_the_known_empty_deck_cannot_recover() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].hand.push("ST23-05".into());
        g.players[0].deck.clear();
        g.players[0].security = vec![SecCard::up("T-FILL".into()); 2];
        g.players[1].security = sec(1);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::OptionalStep
        );
        assert!(
            e.probe_choice_warnings()
                .iter()
                .any(|w| w.kind == WarningKind::NoEffect(NoEffectReason::PaidForNothing))
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::PaidForNothing { .. }))
        );
    }

    #[test]
    fn box1_most_security_is_counted_after_the_placement() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].hand = vec!["ST23-05".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = sec(2);
        g.players[1].battle = vec![inst(5, &["T-FLOW"], false), inst(6, &["T-FHI"], false)];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Step 1: the lone lowest (3000) is a forced-confirm pick.
        match &e.decision().expect("step-1 pick").kind {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![5]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(
                e.decision().expect("gate").kind.selection_kind(),
                DecisionKind::YesNo | DecisionKind::Confirm
            ),
            "the §15-7 recovery gate"
        );
        // yes → NO mode pick follows: 2 (yours) vs 3 (theirs) is a unique most.
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the yellow Lv.5 line costs 3");
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![6],
            "the lowest-DP Digimon left the field"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "placed on top (3), then the most-security player's top trashed (2)"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-FLOW".to_string()],
            "the trashed top IS the just-placed card — the post-op read in action"
        );
        assert_eq!(
            c.players[0].security.len(),
            3,
            "＜Recovery +1＞ on your side"
        );
        assert_eq!(
            c.players[0].deck.len(),
            4 - 1 - 1,
            "§8-1-3 digivolve draw + the recovery card"
        );
    }

    // A tie: with 3 own security the post-placement counts tie at 3 — BOTH players are
    // candidates and a mode pick appears; choosing the opponent trashes their (just-placed)
    // top.
    #[test]
    fn box1_tie_after_the_placement_offers_both_players() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].hand = vec!["ST23-05".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = sec(3);
        g.players[1].battle = vec![inst(5, &["T-FLOW"], false), inst(6, &["T-FHI"], false)];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        match e.decision().expect("mode pick").kind.selection_kind() {
            DecisionKind::ChooseMode {
                labels, decline, ..
            } => {
                assert_eq!(labels.len(), 3, "both players and decline");
                assert_eq!(*decline, Some(2));
            }
            other => panic!("expected ChooseMode, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle); // the opponent's stack
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "their just-placed top trashed"
        );
        assert_eq!(c.players[1].trash, vec!["T-FLOW".to_string()]);
        assert_eq!(c.players[0].security.len(), 4, "untouched 3 + the recovery");
    }

    // §15-7: declining the "by trashing …" cost skips trash AND recovery — but step 1's
    // mandatory placement stands (face down, on top).
    #[test]
    fn box1_decline_leaves_placed_card_and_skips_recovery() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].hand = vec!["ST23-05".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = sec(2);
        g.players[1].battle = vec![inst(5, &["T-FLOW"], false), inst(6, &["T-FHI"], false)];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 3, "the placement stands");
        let top = c.players[1].security.last().expect("top");
        assert_eq!(top.card, "T-FLOW", "the placed Digimon is the new top");
        assert!(!top.faceup, "placed face down (§3-1-3-5)");
        assert!(c.players[1].trash.is_empty(), "nothing trashed on decline");
        assert_eq!(c.players[0].security.len(), 2, "no recovery");
        assert_eq!(c.players[0].deck.len(), 3, "only the §8-1-3 digivolve draw");
    }

    // "Then," is sequential and independent: with NO opponent Digimon step 1 is skipped but
    // the recovery clause still runs (your own stack is then the most).
    #[test]
    fn box1_recovery_runs_even_with_no_opponent_digimon() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].hand = vec!["ST23-05".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = sec(1);
        let mut e = Engine::new(g, &reg);
        // No step-1 pick at all — the first pause is the recovery gate.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("gate").kind.selection_kind(),
            DecisionKind::YesNo | DecisionKind::Confirm
        ));
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "own top trashed (the unique most), then recovery +1"
        );
        assert_eq!(c.players[0].trash, vec!["T-FILL".to_string()]);
        assert_eq!(c.players[0].deck.len(), 1, "digivolve draw + recovery card");
    }

    // Box 2 happy path: a §14 BATTLE deletion of ANOTHER [Glowing Dawn] Digimon is
    // prevented (cause-unqualified) and the top security card is paid.
    #[test]
    fn box2_prevents_battle_deletion_of_gd_digimon_paying_security() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].battle = vec![inst(5, &["ST23-05"], false), inst(6, &["T-GDV"], true)];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        // 15000 vs 3000 → the GD victim would be deleted in battle → the box asks.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(6),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the battle deletion was prevented"
        );
        assert_eq!(c.players[1].security.len(), 1, "the cost was paid");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Deleted { .. })),
            "a prevented deletion logs no Deleted event"
        );
    }

    // Box 2 protects Habakirimon ITSELF (the board poll includes the leaver), and the
    // `[Once Per Turn]` burns on that acceptance: the SECOND GD leaver in the same effect
    // gets no offer and dies.
    #[test]
    fn box2_protects_itself_and_opt_burns_within_the_turn() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["T-DBL".into()];
        g.players[1].battle = vec![inst(5, &["ST23-05"], false), inst(6, &["T-GDV"], false)];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        // The opponent's Option deletes iid 5 (Habakirimon) then iid 6 (the GD victim).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        // One gate only: the self-protection. The second deletion finds the OPT spent —
        // no further pause, the victim dies.
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 5),
            "Habakirimon prevented its OWN deletion"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 6),
            "the second GD leaver is NOT protected (§15-14-1 OPT burned)"
        );
        assert_eq!(c.players[1].security.len(), 1, "exactly one cost paid");
    }
}
