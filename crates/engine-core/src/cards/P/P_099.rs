//! P-099 Etemon（エテモン） — yellow, black Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Virus / パペット型.
//! Digivolve: yellow/black Lv.4, cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Sukamon] in name
//! [On Play][When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [特殊進化] 〔進化〕『名称に「スカモン」を含むLv.4』から3
//! 【登場時】【進化時】相手のデジモン1体を≪退化1≫。
//! Inherited: [On Deletion] You may play 1 yellow or black Digimon card with a play cost of 3 or less from your hand without paying the cost.
//! 【消滅時】自分の手札から、黄か黒の登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_099::*;

fn de_digivolve(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]))
}
fn small_yellow_black(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.play_cost().at_most(3)
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Yellow | Color::Black))
}

pub static CARD: CardDef = CardDef {
    number: "P-099",
    name: "エテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::PUPPET],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            name: Some("スカモン"),
            cost: 3,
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
                "[On Play][When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 yellow or black Digimon card with a play cost of 3 or less from your hand without paying the cost.",
                "【消滅時】自分の手札から、黄か黒の登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張黃色或黑色登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张登场费用不高于3的黄色或黑色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_digivolve(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Hand],
                        small_yellow_black,
                        &PLAY_GATE,
                    )
                },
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
    fn on_play_de_digivolves_one_card_and_stops_at_level_three() {
        let r = registry();
        for stack in [&["ST1-03", "ST1-05"][..], &["ST1-03"][..]] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[1].battle.push(inst(10, stack));
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .stack(),
                &["ST1-03"]
            );
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn special_sukamon_evolution_costs_three_and_triggers_de_digivolve() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(1, &["BT11-040"]));
        g.players[1].battle.push(inst(10, &["ST1-03", "ST1-05"]));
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
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack(),
            &["ST1-03"]
        );
        idle_restore(&e, &r);
    }
    #[test]
    fn inherited_deletion_plays_only_small_yellow_or_black_from_hand() {
        let r = registry();
        for (hand, plays) in [
            ("ST3-04", true),
            ("ST5-03", true),
            ("ST4-03", false),
            ("ST3-07", false),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].hand = vec![hand.into()];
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
            assert_eq!(e.committed().players[0].hand.is_empty(), plays);
            assert_eq!(e.committed().memory, -2);
            idle_restore(&e, &r);
        }
    }
    static COLOR_CONTROL: CardDef = CardDef {
        number: "T-P099-COLOR-CONTROL",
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
        for source in ["ST3-05", "ST5-07"] {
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
            .extend([inst(1, &["ST3-05"]), inst(2, &[COLOR_CONTROL.number])]);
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
