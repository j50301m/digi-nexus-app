//! P-064 Kiyoshiro Higashimitarai（東御手洗清司郎） — Tamer, blue, play 3.
//! Digivolve: none.
//! Effect: 【自分のターン】進化元に「ジェリーモン」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、このターンの間、そのデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。
//! Inherited: none
//! Security: 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-064",
    name: "東御手洗清司郎",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Your Turn] When you attack with a Digimon that has [Jellymon] in its digivolution cards, you may suspend this Tamer to have that Digimon gain ＜Jamming＞ for the turn. (This Digimon can't be deleted in battles against Security Digimon.)",
                "【自分のターン】進化元に「ジェリーモン」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、このターンの間、そのデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
                "【我方回合】進化元中有「海蜇獸」的我方數碼寶貝攻擊時，使此馴獸師休息，在這個回合，該數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
                "【我方的回合】当我方进化源中持有“洁莉兽”的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，本回合中，该数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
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
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                        return false;
                    };
                    ctx.game.instance(&attacker).is_some_and(|i| {
                        i.under_cards(ctx.registry)
                            .any(|(_, c)| crate::card_query::catalog::p_064::JELLYMON.matches(&c))
                    })
                })),
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(
                        &crate::decision::prompt::catalog::p_064::SUSPEND_GATE,
                    ),
                    payment: CostPlan::One(CostPart::SuspendSelf),
                    benefit: &EffectStage::Process(|ctx, _| {
                        let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                            return Ok(Outcome::Nothing);
                        };
                        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                            targets: vec![attacker],
                            keyword: Kw::Jamming,
                            duration: Duration::ThisTurn,
                        }]))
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
                    DecisionKind::ChooseCards { min, .. } => {
                        Answer::Indices((0..usize::from(*min)).collect())
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                    }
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
    fn own_exact_under_card_and_successful_suspend_payment_are_required() {
        let r = registry();
        for (source, rested, accept, paid) in [
            ("P-061", false, true, true),
            ("P-061", false, false, false),
            ("P-061", true, true, false),
            (FILL.number, false, true, false),
        ] {
            let mut g = game();
            g.players[0].battle = vec![
                inst(1, &[source, HOST.number]),
                inst(2, &[CARD.number]).with_suspended(rested),
            ];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, accept);
            assert_eq!(e.committed().players[0].battle[1].suspended, rested || paid);
            assert_eq!(
                crate::has_keyword(e.committed(), &r, 1, Property::Jamming),
                paid
            );
        }
    }
    #[test]
    fn top_named_card_is_not_a_digivolution_card_and_opponent_tamer_does_not_trigger() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &["P-061"])];
        g.players[1].battle = vec![inst(2, &[CARD.number])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, true);
        assert!(!e.committed().players[1].battle[0].suspended);
    }
    #[test]
    fn security_plays_the_tamer_free_after_real_check() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[1].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, false);
        assert_eq!(e.committed().memory, 10);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack() == [CARD.number])
        );
        assert!(
            e.events()
                .iter()
                .any(|x| matches!(x, ClientEvent::Played { .. }))
        );
    }
    #[test]
    fn paid_attack_bonus_expires_at_this_turn_end() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &["P-061", HOST.number]), inst(2, &[CARD.number])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, true);
        act(&mut e, &r, Action::Pass, false);
        assert!(!crate::has_keyword(e.committed(), &r, 1, Property::Jamming));
    }

    #[test]
    fn paid_jamming_prevents_loss_to_larger_security_digimon() {
        let r = registry();
        for accept in [true, false] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &["P-061", HOST.number]), inst(2, &[CARD.number])];
            g.players[1].security = vec!["P-090".into()];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, accept);
            assert_eq!(
                e.committed().players[0].battle.iter().any(|i| i.iid == 1),
                accept
            );
            assert!(e.committed().players[1].security.is_empty());
        }
    }
}
