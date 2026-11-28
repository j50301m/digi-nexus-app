//! BT16-055 Namakemon（ナマケモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / digivolve Black 2 from Lv.3
//!   / Champion / Virus / [Puppet].
//! Effect: [Special Digivolution Condition] [Digivolve] [Pulsemon]: Cost 2
//!         [On Play] [When Digivolving] If you have 3 or more security cards, until the end of your
//!           opponent's turn, 1 of your Digimon can't have its DP reduced by your opponent's effects
//!           and isn't affected by ＜De-Digivolve＞ effects. If you have 3 or fewer, 1 of your Digimon
//!           gains ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn.
//! Inherited: [All Turns] While this Digimon has [Pulsemon] in its text, it gets +1000 DP.
//! Security: (none)
//! Q&A: Q2644 — with EXACTLY 3 security, BOTH branches fire.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_055::BLOCKER_REBOOT_YOURS;
use crate::decision::prompt::catalog::bt16_055::IMMUNE_YOURS;

fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let dur = until_their_turn_end(ctx);
    let mut ops = Vec::new();
    // 3+ security → 1 of yours: immune to opp DP-reduction + immune to ＜De-Digivolve＞.
    if sec >= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNE_YOURS)?
    {
        ops.push(Op::GrantImmunity {
            targets: vec![target.clone()],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: dur.clone(),
        });
        ops.push(Op::GrantImmunity {
            targets: vec![target],
            immunity: Immunity::DeDigivolve,
            duration: dur,
        });
    }
    if ops.is_empty() {
        return keywords_after_immunity(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        keywords_after_immunity(ctx)
    }))
}

