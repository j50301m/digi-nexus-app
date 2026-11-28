//! BT26-034 Palmon / パルモン — digimon; green; Lv.3; DP 1000; play cost 3.
//! Form: 成長期; Attribute: データ種; Traits: 植物型 / イリアス / TS.
//! Digivolve: [{"colors": ["green"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0
//! [Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a Digimon card with the [Vegetation] or [TS] trait in the hand without paying the cost.
//! inherited_effect (en): [When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.2:コスト0
//! 【自分のメインフェイズ開始時】メモリーが4以下なら、このデジモンを手札の特徴「植物型」/「TS」を持つデジモンカードにコストを支払わず進化できる。
//! inherited_effect (ja): 【アタック時】[ターン1回]相手のデジモン1体をレストできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.2:消耗值0【我方主要階段開始時】若記憶體在4以下，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「植物型」/「TS」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］可使對方1隻數碼寶貝休息。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.2：费用0
//! 【我方的主要阶段开始时】若内存值不多于4，则可以不支付费用将此数码宝贝进化成手牌中拥有“植物型”/“TS”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]可以将对方的1只数码宝贝转换为休息状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7007.
use crate::card_query::catalog::bt26_034 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_034::*;
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    let mode = crate::effect_evolution::catalog::bt26_034::RESPECT.mode();
    let slots = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &mode,
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && (query::PLANT.matches(&d) || query::TS.matches(&d)),
    );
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
            payment: Payment::WithoutPaying,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn suspend(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx.all_digimons(Filter::opponent_digimon());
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
pub static CARD: CardDef = CardDef {
    number: "BT26-034",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::VEGETATION, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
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
                "[Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a Digimon card with the [Vegetation] or [TS] trait in the hand without paying the cost.",
                "【自分のメインフェイズ開始時】メモリーが4以下なら、このデジモンを手札の特徴「植物型」/「TS」を持つデジモンカードにコストを支払わず進化できる。",
                "【我方主要階段開始時】若記憶體在4以下，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「植物型」/「TS」特徵的數碼寶貝卡。",
                "【我方的主要阶段开始时】若内存值不多于4，则可以不支付费用将此数码宝贝进化成手牌中拥有“植物型”/“TS”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターン1回]相手のデジモン1体をレストできる。",
                "【攻擊時】［每回合1次］可使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]可以将对方的1只数码宝贝转换为休息状态。",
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
                run: evolve,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: suspend,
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
        number: "T538-034-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-034-HOST",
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
        number: "T538-034-DELETE",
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

    static EVOLUTION: CardDef = CardDef {
        number: "T538-034-EVO",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::VEGETATION],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn main_start_at_four_or_less_uses_real_requirements_and_free_payment() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &EVOLUTION]);
        for seat in 0..2 {
            for memory in [4, 5] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.phase = Phase::Breeding;
                    g.memory = if seat == 0 { memory } else { -memory };
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand = vec![EVOLUTION.number.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                    finish(&mut e, &r, step, accept);
                    let changed = memory == 4 && accept;
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 { memory } else { -memory }
                    );
                    assert_eq!(
                        e.committed().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(if changed {
                            EVOLUTION.number
                        } else {
                            CARD.number
                        })
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(changed)
                    );
                }
            }
        }
    }
    #[test]
    fn inherited_attack_suspends_opponent_and_can_be_declined() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &EVOLUTION]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), HOST.number.into()],
                )];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, accept);
                assert_eq!(e.committed().players[1 - seat].battle[0].suspended, accept);
            }
        }
    }
}
