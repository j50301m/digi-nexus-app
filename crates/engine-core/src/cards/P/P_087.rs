//! P-087 Ritsu Kodo（鼓堂リツ） — Tamer, yellow, play 3.
//! Digivolve: none.
//! Effect: 【自分のターン】自分の「パルスモン」が登場したとき、このテイマーをレストさせることで、自分のセキュリティが3枚以上なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。自分のセキュリティが3枚以下なら、メモリー+1。
//! Inherited: none
//! Security: 【セキュリティ】このカードをコストを支払わずに登場させる。
//! Q4179: Exactly 3 security cards satisfies both processes.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-087",
    name: "鼓堂リツ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play [Pulsemon], by suspending this Tamer, if you have 3 or more security cards, ＜Draw 1＞. (Draw 1 card from your deck.) If you have 3 or less security cards, gain 1 memory.",
                "【自分のターン】自分の「パルスモン」が登場したとき、このテイマーをレストさせることで、自分のセキュリティが3枚以上なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。自分のセキュリティが3枚以下なら、メモリー+1。",
                "【我方回合】我方的「脈衝獸」登場時，使此馴獸師休息，若我方安全區卡片有3張以上，《1抽》（從我方的卡組中抽取1張卡片）。若我方安全區卡片在3張以下，記憶體+1。",
                "【我方的回合】当我方的“脉冲兽”登场时，可将此驯兽师转换为休息状态，若我方持有3张或更多的安防卡牌 ，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。若我方持有的安防卡牌不多于3张，则内存值+1。",
            ),
        },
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
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.digimon_plays().any(|play| {
                        let facts = play.receipt();
                        facts.player == ctx.controller
                            && facts.facts.as_ref().is_some_and(|c| {
                                c.matches_name(&crate::card_query::catalog::p_087::PULSEMON)
                            })
                    })
                })),
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(
                        &crate::decision::prompt::catalog::p_087::SUSPEND_GATE,
                    ),
                    payment: CostPlan::One(CostPart::SuspendSelf),
                    benefit: &EffectStage::Process(|ctx, _| {
                        if ctx.game.security_len(ctx.controller) >= 3 {
                            return Ok(Outcome::then_sequence(
                                vec![Op::Draw {
                                    player: ctx.controller,
                                    n: 1,
                                }],
                                |ctx, _| {
                                    Ok(if ctx.game.security_len(ctx.controller) <= 3 {
                                        Outcome::Sequence(vec![Op::GainMemory {
                                            player: ctx.controller,
                                            delta: 1,
                                        }])
                                    } else {
                                        Outcome::Nothing
                                    })
                                },
                            ));
                        }
                        Ok(if ctx.game.security_len(ctx.controller) <= 3 {
                            Outcome::Sequence(vec![Op::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            }])
                        } else {
                            Outcome::Nothing
                        })
                    }),
                }),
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
    fn pulsemon_play_pays_suspend_then_reads_both_security_thresholds() {
        let r = registry();
        for (security, accept, rested, draw, memory) in [
            (2, true, false, 0, 8),
            (3, true, false, 1, 8),
            (4, true, false, 1, 7),
            (3, false, false, 0, 7),
            (3, true, true, 0, 7),
        ] {
            let mut g = game();
            g.players[0].hand = vec!["P-069".into()];
            g.players[0].security = vec![FILL.number.into(); security];
            g.players[0].battle = vec![inst(1, &[CARD.number]).with_suspended(rested)];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::PlayFromHand { player: 0, idx: 0 },
                accept,
            );
            assert_eq!(e.committed().memory, memory);
            assert_eq!(e.committed().players[0].hand.len(), draw);
            assert_eq!(
                e.committed().players[0].battle[0].suspended,
                rested || accept
            );
        }
    }
    #[test]
    fn other_name_does_not_trigger_and_security_plays_for_free() {
        let r = registry();
        let mut g = game();
        g.players[0].hand = vec![FILL.number.into()];
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 }, true);
        assert!(!e.committed().players[0].battle[0].suspended);
        assert!(e.committed().players[0].hand.is_empty());
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[1].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, false);
        assert_eq!(e.committed().memory, 10);
        assert_eq!(e.committed().players[1].battle[0].stack(), [CARD.number]);
    }
}
