//! P-100 Kuwagamon（クワガーモン） — green Digimon, Lv.4, DP 4000, play cost 4.
//! Champion / Virus / 昆虫型.
//! Digivolve: green Lv.3, cost 2.
//! Effect: [On Play][When Digivolving] 1 of your opponent's Digimon or Tamers can't unsuspend until the end of their turn.
//! 【登場時】【進化時】次の相手のターン終了まで、相手のデジモンかテイマー1体はアクティブにならない。
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! 【自分のターン】このデジモンをDP+2000。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_100::*;

fn lock(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .game
        .battle(1 - ctx.controller)
        .filter_map(|inst| {
            let iid = inst.iid();
            ctx.game
                .live_top(ctx.registry, &iid)
                .filter(|d| d.is_digimon() || d.is_tamer())
                .map(|_| iid)
        })
        .collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &LOCK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Unsuspend,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-100",
    name: "クワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Champion,
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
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
                "[On Play][When Digivolving] 1 of your opponent's Digimon or Tamers can't unsuspend until the end of their turn.",
                "【登場時】【進化時】次の相手のターン終了まで、相手のデジモンかテイマー1体はアクティブにならない。",
                "【登場時】【進化時】在下一個對方回合結束前，對方1隻數碼寶貝或馴獸師無法為活動狀態。",
                "【登场时】【进化时】直到下个对方的回合结束为止，对方的1只数码宝贝或1张驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnPlayOrDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| lock(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, board, finish, idle_restore, inst, registry};
    #[test]
    fn on_play_can_lock_a_tamer_and_lock_expires() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        let mut t = inst(10, &["ST1-12"]);
        t.suspended = true;
        g.players[1].battle.push(t);
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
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
    fn when_digivolving_locks_a_digimon() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(1, &["ST4-03"]));
        let mut t = inst(10, &["ST1-05"]);
        t.suspended = true;
        g.players[1].battle.push(t);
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
        assert_eq!(e.committed().memory, 8);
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
        idle_restore(&e, &r);
    }
    #[test]
    fn inherited_dp_changes_the_actual_battle_only_on_your_turn() {
        let r = registry();
        for inherited in [true, false] {
            let mut g = board();
            g.players[0].battle.push(if inherited {
                inst(1, &[CARD.number, "ST4-09"])
            } else {
                inst(1, &["ST4-09"])
            });
            let mut enemy = inst(10, &["ST1-05", "BT2-016"]);
            enemy.suspended = true;
            g.players[1].battle.push(enemy);
            let mut e = Engine::new(g, &r);
            assert_eq!(
                crate::effective_dp(e.committed(), &r, 1),
                if inherited { 9000 } else { 7000 }
            );
            let mut other = e.committed().clone();
            other.turn = 1;
            assert_eq!(crate::effective_dp(&other, &r, 1), 7000);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[0].battle.is_empty(), !inherited);
            assert_eq!(e.committed().players[1].battle.is_empty(), inherited);
            idle_restore(&e, &r);
        }
    }
}
