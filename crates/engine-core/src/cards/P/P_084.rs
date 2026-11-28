//! P-084 Lopmon（ロップモン） — yellow Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Data / 獣型.
//! Digivolve: yellow Lv.2, cost 0.
//! Effect: [On Play] If you have a yellow Tamer, 1 of your opponent's Digimon gets ＜Security A. -1＞ until the end of their turn. (This Digimon checks 1 fewer security card.)
//! 【登場時】黄の自分のテイマーがいるとき、次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_084::*;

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
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::SecurityAttack(-1),
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-084",
    name: "ロップモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::BEAST],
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
            "[On Play] If you have a yellow Tamer, 1 of your opponent's Digimon gets ＜Security A. -1＞ until the end of their turn. (This Digimon checks 1 fewer security card.)",
            "【登場時】黄の自分のテイマーがいるとき、次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
            "【登場時】場上存在我方黃色馴獸師時，在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。",
            "【登场时】当我方的场上存在黄色驯兽师时，直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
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
    fn fewer_checks_on_opponent_turn_and_expiration() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(2, &["ST3-12"]));
        g.players[1].battle.push(inst(10, &["ST1-05"]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
        idle_restore(&e, &r);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(e.committed().players[0].security.len(), 5);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(e.committed().players[0].security.len(), 4);
        idle_restore(&e, &r);
    }
    #[test]
    fn no_matching_tamer_keeps_one_security_check() {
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
            let result = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, result);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[0].security.len(), 4);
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
            let result = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, result);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[0].security.len(),
                if qualified { 5 } else { 4 }
            );
            idle_restore(&e, &r);
        }
    }
}
