//! EX13-055 Raptordramon / ラプタードラモン — digimon; black / yellow; Lv.4; DP 5000; play cost 5.
//! Form: Champion; Attribute: Vaccine; Traits: サイボーグ型 / X抗体 / クロニクル.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Dorumon]/Lv.3 w/[Chronicle] trait: Cost 2
//! [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.[When Attacking] This Digimon may digivolve into a Digimon card with the [Chronicle] trait in the hand or trash.
//! inherited_effect (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ドルモン」/特徴「クロニクル」を持つLv.3:コスト2
//! 【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。【アタック時】このデジモンを手札/トラッシュの特徴「クロニクル」を持つデジモンカードに進化できる。
//! inherited_effect (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「多路獸」/擁有「編年史」特徵Lv.3:消耗值2【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。【攻擊時】此數碼寶貝可以進化成手牌/廢卡區中擁有「編年史」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“多路兽”/拥有“Chronicle”特征的Lv.3：费用2
//! 【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。
//! 【攻击时】可以将此数码宝贝进化成手牌/废弃区中拥有“Chronicle”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）
//! security_effect (zh-Hans): none
//! Q&A: Q7378.
use crate::card_query::catalog::ex13_055 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_055::*;
fn evolve(ctx: &ActivationCtx) -> RunResult {
    common::digivolve_self_hand_or_trash_with_trait(
        ctx,
        &query::EVOLVE_CHRONICLE,
        &crate::effect_evolution::catalog::ex13_055::RESPECT,
        &EVOLVE_GATE,
        &EVOLVE,
    )
}

static DEBUFF: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
                .into_iter()
                .map(|iid| Op::ModifyDp {
                    iid,
                    delta: -3000,
                    duration: Duration::ThisTurn,
                })
                .collect(),
        ))
    },
};

