//! P-246 モチモン — digi-egg; black; play None; Lv 2; DP None.
//! Form: In-Training; Attribute: None; Traits: レッサー型.
//! Digivolve: [].
//! inherited_effect: 【自分のターン】[ターン1回]名称に「スカモン」/「マメモン」を含む他の自分のデジモンが消滅したとき、このデジモンを手札の名称に「スカモン」/「エテモン」/「マメモン」を含むデジモンカードに支払うコスト-2で進化できる。
use crate::card_query::catalog::p_246 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_246::*;

fn trigger(ctx: &Ctx) -> bool {
    ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && Some(m.iid.clone()) != ctx.self_iid
            && m.facts.as_ref().is_some_and(|d| {
                d.is_digimon
                    && (d.matches_name(&query::DELETED_0) || d.matches_name(&query::DELETED_1))
            })
    })
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::p_246::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 2 };
    let candidates = ctx
        .effect_digivolve_candidates(
            &target,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|d| {
                d.is_digimon_card()
                    && (query::EVOLUTION_0.matches(&d)
                        || query::EVOLUTION_1.matches(&d)
                        || query::EVOLUTION_2.matches(&d))
            },
        )
        .into_iter()
        .filter(|i| ctx.printed_hand_digivolution_payment_allows(&target, *i, &payment))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let cards = candidates
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| candidates.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target,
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
    number: "P-246",
    name: "モチモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターン1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your other Digimon with [Sukamon] or [Mamemon] in their names are deleted, this Digimon may digivolve into a Digimon card with [Sukamon], [Etemon] or [Mamemon] in its name in the hand with the cost reduced by 2.",
            "【自分のターン】[ターン1回]名称に「スカモン」/「マメモン」を含む他の自分のデジモンが消滅したとき、このデジモンを手札の名称に「スカモン」/「エテモン」/「マメモン」を含むデジモンカードに支払うコスト-2で進化できる。",
            "【我方回合】［每回合1次］我方其他名稱包含「大便獸」/「豆豆獸」的數碼寶貝消滅時，此數碼寶貝可以耗費消耗值-2進化成手牌中名稱包含「大便獸」/「悟空獸」/「豆豆獸」的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方名称中包含“大便兽”/“豆豆兽”的其它数码宝贝被消灭时，可以将此数码宝贝以需支付的费用-2进化成手牌中的名称中包含“大便兽”/“猿猴兽”/“豆豆兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(trigger)),
            run: evolve,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static HOST: CardDef = CardDef {
        number: "T537-L-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static NAMED: CardDef = CardDef {
        number: "T537-L-NAMED",
        name: "キングスカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static EVO: CardDef = CardDef {
        number: "T537-L-EVO",
        name: "エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-L-DRIVER",
        name: "Driver",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx
                        .game
                        .battle(ctx.controller)
                        .find(|i| {
                            top_card_def(ctx.game, ctx.registry, i.iid())
                                .is_some_and(|d| query::DELETED_0.matches(&d))
                        })
                        .map(|i| i.iid())
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn other_own_named_deletion_offers_discounted_carrier_evolution() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &HOST, &NAMED, &EVO, &DRIVER]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                Instance::new(2, vec![NAMED.number.into()]),
                Instance::new(3, vec![DRIVER.number.into()]),
            ];
            g.players[0].hand = vec![EVO.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(if accept { EVO.number } else { HOST.number })
            );
            assert_eq!(e.committed().memory, if accept { 8 } else { 9 });
        }
    }
    #[test]
    fn opposite_turn_named_deletion_does_not_trigger_own_turn_inherited() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &NAMED, &EVO, &DRIVER]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
            Instance::new(2, vec![NAMED.number.into()]).with_suspended(true),
        ];
        g.players[0].hand = vec![EVO.number.into()];
        g.players[1].battle = vec![Instance::new(20, vec![HOST.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(2),
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(HOST.number)
        );
    }
}
