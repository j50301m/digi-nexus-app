//! EX13-067 Nokia Shiramine / 白峰ノキア — tamer; red / blue; Lv.None; DP None; play cost 4.
//! Form: None; Attribute: None; Traits: CS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[Your Turn] When any of your Digimon digivolve, if you have 1 or fewer Digimon, by suspending this Tamer, you may play 1 [Gabumon] if that Digimon has [Greymon] in its name or 1 [Agumon] if it has [Garurumon] in its name from your hand or trash without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。【自分のターン】自分のデジモンが進化したとき、自分のデジモンが1体以下なら、このテイマーをレストさせることで、そのデジモンが名称に、「グレイモン」を含むなら「ガブモン」1枚を、「ガルルモン」を含むなら「アグモン」1枚を、自分の手札/トラッシュから、コストを支払わず登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。【我方回合】我方數碼寶貝進化時，若我方數碼寶貝在1隻以下，使此馴獸師休息，若該數碼寶貝名稱包含「暴龍獸」1張「加布獸」、若該數碼寶貝名稱包含「加魯魯獸」則1張「亞古獸」，從我方手牌/廢卡區中，不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。
//! 【我方的回合】当我方的数码宝贝进化时，若我方场上存在的数码宝贝不多于1只，则可将此驯兽师转换为休息状态，若该数码宝贝名称中包含“暴龙兽”则选择1张“加布兽”，若该数码宝贝名称中包含“加鲁鲁兽”则选择1张“亚古兽”，并可以从我方的手牌/废弃区中不支付费用登场选择的卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7435.
use crate::card_query::catalog::ex13_067 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_067::*;

static PLAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return Ok(Outcome::Nothing);
        };
        let grey = ctx.matches_name(iid, &query::GREY);
        let garuru = ctx.matches_name(iid, &query::GARURU);
        common::free_play_or_use_from_zones(
            ctx,
            &[Zone::Hand, Zone::Trash],
            common::PlayUsePermission::PlayOnly,
            |c| (grey && c.matches_name(&query::GABU)) || (garuru && c.matches_name(&query::AGU)),
            &PLAY,
        )
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX13-067",
    name: "白峰ノキア",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Blue],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve, if you have 1 or fewer Digimon, by suspending this Tamer, you may play 1 [Gabumon] if that Digimon has [Greymon] in its name or 1 [Agumon] if it has [Garurumon] in its name from your hand or trash without paying the cost.",
                "【自分のターン】自分のデジモンが進化したとき、自分のデジモンが1体以下なら、このテイマーをレストさせることで、そのデジモンが名称に、「グレイモン」を含むなら「ガブモン」1枚を、「ガルルモン」を含むなら「アグモン」1枚を、自分の手札/トラッシュから、コストを支払わず登場できる。",
                "【我方回合】我方數碼寶貝進化時，若我方數碼寶貝在1隻以下，使此馴獸師休息，若該數碼寶貝名稱包含「暴龍獸」1張「加布獸」、若該數碼寶貝名稱包含「加魯魯獸」則1張「亞古獸」，從我方手牌/廢卡區中，不需耗費消耗值即可登場。",
                "【我方的回合】当我方的数码宝贝进化时，若我方场上存在的数码宝贝不多于1只，则可将此驯兽师转换为休息状态，若该数码宝贝名称中包含“暴龙兽”则选择1张“加布兽”，若该数码宝贝名称中包含“加鲁鲁兽”则选择1张“亚古兽”，并可以从我方的手牌/废弃区中不支付费用登场选择的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
                        Outcome::Nothing
                    } else {
                        Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }])
                    })
                },
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.all_digimons(Filter::your_digimon()).len() <= 1
                })),
                stages: &PLAY_STAGE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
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
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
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

    const SOURCE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-067-SOURCE", "Source", 3)
    };
    const GREY: CardDef = CardDef {
        colors: &[Color::Blue],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..body("T541-067-GREY", "メタルグレイモン", 4)
    };
    static GARURU: CardDef = CardDef {
        number: "T541-067-GARURU",
        name: "ワーガルルモン",
        ..GREY
    };
    static OTHER: CardDef = CardDef {
        number: "T541-067-OTHER",
        name: "Other",
        ..GREY
    };
    const GABU: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        )],
        ..body("T541-067-GABU", "ガブモン", 3)
    };
    static AGU: CardDef = CardDef {
        number: "T541-067-AGU",
        name: "アグモン",
        ..GABU
    };
    static IMPOSTER: CardDef = CardDef {
        number: "T541-067-IMPOSTER",
        name: "ガブモンX抗体",
        ..GABU
    };
    static ENEMY_TAMER: CardDef = CardDef {
        number: "T541-067-ENEMY-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    #[test]
    fn real_own_main_start_gains_memory_only_if_the_opponent_currently_has_a_digimon() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY_TAMER, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for enemy in [None, Some(&SOURCE), Some(&ENEMY_TAMER)] {
                    let actor = if own_turn { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.phase = Phase::Breeding;
                    g.memory = if actor == 0 { 5 } else { -5 };
                    g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                    if let Some(enemy) = enemy {
                        g.players[1 - seat].battle =
                            vec![Instance::new(20, vec![enemy.number.into()])]
                    }
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                    finish(&mut e, &registry, step, true);
                    assert_eq!(
                        crate::memory_from(e.committed(), seat),
                        (if own_turn { 5 } else { -5 })
                            + i32::from(
                                own_turn && enemy.is_some_and(|c| c.card_type == CardType::Digimon)
                            )
                    );
                }
            }
        }
    }
    #[test]
    fn q7435_actual_evolution_rechecks_the_one_digimon_condition_before_the_second_nokia_can_pay() {
        for target in [&GREY, &GARURU, &OTHER] {
            for candidate in [&GABU, &AGU, &IMPOSTER] {
                let registry = Registry::new(vec![&CARD, &SOURCE, target, candidate, &FILL, &SEC]);
                for seat in 0..2 {
                    for zone in [Zone::Hand, Zone::Trash] {
                        for two in [false, true] {
                            for rested in [false, true] {
                                for other in [false, true] {
                                    for accept in [false, true] {
                                        let mut g = setup(seat);
                                        g.players[seat].battle = vec![
                                            Instance::new(1, vec![SOURCE.number.into()]),
                                            Instance::new(9, vec![CARD.number.into()])
                                                .with_suspended(rested),
                                        ];
                                        if two {
                                            g.players[seat].battle.push(
                                                Instance::new(10, vec![CARD.number.into()])
                                                    .with_suspended(rested),
                                            )
                                        }
                                        if other {
                                            g.players[seat]
                                                .battle
                                                .push(Instance::new(2, vec![SOURCE.number.into()]))
                                        }
                                        g.players[seat].hand = vec![target.number.into()];
                                        if zone == Zone::Hand {
                                            g.players[seat].hand.extend([
                                                candidate.number.into(),
                                                candidate.number.into(),
                                            ]);
                                        } else {
                                            g.players[seat].trash =
                                                vec![candidate.number.into(); 2];
                                        }
                                        let mut e = Engine::new(g, &registry);
                                        let step = input(
                                            &mut e,
                                            &registry,
                                            Ok(Action::Digivolve {
                                                player: seat,
                                                hand_idx: 0,
                                                target: 1,
                                            }),
                                        );
                                        finish(&mut e, &registry, step, accept);
                                        let eligible = (target.number == GREY.number
                                            && candidate.number == GABU.number)
                                            || (target.number == GARURU.number
                                                && candidate.number == AGU.number);
                                        let played = eligible && !rested && !other && accept;
                                        assert_eq!(
                                            e.committed().players[seat]
                                                .battle
                                                .iter()
                                                .filter(|i| i.stack_top().map(String::as_str)
                                                    == Some(candidate.number))
                                                .count(),
                                            usize::from(played),
                                            "seat{seat} {} {} zone{zone:?} two{two} rested{rested} other{other} accept{accept}",
                                            target.number,
                                            candidate.number
                                        );
                                        assert_eq!(
                                            crate::memory_from(e.committed(), seat),
                                            8 + i32::from(played)
                                        );
                                        let paid = if !rested && !other && accept {
                                            if played { 1 } else { 1 + usize::from(two) }
                                        } else {
                                            0
                                        };
                                        let suspended = e.committed().players[seat]
                                            .battle
                                            .iter()
                                            .filter(|i| {
                                                i.stack_top().map(String::as_str)
                                                    == Some(CARD.number)
                                                    && i.suspended
                                            })
                                            .count();
                                        assert_eq!(
                                            suspended,
                                            if rested { 1 + usize::from(two) } else { paid }
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn a_real_security_attack_plays_this_tamer_without_paying() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![SOURCE.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
            );
            assert_eq!(crate::memory_from(e.committed(), 1 - seat), 10);
        }
    }
}
