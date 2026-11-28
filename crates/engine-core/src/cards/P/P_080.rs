//! P-080 Labramon（ラブラモン） — purple Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Vaccine / 獣型.
//! Digivolve: purple Lv.2, cost 0.
//! Effect: [On Play] If you have a purple Tamer, delete 1 of your opponent's level 3 Digimon.
//! 【登場時】紫の自分のテイマーがいるとき、Lv.3の相手のデジモン1体を消滅させる。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_080::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Purple))
    })
}
fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-080",
    name: "ラブラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] If you have a purple Tamer, delete 1 of your opponent's level 3 Digimon.",
            "【登場時】紫の自分のテイマーがいるとき、Lv.3の相手のデジモン1体を消滅させる。",
            "【登場時】場上存在我方紫色馴獸師時，消滅對方1隻Lv.3的數碼寶貝。",
            "【登场时】当我方的场上存在紫色驯兽师时，消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(has_tamer)),
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{
        act, board, finish, idle_restore, inst, recolor_own_tamer, registry,
    };
    #[test]
    fn purple_tamer_gate_and_level_boundary() {
        let r = registry();
        for (tamer, owner, deleted) in [
            ("BT2-090", 0, true),
            ("ST1-12", 0, false),
            ("BT2-090", 1, false),
        ] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[owner].battle.push(inst(2, &[tamer]));
            g.players[1]
                .battle
                .extend([inst(10, &["ST1-03"]), inst(11, &["ST1-05"])]);
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                !deleted
            );
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn no_tamer_keeps_the_level_three_target() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(10, &["ST1-03"]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        idle_restore(&e, &r);
    }
    #[test]
    fn duskmon_current_tamer_color_controls_the_real_on_play_effect() {
        let r = registry();
        for (tamer, color, qualified) in [
            ("BT2-090", Color::Red, false),
            ("P-062", Color::Purple, true),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(2, &[tamer]));

            let enemy = inst(20, &["ST1-03"]);
            g.players[1].battle.push(enemy);
            g.players[1].hand = vec!["BT18-078".into()];
            let mut e = Engine::new(g, &r);
            recolor_own_tamer(&mut e, &r, color);

            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });

            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 20),
                !qualified
            );
            idle_restore(&e, &r);
        }
    }
}
