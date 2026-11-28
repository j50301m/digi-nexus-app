//! P-102 SkullGreymon（スカルグレイモン） — purple, red Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Virus / アンデッド型.
//! Digivolve: purple/red Lv.4, cost 4.
//! Effect: [On Play][When Digivolving] By deleting 1 of your Digimon, delete 2 of your opponent's Digimon with 5000 DP or less.[On Deletion] You may play 1 purple or red level 3 Digimon card from your trash without paying the cost.
//! 【登場時】【進化時】自分のデジモン1体を消滅させることで、DP5000以下の相手のデジモン2体を消滅させる。【消滅時】自分のトラッシュから、紫か赤のLv.3のデジモンカード1枚をコストを支払わずに登場できる。
//! Inherited: [On Deletion] You may play 1 purple or red level 3 Digimon card from your trash without paying the cost.
//! 【消滅時】自分のトラッシュから、紫か赤のLv.3のデジモンカード1枚をコストを支払わずに登場できる。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_102::*;

fn small_purple_red(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().equal_to(3)
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Purple | Color::Red))
}
fn recur(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], small_purple_red, &PLAY_GATE)
}
static DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        read: None,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let filter = Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus()));
        let need = ctx.all_digimons(filter.clone()).len().min(2) as u8;
        let targets = ctx.pick_digimons_prompt(filter, need, need, &TARGET_PICK)?;
        Ok(ops_or_nothing(Simultaneous::Delete { targets }.into_ops()))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-102",
    name: "スカルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::UNDEAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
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
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By deleting 1 of your Digimon, delete 2 of your opponent's Digimon with 5000 DP or less.",
                "【登場時】【進化時】自分のデジモン1体を消滅させることで、DP5000以下の相手のデジモン2体を消滅させる。",
                "【登場時】【進化時】消滅我方1隻數碼寶貝，並消滅對方2隻DP值5000以下的數碼寶貝。",
                "【登场时】【进化时】可消灭我方的1只数码宝贝，并消灭对方2只DP不高于5000的数码宝贝。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 purple or red level 3 Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、紫か赤のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張紫色或紅色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色或红色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 purple or red level 3 Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、紫か赤のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張紫色或紅色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色或红色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlayOrDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: recur,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: recur,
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
    fn q4187_self_deletion_pays_cost_then_deletes_two_and_recurs() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec!["ST1-03".into()];
        g.players[1].battle.extend([
            inst(10, &["ST1-03"]),
            inst(11, &["ST1-05"]),
            inst(12, &["ST1-07"]),
        ]);
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.committed().players[1].battle.first().unwrap().iid, 12);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(
            e.committed().players[0]
                .battle
                .first()
                .unwrap()
                .stack_top()
                .map(String::as_str),
            Some("ST1-03")
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
        assert_eq!(e.committed().memory, 3);
        idle_restore(&e, &r);
    }
    #[test]
    fn declining_the_cost_keeps_self_and_enemy() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(10, &["ST1-03"]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(result, StepResult::AwaitDecision);
        let result = answer(&mut e, &r, Answer::Optional(None));
        finish(&mut e, &r, result);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert!(e.committed().players[0].trash.is_empty());
        idle_restore(&e, &r);
    }
    #[test]
    fn inherited_recurrence_reads_only_purple_or_red_level_three_trash() {
        let r = registry();
        for (trash, plays) in [
            ("ST1-03", true),
            ("ST6-03", true),
            ("ST2-03", false),
            ("BT6-074", false),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].trash = vec![trash.into()];
            g.players[0].hand = vec!["ST1-03".into()];
            g.players[0].battle.push(inst(1, &[CARD.number, "ST1-11"]));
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
            assert_eq!(e.committed().players[0].battle.len(), usize::from(plays));
            assert_eq!(e.committed().players[0].hand.len(), 1);
            assert_eq!(e.committed().memory, -2);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn when_digivolving_can_pay_with_another_ally_and_delete_available_one() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0]
            .battle
            .extend([inst(1, &["BT6-074"]), inst(2, &["ST1-03"])]);
        g.players[1].battle.push(inst(10, &["ST1-05"]));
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
        let result = answer(&mut e, &r, Answer::Iids(vec![2]));
        finish(&mut e, &r, result);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().players[0].battle.first().unwrap().iid, 1);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().memory, 6);
        idle_restore(&e, &r);
    }
    static COLOR_CONTROL: CardDef = CardDef {
        number: "T-P102-COLOR-CONTROL",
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
        for source in ["ST1-05", "BT6-074"] {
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
            assert_eq!(result, StepResult::AwaitDecision);
            let result = answer(&mut e, &r, Answer::Optional(None));
            finish(&mut e, &r, result);
            assert_eq!(e.committed().memory, 6);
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
        g.players[0].battle.push(inst(1, &["ST2-05"]));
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
            .extend([inst(1, &["ST1-05"]), inst(2, &[COLOR_CONTROL.number])]);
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
