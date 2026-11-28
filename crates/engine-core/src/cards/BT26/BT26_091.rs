//! BT26-091 Yoshino Fujieda / 藤枝淑乃 — tamer; green; play cost 3.
//! Form: None; Attribute: None; Traits: セイバーズ.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] By placing 1 [DATA SQUAD] trait card from your hand face down under this Tamer, ＜Draw 1＞ and gain 1 memory.[Your Turn] When any of your opponent's Digimon or Tamers suspend, or effects trash cards from under this Tamer, by suspending this Tamer, 1 of your Digimon may digivolve into a [Vegetation], [Fairy] or [DATA SQUAD] trait Digimon card in the hand with the cost reduced by 1.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】自分の手札から、特徴「セイバーズ」を持つカード1枚をこのテイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。【自分のターン】相手のデジモン/テイマーがレストしたときか、このテイマーの下のカードが効果で破棄されたとき、このテイマーをレストさせることで、自分のデジモン1体を手札の特徴「植物型」/「妖精型」/「セイバーズ」を持つデジモンカードに支払うコスト-1で進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】從我方手牌中，將1張擁有「拯救隊」特徵的卡片背面朝上放置在此馴獸師下面，《1抽》、記憶體+1。【我方回合】對方數碼寶貝/馴獸師休息時，或此馴獸師下面的卡片因效果被廢除時，使此馴獸師休息，我方1隻數碼寶貝可以耗費消耗值-1進化成手牌中擁有「植物型」/「妖精型」/「拯救隊」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“拯救队”特征的卡牌正面朝下置于此驯兽师最下方，并《抽1张卡》，且内存值+1。
//! 【我方的回合】当对方的数码宝贝/驯兽师转换为休息状态时，或当此驯兽师下方的卡牌因效果被丢弃时，可将此驯兽师转换为休息状态，并可以将我方1只数码宝贝以需支付的费用-1进化成手牌中拥有“植物型”/“妖精型”/“拯救队”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7144, Q7145, Q7146, Q7147, Q7148.
use crate::card_query::catalog::bt26_091 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_091::*;
static STORE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|d| query::STORE_DS.matches(&d)),
        card_prompt: &HAND,
        host: CostPlacementHost::This,
        cards: CostTamerCards::HandFaceDown,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }),
});
fn event_matches(ctx: &Ctx) -> bool {
    match &ctx.event {
        Event::Suspended { members } => members
            .iter()
            .any(|m| m.owner != ctx.controller && (m.facts.is_digimon || m.facts.is_tamer)),
        _ => ctx
            .event
            .tamer_stored_trashes()
            .any(|(host, p)| p == ctx.controller && Some(host) == ctx.self_iid),
    }
}
fn evolve(ctx: &Ctx) -> RunResult {
    let mode = crate::effect_evolution::catalog::bt26_091::RESPECT.mode();
    let eligible = |d: LiveCard<'_>| {
        d.is_digimon_card()
            && (query::PLANT.matches(&d) || query::FAIRY.matches(&d) || query::DS.matches(&d))
    };
    let hosts = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| {
            !ctx.effect_digivolve_candidates(
                h,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &eligible,
            )
            .is_empty()
        })
        .collect::<Vec<_>>();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.optional_selection(&EVOLVE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let slots = ctx.effect_digivolve_candidates(
            &host,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &eligible,
        );
        let cards = slots
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| slots.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static GRANT: EffectStage = EffectStage::If {
    condition: |ctx, _| event_matches(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| evolve(ctx)),
    }),
};
static REACT: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &GRANT,
};

