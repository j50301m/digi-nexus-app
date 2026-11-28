//! P-093 Bastemon（バステモン） — Digimon, green, play 7.
//! Lv.5, DP 7000, Ultimate / Virus / 獣人型.
//! Digivolve: green Lv.4: Cost 3.
//! Effect: 【お互いのターン】このデジモンがレストしたとき、相手のデジモン1体をレストさせる。
//! Inherited: 【自分のターン】[ターンに1回]このデジモンが進化するとき、支払う進化コスト-1。
//! Security: none

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-093",
    name: "バステモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    play_cost: CardNumber::new(7),
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon becomes suspended, suspend 1 of your opponent's Digimon.",
                "【お互いのターン】このデジモンがレストしたとき、相手のデジモン1体をレストさせる。",
                "【雙方回合】此數碼寶貝休息時，使對方1隻數碼寶貝休息。",
                "【双方的回合】当此数码宝贝转换为休息状态时，将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが進化するとき、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化時，耗費進化消耗值-1",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化时，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| matches!(&ctx.event,Event::Suspended {members} if members.iter().any(|m|m.iid==me)))
                })),
                run: |ctx| {
                    let Some(iid) = ctx.pick_digimon_prompt(
                        Filter::opponent_digimon(),
                        false,
                        &crate::decision::prompt::catalog::p_093::SUSPEND_PICK,
                    )?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
                },
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(
                    |ctx| matches!(&ctx.event,Event::WouldDigivolve {iid,..} if ctx.self_iid.clone()==Some(iid.clone())),
                )),
                run: |_| Ok(Outcome::replace(Replace::ReduceDigivolveCost(1))),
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

    static MEGA: CardDef = CardDef {
        number: "T-GHOST-MEGA",
        name: "Mega",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LV7: CardDef = CardDef {
        number: "T-GHOST-LV7",
        name: "LevelSeven",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn only_own_suspend_triggers_opponent_suspend() {
        let r = registry();
        for attacker in [1, 2] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &[HOST.number])];
            g.players[1].battle = vec![inst(9, &[FILL.number])];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, attacker, false);
            assert_eq!(e.committed().players[1].battle[0].suspended, attacker == 1);
        }
    }
    #[test]
    fn inherited_discount_is_self_only_once_per_turn_and_top_does_not_reduce() {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &MEGA, &LV7]);
        let r = Registry::new(cards);
        for buried in [true, false] {
            let mut g = game();
            g.players[0].hand = vec![MEGA.number.into(), LV7.number.into()];
            let sources = if buried {
                vec![CARD.number, HOST.number]
            } else {
                vec![CARD.number]
            };
            g.players[0].battle = vec![inst(1, &sources)];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                false,
            );
            assert_eq!(e.committed().memory, if buried { 8 } else { 7 });
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                false,
            );
            assert_eq!(e.committed().memory, 5);
        }
    }
}
