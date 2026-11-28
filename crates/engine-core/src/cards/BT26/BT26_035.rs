//! BT26-035 Morphomon / モルフォモン — digimon; green; Lv.3; DP 1000; play cost 3.
//! Form: 成長期; Attribute: ワクチン種; Traits: 昆虫型 / NSp.
//! Digivolve: [{"colors": ["green"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[NSp] trait: Cost 0
//! [When Moving] [On Play] You may suspend 1 Digimon.
//! inherited_effect (en): [Your Turn] [Once Per Turn] When this Digimon wins a battle, 1 of your [Insectoid] or [NSp] trait Digimon may digivolve into an [Insectoid] or [NSp] trait Digimon card in the hand with the cost reduced by 1.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「NSp」を持つLv.2:コスト0
//! 【移動時】【登場時】デジモン1体をレストできる。
//! inherited_effect (ja): 【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、特徴「昆虫型」/「NSp」を持つ自分のデジモン1体を手札の特徴「昆虫型」/「NSp」を持つデジモンカードに支払うコスト-1で進化できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「NSp」特徵Lv.2:消耗值0【移動時】【登場時】可使1隻數碼寶貝休息。
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，我方1隻擁有「昆蟲型」/「NSp」特徵的數碼寶貝可以耗費消耗值-1進化成手牌中擁有「昆蟲型」/「NSp」特徵的數碼寶貝卡。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“NSp”特征的Lv.2：费用0
//! 【移动时】【登场时】可以将1只数码宝贝转换为休息状态。
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以将我方1只拥有“昆虫型”/“NSp”特征的数码宝贝以需支付的费用-1进化成手牌中拥有“昆虫型”/“NSp”特征的数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7008, Q7009, Q7010, Q7011, Q7012, Q7013.
use crate::card_query::catalog::bt26_035 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_035::*;
fn suspend(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx.all_digimons(Filter::any_digimon());
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(candidates, 1, 1, &SUSPEND)?
                .into_iter()
                .map(|iid| Op::Suspend { iid })
                .collect(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn evolution(ctx: &ActivationCtx) -> RunResult {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| query::INSECT.matches(&d) || query::FAMILY.matches(&d))
        })
        .collect::<Vec<_>>();
    let mode = crate::effect_evolution::catalog::bt26_035::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 1 };
    let candidates = targets
        .into_iter()
        .filter(|host| {
            ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| {
                    d.is_digimon_card() && (query::INSECT.matches(&d) || query::FAMILY.matches(&d))
                },
            )
            .into_iter()
            .any(|index| ctx.printed_hand_digivolution_payment_allows(host, index, &payment))
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let slots = ctx
            .effect_digivolve_candidates(
                &host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| {
                    d.is_digimon_card() && (query::INSECT.matches(&d) || query::FAMILY.matches(&d))
                },
            )
            .into_iter()
            .filter(|index| ctx.printed_hand_digivolution_payment_allows(&host, *index, &payment))
            .collect::<Vec<_>>();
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
pub static CARD: CardDef = CardDef {
    number: "BT26-035",
    name: "モルフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::INSECTOID, TypeTrait::NSP],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["NSp"],
            level: Some(2),
            cost: 0,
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
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] You may suspend 1 Digimon.",
                "【移動時】【登場時】デジモン1体をレストできる。",
                "【移動時】【登場時】可使1隻數碼寶貝休息。",
                "【移动时】【登场时】可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon wins a battle, 1 of your [Insectoid] or [NSp] trait Digimon may digivolve into an [Insectoid] or [NSp] trait Digimon card in the hand with the cost reduced by 1.",
                "【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、特徴「昆虫型」/「NSp」を持つ自分のデジモン1体を手札の特徴「昆虫型」/「NSp」を持つデジモンカードに支払うコスト-1で進化できる。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，我方1隻擁有「昆蟲型」/「NSp」特徵的數碼寶貝可以耗費消耗值-1進化成手牌中擁有「昆蟲型」/「NSp」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以将我方1只拥有“昆虫型”/“NSp”特征的数码宝贝以需支付的费用-1进化成手牌中拥有“昆虫型”/“NSp”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: suspend,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: suspend,
            },
        ),
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: evolution,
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
        number: "T538-035-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-035-HOST",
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
        number: "T538-035-DELETE",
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
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                Answer::Indices(
                    constraints
                        .complete_order(
                            &(0..options.len()).collect::<Vec<_>>(),
                            &(0..options.len()).collect::<Vec<_>>(),
                        )
                        .expect("complete order"),
                )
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
        number: "T538-035-INSECT",
        name: "Insect",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        traits: &[TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T538-035-EVO",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::NSP],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_can_suspend_own_or_opposing_digimon() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &INSECT, &EVOLUTION]);
        for seat in 0..2 {
            for own in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                for _ in 0..10 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if d.prompt.label.as_ref() == Some(SUSPEND.text()) {
                        Answer::Iids(vec![if own { 1 } else { 20 }])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(
                    e.committed().players[if own { seat } else { 1 - seat }].battle[0].suspended
                );
            }
        }
    }
    #[test]
    fn inherited_win_against_field_or_security_can_evolve_a_matching_ally_for_two() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &INSECT, &EVOLUTION]);
        for seat in 0..2 {
            for security in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                    Instance::new(2, vec![INSECT.number.into()]),
                ];
                g.players[seat].hand = vec![EVOLUTION.number.into()];
                g.players[1 - seat].battle = vec![{
                    let mut i = Instance::new(20, vec![FILL.number.into()]);
                    i.suspended = true;
                    i
                }];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: if security {
                            crate::AttackTargetData::Player
                        } else {
                            crate::AttackTargetData::Digimon(20)
                        },
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].battle[1].stack(),
                    vec![INSECT.number.to_string(), EVOLUTION.number.to_string()]
                );
                assert_eq!(e.committed().memory, if seat == 0 { 8 } else { -8 });
                assert_eq!(e.committed().players[seat].deck.len(), 11);
            }
        }
    }
    #[test]
    fn actual_move_from_breeding_uses_the_printed_optional_suspension() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.phase = Phase::Breeding;
            g.players[seat].breeding = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            assert_eq!(
                input(&mut e, &r, Ok(Action::AdvancePhase)),
                StepResult::AwaitDecision
            );
            let step = answer(&mut e, &r, Answer::Number(1));
            assert_eq!(step, StepResult::AwaitDecision);
            let step = answer(&mut e, &r, Answer::Iids(vec![20]));
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].breeding.is_empty());
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("real move target")
                    .suspended
            );
        }
    }
}
