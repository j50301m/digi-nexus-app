//! BT24-101 Jupitermon（ユピテルモン） — Digimon / Yellow / Lv.6 / DP 13000 / play 12 / Mega / Vaccine /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.5: Cost 5.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[TS] trait: Cost 5
//!   [Digivolve] Lv.5 w/[Aegiochusmon] in name: Cost 1 for each of your security cards
//! [Effect]
//!   [On Play] [When Digivolving] Trash your top security card and 1 of your opponent's Digimon gets
//!     -13000 DP until their turn ends. Then, if you have 1 or fewer security cards,
//!     ＜Recovery +2 ≪Deck≫＞.
//!   [All Turns] [Once Per Turn] When your security stack is removed from, trash your opponent's top
//!     security card.
//!   [All Turns] [Once Per Turn] When any of your [TS] trait Digimon or Tamers would leave the
//!     battle area, by trashing your top security card, they don't leave.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q5714, Q5715, Q5716, Q5717, Q5718, §13, §17.

use crate::card_query::catalog::bt24_101 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_101::DP_DEBUFF_PICK;
use crate::decision::prompt::catalog::bt24_101::LEAVE_PREVENT_GATE;

/// M15: the [Aegiochusmon]-name line costs 1 per your security card (Q5714: 0 security ⇒ 0). The
/// other lines keep their printed flat cost — this fn overrides ONLY the name-keyed line.
fn aegiochusmon_line_cost(req: &DigivolveReq, ctx: &PersistentCtx) -> Option<i32> {
    (req.name == Some("アイギオテュースモン"))
        .then(|| ctx.game.security_len(ctx.controller).min(i32::MAX as usize) as i32)
}

/// Trash security, then choose the DP target; recovery reads the resulting security stack.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    // "Trash your top security card" (a no-op with 0 security).
    Ok(Outcome::then_sequence(
        vec![Op::TrashSecurityTop { player: me, n: 1 }],
        move |ctx, _| {
            let mut ops = Vec::new();
            // "and 1 of your opponent's Digimon gets -13000 DP until their turn ends" (mandatory pick when a
            // target exists — an independent half, not gated on the security trash).
            if let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DEBUFF_PICK)?
            {
                ops.push(Op::ModifyDp {
                    iid: target,
                    delta: -13000,
                    duration: until_their_turn_end(ctx),
                });
            }
            // "Then, if you have 1 or fewer security cards, ＜Recovery +2 ≪Deck≫＞." — the count is the
            // security stack as it stands after the trash (§15-8-3-7).
            let recover = move |ctx: &Ctx| {
                Ok(if ctx.game.security_len(me) <= 1 {
                    Outcome::Sequence(vec![Op::ToSecurityFromDeck { player: me, n: 2 }])
                } else {
                    Outcome::Nothing
                })
            };
            if ops.is_empty() {
                recover(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, move |ctx, _| recover(ctx)))
            }
        },
    ))
}

