//! BT17-038 Sakuyamon（サクヤモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 11 / digivolve Yellow 3 from Lv.5
//!   / Mega / Data / [Shaman].
//! Effect: [Special Digivolution Condition] [Digivolve] [Sakuyamon: Maid Mode]: Cost 1
//!         ＜Barrier＞
//!         [When Digivolving] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, from
//!           your hand and without paying the cost, you may use 1 5 cost or lower Option card that
//!           has [Plug-In] in its name or is yellow.
//!         [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, until
//!           the end of your opponent's turn, their effects can't return this Digimon to the hand
//!           or deck.
//! Inherited: (none)
//! Security: (none)
//! Q&A (shared family): Q2788/Q2789 — the "when you use an Option" trigger fires after the used
//!   Option's [Main], only on an actual USE; Q5457/Q5458 — the ≥2 check reads the current use cost at declaration.
//!
//! References: §4-22.

use crate::card_query::catalog::bt17_038 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_038::DEBUFF_PICK;

use crate::decision::prompt::catalog::bt17_038::USE_PICK;

/// "1 5 cost or lower Option card that has [Plug-In] in its name or is yellow": an Option with a
/// printed cost ≤5 whose NAME contains "Plug-In" (§2-3-1-3) OR whose colours include yellow.
fn plug_in_name_or_yellow_option_le5(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    ctx.option_use_cost(ctx.controller, CardZone::Hand, &d)
        .matches(|cost| cost <= 5)
        && (d.matches_option_name(&query::PRINTED_1) || d.option_has_color(Color::Yellow))
}

// [When Digivolving]: −6000 to 1 opp Digimon (mandatory), then the optional FREE ≤5 Option use.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "1 of your opponent's Digimon gets -6000 DP for the turn." — mandatory; none → skipped.
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        return use_option_after_dp(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        use_option_after_dp(ctx)
    }))
}

fn use_option_after_dp(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    play_or_use_free(
        ctx,
        &mut ops,
        PlayUsePermission::UseOnly,
        |d| plug_in_name_or_yellow_option_le5(ctx, d),
        &USE_PICK,
    )?;
    Ok(ops_or_nothing(ops))
}