pub static CARD: CardDef = CardDef {
    number: "EX13-055",
    name: "ラプタードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::CYBORG,
        TypeTrait::X_ANTIBODY,
        TypeTrait::CHRONICLE,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ドルモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["クロニクル"],
            cost: 2,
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon may digivolve into a Digimon card with the [Chronicle] trait in the hand or trash.",
                "【アタック時】このデジモンを手札/トラッシュの特徴「クロニクル」を持つデジモンカードに進化できる。",
                "【攻擊時】此數碼寶貝可以進化成手牌/廢卡區中擁有「編年史」特徵的數碼寶貝卡。",
                "【攻击时】可以将此数码宝贝进化成手牌/废弃区中拥有“Chronicle”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)",
                "≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）",
                "《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）",
                "《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）",
            ),
        },
    ],
    effects: &[
        DEBUFF.at(When::OnPlay),
        DEBUFF.at(When::WhenDigivolving),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: evolve,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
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
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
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
            } else if let DecisionKind::ChooseReaction { options } = decision.kind.selection_kind()
            {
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

    fn route<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        wanted: &[&str],
        trash: bool,
        target: Option<crate::Iid>,
    ) {
        let mut index = 0;
        for _ in 0..96 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = engine.decision().unwrap();
            let k = d.kind.selection_kind();
            assert!(
                !(wanted.is_empty()
                    && d.prompt
                        .effect_ref
                        .as_ref()
                        .is_some_and(|effect| effect.card == CARD.number && effect.id == "main-2")),
                "an unavailable evolution must not ask an empty question"
            );
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseReaction { options } = k {
                Answer::Number(options.len() as i32)
            } else if let DecisionKind::ChoosePendingEffect { options } = k {
                Answer::Number(options.len() as i32)
            } else if matches!(k, DecisionKind::YesNo | DecisionKind::Confirm) {
                Answer::Bool(true)
            } else if let DecisionKind::ChooseCards { options, zones, .. } = k {
                if let Some(next) = wanted.get(index) {
                    if let Some(pos) = options
                        .iter()
                        .enumerate()
                        .find_map(|(i, c)| {
                            (c == next && (!trash || zones.get(i) == Some(&CardZone::Trash)))
                                .then_some(i)
                        })
                        .or_else(|| options.iter().position(|c| c == next))
                    {
                        index += 1;
                        Answer::Indices(vec![pos])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    }
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                }
            } else if let DecisionKind::ChooseDigimon { options, .. } = k {
                if let Some(iid) = target.filter(|i| options.contains(i)) {
                    Answer::Iids(vec![iid])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                }
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            let choice = if matches!(d.kind, DecisionKind::Optional { .. })
                && !matches!(choice, Answer::Optional(_))
            {
                Answer::Optional(Some(Box::new(choice)))
            } else {
                choice
            };
            step = answer(engine, registry, choice);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
        assert_eq!(
            index,
            wanted.len(),
            "requested evolution choices must actually be presented"
        );
    }

    static DORU: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-055-DORU", "ドルモン", 3)
    };
    static FOE: CardDef = CardDef {
        dp: CardNumber::new(6000),
        ..body("T541-055-FOE", "Enemy", 5)
    };
    #[test]
    fn actual_play_or_named_purple_dorumon_evolution_reduces_dp_until_turn_end() {
        let registry = Registry::new(vec![&CARD, &DORU, &FOE, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![FOE.number.into()])];
                let action = if evolve {
                    game.players[seat].battle = vec![Instance::new(1, vec![DORU.number.into()])];
                    Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }
                } else {
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }
                };
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(action));
                finish(&mut engine, &registry, step, true);
                assert_eq!(crate::effective_dp(engine.committed(), &registry, 20), 3000);
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, false);
                assert_eq!(crate::effective_dp(engine.committed(), &registry, 20), 6000);
            }
        }
    }
    const NEXT: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::CHRONICLE],
        digivolve: &[DigivolveReq {
            level: Some(4),
            colors: &[Color::Black],
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T541-055-NEXT", "Next", 5)
    };
    static WRONG_TRAIT: CardDef = CardDef {
        number: "T541-055-WRONG-TRAIT",
        traits: &[],
        ..NEXT
    };
    static WRONG_LINE: CardDef = CardDef {
        number: "T541-055-WRONG-LINE",
        digivolve: &[DigivolveReq {
            level: Some(3),
            colors: &[Color::Black],
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..NEXT
    };
    static UNPAYABLE: CardDef = CardDef {
        number: "T541-055-UNPAYABLE",
        digivolve: &[DigivolveReq {
            level: Some(4),
            colors: &[Color::Black],
            cost: 30,
            ..DigivolveReq::EMPTY
        }],
        ..NEXT
    };
    #[test]
    fn attack_evolution_pairs_the_hand_or_trash_source_with_legal_requirements_and_real_payment() {
        for seat in 0..2 {
            for zone in 0..3 {
                let registry = Registry::new(vec![&CARD, &NEXT, &FILL, &SEC]);
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                if zone != 1 {
                    game.players[seat].hand = vec![NEXT.number.into()];
                }
                if zone != 0 {
                    game.players[seat].trash = vec![NEXT.number.into()];
                }
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                route(
                    &mut engine,
                    &registry,
                    step,
                    &[NEXT.number],
                    zone != 0,
                    None,
                );
                assert_eq!(
                    engine.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(NEXT.number)
                );
                assert_eq!(crate::memory_from(engine.committed(), seat), 7);
                assert!(
                    !engine.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == NEXT.number)
                );
                if zone == 2 {
                    assert!(
                        engine.committed().players[seat]
                            .hand
                            .iter()
                            .any(|c| c == NEXT.number)
                    );
                }
            }
        }
        for target in [&WRONG_TRAIT, &WRONG_LINE, &UNPAYABLE] {
            let registry = Registry::new(vec![&CARD, target, &FILL, &SEC]);
            let mut game = setup(0);
            game.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[0].hand = vec![target.number.into()];
            game.players[0].trash = vec![target.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            route(&mut engine, &registry, step, &[], false, None);
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(engine.committed().memory, 10);
        }
    }
    static HOST: CardDef = CardDef {
        ..body("T541-055-HOST", "Host", 5)
    };
    static LARGE: CardDef = CardDef {
        dp: CardNumber::new(12000),
        ..body("T541-055-LARGE", "Large", 6)
    };
    #[test]
    fn inherited_barrier_requires_security_and_an_accepted_actual_payment() {
        let registry = Registry::new(vec![&CARD, &HOST, &LARGE, &FILL, &SEC]);
        for seat in 0..2 {
            for security in [false, true] {
                for accept in [false, true] {
                    let mut game = setup(1 - seat);
                    if !security {
                        game.players[seat].security.clear();
                    }
                    game.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into(), HOST.number.into()])
                            .with_suspended(true),
                    ];
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![LARGE.number.into()])];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: 20,
                            target: crate::AttackTargetData::Digimon(1),
                        }),
                    );
                    finish(&mut engine, &registry, step, accept);
                    assert_eq!(
                        !engine.committed().players[seat].battle.is_empty(),
                        security && accept
                    );
                    assert_eq!(
                        engine.committed().players[seat].security.len(),
                        if security { 5 - usize::from(accept) } else { 0 }
                    );
                }
            }
        }
    }
}
