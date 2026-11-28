//! BT25-058 Callismon.
//! digimon; green, black; play cost 13; level 6; DP 13000.
//! Traits: Dark Animal, Iliad, TS.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! green/black Lv.5: Cost 5.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 4
//! ＜Reboot＞ ＜Blocker＞ ＜Fortitude＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.[All Turns] [Once Per Turn] When effects play or digivolve any Digimon, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, this Digimon may battle 1 of your opponent's Digimon.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_058::DEDIG_PICK;
use crate::decision::prompt::catalog::bt25_058::LOCK_PICK;
use crate::decision::prompt::catalog::bt25_058::SUSPEND_PICK;

use crate::decision::prompt::catalog::bt25_058::BATTLE_PICK;

/// Optional suspension, then an independent mandatory lock (Q6345).
fn suspend_then_lock(ctx: &Ctx) -> RunResult {
    // The [When Attacking] arm is subject-keyed; gate defensively on the attacker being self.
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let candidates = opponent_digimon_or_tamer(ctx);
    if candidates.is_empty() {
        return Ok(Outcome::Nothing); // no opponent card at all — the OPT key survives
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(candidates, 0, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return then_lock_one(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        |ctx, _applied| then_lock_one(ctx),
    ))
}

/// "Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends." — mandatory and
/// unconditional (fires even if the suspend was declined), candidates read on the board the
/// suspend left (§15-8-3-7); any state qualifies.
fn then_lock_one(ctx: &Ctx) -> RunResult {
    let lockable = opponent_digimon_or_tamer(ctx);
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(lockable, 1, 1, &LOCK_PICK)?
            .first()
            .map(|target| {
                vec![Op::Restrict {
                    iid: target.clone(),
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                }]
            })
            .unwrap_or_default(),
    ))
}

/// effect[1] `[All Turns][OPT]`: an effect played/digivolved a Digimon → mandatory
/// ＜De-Digivolve 1＞ (Q6347), then this Digimon may battle 1 opponent Digimon.
fn on_effect_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing); // nothing to process — the OPT key survives
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(opps, 1, 1, &DEDIG_PICK)?
        .first()
        .cloned()
    else {
        return then_may_battle(ctx, attacker);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }],
        move |ctx, _applied| then_may_battle(ctx, attacker),
    ))
}

