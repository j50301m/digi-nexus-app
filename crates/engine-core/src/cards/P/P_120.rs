//! P-120 Gatomon（テイルモン） — digimon / yellow / play 4.
//! Level: 4; DP: 4000; Form: Champion; Attribute: Vaccine; Traits: 聖獣型.
//! Digivolve: [{"colors": ["yellow", "red"], "cost": 2, "level": 3}].
//! Effect (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of your security stack, prevent that deletion.)
//! Effect (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! Inherited (en): [Your Turn] All of your opponent's Security Digimon get -2000 DP.
//! Inherited (ja): 【自分のターン】相手のセキュリティデジモン全てをDP-2000。
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-120",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::HOLY_BEAST],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Barrier],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -2000,
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-1",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of your security stack, prevent that deletion.)",
                "≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）",
                "《壁壘》（此數碼寶貝在戰鬥中將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）",
                "《屏障》（当此数码宝贝在战斗中将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭。）",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::SecurityMod(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] All of your opponent's Security Digimon get -2000 DP.",
                "【自分のターン】相手のセキュリティデジモン全てをDP-2000。",
                "【我方回合】對方安全區數碼寶貝全體DP值-2000。",
                "【我方的回合】对方所有的安防数码宝贝DP-2000。",
            ),
        },
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
        name: "Source",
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
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T535-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SECURITY: CardDef = CardDef {
        number: "T535-SECURITY",
        name: "Security",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static YELLOW: CardDef = CardDef {
        number: "T535-YELLOW",
        name: "Yellow",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOSE_SOURCE: CardDef = CardDef {
        number: "T535-LOSE",
        name: "LoseSource",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        color_waiver: Some(|_| true),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .take(1)
                        .map(|iid| Op::TrashBottomDigivolution {
                            iid,
                            count: Declared::Fixed(1),
                        })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &YELLOW,
            &LOSE_SOURCE,
            &CARD,
            &FILL,
            &SOURCE,
            &TAMER,
            &HOST,
            &SECURITY,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn compare_run(left: &Engine<'_>, right: &Engine<'_>, r: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(right.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                left.event_log().project(EventViewer::Seat(seat)),
                right.event_log().project(EventViewer::Seat(seat))
            );
            let l: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let r: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(l, r);
        }
    }
    fn assert_projection(e: &Engine<'_>, r: &Registry) {
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        assert_eq!(e.decision(), restored.decision());
        if e.decision().is_some() {
            assert_eq!(
                serde_json::to_value(e.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            if e.decision().is_some() {
                assert_eq!(
                    e.event_log().project(EventViewer::Seat(seat)),
                    restored.event_log().project(EventViewer::Seat(seat))
                );
            }
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.game(), seat, r).unwrap())
                    .unwrap()
            );
        }
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert_projection(e, r);
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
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
        compare_run(e, &restored, r);
        assert_projection(e, r);
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        // Compare the completed action before checking an idle restore's intentionally empty feed.
        assert_projection(e, r);
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "{a:?}"
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut twin = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare_run(e, &twin, r);
        result
    }
    fn present(g: &Game, n: &str) -> bool {
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|s| s == n))
    }

    #[test]
    fn barrier_pays_actual_top_security_and_prevents_battle_deletion() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
        );
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert_eq!(e.committed().players[0].security.len(), 4);
        assert_eq!(e.committed().players[0].trash, vec![FILL.number]);
        assert_eq!(e.committed().memory, 10);
    }
    #[test]
    fn barrier_cannot_pay_without_security_and_can_be_declined() {
        let r = registry();
        for empty in [false, true] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
            if empty {
                g.players[0].security.clear();
            }
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(2),
                },
            );
            let step = if empty {
                assert_eq!(step, StepResult::Idle);
                step
            } else {
                assert_eq!(step, StepResult::AwaitDecision);
                let raw = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::YesNo => Answer::Bool(false),
                    DecisionKind::ChooseReaction { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("expected Barrier reaction, got {other:?}"),
                };
                let result = answer(&mut e, &r, raw);
                assert_eq!(result, StepResult::Idle);
                result
            };
            finish(&mut e, &r, step);
            assert!(!present(e.committed(), CARD.number));
            assert_eq!(
                e.committed().players[0].security.len(),
                if empty { 0 } else { 5 }
            );
        }
    }
    #[test]
    fn inherited_security_minus_two_changes_the_real_battle_and_is_not_a_field_dp_buff() {
        let r = registry();
        for inherited in [false, true] {
            let mut g = base();
            g.players[0].battle = vec![if inherited {
                inst(1, &[CARD.number, HOST.number])
            } else {
                inst(1, &[HOST.number])
            }];
            g.players[1].security = vec![SECURITY.number.into()];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(present(e.committed(), HOST.number), inherited);
            if inherited {
                assert_eq!(crate::effective_dp(e.committed(), &r, 1), 5000);
            }
            assert_eq!(e.committed().players[1].security.len(), 0);
        }
    }
    #[test]
    fn red_and_yellow_rookie_evolutions_both_pay_two() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[FILL.number])];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert_eq!(e.committed().memory, 8);
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-120");
        assert_eq!(CARD.name, "テイルモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Yellow]);
        assert_eq!(CARD.play_cost, CardNumber::new(4));
        assert_eq!(CARD.level, CardNumber::new(4));
        assert_eq!(CARD.dp, CardNumber::new(4000));
        assert_eq!(CARD.form.as_trait(), Form::Champion.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Vaccine.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::HOLY_BEAST]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 2)
        );
        assert_eq!(CARD.effect_texts.len(), 2);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert!(b.registrations.is_empty());
        assert_eq!(b.passive, &[PassiveEffectRef::Property(0)]);
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "inherited-1")
            .unwrap();
        assert!(b.registrations.is_empty());
        assert_eq!(b.passive, &[PassiveEffectRef::SecurityMod(0)]);
    }
    #[test]
    fn yellow_rookie_also_evolves_for_two() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[YELLOW.number])];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert_eq!(e.committed().memory, 8);
    }
    #[test]
    fn removing_inherited_source_removes_security_dp_modifier_before_next_battle() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number])];
        g.players[0].hand = vec![LOSE_SOURCE.number.into()];
        g.players[1].security = vec![SECURITY.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].battle[0].stack().len(), 1);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert!(!present(e.committed(), HOST.number));
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|n| n == CARD.number)
        );
    }
}