fn keywords_after_immunity(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let dur = until_their_turn_end(ctx);
    let mut ops = Vec::new();
    // 3 or fewer security → 1 of yours gains ＜Blocker＞ + ＜Reboot＞.
    if sec <= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BLOCKER_REBOOT_YOURS)?
    {
        ops.push(Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        });
        ops.push(Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Reboot,
            duration: dur,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-055",
    name: "ナマケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Pulsemon]: Cost 2 — bare [Pulsemon] exact name.
        DigivolveReq {
            cost: 2,
            name_exact: Some("パルスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] If you have 3 or more security cards, until the end of your opponent's turn, 1 of your Digimon can't have its DP reduced by your opponent's effects and isn't affected by ＜De-Digivolve＞ effects. If you have 3 or fewer, 1 of your Digimon gains ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn.",
            "【登場時】【進化時】自分のセキュリティが3枚以上なら、相手のターン終了まで、自分のデジモン1体は相手の効果でDPをマイナスされず、≪退化≫の効果を受けない。自分のセキュリティが3枚以下なら、相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫と≪再起動≫を得る。",
            "【登場時】【進化時】若我方安全區卡片有3張以上，在對方回合結束前，我方1隻數碼寶貝不會因對方的效果減少DP值，也不受《退化》的效果影響。若我方安全區卡片在3張以下，在對方回合結束前，我方1隻數碼寶貝獲得《格擋》和《再起動》。",
            "【登场时】【进化时】若我方持有3张或更多的安防卡牌，则直到对方的回合结束为止，我方1只数码宝贝不会因对方的效果而减少DP，不会受到《退化》效果影响。若我方持有的安防卡牌不多于3张，则直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》和《重启》效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                inherited_pulsemon_condition(
                    ctx,
                    &crate::card_query::catalog::bt16_055::TEXT_PULSEMON,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_LV3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] at EXACTLY 3 security → BOTH branches: immunities on one ally + Blocker/Reboot on another.
    #[test]
    fn exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &SRC_LV3, &FILLER, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC3"])); // the digivolve source (iid 2)
        g.players[0].battle.push(inst(3, &["T-ALLY"])); // a second ally for the second pick
        g.players[0].hand = vec!["BT16-055".into()];
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&BLOCKER_REBOOT_YOURS) {
                let modifiers = crate::collect_modifiers(e.game(), &reg, 2);
                assert!(
                    modifiers.contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
                );
                assert!(modifiers.contains(&Modifier::Immune(Immunity::DeDigivolve)));
            }
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&IMMUNE_YOURS) =>
                {
                    e.answer_choice(Answer::Iids(vec![2])) // immunities on the digivolved Namakemon
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])), // Blocker/Reboot on ally
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "iid 2 immune to opponent DP reduction (3+ branch)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 2).contains(&Modifier::Immune(Immunity::DeDigivolve)),
            "iid 2 immune to ＜De-Digivolve＞ (3+ branch)"
        );
        assert!(
            crate::has_keyword(c, &reg, 3, Property::Blocker),
            "iid 3 ＜Blocker＞ (≤3 branch)"
        );
        assert!(
            crate::has_keyword(c, &reg, 3, Property::Reboot),
            "iid 3 ＜Reboot＞ (≤3 branch)"
        );
    }

    // 4 security → only the immunity branch (no Blocker/Reboot).
    #[test]
    fn four_security_only_immunity_branch() {
        let reg = Registry::new(vec![&CARD, &SRC_LV3, &FILLER, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC3"]));
        g.players[0].hand = vec!["BT16-055".into()];
        g.players[0].security = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Blocker),
            "no ＜Blocker＞ at 4 security"
        );
    }

    // box0 [On Play] at exactly 3 security → BOTH branches: immunities on self + Blocker/Reboot on
    // the ally.
    #[test]
    fn on_play_exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 4;
        g.next_iid = 30; // the played Namakemon lands at iid 30
        g.players[0].battle.push(inst(3, &["T-ALLY"])); // a second ally for the second pick
        g.players[0].hand = vec!["BT16-055".into()];
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&IMMUNE_YOURS) =>
                {
                    e.answer_choice(Answer::Iids(vec![30])) // immunities on self
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])), // Blocker/Reboot on ally
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 30)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "self immune to opponent DP reduction (3+ branch)"
        );
        assert!(
            crate::has_keyword(c, &reg, 3, Property::Blocker),
            "ally ＜Blocker＞ (≤3 branch)"
        );
        assert!(
            crate::has_keyword(c, &reg, 3, Property::Reboot),
            "ally ＜Reboot＞ (≤3 branch)"
        );
    }
    // The DP immunity is SCOPED (the De-Digivolve one deliberately is NOT — no 「相手の」 on that
    // clause): after the real grant, your OWN reduction still applies; with the buff live, the
    // OPPONENT's reduction is blocked. Revert the DP grant to unscoped `DpReduction` → the
    // own-side half fails; disable the scoped arm in `Sim::immune_to_dp_reduction` → the opponent
    // half fails.
    #[test]
    fn dp_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: -2000 to iid 2 (p0's OWN protected Digimon).
        static OWN_DEBUFF: CardDef = CardDef {
            number: "T-OWND",
            name: "Owndebuffmon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(2),
                                delta: -2000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 [Main]: -2000 to iid 2 from the OPPONENT's side.
        static OPP_DEBUFF: CardDef = CardDef {
            number: "T-OPPD",
            name: "Oppdebuffmon",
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
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(2),
                                delta: -2000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC_LV3, &FILLER, &OWN_DEBUFF, &OPP_DEBUFF]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC3"]));
        g.players[0].battle.push(inst(3, &["T-OWND"]));
        g.players[0].hand = vec!["BT16-055".into()];
        g.players[0].security = vec!["T-FILL".into(); 4]; // 3+ branch only
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 2)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "precondition: the protection is live"
        );
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            2000,
            "your OWN effect still reduces the DP (Namakemon 4000 − 2000)"
        );
        // Opponent side: fresh board with the scoped buff live; THEIR reduction is blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 5;
        g2.memory = -5;
        g2.next_iid = 40;
        let mut mine = inst(2, &["BT16-055"]);
        mine.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(mine);
        g2.players[1].battle.push(inst(10, &["T-OPPD"]));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e2.committed(), &reg, 2),
            4000,
            "the OPPONENT's effect can't reduce the DP"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        static HOST: CardDef = CardDef {
            number: "TEST-DP-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            name: "パルスモン",
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
        host.suspended = false;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}
