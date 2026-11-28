//! P-143 Drimogemon / ドリモゲモン — Digimon / Green / Lv.4 / DP5000 / play5.
//! Mature form: 成熟期; attribute: データ種; trait: 獣型.
//! Digivolve: Green Lv.3, cost2.
//! [効果] 【自分のターン終了時】[ターンに1回]このデジモンを空いている自分の育成エリアに移動できる。
//! [進化元効果] ≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）
//! Q4250–4258: moving to breeding retains sources, orientation, granted effects and spent uses; breeding is not an attack target.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_143::MOVE_GATE;

fn move_to_breeding(ctx: &ActivationCtx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.game.can_move_to_breeding(ctx.registry, &iid) || !ctx.activation_gate(&MOVE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::MoveBattleInstanceToBreeding {
        iid,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-143",
    name: "ドリモゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[crate::TypeTrait::BEAST],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "move-breeding",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] You may move this Digimon to an empty space in your breeding area.",
                "【自分のターン終了時】[ターンに1回]このデジモンを空いている自分の育成エリアに移動できる。",
                "【我方回合結束時】［每回合1次］可將此數碼寶貝移動至我方育成區空位。",
                "【我方的回合结束时】[每回合1次]可以将此数码宝贝移动到我方空闲的养成区中。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs any security checks it normally would.)",
                "≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）",
                "《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）",
                "《贯通》（当此数码宝贝进行攻击的战斗中对方数码宝贝被消灭时，在攻击结束前进行判定）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: move_to_breeding,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].deck = vec!["ST18-03".into(); 8];
        g.players[1].deck = vec!["ST18-03".into(); 8];
        let mut mover = Instance::new(1, vec!["ST18-01".into(), "ST18-03".into(), "P-143".into()]);
        mover.suspended = true;
        g.players[0].battle.push(mover);
        g.next_iid = 10;
        g
    }

    #[test]
    fn end_turn_moves_the_same_suspended_stack_and_save_resumes_the_gate() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut e = Engine::new(game(), &reg);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        let save = serde_json::to_string(&e.snapshot()).unwrap();
        let continuation = serde_json::from_str(&save).unwrap();
        let mut restored = Engine::restore(continuation, &reg);
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(restored.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(e.committed() == restored.committed());
        let moved = &e.committed().players[0].breeding[0];
        assert_eq!(moved.iid, 1);
        assert_eq!(moved.stack(), vec!["ST18-01", "ST18-03", "P-143"]);
        assert!(moved.suspended);
        assert!(e.committed().players[0].battle.is_empty());
        assert!(e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::Moved {
                from: Zone::BattleArea,
                to: Zone::Breeding,
                ..
            }
        )));
    }

    #[test]
    fn decline_and_occupied_breeding_keep_the_stack_in_battle() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut e = Engine::new(game(), &reg);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert!(e.committed().players[0].breeding.is_empty());
        let mut g = game();
        g.players[0]
            .breeding
            .push(Instance::new(2, vec!["ST18-01".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().players[0].breeding[0].iid, 2);
        assert_eq!(e.committed().players[0].battle[0].iid, 1);
    }

    #[test]
    fn inherited_piercing_checks_security_after_a_won_battle() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = game();
        g.players[0].battle[0] = Instance::new(1, vec!["P-143".into(), "ST18-11".into()]);
        let mut target = Instance::new(2, vec!["ST1-03".into()]);
        target.suspended = true;
        g.players[1].battle.push(target);
        g.players[1].security = vec![SecCard::down("ST1-03".into()); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().players[1].security.len(), 2);
    }
    #[test]
    fn phantom_pain_pending_is_cancelled_when_the_move_resolves_first() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = game();
        let mover = g.players[0].battle.pop().unwrap();
        g.players[1].battle.push(mover);
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["ST16-03".into()]));
        g.players[0].hand = vec!["EX6-070".into()];
        g.memory = 10;
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        assert!(
            e.committed().players[1].battle[0]
                .installed()
                .iter()
                .any(|i| i.source == "EX6-070")
        );
        act_scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().turn, 1);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            e.decision().unwrap().kind.selection_kind()
        else {
            panic!("expected simultaneous end effects");
        };
        let index = options
            .iter()
            .position(|p| p.effect_ref.as_ref().is_some_and(|r| r.card == "P-143"))
            .unwrap();
        let mut result = e.answer_choice(Answer::Number(index as i32));
        if result == StepResult::AwaitDecision {
            result = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(e.committed().players[1].breeding[0].iid, 1);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Deleted { card, .. } if card.iid == Some(1)))
        );
    }
    #[test]
    fn public_move_preserves_clone_and_saved_pause_views_for_both_seats() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut engine = Engine::new(game(), &registry);
        assert_eq!(
            crate::state_selection_test_support::input(&mut engine, &registry, Ok(Action::Pass)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            crate::state_selection_test_support::answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::Idle
        );
        let moved = &engine.committed().players[0].breeding[0];
        assert_eq!(moved.iid, 1);
        assert!(moved.suspended);
        assert_eq!(moved.stack(), vec!["ST18-01", "ST18-03", "P-143"]);
        for seat in [0, 1] {
            assert!(engine.completed_steps().iter().any(|step| {
                !step
                    .events
                    .project(crate::EventViewer::Seat(seat))
                    .is_empty()
            }));
        }
    }
}
