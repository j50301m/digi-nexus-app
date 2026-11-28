//! EX13-016 Omnimon / オメガモン — digimon; red / white / blue; Lv.7; DP 15000; play cost 15.
//! Form: Mega; Attribute: Vaccine; Traits: 聖騎士型 / ロイヤルナイツ / CS.
//! Digivolve: [{"colors": ["red", "blue"], "cost": 5, "level": 6}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.6 w/[CS] trait: Cost 5[DNA Digivolve] Lv.6 w/[Greymon] in name+Lv.6 w/[Garurumon] in name: Cost 0
//! ＜Raid＞ ＜Blocker＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] 2 of your opponent's Digimon or Tamers can't suspend until their turn ends.[On Play] [When Digivolving] [Counter] [Once Per Turn] You may delete 1 of your opponent's Digimon with as many digivolution cards as this Digimon or fewer.[All Turns] When this Digimon would leave the battle area, by trashing 2 same-level cards from its digivolution cards, it doesn't leave.
//! [Special Play Condition] Assembly -7: [WarGreymon]×[MetalGarurumon]×[Agumon]×[Gabumon]
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「CS」を持つLv.6:コスト5〔ジョグレス〕名称に「グレイモン」を含むLv.6+名称に「ガルルモン」を含むLv.6:コスト0
//! ≪突進≫≪ブロッカー≫【登場時】【進化時】【アタック時】[ターン1回]相手のターン終了まで、相手のデジモン/テイマー2体はレストできない。【登場時】【進化時】【カウンター】[ターン1回]このデジモンの進化元枚数以下の相手のデジモン1体を消滅できる。【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、離れない。
//! [特殊登場] アセンブリ-7:「ウォーグレイモン」×「メタルガルルモン」×「アグモン」×「ガブモン」
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「CS」特徵Lv.6:消耗值5〔合體進化〕名稱包含「暴龍獸」Lv.6+名稱包含「加魯魯獸」Lv.6:消耗值0《突進》《格擋》【登場時】【進化時】【攻擊時】［每回合1次］在對方回合結束前，對方2隻數碼寶貝/馴獸師無法休息。【登場時】【進化時】【反擊】［每回合1次］可以消滅對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝。【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，廢除相同Lv.的卡片2張，即不會離開。集結-7:「戰鬥暴龍獸」×「鋼鐵加魯魯獸」×「亞古獸」×「加布獸」
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“CS”特征的Lv.6：费用5
//! 〔合步〕名称中包含“暴龙兽”的Lv.6+名称中包含“加鲁鲁兽”的Lv.6：费用0
//! 《突进》《阻挡者》
//! 【登场时】【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为休息状态。
//! 【登场时】【进化时】【反击】[每回合1次]可以消灭对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝。
//! 【双方的回合】当此数码宝贝将要离开战斗区时，可从此数码宝贝的进化源中，丢弃2张Lv.数值相同的卡牌，并使此数码宝贝不会离开。
//! 【组装-7：“战斗暴龙兽”×“钢铁加鲁鲁兽”×“亚古兽”×“加布兽”】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7253, Q7254.
use crate::card_query::catalog::ex13_016 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_016::*;
fn restrict(ctx: &Ctx) -> RunResult {
    let ids = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|c| c.is_digimon_card() || c.is_tamer_card())
        })
        .map(|i| i.iid())
        .collect();
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(ids, 2, 2, &RESTRICT)?
            .into_iter()
            .map(|iid| Op::Restrict {
                iid,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn delete(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.as_ref().and_then(|me| ctx.game.instance(me)) else {
        return Ok(Outcome::Nothing);
    };
    let max = host.digivolution_len().min(255) as u8;
    let ids = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(max));
    if ids.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE, |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(ids, 1, 1, &DELETE)?
                .into_iter()
                .map(|iid| Op::Delete { iid })
                .collect(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static RESTRICT_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| restrict(ctx),
};
static DELETE_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: delete,
};
static PREVENT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me)))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL,
            pair_prompt: &PAIR,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-016",
    name: "オメガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White, Color::Blue],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::HOLY_WARRIOR,
        TypeTrait::ROYAL_KNIGHT,
        TypeTrait::CS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(6),
            traits: &["CS"],
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ ＜Blocker＞",
                "≪突進≫≪ブロッカー≫",
                "《突進》《格擋》",
                "《突进》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] 2 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のターン終了まで、相手のデジモン/テイマー2体はレストできない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］在對方回合結束前，對方2隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3, 4, 5],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [Counter] [Once Per Turn]",
                "【登場時】【進化時】【カウンター】[ターン1回]",
                "【登場時】【進化時】【反擊】［每回合1次］",
                "【登场时】【进化时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [Counter] [Once Per Turn] You may delete 1 of your opponent's Digimon with as many digivolution cards as this Digimon or fewer.",
                "【登場時】【進化時】【カウンター】[ターン1回]このデジモンの進化元枚数以下の相手のデジモン1体を消滅できる。",
                "【登場時】【進化時】【反擊】［每回合1次］可以消滅對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】【反击】[每回合1次]可以消灭对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[6],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by trashing 2 same-level cards from its digivolution cards, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，廢除相同Lv.的卡片2張，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可从此数码宝贝的进化源中，丢弃2张Lv.数值相同的卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        RESTRICT_BOX.at(When::OnPlay),
        RESTRICT_BOX.at(When::WhenDigivolving),
        RESTRICT_BOX.at(When::WhenAttacking),
        DELETE_BOX.at(When::OnPlay),
        DELETE_BOX.at(When::WhenDigivolving),
        DELETE_BOX.at(When::Counter),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT,
            },
        ),
    ],
    properties: &[Property::Raid, Property::Blocker],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Contains("グレイモン")),
        Some(DnaCardReq::Contains("ガルルモン")),
    ]],
    assembly: Some(AssemblyReq {
        discount: 7,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                count: 1,
                is: |c| query::WARGREYMON.matches(&c),
            },
            AssemblySlot {
                level: None,
                count: 1,
                is: |c| query::METALGARURUMON.matches(&c),
            },
            AssemblySlot {
                level: None,
                count: 1,
                is: |c| query::AGUMON.matches(&c),
            },
            AssemblySlot {
                level: None,
                count: 1,
                is: |c| query::GABUMON.matches(&c),
            },
        ]),
    }),
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if !accept && decision.prompt.counter_window {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::CS],
        ..body("T540-016-SOURCE", "Source", 6)
    };
    static THREE: CardDef = body("T540-016-THREE", "Three", 3);
    static THREE_B: CardDef = body("T540-016-THREE-B", "Three B", 3);
    static FOUR: CardDef = body("T540-016-FOUR", "Four", 4);
    static NO_LEVEL: CardDef = CardDef {
        number: "T540-016-NO-LEVEL",
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(8000),
        ..body("T540-016-ENEMY", "Enemy", 5)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-016-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::any_digimon().min_dp(15000).max_dp(15000))
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::ReturnToHand { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T540-016-TAMER",
        card_type: CardType::Tamer,
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(&KEEP),
                    payment: CostPlan::One(CostPart::SuspendSelf),
                    benefit: &EffectStage::Process(|ctx, _| {
                        Ok(Outcome::Sequence(vec![Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    }),
                }),
            },
        )],
        ..CardDef::EMPTY
    };
    static GREY: CardDef = body("T540-016-GREY", "ウォーグレイモン", 6);
    static GARURU: CardDef = body("T540-016-GARURU", "メタルガルルモン", 6);
    static AGU: CardDef = body("T540-016-AGU", "アグモン", 3);
    static GABU: CardDef = body("T540-016-GABU", "ガブモン", 3);
    #[test]
    fn real_cs_evolution_restricts_both_a_tamer_and_a_digimon_through_the_opponents_turn() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &TAMER, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[1 - seat].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                Instance::new(21, vec![ENEMY.number.into()]),
                Instance::new(22, vec![ENEMY.number.into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let a = if d.prompt.label.as_ref() == Some(DELETE.text()) {
                    Answer::Optional(None)
                } else if let DecisionKind::ChoosePendingEffect { .. } = &d.kind {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, a);
            }
            assert_eq!(step, StepResult::Idle);
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            let legal = crate::legal_actions(engine.committed(), &registry).unwrap();
            assert!(!legal.contains(&Action::ActivateMain { iid: 20 }));
            assert!(!legal.contains(&Action::Attack {
                attacker: 21,
                target: crate::AttackTargetData::Player
            }));
            assert!(legal.contains(&Action::Attack {
                attacker: 22,
                target: crate::AttackTargetData::Player
            }));
        }
    }
    #[test]
    fn real_field_counter_uses_the_live_under_count_and_can_be_declined() {
        let registry = Registry::new(vec![&CARD, &THREE, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for own_under in 0..3 {
                for enemy_under in 0..3 {
                    for accept in [false, true] {
                        let mut game = setup(1 - seat);
                        let mut own = vec![THREE.number.into(); own_under];
                        own.push(CARD.number.into());
                        game.players[seat].battle = vec![Instance::new(1, own)];
                        let mut enemy = vec![THREE.number.into(); enemy_under];
                        enemy.push(ENEMY.number.into());
                        game.players[1 - seat].battle = vec![Instance::new(20, enemy)];
                        let mut engine = Engine::new(game, &registry);
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Attack {
                                attacker: 20,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut engine, &registry, step, accept);
                        let deleted = accept && enemy_under <= own_under;
                        assert_eq!(
                            engine.committed().players[1 - seat].battle.is_empty(),
                            deleted
                        );
                        assert_eq!(
                            engine.committed().players[seat].security.len(),
                            if deleted { 5 } else { 4 }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn actual_leave_payment_requires_two_existing_equal_levels_and_has_no_once_limit() {
        let registry = Registry::new(vec![
            &CARD, &THREE, &THREE_B, &FOUR, &NO_LEVEL, &DRIVER, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for shape in 0..4 {
                for accept in [false, true] {
                    let mut game = setup(1 - seat);
                    let cards = match shape {
                        0 => vec![THREE.number, THREE_B.number, THREE.number, THREE_B.number],
                        1 => vec![THREE.number, FOUR.number],
                        2 => vec![NO_LEVEL.number, NO_LEVEL.number],
                        _ => vec![THREE.number],
                    };
                    let mut stack: Vec<_> = cards.iter().map(|c| (*c).into()).collect();
                    stack.push(CARD.number.into());
                    game.players[seat].battle = vec![Instance::new(1, stack)];
                    game.players[1 - seat].battle =
                        vec![Instance::new(9, vec![DRIVER.number.into()])];
                    let mut engine = Engine::new(game, &registry);
                    for n in 0..if shape == 0 && accept { 3 } else { 1 } {
                        let step =
                            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                        finish(&mut engine, &registry, step, accept);
                        let kept = shape == 0 && accept && n < 2;
                        assert_eq!(
                            engine.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1),
                            kept
                        );
                        if kept {
                            assert_eq!(
                                engine.committed().players[seat].battle[0].stack().len(),
                                3 - 2 * n
                            );
                        } else {
                            break;
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn actual_named_dna_and_four_name_assembly_use_the_printed_sources() {
        let registry = Registry::new(vec![&CARD, &GREY, &GARURU, &AGU, &GABU, &FILL, &SEC]);
        for seat in 0..2 {
            for assembly in [false, true] {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                let action = if assembly {
                    game.players[seat].trash = vec![
                        GREY.number.into(),
                        GARURU.number.into(),
                        AGU.number.into(),
                        GABU.number.into(),
                    ];
                    Action::Assembly {
                        player: seat,
                        hand_idx: 0,
                        trash_indices: vec![],
                    }
                } else {
                    game.players[seat].battle = vec![
                        Instance::new(1, vec![GREY.number.into()]),
                        Instance::new(2, vec![GARURU.number.into()]),
                    ];
                    Action::DnaDigivolve {
                        player: seat,
                        hand_idx: 0,
                        sources: [1, 2],
                    }
                };
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(action));
                finish(&mut engine, &registry, step, true);
                assert_eq!(engine.committed().players[seat].battle.len(), 1);
                assert_eq!(
                    engine.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(CARD.number)
                );
                assert_eq!(
                    engine.committed().players[seat].battle[0].stack().len(),
                    if assembly { 5 } else { 3 }
                );
                assert_eq!(
                    engine.committed().memory,
                    if assembly { 2 } else { 10 } * if seat == 0 { 1 } else { -1 }
                );
            }
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(
            &CARD,
            &[Property::Raid, Property::Blocker],
        );
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
    }
    #[test]
    fn real_evolution_can_activate_its_separate_under_count_deletion_box() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(engine.committed().players[1 - seat].battle.is_empty());
            let events: Vec<_> = engine
                .completed_steps()
                .iter()
                .flat_map(|s| s.events.project(EventViewer::Public))
                .collect();
            assert!(events.iter().any(|e|matches!(e,ClientEvent::EffectActivated{effect_ref:Some(r),timing:Some(EffectTiming::OnDigivolve),..}if r.card==CARD.number&&r.id=="main-2")));
        }
    }
}
