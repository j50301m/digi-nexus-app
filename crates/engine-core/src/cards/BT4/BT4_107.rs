//! BT4-107 Pollen Spray（アン・ドゥ・ポラン） — Green Option, play cost 3.
//! Effect: [Main] Reveal the top 3 cards of your deck. Add all Digimon cards with ＜Digi-Burst＞
//!         among them to your hand. Place the remaining cards at the bottom of your deck in any
//!         order. Then, suspend 1 of your opponent's Digimon for each card added to your hand by
//!         this effect.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_107::SUSPEND_PICK;

fn pollen_spray(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let to_hand_offsets = revealed_offsets_where(&reveal, crate::has_digiburst);
            Ok(Outcome::then_sequence(
                vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                }],
                |ctx, applied| {
                    // A short reveal can still add cards: neither complete nor revealed count answers this.
                    let added = applied.revealed_to_hand(0) as u8;
                    if added == 0 {
                        return Ok(Outcome::Nothing);
                    }
                    let targets = ctx.pick_digimons_prompt(
                        Filter::opponent_digimon(),
                        added,
                        added,
                        &SUSPEND_PICK,
                    )?;
                    Ok(Outcome::Sequence(
                        Simultaneous::Suspend { targets }.into_ops(),
                    ))
                },
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-107",
    name: "アン・ドゥ・ポラン",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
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
                "[Main] Reveal the top 3 cards of your deck. Add all Digimon cards with ＜Digi-Burst＞ among them to your hand. Place the remaining cards at the bottom of your deck in any order. Then, suspend 1 of your opponent's Digimon for each card added to your hand by this effect.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の≪デジバースト≫を持つデジモンカード全てを手札に加える。残ったカードは好きな順番でデッキの下に戻す。その後、この効果で手札に加えたカード1枚ごとに、相手のデジモン1体をレストさせる。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中持有《數碼爆裂》的數碼寶貝卡全數加入手牌。其餘卡片依任意順序放回卡組下面。之後，每有1張因此效果而加入手牌的卡片，使對方1隻數碼寶貝休息。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中所有拥有《数码爆裂》效果的数码宝贝卡牌加入手牌，剩余的卡牌可自选顺序放回到卡组最下方。此后，通过此效果每有1张卡牌加入手牌，将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| pollen_spray(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| pollen_spray(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GSRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Green Source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BURST: CardDef = CardDef {
        number: "T-BURST",
        name: "Burstmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::DigiBurst(2)],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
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
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Reveal 3 (two with ＜Digi-Burst＞), add both to hand, rest to deck bottom, suspend 2 opponents.
    #[test]
    fn adds_burst_digimon_and_suspends_per_card() {
        let reg = Registry::new(vec![&CARD, &GSRC, &BURST, &PLAIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-107".into()];
        g.players[0].battle.push(inst(1, "T-GSRC")); // green source
        // Deck top→bottom (Vec tail = top): BURST, BURST, PLAIN, then deeper.
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-BURST".into(),
            "T-BURST".into(),
        ];
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[1].battle.push(inst(11, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        // Two ＜Digi-Burst＞ added → must suspend 2 opponents (forced count, free choice of which).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[0].hand,
            ["T-BURST", "T-BURST"],
            "the additions have completed before the suspend question"
        );
        assert_eq!(
            e.game().players[0].deck.len(),
            2,
            "the rest has returned before the independent Then"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        let burst_in_hand = c.players[0].hand.iter().filter(|x| *x == "T-BURST").count();
        assert_eq!(
            burst_in_hand, 2,
            "both ＜Digi-Burst＞ Digimon added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PLAIN"),
            "non-burst stays in deck"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
    }

    // effect[1] [Security]: activates the same reveal-add-then-suspend body off a security check —
    // 1 ＜Digi-Burst＞ revealed → the attacker is suspended (already suspended by attacking, but the
    // op is still exercised).
    #[test]
    fn security_adds_burst_and_suspends_attacker() {
        let reg = Registry::new(vec![&CARD, &BURST, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE"));
        g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into(), "T-BURST".into()]; // top = BURST
        g.players[0].security = vec!["BT4-107".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BURST"),
            "the ＜Digi-Burst＞ card was added via [Security]"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attacker was (re-)suspended by the effect"
        );
    }

    // No ＜Digi-Burst＞ revealed → nothing added, no suspend decision.
    #[test]
    fn no_burst_no_suspend() {
        let reg = Registry::new(vec![&CARD, &GSRC, &PLAIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-107".into()];
        g.players[0].battle.push(inst(1, "T-GSRC"));
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(
                &mut e,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }
            ),
            StepResult::Idle,
            "no burst added → no suspend decision"
        );
        let c = e.committed();
        assert!(!c.players[0].hand.iter().any(|x| x == "T-PLAIN"));
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn short_reveal_uses_actual_additions_instead_of_complete_or_revealed_count() {
        let reg = Registry::new(vec![&CARD, &GSRC, &BURST, &PLAIN, &FOE]);
        for burst in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.memory = 5;
            game.players[0].hand.push("BT4-107".into());
            game.players[0].battle.push(inst(1, "T-GSRC"));
            game.players[0]
                .deck
                .push(if burst { "T-BURST" } else { "T-PLAIN" }.into());
            game.players[1].battle.push(inst(10, "T-FOE"));
            let mut engine = Engine::new(game, &reg);
            let result = engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            if burst {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(engine.game().players[0].hand, ["T-BURST"]);
                assert_eq!(
                    engine.answer_choice(Answer::Iids(vec![10])),
                    StepResult::Idle
                );
            } else {
                assert_eq!(result, StepResult::Idle);
            }
            assert_eq!(engine.committed().players[1].battle[0].suspended, burst);
        }
    }
}
