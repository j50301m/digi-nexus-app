//! P-098 Seadramon（シードラモン） — blue Digimon, Lv.4, DP 5000, play cost 5.
//! Champion / Data / 水棲型.
//! Digivolve: blue Lv.3, cost 2.
//! Effect: [On Play][When Digivolving] 1 of your blue Digimon can't be deleted in battle until the end of your opponent's turn.
//! 【登場時】【進化時】次の相手のターン終了まで、青の自分のデジモン1体はバトルでは消滅しない。
//! Inherited: [Your Turn][Once Per Turn] When one of your effects plays another Digimon, 1 of your blue Digimon gains ＜Rush＞ for the turn.
//! 【自分のターン】[ターンに1回]他の自分のデジモンが効果で登場したとき、このターンの間、青の自分のデジモン1体は≪速攻≫を得る。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_098::*;

fn protect(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::your_digimon().color(Color::Blue),
        false,
        &PROTECT_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![iid],
        immunity: Immunity::DeletionInBattle,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}
fn other_played_by_effect(ctx: &Ctx) -> bool {
    ctx.self_iid.as_ref().is_some_and(|me| {
        ctx.event.digimon_plays().any(|play| {
            let f = play.receipt();
            f.player == ctx.controller && f.by_effect && &f.iid != me
        })
    })
}
fn grant_rush(ctx: &Ctx) -> RunResult {
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::your_digimon().color(Color::Blue), false, &RUSH_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-098",
    name: "シードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Champion,
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::AQUATIC],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
                "[On Play][When Digivolving] 1 of your blue Digimon can't be deleted in battle until the end of your opponent's turn.",
                "【登場時】【進化時】次の相手のターン終了まで、青の自分のデジモン1体はバトルでは消滅しない。",
                "【登場時】【進化時】在下一個對方回合結束前，我方1隻藍色數碼寶貝對戰不會消滅。",
                "【登场时】【进化时】直到下个对方的回合结束为止，我方的1只蓝色数码宝贝在战斗中不会被消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects plays another Digimon, 1 of your blue Digimon gains ＜Rush＞ for the turn.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが効果で登場したとき、このターンの間、青の自分のデジモン1体は≪速攻≫を得る。",
                "【我方回合】［每回合1次］我方其他數碼寶貝因效果登場時，在這個回合，我方1隻藍色數碼寶貝獲得《速攻》。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝通过效果登场时，本回合中，我方的1只蓝色数码宝贝获得≪速攻≫效果。",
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
                run: |ctx| protect(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(other_played_by_effect)),
                run: |ctx| grant_rush(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, answer, board, finish, idle_restore, inst, registry};
    static PLAY_DRIVER: CardDef = CardDef {
        number: "T-P098-PLAY",
        name: "Effect play fixture",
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
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn with_driver() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.push(&PLAY_DRIVER);
        Registry::new(cards)
    }
    #[test]
    fn on_play_protection_saves_a_blue_digimon_from_a_lost_battle() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        let mut blue = inst(3, &["ST2-03"]);
        blue.suspended = true;
        g.players[0].battle.extend([blue, inst(4, &["ST1-03"])]);
        g.players[1].battle.push(inst(10, &["ST1-05"]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(result, StepResult::AwaitDecision);
        assert!(
            matches!(e.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon{options,..} if options.contains(&3) && !options.contains(&4))
        );
        let result = answer(&mut e, &r, Answer::Iids(vec![3]));
        finish(&mut e, &r, result);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(3),
            },
        );
        finish(&mut e, &r, result);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 3));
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
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 3));
        idle_restore(&e, &r);
    }
    #[test]
    fn q4185_when_digivolving_protection_also_saves_from_security_battle() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(1, &["ST2-03"]));
        g.players[1].security = vec!["ST1-11".into()];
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
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(e.committed().players[1].security.is_empty());
        idle_restore(&e, &r);
    }
    #[test]
    fn inherited_rush_needs_effect_play_and_is_once_per_turn() {
        let r = with_driver();
        let mut g = board();
        g.players[0].hand = vec!["ST2-03".into(), "ST2-03".into()];
        g.players[0].battle.extend([
            inst(1, &[CARD.number, "ST2-08"]),
            inst(2, &[PLAY_DRIVER.number]),
        ]);
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::ActivateMain { iid: 2 });
        assert_eq!(result, StepResult::AwaitDecision);
        let first = e.game().players[0]
            .battle
            .iter()
            .find(|i| i.entered_by_effect && i.iid != 1)
            .unwrap()
            .iid;
        let result = answer(&mut e, &r, Answer::Iids(vec![first]));
        finish(&mut e, &r, result);
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&Action::Attack {
                    attacker: first,
                    target: crate::AttackTargetData::Player
                })
        );
        idle_restore(&e, &r);
        let result = act(&mut e, &r, Action::ActivateMain { iid: 2 });
        finish(&mut e, &r, result);
        let second = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.entered_by_effect && i.iid != 1 && i.iid != first)
            .unwrap()
            .iid;
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&Action::Attack {
                    attacker: second,
                    target: crate::AttackTargetData::Player
                })
        );
        idle_restore(&e, &r);
    }
    #[test]
    fn q4184_normal_play_and_top_location_do_not_grant_rush() {
        let r = registry();
        for inherited in [true, false] {
            let mut g = board();
            g.players[0].hand = vec!["ST2-03".into()];
            g.players[0].battle.push(if inherited {
                inst(1, &[CARD.number, "ST2-08"])
            } else {
                inst(1, &[CARD.number])
            });
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            let played = e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid != 1)
                .unwrap()
                .iid;
            assert!(
                !crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&Action::Attack {
                        attacker: played,
                        target: crate::AttackTargetData::Player
                    })
            );
            idle_restore(&e, &r);
        }
    }
}