// [Your Turn][Once Per Turn] (When::WhenOptionUsed): using a cost≥2 Option makes the opponent's
// effects unable to return THIS Digimon to hand/deck until the end of their turn.
fn inherited_option_used_immunity(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // Q5457/Q5458: read the used card's ORIGINAL/printed use cost.
    if !facts.use_cost().at_least(2) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![me],
        immunity: Immunity::ReturnByOpponentEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-038",
    name: "サクヤモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Sakuyamon: Maid Mode]: Cost 1 (exact name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("サクヤモン：巫女モード"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN],
    properties: &[Property::Barrier],
    effect_texts: &[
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
                "[When Digivolving] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, from your hand and without paying the cost, you may use 1 5 cost or lower Option card that has [Plug-In] in its name or is yellow.",
                "【進化時】ターン終了まで、相手のデジモン1体をDP-6000。その後、自分の手札から、名称に「プラグイン」を含むか黄の使用コスト5以下のオプションカード1枚をコストを支払わずに使用できる。",
                "【進化時】在回合結束前，對方1隻數碼寶貝的DP值-6000。之後，從我方手牌中，1張名稱包含「外掛程式」或黃色消耗值5以下的行動卡不需耗費消耗值即可使用。",
                "【进化时】直到回合结束为止，对方1只数码宝贝的DP-6000。此后，可以从我方的手牌中，不支付费用使用1张名称中包含“插件”或黄色的费用不高于5的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, until the end of your opponent's turn, their effects can't return this Digimon to the hand or deck.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、相手のターン終了まで、このデジモンは相手の効果で手札、デッキに戻らない。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在對方回合結束前，此數碼寶貝不會因對方的效果而放回手牌、卡組。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，直到对方的回合结束为止，此数码宝贝不会因对方的效果而放回到手牌、卡组。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_immunity(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MAID: CardDef = CardDef {
        number: "T-MAID",
        name: "サクヤモン：巫女モード",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "タオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A yellow Option (use cost 4 ≤ 5), [Main] draws 1 — the free-use candidate AND the cost≥2
    // trigger source for the [Your Turn] immunity box.
    static YELLOW_OPT: CardDef = CardDef {
        number: "T-YOPT",
        name: "Yellowopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // An opponent Option that bounces 1 of YOUR Digimon to hand — to probe the return immunity.
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(t),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_barrier() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT17-038"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "printed ＜Barrier＞"
        );
    }

    // Special digivolve: a [Sakuyamon: Maid Mode] source digivolves into this for cost 1, then the
    // [When Digivolving] −6000 lands and a yellow Option is used for free.
    #[test]
    fn maid_mode_line_costs_1_then_debuff_and_free_option() {
        let reg = Registry::new(vec![&CARD, &MAID, &LV5, &OPP, &YELLOW_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MAID"])); // a Maid Mode (Lv.6) source
        g.players[0].hand = vec!["BT17-038".into(), "T-YOPT".into()];
        g.players[0].deck = vec!["T-L5".into(); 4];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&USE_PICK) {
                assert_eq!(
                    crate::effective_dp(e.game(), &reg, 9),
                    2000,
                    "the DP step has landed before the independent use question"
                );
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // digivolve-line pick
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])), // −6000 target
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // free-use gate
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Option
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 1,
            "the [Maid Mode] special line cost 1; the Option use was free"
        );
        assert_eq!(crate::effective_dp(c, &reg, 9), 8000 - 6000, "-6000 landed");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YOPT"),
            "the used Option was trashed (free use)"
        );
    }

    // [Your Turn][OPT]: using a cost-2+ Option grants the opponent-scoped return immunity — an
    // opponent bounce then can't return this Digimon (it stays on the field).
    #[test]
    fn option_use_grants_return_immunity() {
        let reg = Registry::new(vec![&CARD, &LV5, &YELLOW_OPT, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 0; // your turn — the immunity box scopes [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-038"]));
        g.players[0].hand = vec!["T-YOPT".into(), "T-BNC".into()];
        g.players[0].deck = vec!["T-L5".into(); 4];
        let mut e = Engine::new(g, &reg);
        // Use the cost-4 Option → grants the opponent-scoped return immunity to Sakuyamon (iid 1).
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        // Now p0 uses its own Bouncer targeting... it bounces an OPPONENT Digimon, so to probe the
        // immunity we instead assert the immunity buff is present on Sakuyamon.
        let c = e.committed();
        assert!(
            c.players[0].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "Sakuyamon gained the opponent-scoped return immunity after a cost-2+ Option use"
        );
    }

    // The immunity is SCOPED to the opponent: after the real grant, your OWN effect still returns
    // Sakuyamon to hand; with the buff live, the OPPONENT's bounce is blocked. Revert the grant to
    // the unscoped `ReturnByEffects` → the own-side bounce is blocked → the first half fails;
    // disable the scoped arm in `Sim::immune_to_return` → the second half fails.
    #[test]
    fn return_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: return iid 1 (p0's OWN Sakuyamon) to hand.
        static OWN_BOUNCER: CardDef = CardDef {
            number: "T-OBNC",
            name: "Ownbouncemon",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV5, &YELLOW_OPT, &OWN_BOUNCER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-038"]));
        g.players[0].battle.push(inst(2, &["T-OBNC"]));
        g.players[0].hand = vec!["T-YOPT".into()];
        g.players[0].deck = vec!["T-L5".into(); 4];
        let mut e = Engine::new(g, &reg);
        // Drive the REAL grant (cost-4 Option use fires the [Your Turn][OPT] box).
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "precondition: the protection is live"
        );
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT17-038".to_string()),
            "your OWN effect still returns Sakuyamon to hand"
        );
        // Opponent side: a fresh board with the scoped buff live; THEIR bounce is blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 7;
        g2.memory = -5;
        g2.next_iid = 30;
        // The driver is a BATTLE Tamer, not a hand Option: p1 holds no blue card, so a blue
        // Option would be unusable (§4-22 colour requirement) and the phase would pass vacuously.
        static OPP_BOUNCER: CardDef = CardDef {
            number: "T-PBNC",
            name: "Oppbouncemon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg2 = Registry::new(vec![&CARD, &OPP_BOUNCER]);
        let mut me2 = inst(1, &["BT17-038"]);
        me2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(me2);
        g2.players[1].battle.push(inst(10, &["T-PBNC"]));
        let mut e2 = Engine::new(g2, &reg2);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert!(
            e2.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's effect can't return Sakuyamon"
        );
    }

    // The immunity box does NOT fire for a cost-1 Option (below ≥2).
    #[test]
    fn no_immunity_below_cost2() {
        static OPT1: CardDef = CardDef {
            number: "T-OPT1",
            name: "Smallopt",
            card_type: CardType::Option,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(1),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV5, &OPT1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-038"]));
        g.players[0].hand = vec!["T-OPT1".into()];
        g.players[0].deck = vec!["T-L5".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "no immunity for a cost-1 Option"
        );
    }
    #[test]
    fn free_use_includes_a_qualifying_dual_but_not_a_yellow_digimon() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT17-035".into()]));
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["ST1-03".into()]));
        g.players[0].hand = vec!["BT17-038".into(), "ST24-07".into(), "ST3-04".into()];
        g.players[0].deck = vec!["ST1-02".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseCards { options, .. } = &e.decision().unwrap().kind else {
            panic!("card pick");
        };
        assert_eq!(options, &["ST24-07"]);
        let mut state = e.answer_choice(Answer::Indices(vec![0]));
        for _ in 0..8 {
            if state != StepResult::AwaitDecision {
                break;
            }
            state = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(state, StepResult::Idle);
        assert_eq!(e.committed().memory, 7, "only digivolution costs memory");
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "ST24-07")
        );
        assert!(e.committed().players[0].hand.iter().any(|c| c == "ST3-04"));
    }
}
