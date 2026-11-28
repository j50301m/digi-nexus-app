//! BT26-044 Lilamon / ライラモン — digimon; green; Lv.5; DP 7000; play cost 6.
//! Form: 完全体; Attribute: データ種; Traits: 妖精型 / セイバーズ.
//! Digivolve: [{"colors": ["green"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[DATA SQUAD] trait: Cost 3
//! [On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.[Your Turn] [Once Per Turn] When any of your opponent's Digimon or Tamers suspend, or effects trash cards from under your Tamers, this Digimon may digivolve into a [Vegetation], [Fairy] or [DATA SQUAD] trait Digimon card in the hand with the cost reduced by 1.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon with [Rosemon] in its name or the [DATA SQUAD] trait would leave the battle area, by trashing the bottom face-down card from under any of your Tamers, it doesn't leave.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.4:コスト3
//! 【登場時】【進化時】相手のデジモン/テイマー1体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。【自分のターン】[ターン1回]相手のデジモン/テイマーがレストしたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンを手札の特徴「植物型」/「妖精型」/「セイバーズ」を持つデジモンカードに支払うコスト-1で進化できる。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]名称に「ロゼモン」を含むか特徴「セイバーズ」を持つこのデジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.4:消耗值3【登場時】【進化時】可使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。【我方回合】［每回合1次］對方數碼寶貝/馴獸師休息時，或我方馴獸師下面的卡片因效果被廢除時，此數碼寶貝可以耗費消耗值-1進化成手牌中擁有「植物型」/「妖精型」/「拯救隊」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］名稱包含「薔薇獸」或擁有「拯救隊」特徵的此數碼寶貝即將離開戰鬥區時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.4：费用3
//! 【登场时】【进化时】可以将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。
//! 【我方的回合】[每回合1次]当对方的数码宝贝/驯兽师转换为休息状态时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以将此数码宝贝以需支付的费用-1进化成手牌中拥有“植物型”/“妖精型”/“拯救队”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当名称中包含“蔷薇兽”或拥有“拯救队”特征的此数码宝贝将要离开战斗区时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使其不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7035.
use crate::card_query::catalog::bt26_044 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_044::*;
fn enemy_fields(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn event_matches(ctx: &Ctx) -> bool {
    match &ctx.event {
        Event::Suspended { members } => members
            .iter()
            .any(|m| m.owner != ctx.controller && (m.facts.is_digimon || m.facts.is_tamer)),
        _ => ctx
            .event
            .tamer_stored_trashes()
            .any(|(_, p)| p == ctx.controller),
    }
}
fn lock(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(enemy_fields(ctx), 1, 1, &LOCK)?
            .into_iter()
            .map(|iid| Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn main(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_from_iids_or_none_prompt(enemy_fields(ctx), 1, &SUSPEND)?
        .into_iter()
        .map(|iid| Op::Suspend { iid })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock(ctx)))
    }
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::bt26_044::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 1 };
    let slots = ctx
        .effect_digivolve_candidates(
            &host,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|d| {
                d.is_digimon_card()
                    && (query::PLANT.matches(&d)
                        || query::FAIRY.matches(&d)
                        || query::DS.matches(&d))
            },
        )
        .into_iter()
        .filter(|i| ctx.printed_hand_digivolution_payment_allows(&host, *i, &payment))
        .collect::<Vec<_>>();
    if slots.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let cards = slots
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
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
            hand_index: index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static PROTECT_TARGET: Capture<(), Iid> = Capture::new(
    |ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        Ok(members
            .iter()
            .any(|m| {
                m.iid == host
                    && m.facts.as_ref().is_some_and(|d| {
                        d.is_digimon
                            && (d.matches_name(&query::ROSE) || d.matches_trait(&query::KEEP_DS))
                    })
            })
            .then_some(host))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: vec![input.captured().clone()],
        }),
    }),
);
static PROTECT: EffectStage = PROTECT_TARGET.stage();