/// "Then, this Digimon may battle 1 of your opponent's Digimon." — optional (Q6347); the
/// candidates are read on the board the ＜De-Digivolve＞ left (§4-3-1: a stack whose new top is
/// not a Digimon is no Digimon), and the target may differ from the De-Digivolved one.
fn then_may_battle(ctx: &Ctx, attacker: Iid) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(opps, 0, 1, &BATTLE_PICK)?
            .first()
            .map(|target| {
                vec![Op::BattleByEffect {
                    attacker,
                    target: target.clone(),
                    comparison: BattleComparison::Rules,
                }]
            })
            .unwrap_or_default(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-058",
    name: "カリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 4,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Reboot, Property::Blocker, Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のデジモン/テイマー1体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］可使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects play or digivolve any Digimon, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, this Digimon may battle 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]デジモンが効果で登場/進化したとき、相手のデジモン1体を≪退化1≫。その後、このデジモンと相手のデジモン1体でバトルできる。",
                "【雙方回合】［每回合1次］數碼寶貝因效果登場/進化時，將對方1隻數碼寶貝《退化1》。之後，此數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【双方的回合】[每回合1次]当数码宝贝通过效果登场/进化时，将对方的1只数码宝贝《退化1》。此后，可以用此数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| suspend_then_lock(ctx),
            },
        ),
        Effect::new(
            When::DigimonPlayedOrDigivolvedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_effect_play_or_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_play_keeps_the_independent_lock_choice() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["BT25-058".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, LOCK_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![11])),
                StepResult::Idle
            );
            let game = engine.committed();
            assert!(crate::restriction_active(
                game,
                &registry,
                11,
                Restriction::Unsuspend
            ));
            assert!(!crate::restriction_active(
                game,
                &registry,
                10,
                Restriction::Unsuspend
            ));
            assert!(
                game.players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(game.memory.abs(), 3);
        }
    }

    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p0 driver Tamer: [Main] plays p0's trash card 0 by EFFECT (free).
    static FX_PLAYER: CardDef = CardDef {
        number: "T-FXPLAY",
        name: "Fxplaymon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 13;
        g.next_iid = 40;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &OPP3, &OPP4, &OPP_TAMER, &FX_PLAYER, &FILL])
    }

    // [On Play]: suspend the opponent's TAMER, lock the opponent's DIGIMON (different cards —
    // Q6345); the locked, separately-suspended Digimon then stays suspended through the
    // opponent's unsuspend phase while their Tamer unsuspends normally... the lock is on the
    // Digimon only.
    #[test]
    fn on_play_suspends_one_and_locks_another() {
        let reg = registry();
        let mut g = base();
        g.memory = 20; // paying 13 must not land on 0 (a 0 hands the turn over on its own)
        g.players[0].hand = vec!["BT25-058".into()];
        let mut opp_d = inst(10, &["T-OPP3"]);
        opp_d.suspended = true; // §1-3-3: eligible without another state change
        g.players[1].battle.push(opp_d);
        g.players[1].battle.push(inst(11, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&SUSPEND_PICK) {
                        assert_eq!(
                            options,
                            vec![10, 11],
                            "both active and suspended opponents are eligible"
                        );
                        e.answer_choice(Answer::Iids(vec![11]))
                    } else {
                        assert_eq!(label.as_ref(), Some(LOCK_PICK.text()));
                        assert_eq!(options, vec![10, 11], "the lock pick spans ALL their cards");
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "the Tamer was suspended"
        );
        // Hand the turn over: the opponent's unsuspend phase must NOT unsuspend the locked
        // Digimon, while the (unlocked) Tamer unsuspends normally.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn, 1);
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the locked Digimon stayed suspended through their unsuspend phase"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| !i.suspended),
            "the unlocked Tamer unsuspended normally"
        );
    }

    // [All Turns][OPT]: an EFFECT play fires the box — the De-Digivolve is processed (Q6347:
    // mandatory, no gate before it), then the optional battle deletes the stripped target; the
    // OPT key blocks a second fire in the same turn.
    #[test]
    fn effect_play_fires_dedigivolve_then_optional_battle_once_per_turn() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-058"]));
        g.players[0].battle.push(inst(2, &["T-FXPLAY"]));
        g.players[0].trash = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_dedig_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // The FIRST pause is the De-Digivolve pick — no yes/no gate precedes it (Q6347).
                DecisionKind::ChooseDigimon { options, .. } => {
                    if !saw_dedig_pick {
                        assert_eq!(
                            label.as_ref(),
                            Some(DEDIG_PICK.text()),
                            "the mandatory half comes first"
                        );
                        saw_dedig_pick = true;
                    }
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // take the battle
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_dedig_pick);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "De-Digivolve stripped the 4000 top; the 13000-vs-3000 battle deleted the rest"
        );
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. })),
            "the effect battle is a visible log fact"
        );
        // Second effect play the same turn: the OPT key is spent — no pause, no processing.
        g = e.committed().clone();
        g.players[1].battle.push(inst(11, &["T-OPP3", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::Idle,
            "[Once Per Turn] — the second effect play does not re-fire the box"
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.stack().len() == 2),
            "the new target kept its digivolution card"
        );
    }

    // Q6346: Callismon ITSELF being played by an effect fires its own [All Turns] box.
    #[test]
    fn self_effect_play_triggers_own_box() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-FXPLAY"]));
        g.players[0].trash = vec!["BT25-058".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the battle
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.stack().len() == 1),
            "the self effect-play fired the box — the target was De-Digivolved (Q6346)"
        );
    }

    // "Then, 1 of their Digimon or Tamers can't unsuspend" is chosen on the board the suspend
    // left: the chosen target is already suspended at the lock pick.
    #[test]
    fn lock_pick_arrives_after_the_suspend_happened() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-058".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&LOCK_PICK) => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .any(|i| i.iid == 10 && i.suspended),
                        "the suspend already happened"
                    );
                    checked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(checked);
        assert_eq!(r, StepResult::Idle);
    }

    // The battle candidates read the board the ＜De-Digivolve＞ left: a stack whose new top is a
    // Tamer is no Digimon (§4-3-1), so no battle is offered.
    #[test]
    fn a_stack_dedigivolved_down_to_a_tamer_is_no_battle_target() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-058"]));
        g.players[0].battle.push(inst(2, &["T-FXPLAY"]));
        g.players[0].trash = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OTAM", "T-OPP4"])); // a Tamer under the top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&DEDIG_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&BATTLE_PICK) => {
                    panic!("the only opponent stack is now a Tamer — no battle may be offered");
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.stack() == ["T-OTAM"]),
            "the Tamer stayed on the field, unbattled"
        );
    }
}
