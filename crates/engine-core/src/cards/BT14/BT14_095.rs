//! BT14-095 Poison Ivy（ポイズンアイビー） — Option / Green / play 1
//! [Effect]
//!   [Main] 1 of your opponent's Digimon gains "[All Turns] When this Digimon becomes suspended, lose
//!     2 memory." until the end of their turn.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect. Then, add this card to the hand.
//! Q&A: (no official Q&A). The granted body's controller is the recipient's owner (the opponent), so
//!   `Op::GainMemory{ player: ctx.controller, delta: -2 }` makes the OPPONENT lose 2 memory on suspend
//!   (the BT11-103 grant idiom). "until the end of their turn" = the opponent's next turn-end.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_095::GRANT_PICK;

fn main_grant(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon gains …" — mandatory when a target exists.
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "BT14-095".to_string(),
        effect_idx: 2, // the granted [All Turns] When-suspended body below
        expires: until_their_turn_end(ctx),
    }]))
}

fn security_grant_add_self(ctx: &Ctx) -> RunResult {
    let mut ops = match main_grant(ctx)? {
        Outcome::Sequence(ops) => ops,
        _ => Vec::new(),
    };
    // "Then, add this card to the hand."
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

/// effect[2] GRANTED `[All Turns]` `When::WhenSuspended`: lose 2 memory. The grant runs with
/// `controller` = the recipient's owner (the opponent), so the opponent loses the memory.
fn granted_when_suspended_lose2(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-095",
    name: "ポイズンアイビー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect. Then, add this card to the hand.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。その後、このカードを手札に加える。",
                "【安全區】發揮此張卡片的【主要】效果。之後，將這張卡片加入手牌。",
                "【安防】发动此卡牌的【主要】效果。此后，此卡牌加入手牌。",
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
                "[Main] 1 of your opponent's Digimon gains \"[All Turns] When this Digimon becomes suspended, lose 2 memory.\" until the end of their turn.",
                "【メイン】相手のターン終了まで、相手のデジモン1体に「【お互いのターン】このデジモンがレストしたとき、メモリー-2。」の効果を与える。",
                "【主要】在對方回合結束前，造成對方1隻數碼寶貝「【雙方回合】此數碼寶貝休息時，記憶體-2。」的效果。",
                "【主要】直到对方的回合结束为止，给与对方的1只数码宝贝“【双方的回合】当此数码宝贝转换为休息状态时，内存值-2。”效果。",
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
                "[All Turns] When this Digimon becomes suspended, lose 2 memory.",
                "【お互いのターン】このデジモンがレストしたとき、メモリー-2。",
                "【雙方回合】此數碼寶貝休息時，記憶體-2。",
                "【双方的回合】当此数码宝贝转换为休息状态时，内存值-2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_grant_add_self(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_when_suspended_lose2(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GRN: CardDef = CardDef {
        number: "T-GRN",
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

    // [Main]: grant 1 opponent Digimon the When-suspended body.
    #[test]
    fn main_grants_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GRN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GRN")); // green §4-22 colour
        g.players[0].hand = vec!["BT14-095".into()];
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
                .unwrap()
                .installed()
                .iter()
                .any(|i| i.source == "BT14-095" && i.effect_idx == 2),
            "the opponent Digimon got the granted When-suspended body"
        );
    }

    // effect[2]: a granted opponent Digimon that becomes suspended makes the OPPONENT lose 2 memory.
    #[test]
    fn granted_when_suspended_opponent_loses_2() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        let mut foe = inst(10, "T-FOE");
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT14-095".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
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
        let reg = Registry::new(vec![&CARD, &FOE, &SUSPENDER]);
        g.players[0].battle.push(inst(1, "T-SUS"));
        let before = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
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
            crate::memory_from(c, 1) - before,
            -2,
            "the opponent lost 2 memory on suspend"
        );
    }

    // [Security]: runs the [Main] (grants 1 opponent Digimon), then adds this card to hand.
    #[test]
    fn security_grants_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &GRN, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-GRN")); // p1 attacker (an opponent Digimon to grant)
        g.players[0].security = vec!["BT14-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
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
                .find(|i| i.iid == 1)
                .unwrap()
                .installed()
                .iter()
                .any(|i| i.source == "BT14-095" && i.effect_idx == 2),
            "[Security] ran the [Main] grant"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT14-095".to_string()),
            "Poison Ivy added to hand"
        );
    }
}
