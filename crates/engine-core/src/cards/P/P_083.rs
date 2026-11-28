//! P-083 Floramon（フローラモン） — green Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Data / 植物型.
//! Digivolve: green Lv.2, cost 0.
//! Effect: [On Play] If you have a green Tamer, 1 of your opponent's Digimon can't unsuspend until the end of their turn.
//! 【登場時】緑の自分のテイマーがいるとき、次の相手のターン終了まで、相手のデジモン1体はアクティブにならない。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_083::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Green))
    })
}
fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Unsuspend,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-083",
    name: "フローラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::VEGETATION],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
            "[On Play] If you have a green Tamer, 1 of your opponent's Digimon can't unsuspend until the end of their turn.",
            "【登場時】緑の自分のテイマーがいるとき、次の相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
            "【登場時】場上存在我方綠色馴獸師時，在下一個對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
            "【登场时】当我方的场上存在绿色驯兽师时，直到下个对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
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
    fn unsuspend_lock_spans_opponent_turn_and_expires() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(2, &["ST4-14"]));
        let mut target = inst(10, &["ST1-05"]);
        target.suspended = true;
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
        idle_restore(&e, &r);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        idle_restore(&e, &r);
    }
    #[test]
    fn wrong_controller_or_color_and_absent_tamer_do_not_lock() {
        let r = registry();
        for t in [None, Some((0, "ST1-12")), Some((1, "ST4-14"))] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if let Some((owner, tamer)) = t {
                g.players[owner].battle.push(inst(2, &[tamer]));
            }
            let mut target = inst(10, &["ST1-05"]);
            target.suspended = true;
            g.players[1].battle.push(target);
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            let result = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, result);
            assert!(
                !e.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended
            );
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn duskmon_current_tamer_color_controls_the_real_on_play_effect() {
        let r = registry();
        for (tamer, color, qualified) in [
            ("ST4-14", Color::Purple, false),
            ("P-062", Color::Green, true),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(2, &[tamer]));

            let mut enemy = inst(20, &["ST1-05"]);
            enemy.suspended = true;
            g.players[1].battle.push(enemy);
            g.players[1].hand = vec!["BT18-078".into()];
            let mut e = Engine::new(g, &r);
            recolor_own_tamer(&mut e, &r, color);

            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });

            finish(&mut e, &r, result);
            let result = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 20)
                    .unwrap()
                    .suspended,
                qualified
            );
            idle_restore(&e, &r);
        }
    }
}
