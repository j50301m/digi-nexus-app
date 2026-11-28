//! BT26-047 TyrantKabuterimon / タイラントカブテリモン — digimon; green; Lv.6; DP 13000; play cost 13.
//! Form: 究極体; Attribute: ウィルス種; Traits: 昆虫型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["green"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Insectoid]/[TS] trait: Cost 3
//! [On Play] [When Digivolving] This Digimon may battle 1 of your opponent's Digimon.[Start of Your Main Phase] [On Play] [When Digivolving] By suspending 1 Digimon, until your opponent's turn ends, none of your suspended [Insectoid] or [Titan] trait Digimon are affected by your opponent's Option effects, and they get +3000 DP.
//! [Special Play Condition] Assembly -6: 4 [Larva]/[Insectoid]/[Titan] trait Digimon cards w/different levels
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「昆虫型」/「TS」を持つLv.5:コスト3
//! 【登場時】【進化時】このデジモンと相手のデジモン1体でバトルできる。【自分のメインフェイズ開始時】【登場時】【進化時】デジモン1体をレストさせることで、相手のターン終了まで、特徴「昆虫型」/「タイタン族」を持つレスト状態の自分のデジモン全ては相手のオプションの効果を受けず、DP+3000。
//! [特殊登場] アセンブリ-6:特徴「幼虫型」/「昆虫型」/「タイタン族」を持つLv.の異なるデジモンカード4枚
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「昆蟲型」/「TS」特徵Lv.5:消耗值3【登場時】【進化時】此數碼寶貝可以與對方1隻數碼寶貝對戰。【我方主要階段開始時】【登場時】【進化時】使1隻數碼寶貝休息，在對方回合結束前，我方全數擁有「昆蟲型」/「泰坦族」特徵休息狀態的數碼寶貝不受對方行動卡的效果影響、DP值+3000。集結-6:擁有「幼蟲型」/「昆蟲型」/「泰坦族」特徵Lv.不同的數碼寶貝卡4張
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“昆虫型”/“TS”特征的Lv.5：费用3
//! 【登场时】【进化时】可以用此数码宝贝和对方的1只数码宝贝进行战斗。
//! 【我方的主要阶段开始时】【登场时】【进化时】可将1只数码宝贝转换为休息状态，直到对方的回合结束为止，我方所有拥有“昆虫型”/“泰坦族”特征的休息状态数码宝贝不受到对方选项卡牌的效果影响，且DP+3000。
//! 【组装-6：4张Lv.数值不同的拥有“幼虫型”/“昆虫型”/“泰坦族”特征的数码宝贝卡牌】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7040, Q7041, Q7042, Q7043, Q7044, Q7045, Q7046, Q7047, Q7048, Q7049.
use crate::card_query::catalog::bt26_047 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_047::*;
fn battle(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let targets = ctx.all_digimons(Filter::opponent_digimon());
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BATTLE_GATE, |ctx| {
        Ok(ctx
            .pick_from_iids_prompt(targets, 1, 1, &BATTLE)?
            .first()
            .cloned()
            .map_or(Outcome::Nothing, |target| {
                Outcome::Sequence(vec![Op::BattleByEffect {
                    attacker: host,
                    target,
                    comparison: BattleComparison::Rules,
                }])
            }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::any_digimon()),
        prompt: &FEE,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::AddTimedAura {
            controller: ctx.controller,
            suspended: Some(true),
            recipient: Some(AuraRecipient::AnyTrait(vec![
                "昆虫型".into(),
                "タイタン族".into(),
            ])),
            dp: 3000,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: Some(Immunity::OpponentOptionEffects),
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            duration: until_their_turn_end(ctx),
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-047",
    name: "タイラントカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::INSECTOID, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["昆虫型"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] This Digimon may battle 1 of your opponent's Digimon.",
                "【登場時】【進化時】このデジモンと相手のデジモン1体でバトルできる。",
                "【登場時】【進化時】此數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【登场时】【进化时】可以用此数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3, 4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play] [When Digivolving]",
                "【自分のメインフェイズ開始時】【登場時】【進化時】",
                "【我方主要階段開始時】【登場時】【進化時】",
                "【我方的主要阶段开始时】【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] [When Digivolving] By suspending 1 Digimon, until your opponent's turn ends, none of your suspended [Insectoid] or [Titan] trait Digimon are affected by your opponent's Option effects, and they get +3000 DP.",
                "【自分のメインフェイズ開始時】【登場時】【進化時】デジモン1体をレストさせることで、相手のターン終了まで、特徴「昆虫型」/「タイタン族」を持つレスト状態の自分のデジモン全ては相手のオプションの効果を受けず、DP+3000。",
                "【我方主要階段開始時】【登場時】【進化時】使1隻數碼寶貝休息，在對方回合結束前，我方全數擁有「昆蟲型」/「泰坦族」特徵休息狀態的數碼寶貝不受對方行動卡的效果影響、DP值+3000。",
                "【我方的主要阶段开始时】【登场时】【进化时】可将1只数码宝贝转换为休息状态，直到对方的回合结束为止，我方所有拥有“昆虫型”/“泰坦族”特征的休息状态数码宝贝不受到对方选项卡牌的效果影响，且DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: battle,
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: battle,
            },
        ),
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
    ],
    assembly: Some(AssemblyReq {
        discount: 6,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentLevels {
            count: 4,
            is: |d| {
                d.is_digimon_card()
                    && (query::ASSEMBLY_LARVA.matches(&d)
                        || query::ASSEMBLY_INSECT.matches(&d)
                        || query::ASSEMBLY_TITAN.matches(&d))
            },
            max_level: None,
        },
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-047-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-047-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-047-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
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
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static INSECT: CardDef = CardDef {
        number: "T538-047-INSECT",
        name: "Insect",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        traits: &[TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T538-047-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        traits: &[TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T538-047-LOW",
        name: "Low",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T538-047-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Delete {
                    iid: ctx.game.test_reference(2),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    #[test]
    fn evolution_can_battle_without_attacking_and_paid_live_aura_shields_only_suspended_family() {
        let r = Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &INSECT, &SOURCE, &LOW, &OPTION,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![SOURCE.number.into()]),
                Instance::new(2, vec![INSECT.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![LOW.number.into()]),
                Instance::new(21, vec![FILL.number.into()]),
            ];
            g.players[1 - seat].hand = vec![OPTION.number.into()];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                    Answer::Number(0)
                } else if d.prompt.label.as_ref() == Some(FEE.text()) {
                    Answer::Iids(vec![2])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert_eq!(crate::effective_dp(e.game(), &r, 2), 8000);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 13000);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, false);
            let step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: 1 - seat,
                    hand_idx: 0,
                }),
            );
            finish(&mut e, &r, step, false);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2)
            );
        }
    }
    const fn assembly_material(number: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(level),
            dp: CardNumber::new(1000),
            traits: &[TypeTrait::INSECTOID],
            ..CardDef::EMPTY
        }
    }
    static MATERIAL3: CardDef = assembly_material("T538-047-MAT3", 3);
    static MATERIAL4: CardDef = assembly_material("T538-047-MAT4", 4);
    static MATERIAL5: CardDef = assembly_material("T538-047-MAT5", 5);
    static MATERIAL6: CardDef = assembly_material("T538-047-MAT6", 6);
    #[test]
    fn assembly_requires_four_different_printed_levels_and_pays_the_actual_discounted_cost() {
        let r = Registry::new(vec![
            &CARD, &FILL, &MATERIAL3, &MATERIAL4, &MATERIAL5, &MATERIAL6,
        ]);
        for seat in 0..2 {
            for distinct in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = vec![
                    MATERIAL3.number.into(),
                    MATERIAL4.number.into(),
                    MATERIAL5.number.into(),
                    if distinct {
                        MATERIAL6.number
                    } else {
                        MATERIAL5.number
                    }
                    .into(),
                ];
                let action = Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                };
                let offered = crate::legal_actions(&g, &r).expect("actual Assembly actions");
                assert_eq!(offered.contains(&action), distinct);
                if !distinct {
                    assert_eq!(g.players[seat].hand, vec![CARD.number.to_string()]);
                    assert_eq!(g.players[seat].trash.len(), 4);
                    continue;
                }
                if distinct {
                    let mut e = Engine::new(g, &r);
                    let mut step = input(&mut e, &r, Ok(action));
                    for _ in 0..16 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().expect("post-Assembly");
                        let a = if matches!(
                            d.kind.selection_kind(),
                            DecisionKind::ChooseMaterials { .. }
                        ) {
                            Answer::Indices(vec![0, 1, 2, 3])
                        } else if matches!(
                            d.kind.selection_kind(),
                            DecisionKind::ChoosePendingEffect { .. }
                        ) {
                            Answer::Number(0)
                        } else if matches!(d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut e, &r, a);
                    }
                    assert_eq!(step, StepResult::Idle);
                    let carrier = e.committed().players[seat]
                        .battle
                        .first()
                        .expect("assembled Tyrant");
                    assert_eq!(carrier.stack_top().map(String::as_str), Some(CARD.number));
                    assert_eq!(carrier.stack().len(), 5);
                    assert!(e.committed().players[seat].trash.is_empty());
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 { 3 } else { -3 },
                        "13-6=7 actual payment"
                    );
                }
            }
        }
    }
    static STANCE: CardDef = CardDef {
        number: "T538-047-STANCE",
        name: "Stance partner",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![if ctx
                        .game
                        .instance(&ctx.game.test_reference(2))
                        .is_some_and(|i| i.suspended())
                    {
                        Op::Unsuspend {
                            iid: ctx.game.test_reference(2),
                        }
                    } else {
                        Op::Suspend {
                            iid: ctx.game.test_reference(2),
                        }
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DELETE_ALLY: CardDef = CardDef {
        number: "T538-047-DELETE-ALLY",
        name: "Other Digimon effect",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_suspension_changes_enter_and_leave_the_aura_but_non_option_effects_still_delete() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &SOURCE,
            &INSECT,
            &LOW,
            &OPTION,
            &STANCE,
            &DELETE_ALLY,
        ]);
        for seat in 0..2 {
            for option in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![SOURCE.number.into()]),
                    Instance::new(2, vec![INSECT.number.into()]),
                    Instance::new(3, vec![STANCE.number.into()]),
                ];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![DELETE_ALLY.number.into()]),
                ];
                g.players[1 - seat].hand = vec![OPTION.number.into()];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                for _ in 0..24 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("evolution effects");
                    let a = if d.prompt.label.as_ref() == Some(FEE.text()) {
                        Answer::Iids(vec![2])
                    } else if matches!(
                        d.kind.selection_kind(),
                        DecisionKind::ChoosePendingEffect { .. }
                    ) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(crate::effective_dp(e.game(), &r, 2), 8000);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
                finish(&mut e, &r, step, true);
                assert_eq!(crate::effective_dp(e.game(), &r, 2), 5000);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
                finish(&mut e, &r, step, true);
                assert_eq!(crate::effective_dp(e.game(), &r, 2), 8000);
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
                let step = input(
                    &mut e,
                    &r,
                    Ok(if option {
                        Action::UseOption {
                            player: 1 - seat,
                            hand_idx: 0,
                        }
                    } else {
                        Action::ActivateMain { iid: 21 }
                    }),
                );
                finish(&mut e, &r, step, false);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2),
                    option,
                    "only opponent Option effects are barred"
                );
            }
        }
    }
    #[test]
    fn actual_on_play_and_main_start_pay_the_same_optional_suspension_aura() {
        let r = Registry::new(vec![&CARD, &FILL, &INSECT]);
        for seat in 0..2 {
            for main_start in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(2, vec![INSECT.number.into()])];
                if main_start {
                    g.phase = Phase::Breeding;
                    g.players[seat]
                        .battle
                        .insert(0, Instance::new(1, vec![CARD.number.into()]));
                } else {
                    g.players[seat].hand = vec![CARD.number.into()];
                }
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(if main_start {
                        Action::AdvancePhase
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    }),
                );
                for _ in 0..24 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("real timing");
                    let a = if d.prompt.label.as_ref() == Some(FEE.text()) {
                        Answer::Iids(vec![2])
                    } else if matches!(
                        d.kind.selection_kind(),
                        DecisionKind::ChoosePendingEffect { .. }
                    ) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .expect("paid recipient")
                        .suspended
                );
                assert_eq!(crate::effective_dp(e.game(), &r, 2), 8000);
            }
        }
    }

    #[test]
    fn actual_on_play_direct_battle_deletes_the_enemy_without_an_attack_or_suspending() {
        let r = Registry::new(vec![&CARD, &FILL, &LOW]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![LOW.number.into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            for _ in 0..16 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("actual on-play battle");
                let a = if d.prompt.label.as_ref() == Some(FEE.text()) {
                    Answer::Optional(None)
                } else if matches!(
                    d.kind.selection_kind(),
                    DecisionKind::ChoosePendingEffect { .. }
                ) {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            let host = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
                .expect("played Tyrant");
            assert!(!host.suspended);
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
        }
    }
}
