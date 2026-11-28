//! P-076 Deltamon（デルタモン） — black, red Digimon, Lv.4, DP 6000, play cost 5.
//! Champion / Virus / 合成型.
//! Digivolve: black/red Lv.3, cost 3.
//! Effect: [Your Turn] When this Digimon would digivolve into a card with 2 colors or [Composite] in its traits, reduce the digivolution cost by 2.
//! 【自分のターン】このデジモンが特徴に「合成型」を持つか、2色のカードに進化するとき、支払う進化コスト-2。
//! Inherited: [When Attacking] For each of this Digimon’s colors, delete 1 of your opponent's Digimon with 3000 DP or less.
//! 【アタック時】このデジモンの色1色ごとに、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_076::*;

fn delete_for_colors(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(top) = top_card_def(ctx.game, ctx.registry, &me) else {
        return Ok(Outcome::Nothing);
    };
    let filter = Filter::opponent_digimon()
        .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus()));
    let need = top
        .color_count()
        .min(ctx.all_digimons(filter.clone()).len())
        .min(usize::from(u8::MAX)) as u8;
    let targets = ctx.pick_digimons_prompt(filter, need, need, &DELETE_PICK)?;
    Ok(ops_or_nothing(Simultaneous::Delete { targets }.into_ops()))
}

pub static CARD: CardDef = CardDef {
    number: "P-076",
    name: "デルタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    form: Form::Champion,
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::COMPOSITE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 2,
        applies: |d| {
            d.color_count() == 2 || crate::card_query::catalog::p_076::COMPOSITE.matches(&d)
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::DigivolveCostMod(0)],
            id: "main-1",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon would digivolve into a card with 2 colors or [Composite] in its traits, reduce the digivolution cost by 2.",
                "【自分のターン】このデジモンが特徴に「合成型」を持つか、2色のカードに進化するとき、支払う進化コスト-2。",
                "【我方回合】此數碼寶貝進化成擁有「合成型」特徵，或2色的卡片時，耗費進化消耗值-2。",
                "【我方的回合】当此数码宝贝将要进化成拥有“合成型”特征或2色的卡牌时，需支付的进化费用-2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[0],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] For each of this Digimon’s colors, delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】このデジモンの色1色ごとに、DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】此數碼寶貝每有1種顏色，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】此数码宝贝每有1种颜色，消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_for_colors(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, board, finish, idle_restore, inst, registry};
    #[test]
    fn two_colors_or_composite_reduce_only_this_sources_cost_by_two() {
        let r = registry();
        for (target, paid) in [("BT8-067", 2), ("BT8-084", 2), ("ST1-09", 3)] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number]));
            g.players[0].hand = vec![target.into()];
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
            assert_eq!(e.committed().memory, 10 - paid);
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .first()
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(target)
            );
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn reduction_does_not_apply_to_another_source() {
        let r = registry();
        let mut g = board();
        g.players[0]
            .battle
            .extend([inst(1, &[CARD.number]), inst(2, &["ST1-05"])]);
        g.players[0].hand = vec!["BT8-067".into()];
        let mut e = Engine::new(g, &r);
        let result = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(e.committed().memory, 6);
        idle_restore(&e, &r);
    }
    #[test]
    fn inherited_deletion_counts_carriers_colors_and_respects_dp_cap() {
        let r = registry();
        for (top, count) in [("BT8-067", 2), ("ST1-09", 1)] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number, top]));
            g.players[1].battle.extend([
                inst(10, &["ST1-03"]),
                inst(11, &["ST1-03"]),
                inst(12, &["ST1-05"]),
            ]);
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
            assert_eq!(e.committed().players[1].battle.len(), 3 - count);
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 12));
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn printed_top_does_not_have_the_inherited_attack_deletion() {
        let r = registry();
        let mut g = board();
        g.players[0].battle.push(inst(1, &[CARD.number]));
        g.players[1].battle.push(inst(10, &["ST1-03"]));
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
        assert_eq!(e.committed().players[1].battle.len(), 1);
        idle_restore(&e, &r);
    }
    static OTHER_TURN_EVOLVE: CardDef = CardDef {
        number: "T-P076-OTHER-TURN",
        name: "Effect evolution fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                        controller: 0,
                        target: ctx.game.test_reference(1),
                        hand_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::test_respect(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn opponent_turn_effect_evolution_pays_full_cost() {
        let mut cards = crate::cards::all_cards();
        cards.push(&OTHER_TURN_EVOLVE);
        let r = Registry::new(cards);
        let mut g = board();
        g.turn = 1;
        g.memory = -3;
        g.players[0].hand = vec!["BT8-067".into()];
        g.players[0].battle.push(inst(1, &[CARD.number]));
        g.players[1]
            .battle
            .push(inst(10, &[OTHER_TURN_EVOLVE.number]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::ActivateMain { iid: 10 });
        finish(&mut e, &r, result);
        assert_eq!(
            e.committed().players[0]
                .battle
                .first()
                .unwrap()
                .stack_top()
                .map(String::as_str),
            Some("BT8-067")
        );
        assert_eq!(e.committed().memory, -7);
        idle_restore(&e, &r);
    }
    static COLOR_CONTROL: CardDef = CardDef {
        number: "T-P076-COLOR-CONTROL",
        name: "Color control fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::OverrideCardInfo {
                        targets: vec![ctx.game.test_reference(1)],
                        name: None,
                        colors: vec![Color::Blue],
                        base_dp: None,
                        duration: Duration::ThisTurn,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn ordinary_color_requirements_are_or_and_read_current_colors() {
        let r = registry();
        for source in ["ST5-03", "ST1-03"] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[source]));
            g.players[0].hand = vec![CARD.number.into()];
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
            assert_eq!(e.committed().memory, 7);
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .first()
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            idle_restore(&e, &r);
        }
        let mut g = board();
        g.players[0].battle.push(inst(1, &["ST2-03"]));
        g.players[0].hand = vec![CARD.number.into()];
        let e = Engine::new(g, &r);
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
        let mut cards = crate::cards::all_cards();
        cards.push(&COLOR_CONTROL);
        let r = Registry::new(cards);
        let mut g = board();
        g.players[0]
            .battle
            .extend([inst(1, &["ST5-03"]), inst(2, &[COLOR_CONTROL.number])]);
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let evolution = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&evolution)
        );
        let result = act(&mut e, &r, Action::ActivateMain { iid: 2 });
        finish(&mut e, &r, result);
        assert_eq!(
            crate::effective_colors(e.committed(), &r, 1),
            vec![Color::Blue]
        );
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&evolution)
        );
        idle_restore(&e, &r);
    }
}
