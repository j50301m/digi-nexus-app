//! BT12-088 Takuya Kanbara（神原拓也） — Tamer / Red / play 4
//! Traits: (none)
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP. While this Digimon has 10000 DP or more, it gains
//!     "[Your Turn][Once Per Turn] When this Digimon checks an opponent's security, gain 2 memory."
//! [Security] Play this card without paying the cost.
//!
//! Q&A references: Q2220, Q2222.

use crate::cards::prelude::*;

fn start_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}
/// Inherited gained effect (N2): "[Your Turn][Once Per Turn] when this Digimon checks an opponent's
/// security, gain 2 memory" — gated on the carrier's EFFECTIVE DP ≥10000 at activation (Q2220). The
/// `When::SecurityChecked` event is keyed to the checker, so `ctx.self_iid == Some(attacker)`.
fn security_check_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityChecked { attacker, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Self-scoped: this gained effect belongs to the checking Digimon.
    if ctx.self_iid.clone() != Some(attacker.clone()) {
        return Ok(Outcome::Nothing);
    }
    // Q2220: the +2000-on-your-turn-inclusive effective DP must be ≥10000 AT ACTIVATION.
    if ctx.dp(&attacker) < 10000 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-088",
    name: "神原拓也",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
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
            id: "inherited-r2",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon checks an opponent's security, gain 2 memory.",
                "【自分のターン】[ターンに1回]このデジモンが相手のセキュリティをチェックしたとき、メモリー+2。",
                "【我方回合】［每回合1次］此數碼寶貝確認對方的安全區時，記憶體+2。",
                "【我方的回合】[每回合1次]当此数码宝贝判定对方的安防卡牌时，内存值+2",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_turn_set_memory(ctx),
            },
        ),
        // The inherited gained effect (only live while ≥10000 DP — gated in the run, Q2220).
        Effect::new(
            When::SecurityChecked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| security_check_gain_memory(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 red carrier: 8000 DP + Takuya's +2000 = 10000 on your turn (threshold MET).
    static CARRIER_10K: CardDef = CardDef {
        number: "T-C10",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.5 red carrier: 7000 + 2000 = 9000 on your turn (threshold NOT met).
    static CARRIER_9K: CardDef = CardDef {
        number: "T-C9",
        name: "Carrierlow",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC_OPT: CardDef = CardDef {
        number: "T-SEC",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited +2000 DP on your turn.
    #[test]
    fn inherited_plus_2000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER_10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(on_field(1, &["BT12-088", "T-C10"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000,
            "+2000 on your turn"
        );
        g.turn = 1; // opponent's turn → [Your Turn] inactive
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "no +2000 off your turn"
        );
    }

    // N2: while ≥10000 DP, checking the opponent's security gains 2 memory.
    #[test]
    fn security_check_gains_two_memory_when_10k() {
        let reg = Registry::new(vec![&CARD, &CARRIER_10K, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(on_field(1, &["BT12-088", "T-C10"])); // 10000 DP attacker
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: false,
        }];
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
        assert_eq!(
            e.committed().memory,
            2,
            "checking security at 10000 DP gained 2 memory"
        );
    }

    // N2 negative: below 10000 DP, no memory is gained (Q2220).
    #[test]
    fn security_check_no_memory_below_10k() {
        let reg = Registry::new(vec![&CARD, &CARRIER_9K, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT12-088", "T-C9"])); // 9000 DP attacker
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: false,
        }];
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
        assert_eq!(e.committed().memory, 0, "below 10000 DP → no memory gained");
    }

    // [Start of Your Turn]: ≤2 memory → set memory to 3.
    #[test]
    fn start_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-088"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "memory set to 3 at start of your turn"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-FILL"]));
        g.players[0].security = vec!["BT12-088".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-088")),
            "the Tamer played from security for free"
        );
    }
    #[test]
    fn security_check_memory_resolves_before_battle_but_after_security_effects() {
        static ARMOR_CARRIER: CardDef = CardDef {
            number: "T-ARMOR-68",
            name: "Armor carrier",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            properties: &[Property::ArmorPurge],
            ..CardDef::EMPTY
        };
        static HIGH_SECURITY: CardDef = CardDef {
            number: "T-HIGH-68",
            name: "High security",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(20000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        static LOWER_SECURITY: CardDef = CardDef {
            number: "T-LOWER-68",
            name: "Lower before battle",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(20000),
            play_cost: CardNumber::new(15),
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::LiveEvent::Attacking { iid, .. } = ctx.event.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid,
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static REMOVE_SECURITY: CardDef = CardDef {
            number: "T-REMOVE-68",
            name: "Remove before check trigger",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(8),
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::LiveEvent::Attacking { iid, .. } = ctx.event.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &ARMOR_CARRIER,
            &HIGH_SECURITY,
            &LOWER_SECURITY,
            &REMOVE_SECURITY,
        ]);
        for (security, memory) in [
            (&HIGH_SECURITY, 2),
            (&LOWER_SECURITY, 0),
            (&REMOVE_SECURITY, 0),
        ] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.next_iid = 30;
            g.players[0]
                .battle
                .push(on_field(1, &[CARD.number, ARMOR_CARRIER.number]));
            g.players[1].security = vec![security.number.into()];
            let action = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            };
            assert!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            assert!(
                matches!(e.decision().unwrap().kind, DecisionKind::YesNo),
                "Armor cost"
            );
            assert_eq!(
                e.game().memory,
                memory,
                "Q2222: gain before battle; Q2220: security first"
            );
            assert_eq!(e.game().players[0].battle.len(), 1);
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert!(e.committed().players[0].battle.is_empty());
            assert_eq!(e.committed().memory, memory);
            assert_eq!(
                e.committed().players[1].trash,
                vec![security.number.to_string()]
            );
        }
    }
}
