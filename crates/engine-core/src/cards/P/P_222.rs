//! P-222 ロゼモン — digimon; colors green,red; play/use cost 11.
//! Level 6; DP 11000; Mega; Data; traits 妖精型/WG.
//! Normal digivolution: [{"colors": ["green", "red"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[WG] trait: Cost 3
//! effect (en): When this card would be played, if you have a face-up [Wind Guardians] security card, reduce the play cost by 4.[On Play] [When Digivolving] You may suspend 1 Digimon.[All Turns] [Once Per Turn] When any Digimon suspend, you may delete 1 of your opponent's lowest DP Digimon.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「WG」を持つLv.5:コスト3
//! effect (ja): このカードが登場するとき、自分の表向きのセキュリティに「ウィンドガーディアンズ」があるなら、支払う登場コスト-4。【登場時】【進化時】デジモン1体をレストできる。【お互いのターン】[ターンに1回]デジモンがレストしたとき、最もDPの低い相手のデジモン1体を消滅できる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「WG」特徵Lv.5:消耗值3這張卡片登場時，若我方正面朝上的安全區卡片有「風之守衛」，耗費登場消耗值-4。【登場時】【進化時】可使1隻數碼寶貝休息。【雙方回合】［每回合1次］數碼寶貝休息時，可以消滅對方1隻DP值最低的數碼寶貝。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“WG”特征的Lv.5：费用3
//! effect (zh-Hans): 当此卡牌将要登场时，若我方正面朝上的安防卡牌中存在“风之守卫”，则需支付的登场费用-4。
//! effect (zh-Hans): 【登场时】【进化时】可以将1只数码宝贝转换为休息状态。
//! effect (zh-Hans): 【双方的回合】[每回合1次]当数码宝贝转换为休息状态时，可以消灭对方1只DP最低的数码宝贝。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q5771: はい、レストできます。

use crate::card_query::catalog::p_222 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_222::*;

fn discount(ctx: &Ctx) -> RunResult {
    Ok(
        if ctx
            .game
            .security_face_up(ctx.controller)
            .any(|(_, c)| ctx.registry.get(c).is_some_and(|d| query::WG.matches(&d)))
        {
            Outcome::replace(Replace::ReducePlayCost(4))
        } else {
            Outcome::Nothing
        },
    )
}
fn suspend(ctx: &ActivationCtx) -> RunResult {
    ctx.activate_selection(&GATE, |ctx| {
        Ok(ctx
            .pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Suspend { iid }])
            }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn delete(ctx: &ActivationCtx) -> RunResult {
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        delete_one_lowest_opponent(ctx, |ctx, i| ctx.dp(&i), &DELETE)
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn triggered(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|m.facts.is_digimon))
}

