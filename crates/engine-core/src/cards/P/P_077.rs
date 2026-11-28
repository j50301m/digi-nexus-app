//! P-077 Wizardmon（ウィザーモン） — purple Digimon, Lv.4, DP 5000, play cost 5.
//! Champion / Data / 魔人型.
//! Digivolve: purple Lv.3, cost 2.
//! Effect: When this card is trashed from your deck, gain 1 memory.
//! このカードがデッキから破棄されたとき、メモリー+1。
//! Inherited: [When Attacking] You may reveal 1 purple card from your hand and place it on top of your deck.
//! 【アタック時】自分の手札から、紫のカード1枚をオープンしてデッキの上に戻せる。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_077::*;

fn deck_trash(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}
fn return_hand(ctx: &ActivationCtx) -> RunResult {
    let candidates: Vec<_> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry
                .get(id)
                .is_some_and(|d| d.has_color(Color::Purple))
        })
        .map(|(index, id)| (index, id.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts = candidates.iter().map(|(_, id)| id.clone()).collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
            .and_then(|&i| candidates.get(i))
            .map(|(index, _)| *index)
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::RevealHandCard {
                player: ctx.controller,
                index,
            },
            Op::ReturnHandToDeckTop {
                player: ctx.controller,
                index,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "P-077",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Champion,
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::WIZARD],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, gain 1 memory.",
                "このカードがデッキから破棄されたとき、メモリー+1。",
                "這張卡片從卡組中被廢除時，記憶體+1。",
                "当此卡牌从卡组中被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may reveal 1 purple card from your hand and place it on top of your deck.",
                "【アタック時】自分の手札から、紫のカード1枚をオープンしてデッキの上に戻せる。",
                "【攻擊時】從我方手牌中，可以翻開1張紫色卡片然後放回卡組上面。",
                "【攻击时】可以从我方的手牌中，翻开1张紫色卡牌并放回到卡组最上方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| deck_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: return_hand,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, board, finish, idle_restore, inst, registry};
    #[test]
    fn q4177_direct_deck_trash_gains_one_memory_per_copy() {
        let r = registry();
        let mut g = board();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT3-077"]));
        g.players[0].hand = vec!["BT9-070".into()];
        g.players[0].deck = vec!["ST1-03".into(); 8];
        g.players[0].deck.extend([
            CARD.number.into(),
            CARD.number.into(),
            "ST1-03".into(),
            "ST1-03".into(),
        ]);
        let mut e = Engine::new(g, &r);
        let result = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .filter(|c| c.as_str() == CARD.number)
                .count(),
            2
        );
        assert_eq!(e.committed().memory, 5);
        idle_restore(&e, &r);
    }
    #[test]
    fn q4177_revealed_then_trashed_cards_do_not_gain_memory() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec!["BT3-084".into()];
        g.players[0].deck = vec!["ST1-03".into(); 8];
        g.players[0]
            .deck
            .extend([CARD.number.into(), CARD.number.into(), "ST1-03".into()]);
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .filter(|c| c.as_str() == CARD.number)
                .count(),
            2
        );
        assert_eq!(e.committed().memory, 5);
        idle_restore(&e, &r);
    }
    #[test]
    fn inherited_attack_reveals_only_purple_then_returns_to_deck_top() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into(), "ST1-03".into()];
        g.players[0].battle.push(inst(1, &[CARD.number, "BT6-077"]));
        let mut e = Engine::new(g, &r);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(e.committed().players[0].hand.as_slice(), &["ST1-03"]);
        assert_eq!(
            e.committed().players[0]
                .deck
                .last()
                .map(|card| card.number().as_str()),
            Some(CARD.number)
        );
        assert_eq!(e.committed().players[0].deck.len(), 17);
        assert_eq!(e.committed().memory, 10);
        idle_restore(&e, &r);
    }
    #[test]
    fn wrong_color_or_top_location_does_not_return_a_hand_card() {
        let r = registry();
        for inherited in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![if inherited {
                "ST1-03".into()
            } else {
                CARD.number.into()
            }];
            g.players[0].battle.push(if inherited {
                inst(1, &[CARD.number, "BT6-077"])
            } else {
                inst(1, &[CARD.number])
            });
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[0].hand.len(), 1);
            assert_eq!(e.committed().players[0].deck.len(), 16);
            idle_restore(&e, &r);
        }
    }
}
