//! P-208 メルクリモン — digimon; colors green,purple; play/use cost 12.
//! Level 6; DP 12000; Mega; Virus; traits 神人型/オリンポス十二神/イリアス/TS.
//! Normal digivolution: [{"colors": ["green", "purple"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Beastkin]/[TS] trait: Cost 3
//! effect (en): ＜Execute＞[When Digivolving] [On Deletion] You may play 1 level 4 or lower Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [TS] trait from your trash without paying the cost.[When Attacking] [Once Per Turn] Return 1 of your opponent's suspended Digimon to the bottom of the deck.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「獣人型」/「TS」を持つLv.5:コスト3
//! effect (ja): ≪エグゼキュート≫【進化時】【消滅時】自分のトラッシュから、Lv.4以下の、特徴に「鳥」/「獣」を含むか特徴に「TS」を持つデジモンカード1枚をコストを支払わずに登場できる。【アタック時】[ターンに1回]レスト状態の相手のデジモン1体をデッキの下に戻す。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「獸人型」/「TS」特徵Lv.5:消耗值3《執行》【進化時】【消滅時】從我方廢卡區中，1張Lv.4以下、含有「鳥」/「獸」特徵或擁有「TS」特徵的數碼寶貝卡不需耗費消耗值即可登場。【攻擊時】［每回合1次］將對方1隻休息狀態的數碼寶貝放回卡組下面。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“兽人型”/“TS”特征的Lv.5：费用3
//! effect (zh-Hans): 《处决》
//! effect (zh-Hans): 【进化时】【消灭时】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4，且特征中包含“鸟”/“兽”或拥有“TS”特征的数码宝贝卡牌。
//! effect (zh-Hans): 【攻击时】[每回合1次]将对方1只休息状态的数码宝贝放回到其卡组最下方。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q5400: 『Lv.4以下の特徴に「鳥」/「獣」を含むデジモンカード』1枚か『Lv.4以下の特徴に「TS」を持つデジモンカード』1枚です。

use crate::card_query::catalog::p_208 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_208::*;

