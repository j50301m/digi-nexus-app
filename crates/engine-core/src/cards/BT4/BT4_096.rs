//! BT4-096 Izzy Izumi（泉光子郎） — Black Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [On Play] Reveal the top 3 cards of your deck. If all of the revealed cards are black,
//!           gain 1 memory. Place the cards on top of your deck in any order.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::cards::prelude::*;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckTop,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // "if every revealed card is black" — read on the cards actually revealed.
            let all_black = !reveal.is_empty() && reveal.iter().all(|r| r.has_color(Color::Black));
            let mut ops = Vec::new();
            if all_black {
                ops.push(Op::GainMemory {
                    player: p,
                    delta: 1,
                });
            }
            // "Return the remaining cards to the top of the deck in any order."
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: reveal.iter().map(|r| r.offset).collect(),
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-096",
    name: "泉光子郎",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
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
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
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
                "【我方回合開始時】我方的記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. If all of the revealed cards are black, gain 1 memory. Place the cards on top of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。オープンしたカードが全て黒のカードのとき、メモリーを+1する。残ったカードは好きな順番でデッキの上に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。若翻開的卡片皆為黑色時，記憶體+1。其餘卡片依任意順序放回卡組上面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。当翻开的卡牌均为黑色卡牌时，内存值+1。剩余的卡牌可自选顺序放回到卡组最上方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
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

    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &BLACK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-096"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }

    // [On Play]: top 3 all black → gain 1 memory; the cards return to the deck TOP (same order).
    #[test]
    fn on_play_all_black_gains_memory_and_keeps_order() {
        let reg = Registry::new(vec![&CARD, &BLACK, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT4-096".into()];
        // top 3 (tail) all black.
        g.players[0].deck = vec![
            "T-RED".into(),
            "T-BLK".into(),
            "T-BLK".into(),
            "T-BLK".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        // 5 start − 4 play cost + 1 all-black gain = 2.
        assert_eq!(
            c.memory, 2,
            "all-black top 3 → +1 memory after paying the cost-4 play"
        );
        // Deck unchanged in content; top stays the same (no cards taken, to_deck_top preserves order).
        assert_eq!(
            c.players[0].deck.last().map(|card| card.as_str()),
            Some("T-BLK")
        );
        assert_eq!(c.players[0].deck.len(), 4, "all 3 returned to the deck top");
    }

    // effect[2] [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-ATK"]));
        g.players[0].security = vec!["BT4-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT4-096")),
            "Izzy was played from security for free"
        );
    }

    // [On Play]: a non-black among the top 3 → no memory gain (cards still return to top).
    #[test]
    fn on_play_mixed_no_memory() {
        let reg = Registry::new(vec![&CARD, &BLACK, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT4-096".into()];
        g.players[0].deck = vec!["T-BLK".into(), "T-RED".into(), "T-BLK".into()]; // a red in top 3
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // 5 start − 4 play cost + 0 (not all black) = 1.
        assert_eq!(
            e.committed().memory,
            1,
            "not all black → no gain, only the cost-4 play paid"
        );
    }
}
