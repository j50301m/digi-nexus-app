//! BT25-050 Kiwimon（キウイモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / Champion / Data /
//!   [Ancient Bird]/[Iliad]/[TS].
//! Digivolve: Green Lv.3: Cost 2. [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait:
//!   Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. Then, if there are 2 or more suspended
//!     Digimon, 1 of your opponent's Digimon can't unsuspend until their turn ends.
//!   (Rule) Trait: Has [Vegetation] Type.
//! [Inherited]
//!   [Your Turn] All of your Digimon get +1000 DP.
//! [Security] (none)
//! Q&A: Q6322 — the suspend may target EITHER player's Digimon ("1 Digimon", no side word).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_050::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt25_050::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: optional suspend of 1 Digimon (either side, Q6322); then on
/// ≥2 suspended Digimon (post-suspend) a mandatory can't-unsuspend on 1 opponent Digimon.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return then_restrict_at_two_suspended(ctx);
    }
    let Some(s) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return then_restrict_at_two_suspended(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: s }],
        |ctx, _applied| then_restrict_at_two_suspended(ctx),
    ))
}

/// "Then, if there are 2 or more suspended Digimon" — resolves regardless of the first half
/// (§15-2 Then); the count is read on the board the suspend left (§15-8-3-7), so a suspend that
/// a restriction or immunity barred does not count.
fn then_restrict_at_two_suspended(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::any_digimon().suspended(true))
        .len()
        < 2
    {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
            .map(|r| {
                vec![Op::Restrict {
                    iid: r,
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                }]
            })
            .unwrap_or_default(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-050",
    name: "キウイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_BIRD,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["植物型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, if there are 2 or more suspended Digimon, 1 of your opponent's Digimon can't unsuspend until their turn ends.",
            "【登場時】【進化時】デジモン1体をレストできる。その後、レスト状態のデジモンが2体以上いるなら、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
            "【登場時】【進化時】可使1隻數碼寶貝休息。之後，若場上存在休息狀態的數碼寶貝2隻以上，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
            "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，若场上存在2只或更多休息状态的数码宝贝，则直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    // Inherited [Your Turn] "All of your Digimon get +1000 DP".
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: suspend the opponent's Digimon (Q6322 — the just-played Kiwimon is also offered),
    // reaching 2 suspended (one pre-suspended on board) → the mandatory can't-unsuspend lands.
    #[test]
    fn on_play_suspends_then_restricts() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-050".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // pre-suspended → count reaches 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&SUSPEND_PICK) {
                        // Q6322: both sides offered — the fresh Kiwimon (iid 40) AND the opponent's.
                        assert!(options.contains(&40) && options.contains(&10));
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert_eq!(label.as_ref(), Some(RESTRICT_PICK.text()));
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the picked opponent Digimon carries the can't-unsuspend restriction"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Kiwimon also offers the suspend, then
    // (≥2 suspended) restricts unsuspend.
    #[test]
    fn when_digivolving_suspends_then_restricts() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"], false));
        g.players[0].hand = vec!["BT25-050".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // pre-suspended → count reaches 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    if label.as_ref() == Some(&SUSPEND_PICK) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert_eq!(label.as_ref(), Some(RESTRICT_PICK.text()));
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the picked opponent Digimon carries the can't-unsuspend restriction"
        );
    }

    // The "Then" half resolves even when the suspend gate is DECLINED: with 2 already-suspended
    // Digimon on the board the restriction pick is still offered (§15-2).
    #[test]
    fn then_half_fires_even_if_suspend_declined() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-050".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].battle.push(inst(11, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut restricted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the suspend
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(label.as_ref(), Some(RESTRICT_PICK.text()));
                    restricted = true;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            restricted,
            "the Then clause still resolved after the declined suspend"
        );
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
        );
    }

    // Inherited [Your Turn]: all of YOUR Digimon (carrier included) get +1000 DP — only on your turn.
    #[test]
    fn inherited_buffs_all_your_digimon_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &OPP, &TOP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-050", "T-TOP"], false)); // Kiwimon buried
        g.players[0].battle.push(inst(2, &["T-OPP"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.turn = 0;
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000, "carrier gets +1000");
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            6000,
            "other friendly gets +1000"
        );
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 10, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 10),
            5000,
            "opponent unaffected"
        );
        g.turn = 1;
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "off on the opponent's turn"
        );
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 5000);
    }

    // "if there are 2 or more suspended Digimon" counts the board the suspend really left: an
    // opponent Digimon immune to your Digimon effects does not suspend, so the count stays at 1
    // and no restriction is offered.
    #[test]
    fn a_barred_suspend_does_not_count_toward_two() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(12),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &IMMUNE]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-050".into()];
        g.players[1].battle.push(inst(10, &["T-IMM"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // the only real suspended one
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&RESTRICT_PICK) => {
                    panic!("only one Digimon is really suspended — no restriction may follow");
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && !i.suspended),
            "the immune Digimon did not suspend"
        );
    }

    #[test]
    fn resting_selection_does_not_force_suspending_an_active_alternative() {
        use crate::card_deadline_test_support::{act, answer, mixed_suspension_game};
        let registry = crate::card_registry();
        for owner in 0..2 {
            let mut game = mixed_suspension_game(owner);
            game.players[1 - owner].battle[1] =
                crate::card_deadline_test_support::instance(11, &["ST1-03"]);
            game.players[owner].hand = vec![CARD.number.into()];
            game.players[1 - owner].battle.push(
                crate::card_deadline_test_support::instance(12, &["ST5-02"]).with_suspended(true),
            );
            let mut engine = Engine::new(game, &registry);
            let mut result = act(
                &mut engine,
                &registry,
                Action::PlayFromHand {
                    player: owner,
                    idx: 0,
                },
            );
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(&*SUSPEND_PICK)
            );
            result = answer(&mut engine, &registry, Answer::Iids(vec![10]));
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(&*RESTRICT_PICK)
            );
            result = answer(&mut engine, &registry, Answer::Iids(vec![11]));

            assert_eq!(
                result,
                StepResult::Idle,
                "unexpected remaining decision: {:?}",
                engine.decision()
            );
            let active = engine.committed().players[1 - owner]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap();
            assert!(
                !active.suspended,
                "a legal resting target must not force a different active target"
            );
            assert!(
                engine.events().iter().all(|event| !matches!(
                    event,
                    crate::ClientEvent::SuspendChanged {
                        suspended: true,
                        ..
                    }
                )),
                "choosing an already-resting target creates no new suspension"
            );
            assert!(
                crate::collect_modifiers(engine.committed(), &registry, 11)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "the independent restriction keeps its separately chosen recipient"
            );
        }
    }
}
