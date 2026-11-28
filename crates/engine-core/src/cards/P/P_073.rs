//! P-073 WereGarurumon: Sagittarius Mode（ワーガルルモン：サジタリウスモード） — blue Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Vaccine / 獣人型.
//! Digivolve: blue Lv.4, cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [WereGarurumon]
//! ⟨Rule⟩ Name: Also treated as [WereGarurumon].[When Digivolving] If you have a Tamer in play, return 2 of your opponent’s level 3 Digimon to their owners’ hands.
//! [特殊進化] 〔進化〕「ワーガルルモン」から0
//! 〈ルール〉名称:「ワーガルルモン」としても扱う。【進化時】自分のテイマーがいるとき、Lv.3の相手のデジモン2体を手札に戻す。
//! Inherited: [All Turns] When this Digimon has [Garurumon] or [Omnimon] in its name and would be deleted in battle, you may trash 2 cards of the same level in this Digimon's digivolution cards to prevent that deletion.
//! 【お互いのターン】名称に「ガルルモン」か「オメガモン」を含むこのデジモンがバトルで消滅するとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅しない。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_073::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    let need = ctx.all_digimons(filter.clone()).len().min(2) as u8;
    let targets = ctx.pick_digimons_prompt(filter, need, need, &BOUNCE_PICK)?;
    Ok(ops_or_nothing(
        Simultaneous::ReturnToHand { targets }.into_ops(),
    ))
}
static PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, cause } = &ctx.event else {
            return false;
        };
        if ctx.self_iid.as_ref() != Some(iid) || *cause != Cause::Battle {
            return false;
        }
        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            d.matches_name(&crate::card_query::catalog::p_073::GARURUMON)
                || d.matches_name(&crate::card_query::catalog::p_073::OMNIMON)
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
    number: "P-073",
    name: "ワーガルルモン：サジタリウスモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ワーガルルモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    also_named: &["ワーガルルモン"],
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
                "[When Digivolving] If you have a Tamer in play, return 2 of your opponent’s level 3 Digimon to their owners’ hands.",
                "【進化時】自分のテイマーがいるとき、Lv.3の相手のデジモン2体を手札に戻す。",
                "【進化時】場上存在我方馴獸師時，將對方2隻Lv.3的數碼寶貝放回手牌。",
                "【进化时】当我方的场上存在驯兽师时，将对方2只Lv.3的数码宝贝放回到其手牌中。",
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
                "[All Turns] When this Digimon has [Garurumon] or [Omnimon] in its name and would be deleted in battle, you may trash 2 cards of the same level in this Digimon's digivolution cards to prevent that deletion.",
                "【お互いのターン】名称に「ガルルモン」か「オメガモン」を含むこのデジモンがバトルで消滅するとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅しない。",
                "【雙方回合】名稱包含「加魯魯獸」或「奧米加獸」的此數碼寶貝因戰鬥即將消滅時，從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，此數碼寶貝即不會消滅。",
                "【双方的回合】当名称中包含“加鲁鲁兽”或“奥米加兽”的此数码宝贝因战斗将要被消灭时，可丢弃此数码宝贝进化源中2张Lv.相同的卡牌，并使此数码宝贝不会被消灭。",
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
            When::WouldBeDeleted,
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
    fn special_evolution_bounces_two_level_threes_only_with_your_tamer() {
        let r = registry();
        for (tamer, count) in [(true, 2), (true, 1), (false, 2)] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(1, &["ST2-08"]));
            if tamer {
                g.players[0].battle.push(inst(2, &["ST2-12"]));
            }
            for j in 0..count {
                g.players[1].battle.push(inst(10 + j, &["ST1-03"]));
            }
            g.players[1].battle.push(inst(20, &["ST1-05"]));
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
                e.committed().players[1].hand.len(),
                if tamer { count as usize } else { 0 }
            );
            assert_eq!(
                e.committed().players[1].battle.len(),
                if tamer { 1 } else { count as usize + 1 }
            );
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn rule_alias_in_breeding_accepts_same_mode_zero_evolution() {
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
    fn q4174_two_level_fives_save_level_six_from_security_battle() {
        let r = registry();
        let mut g = board();
        g.players[0]
            .battle
            .push(inst(1, &["ST2-08", CARD.number, "ST2-11"]));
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
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(
            e.committed().players[0].battle.first().unwrap().stack(),
            &["ST2-11"]
        );
        assert_eq!(e.committed().players[0].trash.len(), 2);
        idle_restore(&e, &r);
    }
    #[test]
    fn effect_deletion_and_insufficient_pair_do_not_save_host() {
        let r = registry();
        for effect in [false, true] {
            let mut g = board();
            g.players[0].battle.push(if effect {
                inst(1, &["ST2-08", CARD.number, "ST2-11"])
            } else {
                inst(1, &[CARD.number, "ST2-11"])
            });
            let action = if effect {
                g.turn = 1;
                g.memory = -10;
                g.players[1].battle.push(inst(10, &["ST1-03"]));
                g.players[1].hand = vec!["ST1-16".into()];
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                }
            } else {
                g.players[1].security = vec!["ST1-11".into()];
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }
            };
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, action);
            finish(&mut e, &r, result);
            assert!(e.committed().players[0].battle.is_empty());
            assert_eq!(
                e.committed().players[0].trash.len(),
                if effect { 3 } else { 2 }
            );
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn wrong_host_name_cannot_pay_to_prevent_battle_deletion() {
        let r = registry();
        let mut g = board();
        g.players[0]
            .battle
            .push(inst(1, &["ST2-08", CARD.number, "ST2-10"]));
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
