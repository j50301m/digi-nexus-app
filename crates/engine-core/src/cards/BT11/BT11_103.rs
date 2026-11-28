//! BT11-103 Poison Powder（ポイズンパウダー） — Green Option, play cost 3.
//! Effect: When you would use this card, if you have a green Tamer in play, reduce the cost by 1.
//!         [Main] Until the end of your opponent's turn, all of their Digimon gain "[All Turns] When
//!           this Digimon becomes suspended, lose 1 memory."
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
use crate::cards::prelude::*;

/// `play_cost_mods`: −1 while the controller has a green Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    if controls_green_tamer(pctx.game, pctx.registry, pctx.controller) {
        1
    } else {
        0
    }
}

fn main_poison(ctx: &Ctx) -> RunResult {
    // "All of their Digimon" — every opponent field Digimon, no player choice.
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: Some(("BT11-103".into(), 2)),
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

/// effect[2] GRANTED `[All Turns]` `When::WhenSuspended`: lose 1 memory. The grant runs with
/// `controller` = the recipient's owner (the opponent), so the opponent loses the memory.
fn granted_when_suspended_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-103",
    name: "ポイズンパウダー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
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
                "[Main] Until the end of your opponent's turn, all of their Digimon gain \"[All Turns] When this Digimon becomes suspended, lose 1 memory.\"",
                "【メイン】次の相手のターン終了まで、相手のデジモン全てに「【お互いのターン】このデジモンがレストしたとき、メモリー-1。」の効果を与える。",
                "【主要】在下一個對方回合結束前，造成對方全數數碼寶貝「【雙方回合】此數碼寶貝休息時，記憶體-1」的效果。",
                "【主要】直到下个对方的回合结束为止，给与对方的所有数码宝贝“【双方的回合】当此数码宝贝转换为休息状态时，内存值-1。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon becomes suspended, lose 1 memory.",
                "【お互いのターン】このデジモンがレストしたとき、メモリー-1。",
                "【雙方回合】此數碼寶貝休息時，記憶體-1",
                "【双方的回合】当此数码宝贝转换为休息状态时，内存值-1。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_poison(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_poison(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_when_suspended_lose_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GRN_TAMER: CardDef = CardDef {
        number: "T-GT",
        name: "Green Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };
    static GRN_DIGI: CardDef = CardDef {
        number: "T-GD",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn cost_reduced_with_green_tamer() {
        let reg = Registry::new(vec![&CARD, &GRN_TAMER]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, "T-GT"));
        assert_eq!(reduction(&g), 1);
    }

    // [Main]: grants every opponent Digimon the When-suspended body.
    #[test]
    fn main_grants_all_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GRN_DIGI, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-103".into()];
        g.players[0].battle.push(inst(1, "T-GD")); // §4-22 colour
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[1].battle.push(inst(11, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        for iid in [10, 11] {
            assert!(
                player_view(c, 0, &reg)
                    .expect("board query settles")
                    .field_effects
                    .iter()
                    .any(|e| e.affected == vec![1]
                        && e.granted_effect
                            .as_ref()
                            .is_some_and(|r| r.card == "BT11-103")),
                "opponent Digimon {iid} got the granted When-suspended body"
            );
        }
    }

    // effect[2]: a granted opponent Digimon that becomes suspended makes the OPPONENT lose 1 memory.
    #[test]
    fn granted_when_suspended_opponent_loses_memory() {
        let mut g = game();
        g.memory = 0; // neutral
        let mut foe = inst(10, "T-FOE");
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT11-103".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
        // Drive a suspend of the opponent Digimon via a friendly [Main] effect.
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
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
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg2 = Registry::new(vec![&CARD, &FOE, &SUSPENDER]);
        g.players[0].battle.push(inst(1, "T-SUS"));
        let mem_p1_before = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg2);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp suspended"
        );
        assert_eq!(
            crate::memory_from(c, 1) - mem_p1_before,
            -1,
            "the opponent (recipient's owner) lost 1 memory on suspend"
        );
    }

    // [Security]: runs the [Main] (grants the opponent Digimon).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &GRN_DIGI, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-GD")); // p1 attacker (also an opponent Digimon to grant)
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[0].security = vec!["BT11-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The security-owner's opponent (p1) Digimon got the grant.
        assert!(
            player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects
                .iter()
                .any(|e| e.affected == vec![1]
                    && e.granted_effect
                        .as_ref()
                        .is_some_and(|r| r.card == "BT11-103")),
            "[Security] ran the [Main] grant"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real `UseOption` — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_TAMER: CardDef = CardDef {
            number: "T-CTAM",
            name: "Cost Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COST_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-103".into()];
        // Also the §4-22 colour source. No other card is on either board, so the `[Main]` effect
        // finds no target and the only thing this test can be measuring is the cost.
        g.players[0].battle.push(inst(1, "T-CTAM"));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (3 - 1), "printed 3 − 1 paid");
    }
}