pub static CARD: CardDef = CardDef {
    number: "BT26-044",
    name: "ライラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FAIRY, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(4),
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
                "[On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】可使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】可以将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your opponent's Digimon or Tamers suspend, or effects trash cards from under your Tamers, this Digimon may digivolve into a [Vegetation], [Fairy] or [DATA SQUAD] trait Digimon card in the hand with the cost reduced by 1.",
                "【自分のターン】[ターン1回]相手のデジモン/テイマーがレストしたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンを手札の特徴「植物型」/「妖精型」/「セイバーズ」を持つデジモンカードに支払うコスト-1で進化できる。",
                "【我方回合】［每回合1次］對方數碼寶貝/馴獸師休息時，或我方馴獸師下面的卡片因效果被廢除時，此數碼寶貝可以耗費消耗值-1進化成手牌中擁有「植物型」/「妖精型」/「拯救隊」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当对方的数码宝贝/驯兽师转换为休息状态时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以将此数码宝贝以需支付的费用-1进化成手牌中拥有“植物型”/“妖精型”/“拯救队”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Rosemon] in its name or the [DATA SQUAD] trait would leave the battle area, by trashing the bottom face-down card from under any of your Tamers, it doesn't leave.",
                "【お互いのターン】[ターン1回]名称に「ロゼモン」を含むか特徴「セイバーズ」を持つこのデジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「薔薇獸」或擁有「拯救隊」特徵的此數碼寶貝即將離開戰鬥區時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“蔷薇兽”或拥有“拯救队”特征的此数码宝贝将要离开战斗区时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使其不会离开。",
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
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspendedOrUnderTamerTrashed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(event_matches)),
                run: evolve,
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PROTECT,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-044-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-044-HOST",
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
        number: "T538-044-DELETE",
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

    static EVOLUTION: CardDef = CardDef {
        number: "T538-044-EVO",
        name: "ロゼモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        traits: &[TypeTrait::DATA_SQUAD],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-044-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_suspend_can_trigger_the_discounted_evolution_after_independent_lock() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &EVOLUTION, &TAMER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into(), EVOLUTION.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![TAMER.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(EVOLUTION.number)
            );
            assert_eq!(e.committed().memory, if seat == 0 { 1 } else { -1 });
            assert!(e.committed().players[1 - seat].battle[0].suspended);
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend));
        }
    }
    #[test]
    fn inherited_protection_pays_a_real_stored_card_and_is_once_per_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &EVOLUTION, &TAMER]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), EVOLUTION.number.into()]),
                Instance::new(2, vec![TAMER.number.into()])
                    .with_stored_facedown(vec![FILL.number.into(), FILL.number.into()]),
            ];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETE.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].battle.len(), 2);
            assert_eq!(
                e.committed().players[seat].battle[1]
                    .stored_facedown()
                    .len(),
                1
            );
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].battle.len(), 1);
        }
    }
    static STORED_TRASH_DRIVER: CardDef = CardDef {
        number: "T538-044-STORED-DRIVER",
        name: "Stored trash driver",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    Ok(Outcome::Sequence(vec![Op::TrashUnderTamerFacedownBottom {
                        tamer: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn stored_tamer_trash_offers_discounted_evolution_only_on_own_turn_and_own_tamer() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST,
            &EVOLUTION,
            &TAMER,
            &STORED_TRASH_DRIVER,
        ]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for own_tamer in [false, true] {
                    let actor = if own_turn { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.players[seat]
                        .battle
                        .push(Instance::new(1, vec![CARD.number.into()]));
                    g.players[seat].hand = vec![EVOLUTION.number.into()];
                    g.players[actor]
                        .battle
                        .push(Instance::new(2, vec![STORED_TRASH_DRIVER.number.into()]));
                    g.players[if own_tamer { seat } else { 1 - seat }]
                        .battle
                        .push(
                            Instance::new(10, vec![TAMER.number.into()])
                                .with_stored_facedown(vec![FILL.number.into(); 2]),
                        );
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                    finish(&mut e, &r, step, true);
                    let expected = own_turn && own_tamer;
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .expect("carrier")
                            .stack_top()
                            .map(String::as_str),
                        Some(if expected {
                            EVOLUTION.number
                        } else {
                            CARD.number
                        })
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .hand
                            .iter()
                            .any(|c| c.as_str() == EVOLUTION.number),
                        !expected
                    );
                }
            }
        }
    }

    static EVOLUTION_SOURCE: CardDef = CardDef {
        number: "T538-044-SOURCE",
        name: "Evolution source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_evolution_still_locks_when_optional_suspension_is_declined() {
        let r = Registry::new(vec![&CARD, &FILL, &EVOLUTION_SOURCE, &TAMER, &HOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![Instance::new(1, vec![EVOLUTION_SOURCE.number.into()])];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                Instance::new(21, vec![HOST.number.into()]),
            ];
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
            let mut skipped = false;
            let mut locked = false;
            for _ in 0..16 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("actual evolution frame");
                let a = if d.prompt.label.as_ref() == Some(SUSPEND.text()) {
                    skipped = true;
                    Answer::Iids(vec![])
                } else if d.prompt.label.as_ref() == Some(LOCK.text()) {
                    locked = true;
                    Answer::Iids(vec![21])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(skipped && locked);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.suspended)
            );
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(21), Restriction::Unsuspend));
            assert!(!b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend));
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
        }
    }
}