fn small(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().at_most(4)
        && (query::BIRD.matches(&d) || query::BEAST.matches(&d) || query::TS.matches(&d))
}
fn trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], small, &GATE)
}
fn bottom(ctx: &ActivationCtx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon().suspended(true), false, &TARGET)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "P-208",
    name: "メルクリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    play_cost: CardNumber::new(12),
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::SHAMAN,
        TypeTrait::OLYMPOS_XII,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["獣人型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Execute],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| bottom(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] You may play 1 level 4 or lower Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [TS] trait from your trash without paying the cost.",
                "【進化時】【消滅時】自分のトラッシュから、Lv.4以下の、特徴に「鳥」/「獣」を含むか特徴に「TS」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【消滅時】從我方廢卡區中，1張Lv.4以下、含有「鳥」/「獸」特徵或擁有「TS」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【消灭时】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4，且特征中包含“鸟”/“兽”或拥有“TS”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【アタック時】[ターンに1回]レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【攻擊時】［每回合1次］將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【攻击时】[每回合1次]将对方1只休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Execute＞", "≪エグゼキュート≫", "《執行》", "《处决》\n"),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-SOURCE",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::XROS_HEART,
            TypeTrait::CS,
            TypeTrait::CHRONICLE,
            TypeTrait::TS,
            TypeTrait::MINERAL,
            TypeTrait::DM,
            TypeTrait::COMPOSITE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-MIDDLE-MATCH",
        name: "ティラノモン",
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
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        attribute: Attribute::Social,
        traits: &[
            TypeTrait::TS,
            TypeTrait::TITAN,
            TypeTrait::DARK_MASTERS,
            TypeTrait::X_ANTIBODY,
            TypeTrait::CHRONICLE,
            TypeTrait::DM,
            TypeTrait::CS,
            TypeTrait::MINERAL,
            TypeTrait::THREE_MUSKETEERS,
            TypeTrait::XROS_HEART,
            TypeTrait::COMPOSITE,
            TypeTrait::LIBERATOR,
            TypeTrait::NAVI,
        ],
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        number: "T537-MIDDLE-ENEMY",
        name: "Enemy",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T537-MIDDLE-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-MIDDLE-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER]);
        let r = Registry::new(cards);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.turn = seat;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.ensure_next_iid(100);
        for p in &mut g.players {
            p.deck = vec![MATCH.number.into(); 20];
            p.security = vec![SecCard::down(OTHER.number.into()); 5];
        }
        g.players[seat].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![MATCH.number.into()]),
        ];
        g.players[1 - seat].battle = vec![
            Instance::new(10, vec![ENEMY.number.into()]),
            Instance::new(11, vec![OTHER.number.into()]),
        ];
        g.players[seat].hand = vec![CARD.number.into(), MATCH.number.into()];
        g.players[seat].trash = vec![
            MATCH.number.into(),
            SOURCE.number.into(),
            OTHER.number.into(),
        ];
        (g, r)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => common::greedy_role_answer(roles),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped {
                groups,
                combos,
                allow_none,
                ..
            } => Answer::Indices(if decline && *allow_none {
                vec![]
            } else if let Some(c) = combos.first() {
                c.clone()
            } else {
                groups
                    .iter()
                    .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                    .copied()
                    .collect()
            }),
            other => panic!("unhandled actual decision {other:?}"),
        }
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                return;
            };
            assert!(!matches!(
                answer(e, r, pick(&d.kind, decline)),
                StepResult::Failed(_)
            ));
        }
        panic!("actual choices did not finish")
    }
    fn play<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        let p = e.game().turn;
        let a = if CARD.card_type == CardType::Option {
            Action::UseOption {
                player: p,
                hand_idx: 0,
            }
        } else {
            Action::PlayFromHand { player: p, idx: 0 }
        };
        assert!(!matches!(input(e, r, Ok(a)), StepResult::Failed(_)));
        finish(e, r, decline);
    }
    fn owned<'a>(e: &'a Engine<'_>, seat: Pid) -> &'a crate::Player {
        &e.game().players[seat]
    }
    fn top_count(e: &Engine<'_>, seat: Pid, number: &str) -> usize {
        owned(e, seat)
            .battle
            .iter()
            .filter(|i| i.stack_top().is_some_and(|c| c == number))
            .count()
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
        }
    }

    fn attack<'r>(e: &mut Engine<'r>, r: &'r Registry, attacker: u32, decline: bool) {
        input(
            e,
            r,
            Ok(Action::Attack {
                attacker,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(e, r, decline);
    }
    fn delete_self<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        input(e, r, Ok(Action::ActivateMain { iid: 10 }));
        finish(e, r, decline);
    }
    #[test]
    fn attacking_bottoms_only_suspended_opponents() {
        for suspended in [false, true] {
            let (mut g, r) = setup(0);
            g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[0].hand.clear();
            g.players[1].battle[0].suspended = suspended;
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, false);
            assert_eq!(
                e.game().players[1].battle.iter().any(|i| i.iid == 10),
                !suspended
            );
        }
    }
    #[test]
    fn attacking_requires_a_suspended_opponent_selection_at_both_seats() {
        for seat in [0, 1] {
            let (mut g, r) = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand.clear();
            for target in &mut g.players[1 - seat].battle {
                target.suspended = true;
            }
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTarget::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            let decision = e.decision().expect("mandatory target selection");
            assert_eq!(decision.chooser, seat);
            assert_ne!(decision.prompt.intent, PickIntent::MayActivate);
            let DecisionKind::ChooseDigimon {
                options,
                min,
                max,
                allow_none,
                ..
            } = &decision.kind
            else {
                panic!("mandatory selection cannot be wrapped as optional");
            };
            assert_eq!(options, &vec![10, 11]);
            assert_eq!((*min, *max, *allow_none), (1, 1, false));
            answer(&mut e, &r, Answer::Iids(vec![10]));
            finish(&mut e, &r, true);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10)
            );
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11)
            );
            assert_eq!(
                e.committed().players[1 - seat]
                    .deck
                    .first()
                    .map(|card| card.as_str()),
                Some(ENEMY.number)
            );
        }
    }

    #[test]
    fn deletion_plays_only_low_level_matching_trash() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[1].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
        let mut e = Engine::new(g, &r);
        delete_self(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, MATCH.number), 1);
        assert_eq!(top_count(&e, 0, CARD.number), 0);
    }

    static NORMAL_SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-NORMAL-SOURCE",
        name: "Normal Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T537-MIDDLE-WRONG-LEVEL",
        name: "Wrong Level",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(6),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_normal_evolution_uses_the_actual_player_action_at_both_seats() {
        for seat in 0..2 {
            let (mut g, _) = setup(seat);
            let mut cards = crate::cards::all_cards();
            cards.extend([
                &SOURCE,
                &MATCH,
                &ENEMY,
                &OTHER,
                &TAMER,
                &DRIVER,
                &NORMAL_SOURCE,
                &WRONG_LEVEL,
            ]);
            let r = Registry::new(cards);
            g.players[seat].battle = vec![Instance::new(1, vec![NORMAL_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            let a = Action::Digivolve {
                player: seat,
                hand_idx: 0,
                target: 1,
            };
            assert!(crate::legal_actions(&g, &r).unwrap().contains(&a));
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(a));
            finish(&mut e, &r, false);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(top_count(&e, seat, MATCH.number), 1);
            assert!(!owned(&e, seat).trash.iter().any(|c| c == MATCH.number));
            assert_eq!(e.game().memory, if seat == 0 { 6 } else { -6 });
            assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(EffectTiming::OnDigivolve), .. } if *owner == seat && effect.card == CARD.number && effect.id == "main-1")));
        }
    }
    #[test]
    fn a_wrong_level_without_special_requirements_has_no_evolution_action() {
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &NORMAL_SOURCE,
            &WRONG_LEVEL,
        ]);
        let r = Registry::new(cards);
        g.players[0].battle = vec![Instance::new(1, vec![WRONG_LEVEL.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }

    #[test]
    fn special_beastkin_and_ts_sources_need_level_five_and_pay_three() {
        for seat in 0..2 {
            for (source, accepted) in [
                ("BT1-040", true),
                ("BT24-029", true),
                ("BT1-039", false),
                ("BT1-035", false),
            ] {
                let (mut g, r) = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![source.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash.clear();
                let action = crate::legal_actions(&g, &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat));
                assert_eq!(action.is_some(), accepted, "source {source}, seat {seat}");
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, true);
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 7 } else { -7 });
                    assert!(crate::has_keyword(e.game(), &r, 1, Property::Execute));
                    assert!(!crate::has_keyword(e.game(), &r, 10, Property::Execute));
                }
            }
        }
    }
}
