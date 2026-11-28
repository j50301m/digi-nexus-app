//! EX13-070 Davis Motomiya & Ken Ichijoji / 本宮大輔＆一乗寺賢 — tamer; blue / green; Lv.None; DP None; play cost 4.
//! Form: None; Attribute: None; Traits: .
//! Digivolve: [].
//! effect (en): [Start of Your Turn] If you have 2 or less memory, set it to 3.[End of Your Turn] By suspending this Tamer, activate 1 of the effects below:・1 of your Digimon may digivolve into a Digimon card with [Imperialdramon] in its name or the [Free] trait in the hand. Reduce this effect's paid cost by 1 for each of your opponent's Digimon.・2 of your Digimon may DNA digivolve into a [Free] trait Digimon card in the hand.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のターン開始時】メモリーが2以下なら、3にする。【自分のターン終了時】このテイマーをレストさせることで、以下の効果から1つを発揮する。・自分のデジモン1体を手札の名称に「インペリアルドラモン」を含むか特徴「フリー」を持つデジモンカードに進化できる。相手のデジモン1体ごとに、この効果で支払うコスト-1。・自分のデジモン2体で手札の特徴「フリー」を持つデジモンカードにジョグレス進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方回合開始時】若記憶體在2以下，增加至3。【我方回合結束時】使此馴獸師休息，發揮以下其中1種効果。・我方1隻數碼寶貝可以進化成手牌中名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡。對方每有1隻數碼寶貝，以此效果耗費的消耗值-1。・可將我方2隻數碼寶貝合體進化成手牌中擁有「自由種」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的回合开始时】若内存值不多于2，则将内存值变为3。
//! 【我方的回合结束时】可将此驯兽师转换为休息状态，并发动以下的1个效果。
//! ・可以将我方1只数码宝贝进化成手牌中的名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌。对方的场上每存在1只数码宝贝，通过此效果需支付的费用-1。
//! ・可以将我方2只数码宝贝合步进化成手牌中拥有“自由”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7440, Q7441.
use crate::card_query::catalog::ex13_070 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_070::*;