pub static CARD: CardDef = CardDef {
    number: "P-222",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    play_cost: CardNumber::new(11),
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FAIRY, TypeTrait::WG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["WG"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(triggered)),
                run: |ctx| delete(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-discount",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Special Digivolution Condition] [Digivolve]",
                "[特殊進化]",
                "",
                "",
            )),
            text: PromptText::new(
                "[Special Digivolution Condition] [Digivolve] Lv.5 w/[WG] trait: Cost 3\nWhen this card would be played, if you have a face-up [Wind Guardians] security card, reduce the play cost by 4.",
                "[特殊進化] 〔進化〕特徴に「WG」を持つLv.5:コスト3\nこのカードが登場するとき、自分の表向きのセキュリティに「ウィンドガーディアンズ」があるなら、支払う登場コスト-4。",
                "〔進化〕擁有「WG」特徵Lv.5:消耗值3這張卡片登場時，若我方正面朝上的安全區卡片有「風之守衛」，耗費登場消耗值-4。",
                "〔进化〕拥有“WG”特征的Lv.5：费用3\n当此卡牌将要登场时，若我方正面朝上的安防卡牌中存在“风之守卫”，则需支付的登场费用-4。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 1 Digimon.",
                "【登場時】【進化時】デジモン1体をレストできる。",
                "【登場時】【進化時】可使1隻數碼寶貝休息。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon suspend, you may delete 1 of your opponent's lowest DP Digimon.",
                "【お互いのターン】[ターンに1回]デジモンがレストしたとき、最もDPの低い相手のデジモン1体を消滅できる。",
                "【雙方回合】［每回合1次］數碼寶貝休息時，可以消滅對方1隻DP值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当数码宝贝转换为休息状态时，可以消灭对方1只DP最低的数码宝贝。",
            ),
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
    fn play_choosing_own_digimon<'r>(e: &mut Engine<'r>, r: &'r Registry) {
        let player = e.game().turn;
        input(e, r, Ok(Action::PlayFromHand { player, idx: 0 }));
        let mut selected = false;
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                assert!(
                    selected,
                    "the actual either-player target choice must be reached"
                );
                return;
            };
            let explicit = matches!(d.kind.selection_kind(),DecisionKind::ChooseDigimon{options,..}if options.contains(&1));
            let a = if explicit {
                selected = true;
                let target = Answer::Iids(vec![1]);
                if matches!(&d.kind, DecisionKind::Optional { .. }) {
                    Answer::Optional(Some(Box::new(target)))
                } else {
                    target
                }
            } else {
                pick(&d.kind, false)
            };
            assert!(!matches!(answer(e, r, a), StepResult::Failed(_)));
        }
        panic!("actual choices did not finish: {:?}", e.decision());
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play_choosing_own_digimon(&mut e, &r);
            assert!(owned(&e, seat).battle[0].suspended);
            assert!(
                !e.game().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10)
            );
        }
    }

    #[test]
    fn face_up_wind_guardians_reduces_play_cost_but_face_down_does_not() {
        for up in [false, true] {
            let (mut g, r) = setup(0);
            g.players[0].security = vec![if up {
                SecCard::up("BT21-095".into())
            } else {
                SecCard::down("BT21-095".into())
            }];
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, true);
            assert_eq!(e.game().memory, if up { 3 } else { -1 });
        }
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
            finish(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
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
    fn repeated_actual_suspensions_delete_only_once_and_reset_on_a_new_turn() {
        for seat in 0..2 {
            let (mut g, r) = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![SOURCE.number.into()]),
                Instance::new(2, vec![SOURCE.number.into()]),
                Instance::new(3, vec![CARD.number.into()]),
            ];
            g.players[seat].hand.clear();
            g.players[1 - seat].security = vec![SecCard::down(MATCH.number.into()); 5];
            let mut e = Engine::new(g, &r);
            for (attacker, deletes) in [(1, true), (2, false)] {
                let action = crate::legal_actions(e.game(), &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::Attack { attacker: actual, target: crate::AttackTarget::Player } if *actual == attacker)).unwrap();
                input(&mut e, &r, Ok(action));
                finish(&mut e, &r, false);
                assert!(
                    !e.game().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 10)
                );
                assert!(
                    e.game().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 11)
                );
                assert_eq!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. } if *owner == seat && effect.card == CARD.number && effect.id == "main-2")), deletes);
            }
            input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, false);
            input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, false);
            input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTarget::Player,
                }),
            );
            finish(&mut e, &r, false);
            assert!(e.game().players[1 - seat].battle.is_empty());
        }
    }

    #[test]
    fn the_off_color_wg_route_requires_level_five_and_pays_three() {
        for seat in 0..2 {
            for (source, accepted) in [("BT21-038", true), ("BT1-039", false), ("BT21-034", false)]
            {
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
                }
            }
        }
    }

    #[test]
    fn accepted_when_digivolving_suspends_either_side_and_deletes_only_after_a_new_suspension() {
        for seat in 0..2 {
            for (target, already_suspended, accept) in [
                (2, false, true),
                (11, false, true),
                (11, true, true),
                (2, false, false),
            ] {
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
                ]);
                let r = Registry::new(cards);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![NORMAL_SOURCE.number.into()]),
                    Instance::new(2, vec![MATCH.number.into()]),
                    Instance::new(4, vec![TAMER.number.into()]),
                ];
                g.players[1 - seat].battle[1] =
                    Instance::new(11, vec![OTHER.number.into()]).with_suspended(already_suspended);
                g.players[seat].hand = vec![CARD.number.into()];
                let mut e = Engine::new(g, &r);
                assert!(!matches!(
                    input(
                        &mut e,
                        &r,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        })
                    ),
                    StepResult::Failed(_)
                ));
                let mut chose_suspend = false;
                for _ in 0..40 {
                    let Some(d) = e.decision().cloned() else {
                        break;
                    };
                    let choice = if matches!(d.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) && options.contains(&11))
                    {
                        if let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind()
                        {
                            assert!(!options.contains(&4), "a Tamer is not a Digimon target");
                        }
                        chose_suspend = accept;
                        if accept {
                            Answer::Iids(vec![target])
                        } else {
                            Answer::Bool(false)
                        }
                    } else {
                        pick(&d.kind, !accept)
                    };
                    assert!(!matches!(answer(&mut e, &r, choice), StepResult::Failed(_)));
                }
                assert!(e.decision().is_none());
                assert_eq!(chose_suspend, accept);
                assert_eq!(top_count(&e, seat, CARD.number), 1);
                assert_eq!(e.game().memory, if seat == 0 { 7 } else { -7 });
                let target_owner = if target == 2 { seat } else { 1 - seat };
                assert_eq!(
                    owned(&e, target_owner)
                        .battle
                        .iter()
                        .find(|i| i.iid == target)
                        .unwrap()
                        .suspended,
                    accept || already_suspended
                );
                assert!(
                    !owned(&e, seat)
                        .battle
                        .iter()
                        .find(|i| i.iid == 4)
                        .unwrap()
                        .suspended
                );
                let new_suspension = accept && !already_suspended;
                assert_eq!(
                    owned(&e, 1 - seat).battle.iter().any(|i| i.iid == 10),
                    !new_suspension
                );
                assert_eq!(
                    owned(&e, 1 - seat).trash.iter().any(|c| c == ENEMY.number),
                    new_suspension
                );
                assert_eq!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event,
                    ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(crate::EffectTiming::OnDigivolve), .. }
                    if *owner == seat && effect.card == CARD.number && effect.id == "main-1")), accept);
                assert_eq!(
                    e.completed_steps()
                        .iter()
                        .flat_map(|s| s.events.iter())
                        .any(|event| matches!(event,
                    ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. }
                    if *owner == seat && effect.card == CARD.number && effect.id == "main-2")),
                    new_suspension
                );
            }
        }
    }
}
