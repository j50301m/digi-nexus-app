//! P-042 Gabumon（ガブモン） — Digimon, blue, Lv.3, DP 2000, play 3.
//! Rookie / Data / 爬虫類型.
//! Digivolve: blue Lv.2: Cost 0.
//! Effect: 【登場時】自分のデッキの上から5枚オープンする。その中のテイマーカード1枚を手札に加える。残りはデッキの下に戻す。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_042::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        5,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let shown = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &shown,
                |c| c.card_type() == CardType::Tamer,
                &PICK_TAMER,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "P-042",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::REPTILE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 5 cards of your deck. Add 1 Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中のテイマーカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中1張馴獸師卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中的1张驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    // Artificial support cards isolate the authored effect while public actions execute normally.
    static FILL: CardDef = CardDef {
        number: "T-P-LATE-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-P-LATE-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST]);
        Registry::new(cards)
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.committed(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.committed(), seat, r).unwrap())
                    .unwrap()
            );
        }
        *e = restored;
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let a = if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseCards { min, .. } => {
                        Answer::Indices((0..usize::from(*min)).collect())
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                    }
                    DecisionKind::ChooseGrouped { .. } => Answer::Indices(vec![0]),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(false),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected {other:?}"),
                }
            };
            step = answer(e, r, a);
        }
        panic!("did not finish: {:?}", e.decision());
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s);
    }

    #[test]
    fn reveal_is_mandatory_and_returns_every_remaining_physical_card_in_order() {
        let r = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            FILL.number.into(),
            "BT1-085".into(),
            "BT1-086".into(),
            FILL.number.into(),
            FILL.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        let a = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut e, &r, Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        let s = answer(&mut e, &r, Answer::Indices(vec![1]));
        finish(&mut e, &r, s);
        let after = serde_json::to_value(e.committed()).unwrap();
        assert_eq!(
            after["players"][0]["hand"][0]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID"),
            before["players"][0]["deck"][2]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID")
        );
        assert_eq!(e.committed().players[0].hand[0].as_str(), "BT1-085");
        assert_eq!(e.committed().players[0].deck.len(), 5);
        let mut expected_cids: Vec<_> = before["players"][0]["deck"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 2)
            .map(|(_, c)| c["identity"]["cid"].as_u64().unwrap())
            .collect();
        let mut actual_cids: Vec<_> = after["players"][0]["deck"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["identity"]["cid"].as_u64().unwrap())
            .collect();
        expected_cids.sort_unstable();
        actual_cids.sort_unstable();
        assert_eq!(actual_cids, expected_cids);

        assert!(
            e.events()
                .iter()
                .any(|v| matches!(v, ClientEvent::Revealed { .. }))
        );
    }
    #[test]
    fn no_tamer_short_or_empty_deck_adds_nothing_and_still_resolves() {
        let r = registry();
        for count in [0, 2, 5] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![FILL.number.into(); count];
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            assert!(e.committed().players[0].hand.is_empty());
            assert_eq!(e.committed().players[0].deck.len(), count);
        }
    }
}
