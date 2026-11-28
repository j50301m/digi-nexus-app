//! BT16-095 Shine of Bee（シャインオブビー） — Option / Green / play cost 7
//! [Effect]
//!   [Main] Suspend 2 of your opponent's Digimon. Then, return all of your opponent's suspended
//!     Digimon with the lowest DP to the bottom of the deck. All of your Digimon get +3000 DP until
//!     the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: (no official Q&A).
//!
//! - "All of your Digimon get +3000 DP until the end of your opponent's turn" — a period aura after the complete return, including later entrants.
//!
//! References: §15-15-5-3, §2-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_095::SUSPEND_PICK;

fn main_shine_of_bee(ctx: &Ctx) -> RunResult {
    // "Suspend 2 of your opponent's Digimon" — MANDATORY (min 2, ST17-08 idiom); §15-10-2-1 do-what-you-
    // can if fewer than 2 exist (`choose_iids` auto-takes all when `options.len() < min`).
    let to_suspend = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 2, 2, &SUSPEND_PICK)?;
    let ops = Simultaneous::Suspend {
        targets: to_suspend,
    }
    .into_ops();
    if ops.is_empty() {
        return bottom_lowest_suspended_then_buff(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        bottom_lowest_suspended_then_buff(ctx)
    }))
}

/// "Then, return all of your opponent's suspended Digimon with the lowest DP to the bottom of the
/// deck. All of your Digimon get +3000 DP until the end of your opponent's turn." — read on the
/// board the suspends really left. §15-15-5-3: a Digimon that "isn't affected by your effects" may
/// still be CHOSEN by the suspend and simply not become suspended, so the set is asked of the
/// resolved board rather than predicted from what was picked.
fn bottom_lowest_suspended_then_buff(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let suspended: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    let min_dp = CardNumber::lowest(suspended.iter().map(|iid| ctx.dp(iid)));
    if min_dp.exists() {
        let mut batch_targets = Vec::new();
        for iid in &suspended {
            if ctx.dp(iid) == min_dp {
                batch_targets.push(iid.clone());
            }
        }
        ops.extend(
            Simultaneous::ReturnToDeck {
                targets: batch_targets,
                top: false,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        return period_dp_bonus(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| period_dp_bonus(ctx)))
}

fn period_dp_bonus(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        max_level: None,
        suspended: None,
        controller: ctx.controller,
        dp: 3000,
        restriction: None,
        max_digivolution_cards: None,
        side: AuraSide::Own,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-095",
    name: "シャインオブビー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(7),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Suspend 2 of your opponent's Digimon. Then, return all of your opponent's suspended Digimon with the lowest DP to the bottom of the deck. All of your Digimon get +3000 DP until the end of your opponent's turn.",
                "【メイン】相手のデジモン2体をレストさせる。その後、最もDPの低いレスト状態の相手のデジモン全てをデッキの下に戻す。相手のターン終了まで、自分のデジモン全てをDP+3000。",
                "【主要】使對方2隻數碼寶貝休息。之後，將對方DP值最低休息狀態的數碼寶貝全數放回卡組下面。在對方回合結束前，我方數碼寶貝全體DP值+3000。",
                "【主要】将对方的2只数码宝贝转换为休息状态。此后，将对方所有DP最低且处于休息状态的数码宝贝放回到其卡组最下方。直到对方的回合结束为止，我方所有数码宝贝的DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_shine_of_bee(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_shine_of_bee(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GREEN3, &OPP_LOW, &OPP_HIGH])
    }

    // §15-15-5-3: a Digimon may be CHOSEN by "suspend 2" and still not become suspended. The "Then"
    // reads the resolved board, so the one that never suspended is not "a suspended Digimon with the
    // lowest DP". Reverting the two-step split unions the chosen targets back in, and the 4000-DP
    // Digimon that was never suspended is deck-bottomed instead of the 9000-DP one that was.
    #[test]
    fn a_chosen_target_that_never_suspended_is_not_suspended() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-G3"));
        g.players[0].hand = vec!["BT16-095".into()];
        let mut low = inst(10, "T-OLO"); // DP 4000 — but it cannot be suspended
        low.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(low);
        g.players[1].battle.push(inst(11, "T-OHI")); // DP 9000 — really suspends
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Digimon that never suspended stays on the field"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the only really-suspended Digimon is the lowest-DP suspended one"
        );
    }

    // The other §15-15-5-3 route to the same place: not a §15-1-3 prohibition on suspending, but
    // "isn't affected by your opponent's Option effects" — chosen by the suspend, unaffected by it.
    // This card IS the Option, so the immunity refuses at the checkpoint rather than at the
    // `Op::Suspend` handler; the "Then" must reach the same answer either way.
    #[test]
    fn a_chosen_target_immune_to_the_option_is_not_suspended() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-G3"));
        g.players[0].hand = vec!["BT16-095".into()];
        let mut low = inst(10, "T-OLO"); // DP 4000 — chosen, but this Option cannot affect it
        low.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentOptionEffects),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(low);
        g.players[1].battle.push(inst(11, "T-OHI")); // DP 9000 — really suspends
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "the immune Digimon was chosen but never suspended, so it stays on the field"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the only really-suspended Digimon is the lowest-DP suspended one"
        );
    }

    // [Main]: suspend 2 opponents → return all suspended lowest-DP to deck bottom → your Digimon +3000.
    #[test]
    fn main_suspends_returns_lowest_and_buffs() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-G3")); // your Digimon (green §4-22)
        g.players[0].hand = vec!["BT16-095".into()];
        let opp_deck_before = g.players[1].deck.len();
        g.players[1].battle.push(inst(10, "T-OLO")); // DP 4000 (the lowest after suspend)
        g.players[1].battle.push(inst(11, "T-OHI")); // DP 9000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The lowest-DP suspended opponent (iid 10, DP 4000) returned to the deck bottom; iid 11 stays.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP Digimon returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP Digimon stays"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "one went to the deck bottom"
        );
        // Your Digimon got +3000 (3000 base → 6000).
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000, "your Digimon +3000");
    }

    // Tie on lowest DP → ALL tied Digimon are returned (the text says "all … with the lowest DP").
    #[test]
    fn returns_all_tied_lowest() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-G3"));
        g.players[0].hand = vec!["BT16-095".into()];
        g.players[1].battle.push(inst(10, "T-OLO")); // 4000
        g.players[1].battle.push(inst(11, "T-OLO")); // 4000 — tie
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10, 11]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both tied lowest returned"
        );
    }

    // [Security]: runs the [Main] (suspend/return/buff).
    #[test]
    fn security_activates_main() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-G3")); // p1 attacker; only the security owner's Digimon receive +3000
        g.players[0].security = vec!["BT16-095".into()];
        g.players[0].battle.push(inst(10, "T-OLO")); // p0 is the security owner; p1 is the opponent here
        // From the security owner's (p0) POV the opponent is p1. Give p1 a Digimon to suspend/return.
        g.players[1].battle.push(inst(11, "T-OLO"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // suspend whatever p1 Digimon are offered to p0's security effect
                    let pick: Vec<crate::Iid> = options.into_iter().take(2).collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // p0's Digimon (T-OLO, base 4000) got +3000 (the security effect's controller is p0) → 7000.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000,
            "[Security] buffed the owner's Digimon"
        );
    }
    #[test]
    fn return_would_finishes_before_period_buff_includes_child_play() {
        static WATCHER: CardDef = CardDef {
            number: "T-RETURN89",
            name: "Return observer",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::WouldLeaveSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.pick_yesno_prompt(&PromptRef::fixture(PromptText::uniform(
                            "Play a child before leaving?",
                        )))? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: 0,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for accept in [false, true] {
            let reg = Registry::new(vec![&CARD, &GREEN3, &WATCHER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, GREEN3.number));
            g.players[0].hand = vec![
                CARD.number.into(),
                GREEN3.number.into(),
                GREEN3.number.into(),
            ];
            g.players[1].battle.push(inst(2, WATCHER.number));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
            assert_eq!(
                crate::effective_dp(e.game(), &reg, 1),
                3000,
                "the return has not finished"
            );
            assert_eq!(e.answer_choice(Answer::Bool(accept)), StepResult::Idle);
            assert!(e.game().players[1].battle.is_empty());
            assert_eq!(e.game().players[1].deck, [WATCHER.number]);
            assert_eq!(e.game().players[0].battle.len(), if accept { 2 } else { 1 });
            for recipient in &e.game().players[0].battle {
                assert_eq!(crate::effective_dp(e.game(), &reg, recipient.iid), 6000);
            }
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle
            );
            for recipient in &e.game().players[0].battle {
                assert_eq!(
                    crate::effective_dp(e.game(), &reg, recipient.iid),
                    6000,
                    "the period bonus also covers a later ordinary play"
                );
            }
        }
    }
}
