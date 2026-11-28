//! BT13-099 Spencer Damon（大門英） — Tamer / Yellow / play 3
//! Traits: (none)
//! [Effect]
//!   [All Turns][Once Per Turn] When one of your yellow Digimon becomes suspended, 1 of your
//!     opponent's Digimon gets -1000 DP until the end of your opponent's turn.
//!   [End of Your Turn][Once Per Turn] If there're 6 or fewer total cards in both players' security
//!     stacks, until the end of your opponent's turn, this Tamer is also treated as a 3000 DP Digimon,
//!     can't digivolve, and gains ＜Blocker＞.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2347, Q5998, Q5999, Q6001.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_099::MINUS_PICK;

/// "6 or fewer total cards in both players' security stacks" (Q2355-style total across both).
fn total_security(game: Board<'_>) -> usize {
    (0..2usize).map(|__seat| game.security_len(__seat)).sum()
}

// [All Turns][OPT] When one of your YELLOW Digimon becomes suspended → an opponent Digimon -1000 DP
// until the end of your opponent's turn.
fn when_yellow_suspended_minus1000(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller && m.facts.is_digimon && m.facts.colors.contains(&Color::Yellow)
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -1000,
        duration: Duration::UntilNextTurn,
    }]))
}

// [End of Your Turn][OPT] if ≤6 total security → this Tamer is also a 3000 DP Digimon that can't
// digivolve and gains ＜Blocker＞ until the end of the opponent's turn.
fn end_of_turn_treat_as_digimon(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of YOUR Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if total_security(ctx.game) > 6 {
        return Ok(Outcome::Nothing); // "If there're 6 or fewer total cards …"
    }
    Ok(Outcome::Sequence(vec![
        Op::TreatTamerAsDigimon {
            iid: me.clone(),
            dp: 3000,
            duration: Duration::UntilNextTurn,
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: Duration::UntilNextTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-099",
    name: "大門英",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] If there're 6 or fewer total cards in both players' security stacks, until the end of your opponent's turn, this Tamer is also treated as a 3000 DP Digimon, can't digivolve, and gains ＜Blocker＞.",
                "【自分のターン終了時】[ターンに1回]お互いのセキュリティ合計が6枚以下なら、次の相手のターン終了まで、このテイマーはデジモン・DP3000としても扱い、進化できず、≪ブロッカー≫を得る。",
                "【我方回合結束時】［每回合1次］若雙方安全區卡片合計6張以下，在下一個對方回合結束前，此馴獸師即可視為數碼寶貝・DP3000，無法進化並獲得《格擋》。",
                "【我方的回合结束时】[每回合1次]若双方的安防卡牌合计不多于6张，则直到下个对方的回合结束为止，此驯兽师也视为数码宝贝·DP3000，无法进化，并获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your yellow Digimon becomes suspended, 1 of your opponent's Digimon gets -1000 DP until the end of your opponent's turn.",
                "【お互いのターン】[ターンに1回]黄の自分のデジモンがレストしたとき、次の相手のターン終了まで、相手のデジモン1体をDP-1000。",
                "【雙方回合】［每回合1次］我方黃色數碼寶貝休息時，在下一個對方回合結束前，對方1隻數碼寶貝的DP值-1000。",
                "【双方的回合】[每回合1次]当我方的黄色数码宝贝转换为休息状态时，直到下个对方的回合结束为止，对方1只数码宝贝的DP-1000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_yellow_suspended_minus1000(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_treat_as_digimon(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW_DIG: CardDef = CardDef {
        number: "T-YEL",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] suspends the yellow Digimon at a fixed iid.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: a yellow Digimon becomes suspended → an opponent Digimon gets -1000 DP.
    #[test]
    fn yellow_suspended_minus1000_opponent() {
        let reg = Registry::new(vec![&CARD, &YELLOW_DIG, &FOE, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-099"])); // the Tamer
        g.players[0].battle.push(inst(2, &["T-YEL"])); // a yellow Digimon (suspend target)
        g.players[0].battle.push(inst(3, &["T-SUS"])); // suspends iid 2
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "opponent Digimon -1000 DP"
        );
    }

    // While this Tamer is ALSO a Digimon (§4-3 / Q2228/Q2229 — it is both at once),
    // the effects it puts out are a Digimon's effects, so an opponent printing "isn't affected by
    // your opponent's Digimon effects" stops the -1000 DP. The engine used to type the source by
    // the card's PRINTED type alone (Tamer), and the protection let it straight through.
    //
    // This is one card doing it all: its own `[End of Your Turn]` is what makes it a Digimon (the
    // buff below is that effect's result), and blocking on the opponent's turn suspends it, which
    // is what fires the `[All Turns]` box.
    //
    // Revert proof: drop the instance from the source in `Sim::run_effect` (`sim/triggers.rs`) —
    //   `EffectSource::effect(&pe.source, BoxIdx::Effect(pe.effect_idx))`
    // in place of
    //   `EffectSource::effect(&pe.source, BoxIdx::Effect(pe.effect_idx)).on_instance(pe.iid)`
    // — and the first assertion goes red (the source types back to a bare Tamer and the -1000 lands).
    #[test]
    fn a_tamer_the_board_treats_as_a_digimon_puts_out_digimon_effects() {
        static IMMUNE_FOE: CardDef = CardDef {
            number: "T-IMMFOE",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        // `treated` = does this Tamer currently count as a Digimon too?
        fn run(treated: bool) -> i32 {
            let reg = Registry::new(vec![&CARD, &YELLOW_DIG, &IMMUNE_FOE, &SUSPENDER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 100;
            let mut tamer = inst(1, &["BT13-099"]);
            if treated {
                tamer.buffs_mut().push(Buff::rule(
                    BuffKind::TreatTamerAsDigimon { dp: 3000 },
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].battle.push(tamer);
            g.players[0].battle.push(inst(2, &["T-YEL"])); // the yellow Digimon that suspends
            g.players[0].battle.push(inst(3, &["T-SUS"])); // suspends iid 2
            let mut foe = inst(10, &["T-IMMFOE"]);
            foe.buffs_mut().push(Buff::rule(
                BuffKind::Immune(Immunity::OpponentDigimonEffects),
                crate::DurationData::Permanent,
            ));
            g.players[1].battle.push(foe);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                r = match kind {
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            crate::effective_dp(e.committed(), &reg, 10)
        }
        assert_eq!(
            run(true),
            6000,
            "treated as a Digimon: the -1000 is an opponent Digimon's effect and is barred"
        );
        assert_eq!(
            run(false),
            5000,
            "a plain Tamer's effect is NOT barred by the Digimon-effect protection"
        );
    }

    // [End of Your Turn] with ≤6 total security → the Tamer is a 3000-DP ＜Blocker＞ that can't digivolve.
    #[test]
    fn end_of_turn_treats_tamer_as_blocker_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-099"]));
        g.players[0].security = vec!["T-FOE".into(), "T-FOE".into(), "T-FOE".into()];
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()]; // total 5 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Main → end of turn
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into the treat
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000,
            "the Tamer is a 3000-DP Digimon"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "treated Tamer can't digivolve"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞"
        );
    }

    // [End of Your Turn]: more than 6 total security → not offered.
    #[test]
    fn end_of_turn_skipped_above_6_security() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-099"]));
        g.players[0].security = vec!["T-FOE".into(); 5];
        g.players[1].security = vec!["T-FOE".into(); 5]; // total 10 > 6
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(r, StepResult::Idle, "no offer above 6 total security");
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            0,
            "still a plain Tamer"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-FOE"]));
        g.players[0].security = vec!["BT13-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-099")),
            "the Tamer played from security for free"
        );
    }

    #[test]
    fn end_of_turn_treatment_is_mandatory() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &FOE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 3;
            g.next_iid = 100;
            g.players[0].battle.push(inst(1, &["BT13-099"]));
            g.players[0].security = vec!["T-FOE".into(); 3];
            g.players[1].security = vec!["T-FOE".into(); 2];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            act_scripted(&mut e, Action::Pass, &[]);
            assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 3000);
            assert!(crate::has_keyword(
                e.committed(),
                &reg,
                1,
                Property::Blocker
            ));
            assert!(
                crate::collect_modifiers(e.committed(), &reg, 1)
                    .contains(&Modifier::Restrict(Restriction::Digivolve))
            );
        }
    }
}
