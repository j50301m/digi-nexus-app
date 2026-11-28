//! BT26-077 Reapermon / ゴクモン — digimon; purple / black; Lv.6; DP 12000; play cost 12.
//! Form: 究極体; Attribute: ウィルス種; Traits: サイボーグ型 / DM / Ver.3.
//! Digivolve: [{"colors": ["purple", "black"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[DM] trait: Cost 3
//! ＜Security A. +1＞ ＜Execute＞ ＜Fragment《2》＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 play cost 6 or lower [Ver.3] trait Digimon card from your trash without paying the cost. For each of this Digimon's face-down digivolution cards, add 1 to the play cost maximum.[On Deletion] Delete 1 of your opponent's Digimon or Tamers with the highest play cost.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DM」を持つLv.5:コスト3
//! ≪Sアタック+1≫≪エグゼキュート≫≪フラグメント《2》≫【登場時】【進化時】【アタック時】[ターン1回]自分のトラッシュから、特徴「Ver.3」を持つ登場コスト6以下のデジモンカード1枚をコストを支払わず登場できる。このデジモンの裏向きの進化元1枚ごとに、この効果の登場コスト上限+1。【消滅時】最も登場コストの高い相手のデジモン/テイマー1体を消滅させる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DM」特徵Lv.5:消耗值3《S攻擊+1》《執行》《破碎《2》》【登場時】【進化時】【攻擊時】［每回合1次］從我方廢卡區中，1張擁有「Ver.3」特徵登場消耗值6以下的數碼寶貝卡不需耗費消耗值即可登場。此數碼寶貝每有1張背面朝上的進化元卡，此效果的登場消耗值上限+1。【消滅時】消滅對方1隻登場消耗值最高的數碼寶貝/馴獸師。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DM”特征的Lv.5：费用3
//! 《安防攻击+1》《处决》《碎片<2>》
//! 【登场时】【进化时】【攻击时】[每回合1次]可以从我方的废弃区中，不支付费用登场1张拥有“Ver.3”特征且登场费用不高于6的数码宝贝卡牌。此数码宝贝每持有1张正面朝下的进化源，此效果的登场费用上限+1。
//! 【消灭时】消灭对方1只登场费用最高的数码宝贝/驯兽师。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_077 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_077::*;
fn play(ctx: &ActivationCtx) -> RunResult {
    let extra = ctx
        .self_iid
        .as_ref()
        .map_or(0, |id| facedown_digivolution_count(ctx.game, id))
        .min(i32::MAX as usize) as i32;
    let cap = 6_i32.saturating_add(extra);
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        |d| d.is_digimon_card() && query::VER3.matches(&d) && d.printed_play_cost().at_most(cap),
        &PLAY,
    )
}
fn deletion(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let highest = extreme_play_cost_iids(ctx, candidates, Extreme::Highest);
    Ok(ctx
        .pick_from_iids_prompt(highest, 1, 1, &DELETE)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-077",
    name: "ゴクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::CYBORG, TypeTrait::DM, TypeTrait::VER_3],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["DM"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Security A. +1＞ ＜Execute＞ ＜Fragment《2》＞",
                "≪Sアタック+1≫≪エグゼキュート≫≪フラグメント《2》≫",
                "《S攻擊+1》《執行》《破碎《2》》",
                "《安防攻击+1》《处决》《碎片<2>》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 play cost 6 or lower [Ver.3] trait Digimon card from your trash without paying the cost. For each of this Digimon's face-down digivolution cards, add 1 to the play cost maximum.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分のトラッシュから、特徴「Ver.3」を持つ登場コスト6以下のデジモンカード1枚をコストを支払わず登場できる。このデジモンの裏向きの進化元1枚ごとに、この効果の登場コスト上限+1。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方廢卡區中，1張擁有「Ver.3」特徵登場消耗值6以下的數碼寶貝卡不需耗費消耗值即可登場。此數碼寶貝每有1張背面朝上的進化元卡，此效果的登場消耗值上限+1。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以从我方的废弃区中，不支付费用登场1张拥有“Ver.3”特征且登场费用不高于6的数码宝贝卡牌。此数码宝贝每持有1张正面朝下的进化源，此效果的登场费用上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's Digimon or Tamers with the highest play cost.",
                "【消滅時】最も登場コストの高い相手のデジモン/テイマー1体を消滅させる。",
                "【消滅時】消滅對方1隻登場消耗值最高的數碼寶貝/馴獸師。",
                "【消灭时】消灭对方1只登场费用最高的数码宝贝/驯兽师。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| deletion(ctx),
            },
        ),
    ],
    properties: &[
        Property::SecurityAttack(1),
        Property::Execute,
        Property::Fragment { count: 2 },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-077-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-077-BLUE", 5, 7000)
    };
    static TARGET: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::VER_3],
        play_cost: CardNumber::new(8),
        ..body("T539-077-TARGET", 5, 7000)
    };
    static COSTLY: CardDef = CardDef {
        number: "T539-077-COSTLY",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-077-HOST", 5, 7000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-077-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-077-ENEMY", 6, 15000)
    };
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_evolution_or_attack_counts_only_facedown_sources_for_the_free_play_cap() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TARGET, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for facedown in 0..=2 {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        let mut host = Instance::new(
                            1,
                            if evolve {
                                vec![HOST.number.into()]
                            } else {
                                vec![CARD.number.into()]
                            },
                        );
                        host = host.with_stored_facedown(vec![FILL.number.into(); facedown]);
                        g.players[seat].battle = vec![host];
                        g.players[seat].trash = vec![TARGET.number.into()];
                        let action = if evolve {
                            g.players[seat].hand = vec![CARD.number.into()];
                            Action::Digivolve {
                                player: seat,
                                hand_idx: 0,
                                target: 1,
                            }
                        } else {
                            Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }
                        };
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(action));
                        finish(&mut e, &r, step, accept);
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == TARGET.number)),
                            facedown == 2 && accept
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn fragment_requires_the_full_two_cards_before_preventing_a_lost_battle() {
        let r = Registry::new(vec![&CARD, &FILL, &ENEMY, &COSTLY, &SEC]);
        for seat in 0..2 {
            for under in 0..=2 {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(
                        1,
                        vec![FILL.number.into(); under]
                            .into_iter()
                            .chain([CARD.number.into()])
                            .collect(),
                    )];
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true),
                        Instance::new(21, vec![COSTLY.number.into()]),
                    ];
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Digimon(20),
                        }),
                    );
                    let mut step = step;
                    for _ in 0..48 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().unwrap();
                        let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                            Answer::Number(0)
                        } else if !accept
                            && d.prompt.cause_deletion.is_some()
                            && matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { .. })
                        {
                            Answer::Indices(vec![])
                        } else if matches!(d.kind, DecisionKind::Optional { .. }) && !accept {
                            Answer::Optional(None)
                        } else if d.prompt.intent == PickIntent::Block {
                            Answer::Iids(vec![])
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut e, &r, a);
                    }
                    assert_eq!(step, StepResult::Idle);
                    let survived = under == 2 && accept;
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        survived,
                        "seat={seat} under={under} accept={accept}"
                    );
                    assert_eq!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 21),
                        survived,
                        "seat={seat} under={under} accept={accept}"
                    );
                    assert!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20)
                    );
                    if survived {
                        assert_eq!(e.committed().players[seat].battle[0].stack().len(), 1)
                    }
                }
            }
        }
    }
    #[test]
    fn printed_security_attack_checks_twice_only_on_top() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    if buried {
                        vec![CARD.number.into(), BLUE.number.into()]
                    } else {
                        vec![CARD.number.into()]
                    },
                )];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if buried { 4 } else { 3 }
                );
            }
        }
    }
    #[test]
    fn end_turn_execute_attacks_then_deletes_itself_before_handing_over_the_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::Pass));
            for _ in 0..48 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if matches!(d.kind.selection_kind(), DecisionKind::ChooseMode { .. }) {
                    Answer::Number(1)
                } else if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            assert_eq!(e.committed().turn, 1 - seat);
        }
    }
}
