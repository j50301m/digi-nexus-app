//! P-116 DIGIMON CON 2023 — White Option / use cost 2.
//! 「アグモン」と「パルスモン」と「ガンマモン」がいる間、このカードの使用コストを0にする。
//! 【メイン】自分のデッキの上から2枚オープンする。その中の登場コスト3以下のテイマーカード全てを手札に加える。残りはデッキの上に戻す。
//! 【セキュリティ】このカードの【メイン】効果を発揮する。
//! Inherited: none. Q4224 includes both players; Q4225 changes the cost while still in hand.

use crate::card_query::catalog::p_116 as query;
use crate::cards::prelude::*;

fn current_cost(ctx: &PersistentCtx) -> i32 {
    let digimon = ctx.matching(InstanceFilter::any_digimon());
    if [&query::AGUMON, &query::PULSEMON, &query::GAMMAMON]
        .into_iter()
        .all(|name| {
            digimon.iter().any(|iid| {
                top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| name.matches(&d))
            })
        })
    {
        0
    } else {
        2
    }
}

fn reveal_tamers(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        2,
        RevealRemainder::DeckTop,
        |ctx, batch| {
            let cards = ctx.revealed(&batch.clone());
            let selected = cards
                .iter()
                .filter(|d| d.is_tamer_card() && d.is_play_cost_at_most(3))
                .map(|d| d.offset)
                .collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(selected)],
                rest: RevealRemainder::DeckTop,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-116",
    name: "DIGIMON CON 2023",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    option_cost: Some(OptionCost::Everywhere(current_cost)),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "While you have [Agumon], [Pulsemon], and [Gammamon], this card costs 0.[Main] Reveal the top 2 cards of your deck. Add all Tamer cards with a play cost of 3 or less among them to the hand. Return the rest to the top of the deck.",
                "「アグモン」と「パルスモン」と「ガンマモン」がいる間、このカードの使用コストを0にする。【メイン】自分のデッキの上から2枚オープンする。その中の登場コスト3以下のテイマーカード全てを手札に加える。残りはデッキの上に戻す。",
                "場上存在「亞古獸」和「脈衝獸」和「伽馬獸」時，這張卡片的消耗值為0。【主要】從我方卡組最上面翻開2張卡片。將其中登場消耗值3以下的馴獸師卡全數加入手牌。其餘卡片放回卡組上面。",
                "场上存在“亚古兽”和“脉冲兽”和“伽马兽”期间，此卡牌的费用变为0。\n【主要】翻开我方卡组最上方的2张卡牌。将其中所有登场费用不高于3的驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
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
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_tamers(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_tamers(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static WHITE: CardDef = CardDef {
        number: "T551-WHITE",
        name: "White",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![
            Instance::new(1, vec![WHITE.number.into()]),
            Instance::new(2, vec!["ST1-03".into()]),
        ];
        g.players[1].battle = vec![
            Instance::new(10, vec!["BT8-047".into()]),
            Instance::new(11, vec!["BT8-008".into()]),
        ];
        g.players[0].hand = vec![CARD.number.into()];
        {
            let mut defs = crate::cards::all_cards();
            defs.push(&WHITE);
            (g, Registry::new(defs))
        }
    }
    fn finish(e: &mut Engine<'_>, mut step: StepResult) {
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().unwrap().kind;
            let answer = match kind.selection_kind() {
                DecisionKind::OrderCards { selected, .. } => {
                    Answer::Indices(selected.iter().rev().copied().collect())
                }
                _ => crate::card_test_choices::first_complete_selection(kind),
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn both_players_supply_the_three_names_and_all_cheap_tamers_are_added() {
        let (mut g, r) = setup();
        g.players[0].deck = vec!["ST1-12".into(), "ST1-12".into()];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        finish(&mut e, step);
        assert_eq!(e.committed().memory, 10);
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert!(e.committed().players[0].hand.iter().all(|n| n == "ST1-12"));
    }
    #[test]
    fn breeding_does_not_supply_a_name_and_a_short_deck_still_resolves() {
        let (mut g, r) = setup();
        let pulse = g.players[1].battle.remove(0);
        g.players[1].breeding.push(pulse);
        g.players[0].deck = vec!["ST1-12".into()];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        finish(&mut e, step);
        assert_eq!(e.committed().memory, 8);
        assert_eq!(e.committed().players[0].hand.len(), 1);
    }
    #[test]
    fn non_tamers_return_to_deck_top_in_chosen_order() {
        let (mut g, r) = setup();
        g.players[0].deck = vec!["ST1-12".into(), "ST1-03".into(), "BT8-008".into()];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        finish(&mut e, step);
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(
            e.committed().players[0]
                .deck
                .iter()
                .map(|n| n.number())
                .collect::<Vec<_>>(),
            vec!["ST1-12", "BT8-008", "ST1-03"]
        );
    }
    #[test]
    fn security_activates_main_without_paying_or_using() {
        let (mut g, r) = setup();
        g.players[1].security = vec![SecCard::down(CARD.number.into())];
        g.players[1].deck = vec!["ST1-12".into()];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        finish(&mut e, step);
        assert_eq!(e.committed().memory, 10);
        assert_eq!(e.committed().players[1].hand.len(), 1);
    }
}
