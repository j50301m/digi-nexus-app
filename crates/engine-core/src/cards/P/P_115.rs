//! P-115 SkullKnightmon（スカルナイトモン） — digimon / purple/black / play 4.
//! Level: 4; DP: 4000; Form: Champion; Attribute: Virus; Traits: アンデッド型/バグラ軍/トワイライト.
//! Digivolve: [{"colors": ["purple", "black"], "cost": 3, "level": 3}].
//! Effect (en): [On Deletion] You may play 1 Tamer card with [Nene Amano]/[Yuu Amano] in its name from your hand or trash without paying the cost. Then, ＜Save＞.
//! Effect (ja): 【消滅時】自分の手札かトラッシュから、名称に「天野ネネ」/「天野ユウ」を含むテイマーカード1枚をコストを支払わずに登場できる。その後、≪セーブ≫。
//! Inherited (en): [Your Turn] While this Digimon has the [Bagra Army] or [Twilight] trait and is level 5 or higher, this Digimon gains ＜Security A. +1＞.
//! Inherited (ja): 【自分のターン】このデジモンが特徴に「バグラ軍」/「トワイライト」を持つLv.5以上の間、このデジモンは≪Sアタック+1≫を得る。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_115 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_115::*;
fn named(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && (d.matches_name(&query::NENE) || d.matches_name(&query::YUU))
}
fn save(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        save_on_deletion_step(ctx)?.into_iter().collect(),
    ))
}
fn deletion(ctx: &Ctx) -> RunResult {
    let Some(op) =
        pick_free_play_from_zones_offered(ctx, &[Zone::Hand, Zone::Trash], named, &PLAY)?
    else {
        return save(ctx);
    };
    Ok(Outcome::then_sequence(vec![op], |ctx, _| save(ctx)))
}
pub static CARD: CardDef = CardDef {
    number: "P-115",
    name: "スカルナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::UNDEAD,
        TypeTrait::BAGRA_ARMY,
        TypeTrait::TWILIGHT,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    prints_save: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 Tamer card with [Nene Amano]/[Yuu Amano] in its name from your hand or trash without paying the cost. Then, ＜Save＞.",
                "【消滅時】自分の手札かトラッシュから、名称に「天野ネネ」/「天野ユウ」を含むテイマーカード1枚をコストを支払わずに登場できる。その後、≪セーブ≫。",
                "【消滅時】從我方的手牌或廢卡區中，1張名稱包含「天野寧寧」/「天野悠」的馴獸師卡不需耗費消耗值即可登場。之後，《儲存》。",
                "【消灭时】可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“天野音音”/“天野悠”的驯兽师卡牌。此后，《保存》。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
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
                "[Your Turn] While this Digimon has the [Bagra Army] or [Twilight] trait and is level 5 or higher, this Digimon gains ＜Security A. +1＞.",
                "【自分のターン】このデジモンが特徴に「バグラ軍」/「トワイライト」を持つLv.5以上の間、このデジモンは≪Sアタック+1≫を得る。",
                "【我方回合】此數碼寶貝在擁有「巴古拉軍」/「Twilight」特徵Lv.5以上時，此數碼寶貝獲得《S攻擊+1》。",
                "【我方的回合】此数码宝贝拥有“巴格拉军”/“黑军”特征且为Lv.5或更高等级的期间，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card().is_some_and(|d| {
                    d.effective_level().at_least(5)
                        && (d.matches_trait(&query::BAGRA) || d.matches_trait(&query::TWILIGHT))
                })
            },
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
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
    static NENE: CardDef = CardDef {
        number: "T535-NENE",
        name: "天野ネネ＆天野ユウ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BAGRA: CardDef = CardDef {
        number: "T535-BAGRA",
        name: "Bagra",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T535-LOW",
        name: "Low",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &SOURCE, &TAMER, &NENE, &BAGRA, &LOW])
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

    #[test]
    fn newly_played_tamer_can_receive_save_after_actual_deletion() {
        let r = registry();
        for trash in [false, true] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
            if trash {
                g.players[0].trash = vec![NENE.number.into()];
            } else {
                g.players[0].hand = vec![NENE.number.into()];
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
            finish(&mut e, &r, step);
            let t = e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|s| s == NENE.number))
                .unwrap();
            assert_eq!(t.stack().first().unwrap(), CARD.number);
            assert_eq!(e.committed().memory, 10);
            assert!(
                !e.committed().players[0]
                    .trash
                    .iter()
                    .any(|n| n == CARD.number)
            );
        }
    }
    #[test]
    fn declining_tamer_play_still_offers_save_under_existing_tamer() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number]), inst(3, &[TAMER.number])];
        g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
        g.players[0].hand = vec![NENE.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
        );
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut e, &r, Answer::Optional(None));
        finish(&mut e, &r, step);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|n| n == NENE.number)
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack().first().unwrap(),
            CARD.number
        );
    }
    #[test]
    fn inherited_security_attack_requires_own_turn_team_and_level_five() {
        let r = registry();
        for (top, turn, has) in [
            (BAGRA.number, 0, true),
            (LOW.number, 0, false),
            (SOURCE.number, 0, false),
            (BAGRA.number, 1, false),
        ] {
            let mut g = base();
            g.turn = turn;
            g.players[0].battle = vec![inst(1, &[CARD.number, top])];
            assert_eq!(
                crate::has_keyword(&g, &r, 1, Property::SecurityAttack(1)),
                has
            );
        }
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-115");
        assert_eq!(CARD.name, "スカルナイトモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Purple, Color::Black]);
        assert_eq!(CARD.play_cost, CardNumber::new(4));
        assert_eq!(CARD.level, CardNumber::new(4));
        assert_eq!(CARD.dp, CardNumber::new(4000));
        assert_eq!(CARD.form.as_trait(), Form::Champion.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Virus.as_trait());
        assert_eq!(
            CARD.traits,
            &[
                TypeTrait::UNDEAD,
                TypeTrait::BAGRA_ARMY,
                TypeTrait::TWILIGHT
            ]
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(3) && r.cost == 3)
        );
        assert_eq!(CARD.effect_texts.len(), 2);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert!(b.passive.is_empty());
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "inherited-1")
            .unwrap();
        assert!(b.registrations.is_empty());
        assert_eq!(b.passive, &[PassiveEffectRef::Persistent(0)]);
    }
    #[test]
    fn wrong_named_tamer_stays_in_hand_and_no_tamer_leaves_deleted_card_in_trash() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
        g.players[0].hand = vec![TAMER.number.into()];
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
        assert_eq!(e.committed().players[0].hand, vec![TAMER.number]);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|n| n == CARD.number)
        );
        assert!(e.committed().players[0].battle.is_empty());
    }
    #[test]
    fn formal_inherited_security_attack_changes_actual_security_checks() {
        let r = Registry::new(crate::cards::all_cards());
        let cases = [
            ("BT10-081", true, 2),
            ("BT10-081", false, 1),
            ("BT10-066", true, 2),
            ("BT10-061", true, 1),
            ("ST1-09", true, 1),
        ];
        for (host, inherited, expected_checks) in cases {
            let printed = r.get(host).unwrap();
            assert!(
                !printed
                    .properties
                    .iter()
                    .any(|p| matches!(p, Property::SecurityAttack(_)))
            );
            let mut g = base();
            for player in &mut g.players {
                player.deck = vec!["ST1-03".into(); 20];
                player.security = vec!["ST1-03".into(); 5];
            }
            g.players[0].battle = vec![if inherited {
                inst(1, &[CARD.number, host])
            } else {
                inst(1, &[host])
            }];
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
            let checked = e
                .events()
                .iter()
                .filter(|event| matches!(event, ClientEvent::SecurityChecked { player: 1, .. }))
                .count();
            assert_eq!(
                checked, expected_checks,
                "{host}/{inherited}: only the inherited box changes the checks"
            );
            assert_eq!(
                e.committed().players[1].security.len(),
                5 - expected_checks,
                "{host}/{inherited}"
            );
            assert_eq!(e.committed().players[1].trash.len(), expected_checks);
            assert!(
                e.committed().players[1]
                    .trash
                    .iter()
                    .all(|card| card == "ST1-03")
            );
            assert_eq!(e.committed().memory, 10);
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some(host))
            );
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.suspended)
            );
        }
    }
}