fn dna(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, card)| {
            ctx.registry.get(card).is_some_and(|c| {
                c.is_digimon_card() && query::DNA.matches(&c) && !c.dna().is_empty()
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let sources = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .map(DnaSourceCand::Field)
        .collect::<Vec<_>>();
    let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates,
        },
        DnaSourceSlots::Slots {
            slots: [sources.clone(), sources],
            headings: [DIGIMON.clone(), DIGIMON.clone()],
        },
        None,
        &DNA,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
        hand_idx,
        sources,
        then: None,
    }]))
}
static EVOLVE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        if ctx.pick_mode_prompt(&[&NORMAL_MODE, &DNA_MODE], &MODE)? == 0 {
            let discount = ctx
                .all_digimons(Filter::opponent_digimon())
                .len()
                .min(i32::MAX as usize) as i32;
            common::digivolve_one_from_hand_step(
                ctx,
                Payment::PrintedCost { discount },
                &crate::effect_evolution::catalog::ex13_070::RESPECT,
                |c| {
                    c.is_digimon_card()
                        && (c.matches_name(&query::IMPERIAL) || query::FREE.matches(&c))
                },
                &NORMAL,
                &HOST,
                &NORMAL,
            )
        } else {
            dna(ctx)
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX13-070",
    name: "本宮大輔＆一乗寺賢",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, activate 1 of the effects below:・1 of your Digimon may digivolve into a Digimon card with [Imperialdramon] in its name or the [Free] trait in the hand. Reduce this effect's paid cost by 1 for each of your opponent's Digimon.・2 of your Digimon may DNA digivolve into a [Free] trait Digimon card in the hand.",
                "【自分のターン終了時】このテイマーをレストさせることで、以下の効果から1つを発揮する。・自分のデジモン1体を手札の名称に「インペリアルドラモン」を含むか特徴「フリー」を持つデジモンカードに進化できる。相手のデジモン1体ごとに、この効果で支払うコスト-1。・自分のデジモン2体で手札の特徴「フリー」を持つデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使此馴獸師休息，發揮以下其中1種効果。・我方1隻數碼寶貝可以進化成手牌中名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡。對方每有1隻數碼寶貝，以此效果耗費的消耗值-1。・可將我方2隻數碼寶貝合體進化成手牌中擁有「自由種」特徵的數碼寶貝卡。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，并发动以下的1个效果。\n・可以将我方1只数码宝贝进化成手牌中的名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌。对方的场上每存在1只数码宝贝，通过此效果需支付的费用-1。\n・可以将我方2只数码宝贝合步进化成手牌中拥有“自由”特征的数码宝贝卡牌。",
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
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.memory_for(ctx.controller) <= 2 {
                        Outcome::Sequence(vec![Op::SetMemory {
                            player: ctx.controller,
                            value: 3,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EVOLVE,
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
        dna: bool,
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
                Answer::Number(if labels.iter().any(|l| l.en.contains("DNA digivolve")) {
                    usize::from(dna)
                } else if !accept {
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

    const BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-070-BLUE", "Blue", 4)
    };
    static GREEN: CardDef = CardDef {
        number: "T541-070-GREEN",
        colors: &[Color::Green],
        ..BLUE
    };
    static RED: CardDef = CardDef {
        number: "T541-070-RED",
        colors: &[Color::Red],
        ..BLUE
    };
    const IMPERIAL: CardDef = CardDef {
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..body(
            "T541-070-IMPERIAL",
            "インペリアルドラモン：ドラゴンモード",
            5,
        )
    };
    static FREE: CardDef = CardDef {
        number: "T541-070-FREE",
        name: "Other",
        attribute: Attribute::Free,
        ..IMPERIAL
    };
    static WRONG: CardDef = CardDef {
        number: "T541-070-WRONG",
        name: "Other",
        ..IMPERIAL
    };
    static UNPAYABLE: CardDef = CardDef {
        number: "T541-070-UNPAYABLE",
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 20,
            ..DigivolveReq::EMPTY
        }],
        ..IMPERIAL
    };
    const DNA_FREE: CardDef = CardDef {
        attribute: Attribute::Free,
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        }],
        ..body("T541-070-DNA", "DNA", 6)
    };
    static DNA_WRONG: CardDef = CardDef {
        number: "T541-070-DNA-WRONG",
        attribute: Attribute::Virus,
        ..DNA_FREE
    };
    #[test]
    fn real_normal_end_turn_evolution_counts_every_opponent_digimon_and_respects_payment_and_discount_prohibition()
     {
        let blocker = &crate::cards::card_bt5_021::CARD;
        for candidate in [&IMPERIAL, &FREE, &WRONG, &UNPAYABLE] {
            for host in [&BLUE, &RED] {
                let registry = Registry::new(vec![&CARD, candidate, host, blocker, &FILL, &SEC]);
                for seat in 0..2 {
                    for own in [false, true] {
                        for opponents in [0, 1, 4] {
                            for prohibit in [false, true] {
                                for accept in [false, true] {
                                    let actor = if own { seat } else { 1 - seat };
                                    let mut g = setup(actor);
                                    g.players[seat].battle = vec![
                                        Instance::new(9, vec![CARD.number.into()]),
                                        Instance::new(1, vec![host.number.into()]),
                                    ];
                                    g.players[seat].hand = vec![candidate.number.into()];
                                    g.players[1 - seat].battle = (0..opponents)
                                        .map(|i| Instance::new(20 + i, vec![FILL.number.into()]))
                                        .collect();
                                    if prohibit {
                                        g.players[1 - seat]
                                            .battle
                                            .push(Instance::new(30, vec![blocker.number.into()]))
                                    }
                                    let mut e = Engine::new(g, &registry);
                                    let step = input(&mut e, &registry, Ok(Action::Pass));
                                    finish(&mut e, &registry, step, accept, false);
                                    let evolved = own
                                        && accept
                                        && host.number == BLUE.number
                                        && (candidate.number == IMPERIAL.number
                                            || candidate.number == FREE.number);
                                    assert_eq!(
                                        e.committed().players[seat]
                                            .battle
                                            .iter()
                                            .find(|i| i.iid == 1)
                                            .unwrap()
                                            .stack()
                                            .len(),
                                        if evolved { 2 } else { 1 }
                                    );
                                    let cost = if prohibit {
                                        4
                                    } else {
                                        (4 - opponents as i32).max(0)
                                    };
                                    assert_eq!(
                                        crate::memory_from(e.committed(), seat),
                                        if own {
                                            -3 - if evolved { cost } else { 0 }
                                        } else {
                                            3
                                        }
                                    );
                                    assert_eq!(
                                        e.committed().players[seat]
                                            .battle
                                            .iter()
                                            .find(|i| i.iid == 9)
                                            .unwrap()
                                            .suspended,
                                        own && accept
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn real_dna_end_turn_evolution_requires_two_compatible_sources_and_a_free_trait_destination() {
        for candidate in [&DNA_FREE, &DNA_WRONG] {
            for second in [&GREEN, &RED] {
                let registry = Registry::new(vec![&CARD, &BLUE, second, candidate, &FILL, &SEC]);
                for seat in 0..2 {
                    for own in [false, true] {
                        for accept in [false, true] {
                            let actor = if own { seat } else { 1 - seat };
                            let mut g = setup(actor);
                            g.players[seat].battle = vec![
                                Instance::new(9, vec![CARD.number.into()]),
                                Instance::new(1, vec![BLUE.number.into()]),
                                Instance::new(2, vec![second.number.into()]),
                            ];
                            g.players[seat].hand = vec![candidate.number.into()];
                            let mut e = Engine::new(g, &registry);
                            let step = input(&mut e, &registry, Ok(Action::Pass));
                            finish(&mut e, &registry, step, accept, true);
                            let evolved = own
                                && accept
                                && candidate.number == DNA_FREE.number
                                && second.number == GREEN.number;
                            assert_eq!(
                                e.committed().players[seat].battle.len(),
                                if evolved { 2 } else { 3 }
                            );
                            assert_eq!(
                                e.committed().players[seat]
                                    .hand
                                    .iter()
                                    .filter(|c| c.as_str() == candidate.number)
                                    .count(),
                                usize::from(!evolved)
                            );
                            if evolved {
                                let result = e.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid != 9)
                                    .unwrap();
                                assert_eq!(result.stack().len(), 3);
                                assert_eq!(
                                    result.stack_top().map(String::as_str),
                                    Some(DNA_FREE.number)
                                );
                            }
                            assert_eq!(
                                crate::memory_from(e.committed(), seat),
                                if own { -3 } else { 3 }
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn real_turn_opening_sets_low_memory_to_three_only_on_the_owners_turn() {
        let registry = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                for memory in [0, 2, 3, 5] {
                    let actor = if own { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.phase = Phase::Unsuspend;
                    g.memory = if actor == 0 { memory } else { -memory };
                    g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                    finish(&mut e, &registry, step, false, false);
                    assert_eq!(
                        crate::memory_from(e.committed(), seat),
                        if own { memory.max(3) } else { -memory }
                    );
                }
            }
        }
    }
    #[test]
    fn a_real_security_attack_plays_this_tamer_without_paying() {
        let registry = Registry::new(vec![&CARD, &BLUE, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![BLUE.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, true, false);
            assert_eq!(e.committed().players[seat].battle.len(), 1);
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(crate::memory_from(e.committed(), 1 - seat), 10);
        }
    }
}
