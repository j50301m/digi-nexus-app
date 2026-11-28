//! EX11-074 Vortexdramon.
//! digimon; green; play cost 14; level 7; DP 14000.
//! Traits: Bird Dragon, Vortex Warriors, LIBERATOR.
//! Form: Mega. Attribute: Data.
//! Digivolve:
//! green Lv.6: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] While you have [Shoto Kazama], [GrandGalemon]: Cost 6
//! ＜Piercing＞ ＜Vortex＞ ＜Blocker＞[When Digivolving] [When Attacking] You may suspend 1 Digimon. If this effect suspended your Digimon, until your opponent's turn ends, their Digimon's effects don't affect this Digimon and it gets +6000 DP.[All Turns] [Once Per Turn] When any Digimon suspend, this Digimon may unsuspend. Then, this Digimon may battle 1 of your opponent's Digimon.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_074::BATTLE_PICK;
use crate::decision::prompt::catalog::ex11_074::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex11_074::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex11_074::UNSUSPEND_GATE;

fn has_shoto(c: &PersistentCtx) -> bool {
    c.game.battle(c.controller).any(|i| {
        top_card_def(c.game, c.registry, i.iid())
            .is_some_and(|d| d.matches_name(&crate::card_query::catalog::ex11_074::NAME_EXACT_1))
    })
}

