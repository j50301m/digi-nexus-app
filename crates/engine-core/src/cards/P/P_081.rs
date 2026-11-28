//! P-081 Falcomon（ファルコモン） — yellow Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Vaccine / 鳥型.
//! Digivolve: yellow Lv.2, cost 0.
//! Effect: [On Play] If you have a yellow Tamer, 1 of your opponent's Digimon gets -2000 DP until the end of their turn.
//! 【登場時】黄の自分のテイマーがいるとき、次の相手のターン終了まで、相手のデジモン1体をDP-2000。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_081::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
    })
}
fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -2000,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-081",
    name: "ファルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::AVIAN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
            "[On Play] If you have a yellow Tamer, 1 of your opponent's Digimon gets -2000 DP until the end of their turn.",
            "【登場時】黄の自分のテイマーがいるとき、次の相手のターン終了まで、相手のデジモン1体をDP-2000。",
            "【登場時】場上存在我方黃色馴獸師時，在下一個對方回合結束前，對方1隻數碼寶貝的DP值-2000。",
            "【登场时】当我方的场上存在黄色驯兽师时，直到下个对方的回合结束为止，对方1只数码宝贝的DP-2000。",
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
    fn dp_reduction_last_through_opponents_turn_then_expires() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(2, &["ST3-12"]));
        g.players[1].battle.push(inst(10, &["ST1-05"]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
        assert_eq!(crate::effective_dp(e.committed(), &r, 10), 3000);
        idle_restore(&e, &r);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        assert_eq!(e.committed().turn, 1);
        assert_eq!(crate::effective_dp(e.committed(), &r, 10), 3000);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        assert_eq!(crate::effective_dp(e.committed(), &r, 10), 5000);
        idle_restore(&e, &r);
    }
    #[test]
    fn wrong_color_opponent_tamer_and_absent_tamer_do_not_reduce_dp() {
        let r = registry();
        for t in [None, Some((0, "ST1-12")), Some((1, "ST3-12"))] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if let Some((owner, tamer)) = t {
                g.players[owner].battle.push(inst(2, &[tamer]));
            }
            g.players[1].battle.push(inst(10, &["ST1-05"]));
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            assert_eq!(crate::effective_dp(e.committed(), &r, 10), 5000);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn duskmon_current_tamer_color_controls_the_real_on_play_effect() {
        let r = registry();
        for (tamer, color, qualified) in [
            ("ST3-12", Color::Purple, false),
            ("P-062", Color::Yellow, true),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(2, &[tamer]));

            let enemy = inst(20, &["ST1-05"]);
            g.players[1].battle.push(enemy);
            g.players[1].hand = vec!["BT18-078".into()];
            let mut e = Engine::new(g, &r);
            recolor_own_tamer(&mut e, &r, color);

            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });

            finish(&mut e, &r, result);
            assert_eq!(
                crate::effective_dp(e.committed(), &r, 20),
                if qualified { 3000 } else { 5000 }
            );
            idle_restore(&e, &r);
        }
    }
}