/// effect[2] `[All Turns][OPT]` (`When::WhenSecurityRemoved`): when YOUR security stack is removed
/// from, trash the opponent's top security card.
fn on_your_security_removed(ctx: &Ctx) -> RunResult {
    // `Event::SecurityRemoved{player}` carries the owner whose stack lost a card — gate to "your".
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

/// effect[3] `[All Turns][OPT]` (`When::WouldLeaveBoard`): your [TS] Digimon/Tamer would leave — by
/// trashing your top security card, it doesn't leave.
static TS_LEAVE_PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                true && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && (d.is_digimon || d.is_tamer)
                        && d.matches_trait(&query::TRAIT_EXACT_TS)
                })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static TS_LEAVE_PREVENT_STAGES: EffectStage = TS_LEAVE_PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT24-101",
    name: "ユピテルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Yellow Lv.5 line, cost 5.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special] Lv.5 w/[TS] trait, cost 5 (colour-agnostic trait line).
        DigivolveReq {
            level: Some(5),
            cost: 5,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
        // [Special] Lv.5 w/[Aegiochusmon] in name — M15 prices this line at 1 per security card
        // (the printed sentinel cost is overridden by `dynamic_line_cost`).
        DigivolveReq {
            level: Some(5),
            cost: 0,
            name: Some("アイギオテュースモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    dynamic_line_cost: Some(aegiochusmon_line_cost),
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash your top security card and 1 of your opponent's Digimon gets -13000 DP until their turn ends. Then, if you have 1 or fewer security cards, ＜Recovery +2 ≪Deck≫＞.",
                "【登場時】【進化時】自分のセキュリティを上から1枚破棄し、相手のターン終了まで、相手のデジモン1体をDP-13000。その後、自分のセキュリティが1枚以下なら、≪リカバリー+2《デッキ》≫。",
                "【登場時】【進化時】從我方安全區最上面廢除1張卡片、在對方回合結束前，對方1隻數碼寶貝的DP值-13000。之後，若自己安全區卡片在1張以下，《復活+2《卡組》》。",
                "【登场时】【进化时】丢弃我方安防区最上方的1张卡牌，且直到对方的回合结束为止，对方1只数码宝贝的DP-13000。此后，若我方持有的安防卡牌不多于1张，则《恢复+2〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [TS] trait Digimon or Tamers would leave the battle area, by trashing your top security card, they don't leave.",
                "【お互いのターン】[ターンに1回]特徴に「TS」を持つ自分のデジモン/テイマーがバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「TS」特徵的數碼寶貝/馴獸師即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“TS”特征的数码宝贝/驯兽师将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_your_security_removed(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TS_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Digivolve sources.
    static Y5_TS: CardDef = CardDef {
        number: "T-Y5TS",
        name: "アイギオテュースモン: Fake", // contains "Aegiochusmon" → the name line
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static Y5_PLAIN: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellowfivemon", // yellow Lv.5, no TS, no Aegiochusmon → the flat printed line only
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A [TS] Tamer that can be the leaver (protected).
    static TS_TAMER: CardDef = CardDef {
        number: "T-TSTAM",
        name: "TStamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // An opponent-effect deletion driver (an Option that deletes the opponent's — here p0's —
    // FIRST battle instance, so it can target a Digimon OR a Tamer, unlike a Digimon-only pick).
    fn del_first_opponent(ctx: &Ctx) -> RunResult {
        let opp = 1 - ctx.controller;
        let Some(iid) = ctx.game.battle(opp).next().map(|i| i.iid()) else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid,
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_first_opponent(ctx),
        })],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Regression (D4/Q5718): TWO [TS] cards (a Digimon AND a Tamer) leaving in ONE op
    // batch are BOTH saved by a single security trash (one OPT burn). Revert to
    // `Replace::PreventLeave` → the [Once Per Turn] cap stops the second → this fails.
    #[test]
    fn one_security_trash_saves_all_simultaneous_ts_leavers() {
        static MASS_DELETER: CardDef = CardDef {
            number: "T-MDEL",
            name: "Massdeleter",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::Delete {
                            targets: vec![ctx.game.test_reference(1), ctx.game.test_reference(3)],
                        }
                        .into_ops(),
                    ))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &Y5_TS, &TS_TAMER, &OPP, &MASS_DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y5TS"])); // qualifier A ([TS] Digimon)
        g.players[0].battle.push(inst(3, &["T-TSTAM"])); // qualifier B ([TS] Tamer)
        g.players[0].battle.push(inst(2, &["BT24-101"])); // the rescuer (itself [TS], not leaving)
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // a red field card (the Option's colour)
        g.players[1].hand = vec!["T-MDEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the rescue gate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "stuck on {:?}", e.decision());
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1)
                && c.players[0].battle.iter().any(|i| i.iid == 3),
            "ONE activation saved BOTH simultaneously-leaving [TS] cards (Q5718)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "exactly ONE security card paid the cost"
        );
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 3, "3 digivolve lines");
        assert!(
            CARD.dynamic_line_cost.is_some(),
            "M15 per-line cost fn present"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "TS"));
    }

    // M15 + Q5714: digivolve from an [Aegiochusmon]-name Lv.5 — the name line costs 1 per security
    // card (here 2), the cheaper distinct cost vs the flat 5.
    #[test]
    fn m15_aegiochusmon_line_prices_per_security() {
        let reg = Registry::new(vec![&CARD, &Y5_TS, &Y5_PLAIN, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5TS"])); // matches TS line (5) AND name line (security count)
        g.players[0].hand = vec!["BT24-101".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2]; // name line = 2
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
                // Pick the cheapest requirement group (the name line costs 2).
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                // No opponent Digimon → the box's DP pick auto-skips; answer anything else safely.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-101")),
            "digivolved into Jupitermon"
        );
    }

    // Box 1 (On Play): trash your top security + -13000 DP to an opponent Digimon; with ≤1 security
    // after the self-trash → Recovery +2 (deck → security).
    #[test]
    fn on_play_trashes_own_security_debuffs_and_recovers() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT24-101".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // 1 → after trash 0 ≤ 1 → Recovery
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"])); // the -13000 DP target (13000 → 0 → deleted §17)
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().expect("d").prompt.label.as_ref() == Some(&DP_DEBUFF_PICK) {
                assert!(e.game().players[0].security.is_empty());
                assert_eq!(e.game().players[0].trash.len(), 1);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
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
        let c = e.committed();
        // The opponent Digimon dropped to 0 DP and was deleted by the §17 rule check (Q5716).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the -13000 DP target was deleted at 0 DP"
        );
        // Recovery +2 placed 2 cards onto security (started 1, trashed 1 → 0, then +2 = 2).
        assert_eq!(
            c.players[0].security.len(),
            2,
            "self-trash (−1) then ＜Recovery +2＞"
        );
    }

    // Q5435: the trashed card's trigger waits until the current effect finishes.
    #[test]
    fn recovery_reads_the_post_trash_stack_before_the_trashed_cards_trigger() {
        static REFILL: CardDef = CardDef {
            number: "T-REFILL",
            name: "Refillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            security_effects_on_effect_trash: true,
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck {
                                player: ctx.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &FILL, &REFILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT24-101".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-REFILL".into()), // top — trashed by step 1, refills 1
        ];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().expect("d").prompt.label.as_ref() == Some(&DP_DEBUFF_PICK) {
                assert_eq!(e.game().players[0].security.len(), 1);
                assert!(e.game().players[0].trash.iter().any(|c| c == "T-REFILL"));
                assert_eq!(e.game().players[0].deck.len(), 4);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-REFILL"),
            "the flagged top card was trashed by step 1"
        );
        assert_eq!(
            c.players[0].security.len(),
            4,
            "trash to 1, recover 2, then resolve the trashed card's recovery"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the parent recovery and the later card trigger both resolve"
        );
    }

    // Box 3 (WouldLeaveBoard): an opponent-effect deletion of your [TS] Digimon is prevented by
    // trashing your top security card. Driven by the opponent USING a deleter Option (a real
    // effect-leave through the engine — the `delete` path is engine-internal, not card-callable).
    #[test]
    fn ts_digimon_leave_prevented_by_security_trash() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the deletion is by the opponent (p1)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        // p0's ONLY battle instance is the [TS] Jupitermon; p0 has a security card to pay the cost.
        g.players[0].battle.push(inst(1, &["BT24-101"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // p1's red colour source for the Option
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the leave-prevent gate
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the [TS] Jupitermon was prevented from leaving (didn't leave)"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed as the cost"
        );
    }

    // Revert-proof: with NO security card the cost can't be paid, so the [TS] Digimon leaves.
    #[test]
    fn ts_digimon_leaves_when_no_security_to_pay() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT24-101"]));
        // no security → §15-7-2 fail-closed → the prevent is not offered.
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "no security → the [TS] Digimon was deleted (not prevented)"
        );
    }

    // Box 3 also protects a [TS] TAMER (not just Digimon).
    #[test]
    fn ts_tamer_leave_prevented() {
        let reg = Registry::new(vec![&CARD, &TS_TAMER, &OPP, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        // p0's FIRST battle instance is the [TS] Tamer (the deleter targets it); Jupitermon is the
        // [TS] responder that prevents the leave.
        g.players[0].battle.push(inst(2, &["T-TSTAM"])); // the [TS] Tamer leaver (targeted)
        g.players[0].battle.push(inst(1, &["BT24-101"])); // the [TS] responder
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "the [TS] Tamer was prevented from leaving"
        );
    }
}