pub static CARD: CardDef = CardDef {
    number: "BT26-091",
    name: "藤枝淑乃",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DATA_SQUAD],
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
                "[Start of Your Main Phase] By placing 1 [DATA SQUAD] trait card from your hand face down under this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「セイバーズ」を持つカード1枚をこのテイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，將1張擁有「拯救隊」特徵的卡片背面朝上放置在此馴獸師下面，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“拯救队”特征的卡牌正面朝下置于此驯兽师最下方，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your opponent's Digimon or Tamers suspend, or effects trash cards from under this Tamer, by suspending this Tamer, 1 of your Digimon may digivolve into a [Vegetation], [Fairy] or [DATA SQUAD] trait Digimon card in the hand with the cost reduced by 1.",
                "【自分のターン】相手のデジモン/テイマーがレストしたときか、このテイマーの下のカードが効果で破棄されたとき、このテイマーをレストさせることで、自分のデジモン1体を手札の特徴「植物型」/「妖精型」/「セイバーズ」を持つデジモンカードに支払うコスト-1で進化できる。",
                "【我方回合】對方數碼寶貝/馴獸師休息時，或此馴獸師下面的卡片因效果被廢除時，使此馴獸師休息，我方1隻數碼寶貝可以耗費消耗值-1進化成手牌中擁有「植物型」/「妖精型」/「拯救隊」特徵的數碼寶貝卡。",
                "【我方的回合】当对方的数码宝贝/驯兽师转换为休息状态时，或当此驯兽师下方的卡牌因效果被丢弃时，可将此驯兽师转换为休息状态，并可以将我方1只数码宝贝以需支付的费用-1进化成手牌中拥有“植物型”/“妖精型”/“拯救队”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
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
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        REACT.at(When::WhenSuspended),
        REACT.at(When::UnderTamerTrashed),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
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
        ..body("T539-091-FILL", 3, 1000)
    };
    static DS: CardDef = CardDef {
        traits: &[TypeTrait::DATA_SQUAD],
        colors: &[Color::Green],
        ..body("T539-091-DS", 4, 5000)
    };
    static TARGET: CardDef = CardDef {
        traits: &[TypeTrait::FAIRY],
        colors: &[Color::Green],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T539-091-TARGET", 5, 7000)
    };
    static BADLINE: CardDef = CardDef {
        traits: &[TypeTrait::FAIRY],
        colors: &[Color::Green],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T539-091-BADLINE", 5, 7000)
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T539-091-SUSPEND",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Suspend {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PAYER: CardDef = CardDef {
        number: "T539-091-PAY",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashUnderTamerFacedownBottom {
                        tamer: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-091-SEC",
        card_type: CardType::Tamer,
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
    fn main_start_matching_storage_draws_and_gains_memory_and_security_plays_free() {
        let r = Registry::new(vec![&CARD, &FILL, &DS, &SEC]);
        for seat in 0..2 {
            for qualified in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.phase = Phase::Breeding;
                    g.memory = if seat == 0 { 2 } else { -2 };
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand =
                        vec![if qualified { DS.number } else { FILL.number }.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                    finish(&mut e, &r, step, accept);
                    let paid = qualified && accept;
                    assert_eq!(
                        e.committed().players[seat].battle[0]
                            .stored_facedown()
                            .len(),
                        usize::from(paid)
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(paid)
                    );
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            2 + i32::from(paid)
                        } else {
                            -2 - i32::from(paid)
                        }
                    );
                }
            }
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == CARD.number))
            );
        }
    }
    #[test]
    fn opponent_suspend_or_self_stored_trash_pays_suspension_before_discounted_legal_evolution() {
        let r = Registry::new(vec![
            &CARD, &FILL, &DS, &TARGET, &BADLINE, &SUSPENDER, &PAYER, &SEC,
        ]);
        for seat in 0..2 {
            for stored in [false, true] {
                for valid in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()])
                                .with_stored_facedown(vec![FILL.number.into()]),
                            Instance::new(2, vec![DS.number.into()]),
                            Instance::new(
                                3,
                                vec![
                                    if stored {
                                        PAYER.number
                                    } else {
                                        SUSPENDER.number
                                    }
                                    .into(),
                                ],
                            ),
                        ];
                        g.players[1 - seat].battle =
                            vec![Instance::new(20, vec![FILL.number.into()])];
                        g.players[seat].hand =
                            vec![if valid { TARGET.number } else { BADLINE.number }.into()];
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
                        finish(&mut e, &r, step, accept);
                        assert_eq!(e.committed().players[seat].battle[0].suspended, accept);
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 2)
                                .unwrap()
                                .stack_top()
                                .map(String::as_str),
                            Some(if valid && accept {
                                TARGET.number
                            } else {
                                DS.number
                            })
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                10 - 2 * i32::from(valid && accept)
                            } else {
                                -10 + 2 * i32::from(valid && accept)
                            }
                        );
                    }
                }
            }
        }
    }
}
