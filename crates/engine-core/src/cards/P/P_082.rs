//! P-082 Kunemon（クネモン） — green Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Virus / 幼虫型.
//! Digivolve: green Lv.2, cost 0.
//! Effect: [On Play] If you have a green Tamer, suspend 1 of your opponent's Digimon.
//! 【登場時】緑の自分のテイマーがいるとき、相手のデジモン1体をレストさせる。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_082::*;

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
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-082",
    name: "クネモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::LARVA],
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
            "[On Play] If you have a green Tamer, suspend 1 of your opponent's Digimon.",
            "【登場時】緑の自分のテイマーがいるとき、相手のデジモン1体をレストさせる。",
            "【登場時】場上存在我方綠色馴獸師時，使對方1隻數碼寶貝休息。",
            "【登场时】当我方的场上存在绿色驯兽师时，将对方的1只数码宝贝转换为休息状态。",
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
    fn only_an_own_green_tamer_enables_suspension() {
        let r = registry();
        for t in [
            Some((0, "ST4-14")),
            None,
            Some((0, "ST1-12")),
            Some((1, "ST4-14")),
        ] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if let Some((owner, tamer)) = t {
                g.players[owner].battle.push(inst(2, &[tamer]));
            }
            g.players[1].battle.push(inst(10, &["ST1-05"]));
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                t == Some((0, "ST4-14"))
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

            let enemy = inst(20, &["ST1-05"]);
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
                    .find(|instance| instance.iid == 20)
                    .unwrap()
                    .suspended,
                qualified
            );
            idle_restore(&e, &r);
        }
    }
}
