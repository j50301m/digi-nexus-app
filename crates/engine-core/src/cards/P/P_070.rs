//! P-070 Dorumon（ドルモン） — Digimon, black, play 3.
//! Lv.3, DP 2000, Rookie / Data / 獣型/X抗体.
//! Digivolve: black Lv.2: Cost 0.
//! Effect: 【セキュリティ】バトル終了時、自分のデッキの上から1枚オープンする。そのカードが黒の登場コスト4以下のデジモンカードなら、コストを支払わずに登場できる。残りは手札に加える。その後、このカードを手札に加える。
//! Inherited: none
//! Security: none
//! Q4171/Q4846/Q4847: Declining the free play adds the reveal to the hand; the final self-return is independent.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-070",
    name: "ドルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::BEAST, TypeTrait::X_ANTIBODY],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-1",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, reveal the top card of your deck. If it’s a black Digimon card with a play cost of 4 or less, you may play it without paying its memory cost. Add the remaining cards to your hand. Then, add this card to its owner’s hand.",
            "【セキュリティ】バトル終了時、自分のデッキの上から1枚オープンする。そのカードが黒の登場コスト4以下のデジモンカードなら、コストを支払わずに登場できる。残りは手札に加える。その後、このカードを手札に加える。",
            "【安全區】對戰結束時，從我方卡組最上面翻開1張卡片。該張卡片為黑色登場消耗值4以下的數碼寶貝卡時，不需耗費消耗值即可登場。其餘卡片加入手牌。之後，將這張卡片加入手牌。",
            "【安防】当战斗结束时，翻开我方卡组最上方的1张卡牌。当该卡牌为登场费用不高于4的黑色数码宝贝时，可以不支付费用登场。剩余的卡牌加入手牌。此后，此卡牌加入手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityEndOfBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::reveal(
                    ctx.controller,
                    1,
                    RevealRemainder::Hand,
                    |ctx, batch| {
                        let revealed = ctx.revealed(&batch);
                        let picked = ctx.for_play(
                            ctx.controller,
                            CardZone::Deck,
                            pick_cards_from_revealed_where(
                                ctx,
                                &revealed,
                                |c| {
                                    c.is_digimon_card()
                                        && c.has_color(Color::Black)
                                        && c.play_cost().at_most(4)
                                },
                                0,
                                1,
                                &crate::decision::prompt::catalog::p_070::PLAY_PICK,
                            ),
                        )?;
                        let mut ops = Vec::new();
                        if let Some(offset) = picked.first().copied() {
                            ops.push(Op::PlayRevealedCardWithPayment {
                                batch: batch.clone(),
                                offset,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                enters_suspended: false,
                            });
                        }
                        ops.push(Op::RouteRevealed {
                            batch,
                            routes: vec![],
                            rest: RevealRemainder::Hand,
                        });
                        Ok(Outcome::then_sequence(ops, |_, _| {
                            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
                        }))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-GHOST-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-GHOST-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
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
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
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
        assert!(e.decision().unwrap().is_explained());
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let mut twin = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap(),
            r,
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                serde_json::to_value(e.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap(),
                serde_json::to_value(twin.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap()
            );
        }
        let s = e.resume(a.clone());
        assert_eq!(twin.resume(a), s);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(twin.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(twin.events()).unwrap()
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
        }
        s
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut s: StepResult, accept: bool) {
        for _ in 0..80 {
            if s != StepResult::AwaitDecision {
                assert_eq!(s, StepResult::Idle);
                return;
            }
            let d = e.decision().unwrap();
            let raw = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseCards { min, .. } => Answer::Indices(
                        (0..usize::from(if accept && *min == 0 { 1 } else { *min })).collect(),
                    ),
                    DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                        options
                            .iter()
                            .take(usize::from(if accept && *min == 0 { 1 } else { *min }))
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(accept),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected decision {other:?}"),
                }
            };
            s = answer(e, r, raw);
        }
        panic!("resolution did not finish");
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action, accept: bool) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s, accept);
    }
    fn attack<'a>(e: &mut Engine<'a>, r: &'a Registry, attacker: crate::Iid, accept: bool) {
        act(
            e,
            r,
            Action::Attack {
                attacker,
                target: crate::AttackTargetData::Player,
            },
            accept,
        );
    }

    #[test]
    fn black_low_cost_reveal_can_play_or_be_added_and_security_always_returns() {
        let r = registry();
        for (reveal, accept, played) in [
            (FILL.number, true, true),
            (FILL.number, false, false),
            (HOST.number, true, false),
        ] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            g.players[1].security = vec![CARD.number.into()];
            g.players[1].deck = vec![reveal.into()];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, accept);
            assert_eq!(e.committed().players[1].battle.len(), usize::from(played));
            assert_eq!(
                e.committed().players[1].hand.len(),
                if played { 1 } else { 2 }
            );
            assert!(
                e.committed().players[1]
                    .hand
                    .iter()
                    .any(|c| c == CARD.number)
            );
            assert_eq!(e.committed().memory, 10);
        }
    }
    #[test]
    fn empty_reveal_still_returns_the_security_card() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[1].security = vec![CARD.number.into()];
        g.players[1].deck.clear();
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, false);
        assert_eq!(e.committed().players[1].hand, [CARD.number]);
    }
    #[test]
    fn free_reveal_play_keeps_on_play_and_blocked_play_routes_reveal_to_hand() {
        let r = registry();
        for blocked in [false, true] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            if blocked {
                g.players[0].battle.push(inst(9, &["BT9-047"]));
            }
            g.players[1].security = vec![CARD.number.into()];
            g.players[1].deck = vec![FILL.number.into(), "P-078".into()];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, true);
            assert_eq!(e.committed().players[1].battle.len(), usize::from(!blocked));
            assert!(
                e.committed().players[1]
                    .hand
                    .iter()
                    .any(|c| c == CARD.number)
            );
            assert_eq!(e.committed().players[1].hand.len(), 2);
            assert_eq!(e.committed().players[1].deck.len(), usize::from(blocked));
            assert_eq!(
                e.committed().players[1].hand.iter().any(|c| c == "P-078"),
                blocked
            );
            assert_eq!(
                e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::SecurityCardPubliclyRevealed { .. })),
                !blocked
            );
        }
    }
}
