//! BT5-100 Royal Nuts（ロイヤルナッツ） — Green Option, play cost 1.
//! Effect: [Main] Reveal 5 cards from the top of your deck. Add 1 Digimon card with ＜Digisorption＞
//!           among them to your hand. Place the remaining cards at the bottom of your deck in any
//!           order.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.

use crate::cards::prelude::*;

fn digisorption_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && r.has_digisorption()
}

fn main_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < revealed.len() <= len` so the index is safe.
            let chosen = pick_one_revealed(ctx, &revealed, digisorption_digimon)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-100",
    name: "ロイヤルナッツ",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] Reveal 5 cards from the top of your deck. Add 1 Digimon card with ＜Digisorption＞ among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【メイン】自分のデッキの上から5枚オープンする。その中の≪吸収進化≫を持つデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【主要】從我方卡組最上面翻開5張卡片。將其中1張持有《吸收進化》的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【主要】翻开我方卡组最上方的5张卡牌。将其中1张拥有《吸收进化》效果的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DIGISORP: CardDef = CardDef {
        number: "T-DS",
        name: "Digisorpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        properties: &[Property::Digisorption(-3)],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A GREEN Digimon on your field to satisfy the Option's §4-22 colour requirement.
    static GREEN_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1: reveal 5, add the ＜Digisorption＞ Digimon to hand, rest to deck bottom.
    #[test]
    fn reveal_adds_digisorption_digimon() {
        let reg = Registry::new(vec![&CARD, &DIGISORP, &PLAIN, &GREEN_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "T-GSRC")); // §4-22 green source
        g.players[0].hand = vec!["BT5-100".into()];
        // Top 5 (last 5 of the Vec): the ＜Digisorption＞ card is among them (offset 4 = deck top? no,
        // top = last element). Place it as the very top so it's revealed.
        g.players[0].deck = vec![
            "B".into(),
            "T-PL".into(),
            "T-PL".into(),
            "T-PL".into(),
            "T-PL".into(),
            "T-DS".into(), // deck top (offset 0)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Sole ＜Digisorption＞ candidate → still prompts; index 0 of the candidate list.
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

            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DS"),
            "＜Digisorption＞ Digimon added to hand"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-DS".to_string()),
            "left the deck"
        );
        assert_eq!(
            c.players[0].deck.len(),
            5,
            "the other 4 revealed + the 1 below went to bottom"
        );
    }

    // box #1 [Security]: a checked Option card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(on_field(1, "T-GSRC"));
        g.players[1].security = vec!["BT5-100".into()];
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

            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT5-100"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT5-100"));
    }
}
