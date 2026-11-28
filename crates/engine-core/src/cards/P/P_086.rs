//! P-086 Syakomon（シャコモン） — blue Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Virus / 甲殻類型.
//! Digivolve: blue Lv.2, cost 0.
//! Effect: [On Play] If you have a blue Tamer, 1 of your Digimon can't be attacked until the end of your opponent's turn.
//! 【登場時】青の自分のテイマーがいるとき、次の相手のターン終了まで、自分のデジモン1体はアタックされない。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_086::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Blue))
    })
}
fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![iid],
        immunity: Immunity::BeingAttacked,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-086",
    name: "シャコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::CRUSTACEAN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
            "[On Play] If you have a blue Tamer, 1 of your Digimon can't be attacked until the end of your opponent's turn.",
            "【登場時】青の自分のテイマーがいるとき、次の相手のターン終了まで、自分のデジモン1体はアタックされない。",
            "【登場時】場上存在我方藍色馴獸師時，在下一個對方回合結束前，我方1隻數碼寶貝不會遭到攻擊。",
            "【登场时】当我方的场上存在蓝色驯兽师时，直到下个对方的回合结束为止，我方的1只数码宝贝不会被攻击。",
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
        act, answer, board, finish, idle_restore, inst, recolor_own_tamer, registry,
    };
    #[test]
    fn protected_digimon_cannot_be_attacked_then_permission_returns() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(2, &["ST2-12"]));
        let mut target = inst(3, &["ST1-05"]);
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[1].battle.push(inst(10, &["ST1-05"]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(result, StepResult::AwaitDecision);
        let result = answer(&mut e, &r, Answer::Iids(vec![3]));
        finish(&mut e, &r, result);
        idle_restore(&e, &r);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let attack = Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(3),
        };
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&attack)
        );
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&attack)
        );
        idle_restore(&e, &r);
    }
    #[test]
    fn no_own_blue_tamer_does_not_protect() {
        let r = registry();
        for t in [None, Some((0, "ST1-12")), Some((1, "ST2-12"))] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if let Some((owner, tamer)) = t {
                g.players[owner].battle.push(inst(2, &[tamer]));
            }
            let mut target = inst(3, &["ST1-05"]);
            target.suspended = true;
            g.players[0].battle.push(target);
            g.players[1].battle.push(inst(10, &["ST1-05"]));
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            let result = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, result);
            assert!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Digimon(3)
                    })
            );
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn duskmon_current_tamer_color_controls_the_real_on_play_effect() {
        let r = registry();
        for (tamer, color, qualified) in [
            ("ST2-12", Color::Purple, false),
            ("P-062", Color::Blue, true),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(2, &[tamer]));
            let mut ally = inst(3, &["ST1-05"]);
            ally.suspended = true;
            g.players[0].battle.push(ally);

            let enemy = inst(20, &["ST1-05"]);
            g.players[1].battle.push(enemy);
            g.players[1].hand = vec!["BT18-078".into()];
            let mut e = Engine::new(g, &r);
            recolor_own_tamer(&mut e, &r, color);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 3,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, result);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            let result = if e.decision().is_some() {
                answer(&mut e, &r, Answer::Iids(vec![3]))
            } else {
                result
            };
            finish(&mut e, &r, result);
            let result = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, result);
            let attack = Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(3),
            };
            assert_eq!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&attack),
                !qualified
            );
            idle_restore(&e, &r);
        }
    }
}