/// `[When Digivolving]`/`[When Attacking]`: you may suspend 1 Digimon; if it suspended YOUR Digimon,
/// until the opponent's turn ends this Digimon is unaffected by their Digimon's effects and gets
/// +6000 DP.
fn suspend_then_ward(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q5948: either player's Digimon, regardless of orientation (§1-3-3).
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(target) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::Suspend {
                iid: target.clone(),
            }],
            move |ctx, applied| {
                // The ward depends on the actual suspend report, not the selected target.
                if !applied.took_effect(0)
                    || find_instance(ctx.game, target).map(|(p, _)| p) != Some(ctx.controller)
                {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![
                    Op::GrantImmunity {
                        targets: vec![me.clone()],
                        immunity: Immunity::OpponentDigimonEffects,
                        duration: Duration::UntilNextTurn,
                    },
                    Op::ModifyDp {
                        iid: me,
                        delta: 6000,
                        duration: Duration::UntilNextTurn,
                    },
                ]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][Once Per Turn]`: when any Digimon suspends, this Digimon may unsuspend, then may
/// battle 1 of the opponent's Digimon.
fn on_any_suspend_unsuspend_battle(ctx: &Ctx) -> RunResult {
    let Event::Suspended { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "This Digimon must be on the field" — a vanished self is a no-op.
    if crate::find_instance(ctx.game, &me).is_none() {
        return Ok(Outcome::Nothing);
    }
    let mut ops: Vec<Op> = Vec::new();
    // §1-3-3: optional processing remains selectable when this Digimon is already active.
    if ctx.pick_yesno_prompt(&UNSUSPEND_GATE)? {
        ops.push(Op::Unsuspend { iid: me.clone() });
    }
    // "Then, this Digimon MAY battle 1 of your opponent's Digimon" (Q5955 — a direct battle). Offered
    // regardless of whether we unsuspended (the two "may"s are independent); requires ≥1 opponent
    // Digimon.
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    if !opp.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(opp, 0, 1, &BATTLE_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::BattleByEffect {
            attacker: me,
            target,
            comparison: BattleComparison::Rules,
        });
    }
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-074",
    name: "ヴォルテクスドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(6),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_name: Some("グランゲイルモン"),
        cost: 6,
        condition: has_shoto,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    traits: &[
        crate::TypeTrait::BIRD_DRAGON,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    properties: &[Property::Piercing, Property::Vortex, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] You may suspend 1 Digimon. If this effect suspended your Digimon, until your opponent's turn ends, their Digimon's effects don't affect this Digimon and it gets +6000 DP.",
                "【進化時】【アタック時】デジモン1体をレストできる。この効果で自分のデジモンがレストしたなら、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けず、DP+6000。",
                "【進化時】【攻擊時】可使1隻數碼寶貝休息。若我方數碼寶貝因此效果休息，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響、DP值+6000。",
                "【进化时】【攻击时】可以将1只数码宝贝转换为休息状态。若通过此效果将我方的数码宝贝转换为休息状态，则直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响，且DP+6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon suspend, this Digimon may unsuspend. Then, this Digimon may battle 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]デジモンがレストしたとき、このデジモンをアクティブにできる。その後、このデジモンと相手のデジモン1体でバトルできる。",
                "【雙方回合】［每回合1次］數碼寶貝休息時，此數碼寶貝可置為活動狀態。之後，此數碼寶貝可以與對方1隻數碼寶貝進行戰鬥。",
                "【双方的回合】[每回合1次]当数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。此后，可以用此数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_ward(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_ward(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_suspend_unsuspend_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.6 source (the printed digivolve line).
    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A low-level source that must not qualify for either line.
    static SEED3: CardDef = CardDef {
        number: "T-SEED3",
        name: "Seed3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SHOTO: CardDef = CardDef {
        number: "T-SHOTO",
        name: "風真照人",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GRAND: CardDef = CardDef {
        number: "T-GRAND",
        name: "グランゲイルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static MYDIGI: CardDef = CardDef {
        number: "T-MY",
        name: "Mymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &GREEN6, &SEED3, &SHOTO, &GRAND, &MYDIGI, &OPP])
    }

    /// Digivolve Vortexdramon onto the Green Lv.6 (iid 1), with an unsuspended ally (iid 2) and an
    /// unsuspended opponent Digimon (iid 10) both available as suspend targets. Returns the board.
    fn digivolve_and_suspend(script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G6"], false));
        g.players[0].battle.push(inst(2, &["T-MY"], false));
        g.players[0].hand = vec!["EX11-074".into()];
        g.players[0].deck = vec!["T-G6".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    // [When Digivolving]: suspending YOUR OWN Digimon wards this one — opponent-Digimon-effect
    // immunity plus +6000 DP.
    #[test]
    fn suspend_own_grants_immunity_and_dp() {
        let c = digivolve_and_suspend(&[
            Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))),
            // The suspend also triggers the independent self-unsuspend and battle choices.
            Answer::Bool(false), // Keep the independent fixed-self choice explicit, even while active.
            Answer::Iids(vec![]),
        ]);
        let reg = reg();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("the ally")
                .suspended
        );
        assert_eq!(crate::effective_dp(&c, &reg, 1), 14000 + 6000);
        assert!(
            crate::collect_modifiers(&c, &reg, 1)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::OpponentDigimonEffects))),
            "the ward is the immunity as well as the DP"
        );
    }

    // Suspending the OPPONENT's Digimon instead pays nothing out: no immunity, no +6000.
    #[test]
    fn suspend_opponent_no_ward() {
        let c = digivolve_and_suspend(&[
            Answer::Optional(Some(Box::new(Answer::Iids(vec![10])))),
            Answer::Bool(false), // Keep the independent fixed-self choice explicit, even while active.
            Answer::Iids(vec![]),
        ]);
        let reg = reg();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("the foe")
                .suspended
        );
        assert_eq!(crate::effective_dp(&c, &reg, 1), 14000, "no ward");
        assert!(
            !crate::collect_modifiers(&c, &reg, 1)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(_)))
        );
    }

    // effect[1] [When Attacking]: the same ward body off the attack timing. Declaring the attack
    // ALSO suspends this Digimon, so effect[2] becomes pending at the same moment and §15-4-3 asks
    // which of the two resolves first.
    #[test]
    fn when_attacking_suspends_own_and_wards() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-074"], false));
        g.players[0].battle.push(inst(2, &["T-MY"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // the attack target
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[
                Answer::Number(2),    // §15-4-3: default queue order — effect[2] resolves first
                Answer::Bool(true),   // Unsuspend before the independent battle choice.
                Answer::Iids(vec![]), // Decline the independent extra battle.
                Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))), // suspend YOUR Digimon → the ward
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("the ally")
                .suspended
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 14000 + 6000, "the ward");
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "it won");
    }

    /// A suspended Vortexdramon (iid 1) watches an ally (iid 2) declare an attack — the ally's
    /// suspension is what trips effect[2]. p1 holds the ally's target (iid 10) and a second
    /// Digimon (iid 11) for the granted battle.
    fn ally_attacks_while_vortex_suspended(script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-074"], true)); // suspended
        g.players[0].battle.push(inst(2, &["T-MY"], false)); // the attacker
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // its target
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // the granted battle's target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(10),
            },
            script,
        );
        e.committed().clone()
    }

    // [All Turns][OPT]: another Digimon suspending lets this one unsuspend and then battle.
    #[test]
    fn any_suspend_unsuspends_then_battles() {
        let c = ally_attacks_while_vortex_suspended(&[
            Answer::Bool(true), // unsuspend
            Answer::Iids(vec![11]),
        ]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ヴォルテクスドラモン");
        assert!(!me.suspended, "it unsuspended");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the granted battle killed the chosen opponent Digimon (14000 vs 6000)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ally lost its own attack (4000 vs 6000)"
        );
    }

    // Declining both halves leaves everything exactly as it was.
    #[test]
    fn any_suspend_both_declined_is_nothing() {
        let c = ally_attacks_while_vortex_suspended(&[Answer::Bool(false), Answer::Iids(vec![])]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ヴォルテクスドラモン");
        assert!(me.suspended, "still suspended");
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    #[test]
    fn special_route_cannot_borrow_another_grandgalemon_on_the_field() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SEED3"], false));
        g.players[0].battle.push(inst(2, &["T-SHOTO"], false));
        g.players[0].battle.push(inst(3, &["T-GRAND"], false));
        g.players[0].hand = vec!["EX11-074".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
    }

    #[test]
    fn special_route_evolves_grandgalemon_for_six_with_shoto() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GRAND"], false));
        g.players[0].battle.push(inst(2, &["T-SHOTO"], false));
        g.players[0].hand = vec!["EX11-074".into()];
        g.players[0].deck = vec!["T-G6".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(false)],
        );
        assert_eq!(e.committed().memory, 4);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("EX11-074")
        );
    }

    #[test]
    fn special_route_requires_own_shoto() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GRAND"], false));
        g.players[1].battle.push(inst(2, &["T-SHOTO"], false));
        g.players[0].hand = vec!["EX11-074".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_same_state_suspend_has_no_ward_and_real_suspend_does() {
        let plain = &crate::cards::card_st1_03::CARD;
        // GREEN6 is an explicit legal source fixture, without an inherited effect.
        let registry = Registry::new(vec![&CARD, &GREEN6, plain]);
        for (all_rested, chosen) in [
            (true, Some(2)),
            (false, Some(2)),
            (false, Some(3)),
            (false, None),
        ] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[GREEN6.number], all_rested),
                selection_b_instance(2, &[plain.number], true),
                selection_b_instance(3, &[plain.number], all_rested),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec![plain.number.into(); 3];
            game.players[1].battle = vec![selection_b_instance(10, &[plain.number], true)];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            let records = selection_b_drive(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[1, 2, 3, 10]);
                        selection_b_pick(chosen)
                    } else if d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        Answer::Bool(false)
                    } else if d.prompt.label.as_ref() == Some(BATTLE_PICK.text()) {
                        Answer::Iids(vec![])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(
                saw,
                "all-rested board still offers the optional suspend selection"
            );
            let ward = chosen == Some(3) && !all_rested;
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                if ward { 20000 } else { 14000 }
            );
            assert_eq!(
                crate::collect_modifiers(engine.game(), &registry, 1)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
                ward
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && i.suspended)
            );
            if chosen == Some(2) {
                assert!(records.iter().all(|step| !step.events.iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, .. } if card.iid == Some(2)))));
            }
        }
    }

    #[test]
    fn selection_b_active_self_confirmation_and_independent_battle_keep_opt() {
        let ally = &crate::cards::card_bt1_083::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        let registry = Registry::new(vec![&CARD, ally, plain]);
        for (rested, accept, battle) in [
            (false, true, None),
            (false, false, None),
            (true, true, None),
            (true, false, Some(10)),
        ] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number], rested),
                selection_b_instance(2, &[ally.number], false),
                selection_b_instance(3, &[ally.number], false),
                selection_b_instance(4, &[plain.number], true),
            ];
            game.players[1].battle = vec![selection_b_instance(10, &[plain.number], true)];
            game.players[1].security = vec![SecCard::down(plain.number.into()); 4];
            let mut engine = Engine::new(game, &registry);
            let (mut saw_self, mut saw_battle) = (false, false);
            let records = selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        saw_self = true;
                        Answer::Bool(accept)
                    } else if d.prompt.label.as_ref() == Some(BATTLE_PICK.text()) {
                        saw_battle = true;
                        selection_b_options(d, &[10]);
                        selection_b_pick(battle)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(
                saw_self && saw_battle,
                "fixed-self choice and independent battle both remain offered"
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.suspended == (rested && !accept))
            );
            assert_eq!(
                engine.game().players[1].battle.iter().any(|i| i.iid == 10),
                battle.is_none()
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4 && i.suspended)
            );
            if !rested {
                assert!(records.iter().all(|step| !step.events.iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, .. } if card.iid == Some(1)))));
            }
            let mut second = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 3,
                    target: crate::AttackTargetData::Player,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        second = true;
                        Answer::Bool(true)
                    } else if d.prompt.label.as_ref() == Some(BATTLE_PICK.text()) {
                        Answer::Iids(vec![])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(
                second,
                !accept && battle.is_none(),
                "same-state acceptance spends OPT; declining both halves preserves it"
            );
        }
    }
}
