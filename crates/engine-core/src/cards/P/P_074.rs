//! P-074 Boutmon（バウトモン） — yellow Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Vaccine / 獣人型.
//! Digivolve: yellow Lv.4, cost 3.
//! Effect: [Your Turn] When this Digimon would digivolve into a card with [Shaman] or [Wizard] in its traits, you may trash up to 3 cards from the top of your security stack. For each security card trashed by this effect, reduce the digivolution cost by 1.
//! 【自分のターン】このデジモンが特徴に「神人型」か「魔人型」を持つカードに進化するとき、自分のセキュリティを3枚まで破棄できる。この効果で破棄したセキュリティ1枚ごとに、支払う進化コスト-1。
//! Inherited: [When Attacking][Once Per Turn] If you have 3 security cards, unsuspend this Digimon.
//! 【アタック時】[ターンに1回]自分のセキュリティが3枚のとき、このデジモンをアクティブにする。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_074::*;

fn may_reduce_cost(ctx: &Ctx, _: &StageInput) -> bool {
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return false;
    };
    ctx.self_iid.as_ref() == Some(iid)
        && ctx.game.security_available_len(ctx.controller) > 0
        && ctx.registry.get(into).is_some_and(|card| {
            crate::card_query::catalog::p_074::SHAMAN.matches(&card)
                || crate::card_query::catalog::p_074::WIZARD.matches(&card)
        })
}

fn trashed_reduction(_: &Ctx, input: &StageInput) -> Replace {
    let count = input.previous().map_or(0, |applied| applied.count(0)) as i32;
    Replace::ReduceDigivolveCost(count)
}

static TRASHED_REDUCTION: EffectStage = EffectStage::Replace(trashed_reduction);
static TRASH_ONE: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(vec![Op::TrashSecurityTop {
            player: ctx.controller,
            n: 1,
        }])
    },
    next: &TRASHED_REDUCTION,
};
static TRASH_TWO: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(vec![Op::TrashSecurityTop {
            player: ctx.controller,
            n: 2,
        }])
    },
    next: &TRASHED_REDUCTION,
};
static TRASH_THREE: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(vec![Op::TrashSecurityTop {
            player: ctx.controller,
            n: 3,
        }])
    },
    next: &TRASHED_REDUCTION,
};
static REDUCTION_STAGES: EffectStage = EffectStage::If {
    condition: may_reduce_cost,
    then: &EffectStage::Optional {
        prompt: &TRASH_GATE,
        then: &EffectStage::Choose {
            choose: |ctx, _| {
                let max = ctx.game.security_available_len(ctx.controller).min(3) as i32;
                let count = ctx.pick_number_prompt(1, max, NumberSense::Tradeoff, &TRASH_COUNT)?;
                Ok(count.saturating_sub(1) as usize)
            },
            branches: &[&TRASH_ONE, &TRASH_TWO, &TRASH_THREE],
        },
    },
};

fn three_security(ctx: &Ctx) -> bool {
    ctx.game.security_len(ctx.controller) == 3
}
fn unsuspend(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.self_iid
            .clone()
            .map(|iid| Op::Unsuspend { iid })
            .into_iter()
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-074",
    name: "バウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon would digivolve into a card with [Shaman] or [Wizard] in its traits, you may trash up to 3 cards from the top of your security stack. For each security card trashed by this effect, reduce the digivolution cost by 1.",
                "【自分のターン】このデジモンが特徴に「神人型」か「魔人型」を持つカードに進化するとき、自分のセキュリティを3枚まで破棄できる。この効果で破棄したセキュリティ1枚ごとに、支払う進化コスト-1。",
                "【我方回合】此數碼寶貝進化成擁有「神人型」或「魔人型」特徵的卡片時，可以廢除我方的安全區卡片至多3張。以此效果每廢除1張安全區卡片，耗費進化消耗值-1。",
                "【我方的回合】当此数码宝贝将要进化成拥有“神人型”或“魔人型”特征的卡牌时，可以丢弃我方的最多3张安防卡牌。通过此效果每丢弃1张安防卡牌，需支付的进化费用-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 3 security cards, unsuspend this Digimon.",
                "【アタック時】[ターンに1回]自分のセキュリティが3枚のとき、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］我方的安全區有3張卡片時，將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]当我方持有3张安防卡牌时，将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &REDUCTION_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(three_security)),
                run: |ctx| unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, answer, board, finish, idle_restore, inst, registry};
    #[test]
    fn optional_top_security_payment_reduces_cost_one_per_actual_card() {
        let r = registry();
        for n in [1, 2, 3] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number]));
            g.players[0].hand = vec!["BT12-044".into()];
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            assert_eq!(result, StepResult::AwaitDecision);
            assert!(matches!(
                e.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseNumber { min: 1, max: 3, .. }
            ));
            let result = answer(&mut e, &r, Answer::Number(n));
            finish(&mut e, &r, result);
            assert_eq!(e.committed().memory, 7 + n);
            assert_eq!(e.committed().players[0].security.len(), (5 - n) as usize);
            assert_eq!(e.committed().players[0].trash.len(), n as usize);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn declining_or_no_security_keeps_original_cost() {
        let r = registry();
        for empty in [false, true] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number]));
            g.players[0].hand = vec!["BT12-044".into()];
            if empty {
                g.players[0].security.clear();
            }
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            let result = if empty {
                result
            } else {
                answer(&mut e, &r, Answer::Optional(None))
            };
            finish(&mut e, &r, result);
            assert_eq!(e.committed().memory, 7);
            assert!(e.committed().players[0].trash.is_empty());
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn q4176_inspected_security_cannot_pay_a_different_cards_discount() {
        let r = registry();
        let mut g = board();
        g.players[0].battle.push(inst(1, &[CARD.number]));
        g.players[0].hand = vec!["BT14-093".into()];
        g.players[0].security = vec![
            "BT10-042".into(),
            "ST1-03".into(),
            "ST1-03".into(),
            "ST1-03".into(),
            "ST1-03".into(),
        ];
        let mut e = Engine::new(g, &r);
        let result = act(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(
            e.committed().players[0]
                .battle
                .first()
                .unwrap()
                .stack_top()
                .map(String::as_str),
            Some("BT10-042")
        );
        assert_eq!(e.committed().players[0].security.len(), 4);
        assert_eq!(e.committed().players[0].trash.as_slice(), &["BT14-093"]);
        idle_restore(&e, &r);
    }
    #[test]
    fn inherited_unsuspend_requires_exactly_three_security_and_is_once_per_turn() {
        let r = registry();
        for security in [2, 3, 4] {
            let mut g = board();
            g.players[0].security = vec!["ST1-03".into(); security];
            g.players[0]
                .battle
                .push(inst(1, &[CARD.number, "BT12-044"]));
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[0].battle.first().unwrap().suspended,
                security != 3
            );
            if security == 3 {
                let result = act(
                    &mut e,
                    &r,
                    Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    },
                );
                finish(&mut e, &r, result);
                assert!(e.committed().players[0].battle.first().unwrap().suspended);
            }
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn unrelated_trait_or_a_different_source_keeps_original_cost() {
        let r = registry();
        for other in [false, true] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number]));
            if other {
                g.players[0].battle.push(inst(2, &["ST3-08"]));
            }
            g.players[0].hand = vec![if other {
                "BT12-044".into()
            } else {
                "ST3-11".into()
            }];
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: if other { 2 } else { 1 },
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(e.committed().memory, if other { 7 } else { 6 });
            assert_eq!(e.committed().players[0].security.len(), 5);
            assert!(e.committed().players[0].trash.is_empty());
            idle_restore(&e, &r);
        }
    }
}
