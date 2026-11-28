//! P-090 Diarbbitmon（ディルビットモン） — Digimon, green, play 11.
//! Lv.6, DP 11000, Mega / Vaccine / 獣騎士型.
//! Digivolve: green Lv.5: Cost 3.
//! Effect: 【進化時】相手のデジモン2体をレストさせる。【お互いのターン】[ターンに1回]自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンの進化元に「アンゴラモン」があるなら、自分のデジモン1体をアクティブにする。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-090",
    name: "ディルビットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    play_cost: CardNumber::new(11),
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::BEAST_KNIGHT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 2 of your opponent's Digimon.",
                "【進化時】相手のデジモン2体をレストさせる。",
                "【進化時】使對方2隻數碼寶貝休息。",
                "【进化时】将对方的2只数码宝贝转换为休息状态。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your Digimon deletes an opponent's Digimon in battle and survives, if [Angoramon] is in this Digimon's digivolution cards, unsuspend 1 of your Digimon.",
                "【お互いのターン】[ターンに1回]自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンの進化元に「アンゴラモン」があるなら、自分のデジモン1体をアクティブにする。",
                "【雙方回合】［每回合1次］我方的數碼寶貝在對戰中只消滅對方的數碼寶貝時，此數碼寶貝的進化元中，若有「安哥拉獸」，將我方1隻數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当我方的数码宝贝通过战斗仅有对方的数码宝贝被消灭时，若此数码宝贝的进化源中存在“安哥拉兽”，则将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let targets = ctx.pick_digimons_prompt(
                        Filter::opponent_digimon(),
                        2,
                        2,
                        &crate::decision::prompt::catalog::p_090::SUSPEND_PICK,
                    )?;
                    Ok(Outcome::Sequence(
                        Simultaneous::Suspend { targets }.into_ops(),
                    ))
                },
            },
        ),
        Effect::new(
            When::WhenAllyWinsBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        name_in_under_cards(ctx, me, &crate::card_query::catalog::p_090::ANGORAMON)
                    })
                })),
                run: |ctx| {
                    let Some(iid) = ctx.pick_digimon_prompt(
                        Filter::your_digimon(),
                        false,
                        &crate::decision::prompt::catalog::p_090::UNSUSPEND_PICK,
                    )?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
                },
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

    #[test]
    fn digivolving_suspends_two_mandatory_targets_as_available() {
        let r = registry();
        for count in [0, 1, 2, 3] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            g.players[1].battle = (0..count).map(|i| inst(10 + i, &[FILL.number])).collect();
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
            assert_eq!(
                e.committed().players[1]
                    .battle
                    .iter()
                    .filter(|i| i.suspended)
                    .count(),
                count.min(2) as usize
            );
        }
    }
    #[test]
    fn actual_ally_battle_deletion_unsuspends_once_with_exact_under_angoramon() {
        let r = registry();
        for source in ["P-060", FILL.number] {
            let mut g = game();
            g.players[0].battle = vec![
                inst(1, &[source, CARD.number]).with_suspended(true),
                inst(2, &[HOST.number]),
            ];
            g.players[1].battle = vec![
                inst(9, &[FILL.number]).with_suspended(true),
                inst(10, &[FILL.number]).with_suspended(true),
            ];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Digimon(9),
                },
                false,
            );
            assert_eq!(
                e.committed().players[0].battle[0].suspended,
                source != "P-060"
            );
            if source == "P-060" {
                act(
                    &mut e,
                    &r,
                    Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(10),
                    },
                    false,
                );
                assert!(e.committed().players[0].battle[0].suspended);
            }
        }
    }
    #[test]
    fn equal_dp_mutual_deletion_is_not_a_surviving_battle_win() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &["P-060", CARD.number]).with_suspended(true),
            inst(2, &[HOST.number]),
        ];
        g.players[1].battle = vec![inst(9, &[HOST.number]).with_suspended(true)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(9),
            },
            false,
        );
        assert!(e.committed().players[0].battle[0].suspended);
        assert!(e.committed().players[1].battle.is_empty());
    }
    #[test]
    fn opponents_turn_ally_winning_on_defense_also_unsuspends() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            inst(1, &["P-060", CARD.number]).with_suspended(true),
            inst(2, &[HOST.number]).with_suspended(true),
        ];
        g.players[1].battle = vec![inst(9, &[FILL.number])];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(2),
            },
            false,
        );
        assert!(!e.committed().players[0].battle[0].suspended);
        assert!(e.committed().players[1].battle.is_empty());
    }
}
