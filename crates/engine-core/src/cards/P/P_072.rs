//! P-072 MetalGreymon: Alterous Mode（メタルグレイモン：アルタラウスモード） — red Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Vaccine / サイボーグ型.
//! Digivolve: red Lv.4, cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [MetalGreymon]
//! ⟨Rule⟩ Name: Also treated as [MetalGreymon].[When Digivolving] If you have a Tamer in play, delete 1 of your opponent's Digimon with 5000 DP or less.
//! [特殊進化] 〔進化〕「メタルグレイモン」から0
//! 〈ルール〉名称:「メタルグレイモン」としても扱う。【進化時】自分のテイマーがいるとき、DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited: [All Turns] When this Digimon has [Greymon] or [Omnimon] in its name and an effect would delete it or return it to your hand or deck, you may trash 2 cards of the same level in this Digimon's digivolution cards to prevent it from leaving play.
//! 【お互いのターン】名称に「グレイモン」か「オメガモン」を含むこのデジモンが効果で消滅するときか、手札、デッキに戻るとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅せず、手札、デッキに戻らない。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_072::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}
static PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave {
            iid,
            by_player,
            kind,
            ..
        } = &ctx.event
        else {
            return false;
        };
        if ctx.self_iid.as_ref() != Some(iid)
            || by_player.is_none()
            || !matches!(kind, LeaveKind::Deleted | LeaveKind::ReturnedToHandOrDeck)
        {
            return false;
        }
        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            d.matches_name(&crate::card_query::catalog::p_072::GREYMON)
                || d.matches_name(&crate::card_query::catalog::p_072::OMNIMON)
        })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL_PICK,
            pair_prompt: &PAIR_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "P-072",
    name: "メタルグレイモン：アルタラウスモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::CYBORG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("メタルグレイモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    also_named: &["メタルグレイモン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have a Tamer in play, delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【進化時】自分のテイマーがいるとき、DP5000以下の相手のデジモン1体を消滅させる。",
                "【進化時】場上存在我方馴獸師時，消滅對方1隻DP值5000以下的數碼寶貝。",
                "【进化时】当我方的场上存在驯兽师时，消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon has [Greymon] or [Omnimon] in its name and an effect would delete it or return it to your hand or deck, you may trash 2 cards of the same level in this Digimon's digivolution cards to prevent it from leaving play.",
                "【お互いのターン】名称に「グレイモン」か「オメガモン」を含むこのデジモンが効果で消滅するときか、手札、デッキに戻るとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅せず、手札、デッキに戻らない。",
                "【雙方回合】名稱包含「暴龍獸」或「奧米加獸」的此數碼寶貝因效果即將消滅，或放回手牌、卡組時，從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，此數碼寶貝即不會消滅，不會放回手牌、卡組。",
                "【双方的回合】当名称中包含“暴龙兽”或“奥米加兽”的此数码宝贝因效果将要被消灭时，或将要放回到手牌、卡组时，可丢弃此数码宝贝进化源中2张Lv.相同的卡牌，并使此数码宝贝不会被消灭、不会放回到手牌、卡组。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(has_tamer)),
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, board, finish, idle_restore, inst, registry};
    #[test]
    fn special_zero_evolution_and_tamer_gate_delete_at_most_5000() {
        let r = registry();
        for tamer in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(1, &["ST1-09"]));
            if tamer {
                g.players[0].battle.push(inst(2, &["ST1-12"]));
            }
            g.players[1]
                .battle
                .extend([inst(10, &["ST1-05"]), inst(11, &["ST1-09"])]);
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
            finish(&mut e, &r, result);
            assert_eq!(e.committed().memory, 10);
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                !tamer
            );
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn rule_alias_is_live_in_breeding_for_special_evolution() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].breeding = vec![inst(1, &[CARD.number])];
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
        finish(&mut e, &r, result);
        assert_eq!(e.committed().memory, 10);
        assert_eq!(
            e.committed().players[0]
                .breeding
                .first()
                .unwrap()
                .stack()
                .len(),
            2
        );
        idle_restore(&e, &r);
    }
    #[test]
    fn q4172_same_level_pair_prevents_effect_deletion_and_hand_return() {
        let r = registry();
        for option in ["ST1-16", "ST2-16"] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0]
                .battle
                .push(inst(1, &["ST1-09", CARD.number, "ST1-11"]));
            g.players[1].battle.push(inst(
                10,
                &[if option == "ST1-16" {
                    "ST1-03"
                } else {
                    "ST2-03"
                }],
            ));
            g.players[1].hand = vec![option.into()];
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[0].battle.len(), 1);
            assert_eq!(
                e.committed().players[0].battle.first().unwrap().stack(),
                &["ST1-11"]
            );
            assert_eq!(e.committed().players[0].trash.len(), 2);
            assert!(e.committed().players[0].hand.is_empty());
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn missing_pair_or_wrong_name_cannot_prevent() {
        let r = registry();
        for stack in [
            &[CARD.number, "ST1-11"][..],
            &["ST1-09", CARD.number, "ST1-10"][..],
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].battle.push(inst(1, stack));
            g.players[1].battle.push(inst(10, &["ST1-03"]));
            g.players[1].hand = vec!["ST1-16".into()];
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                },
            );
            finish(&mut e, &r, result);
            assert!(e.committed().players[0].battle.is_empty());
            assert_eq!(e.committed().players[0].trash.len(), stack.len());
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn battle_deletion_is_not_an_effect_leave() {
        let r = registry();
        let mut g = board();
        g.players[0]
            .battle
            .push(inst(1, &["ST1-09", CARD.number, "ST1-11"]));
        g.players[1].security = vec!["ST1-11".into()];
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
        assert!(e.committed().players[0].battle.is_empty());
        assert_eq!(e.committed().players[0].trash.len(), 3);
        idle_restore(&e, &r);
    }
}
