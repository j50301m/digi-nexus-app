//! BT20-042 Groundramon（グラウンドラモン） — Digimon / Green·Red (DUAL) / Lv.5 / DP 7000 / play cost 7 / Ultimate /
//!   Virus / [Earth Dragon].
//! Digivolve: Green·Red Lv.4: Cost 4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Coredramon]: Cost 3
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their
//!     Digimon or Tamers can't unsuspend until the end of their turn.
//!   [All Turns] This Digimon is also treated as Lv.6 [Breakdramon] for [Examon]'s DNA digivolution.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash
//!     their top security card.
//! [Security] (none)
//!
//! References: Q4358, Q4359, Q4360, §2-3-1, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_042::LOCK_PICK;
use crate::decision::prompt::catalog::bt20_042::SUSPEND_PICK;

/// The opponent's battle-area Digimon AND Tamers (the full Digimon-or-Tamer set). Tamers have no
/// `Filter` constructor, so build the iid list by hand (the BT16-046 idiom).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let mut targets: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
    let opp = 1 - ctx.controller;
    {
        targets.extend(
            ctx.game
                .battle(opp)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid()),
        );
    }
    targets
}

/// `[On Play]`/`[When Digivolving]`: suspend 1 opp Digimon-or-Tamer, then 1 of their Digimon-or-Tamers
/// can't unsuspend until the end of their turn (Q4358: independent targets).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let susp_cands = opponent_digimon_or_tamers(ctx);
    if let Some(iid) = ctx
        .pick_from_iids_prompt(susp_cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Suspend { iid });
    }
    if ops.is_empty() {
        lock_target(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock_target(ctx)))
    }
}

fn lock_target(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let lock_cands = opponent_digimon_or_tamers(ctx);
    if let Some(iid) = ctx
        .pick_from_iids_prompt(lock_cands, 1, 1, &LOCK_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// inherited `[All Turns][Once Per Turn]`: when the carrier deletes an opponent Digimon in battle,
/// trash the opponent's top security card.
fn inherited_battle_win_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-042",
    name: "グラウンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Green, Red]).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Coredramon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("コアドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EARTH_DRAGON],
    // N7: also treated as Lv.6 [Breakdramon] for [Examon]'s DNA digivolution (Q4359).
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::Always,
        target_origin: None,
        as_name: Some("ブレイクドラモン"),
        as_level: 6,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until the end of their turn.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
    ],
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
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_battle_win_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CORE: CardDef = CardDef {
        number: "T-CORE",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // N7: the dna_treat_as field carries exactly the [Examon]→Lv.6 [Breakdramon] entry (the engine's
    // `dna_cost` consumer is authoritatively tested in `sim::execute_and_dna_material_tests`).
    #[test]
    fn dna_treat_as_field_present() {
        assert_eq!(CARD.dna_treat_as.len(), 1);
        let t = &CARD.dna_treat_as[0];
        assert_eq!(t.target_name, "エグザモン");
        assert_eq!(t.as_name, Some("ブレイクドラモン"));
        assert_eq!(t.as_level, 6);
    }

    #[test]
    fn special_digivolve_line_from_coredramon() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("コアドラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 4)
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play]: suspend an opponent Tamer, then lock a DIFFERENT card (the Digimon) from unsuspending
    // (Q4358 — independent targets). The lock keeps that card suspended through the opponent's phase.
    #[test]
    fn suspends_one_then_locks_another_unsuspend() {
        let reg = Registry::new(vec![&CARD, &CORE, &OPP_D, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT20-042".into()];
        g.players[0].deck = vec!["T-CORE".into()];
        g.players[1].battle.push(inst(10, &["T-OD"], true)); // an already-suspended opp Digimon (lock target)
        g.players[1].battle.push(inst(20, &["T-OT"], false)); // an unsuspended opp Tamer (suspend target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![20])) // suspend the unsuspended Tamer
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&LOCK_PICK) =>
                {
                    assert!(options.contains(&10) && options.contains(&20));
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 20)
                            .expect("tamer")
                            .suspended
                    );
                    assert!(
                        !crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Restrict(Restriction::Unsuspend))
                    );
                    e.answer_choice(Answer::Iids(vec![10])) // lock the (different) Digimon's unsuspend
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
                .find(|i| i.iid == 20)
                .expect("tamer")
                .suspended,
            "the Tamer was suspended"
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the Digimon can't unsuspend (lock applied to the independent target)"
        );
    }

    // box1 [When Digivolving] (same body as box0): suspend an opponent Tamer, then lock a DIFFERENT
    // card (the Digimon) from unsuspending, via a real digivolve.
    #[test]
    fn when_digivolving_suspends_one_then_locks_another() {
        let reg = Registry::new(vec![&CARD, &CORE, &OPP_D, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-CORE"], false)); // the digivolve source
        g.players[0].hand = vec!["BT20-042".into()];
        g.players[0].deck = vec!["T-CORE".into()];
        g.players[1].battle.push(inst(10, &["T-OD"], true)); // an already-suspended opp Digimon (lock target)
        g.players[1].battle.push(inst(20, &["T-OT"], false)); // an unsuspended opp Tamer (suspend target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&LOCK_PICK) =>
                {
                    assert!(options.contains(&10) && options.contains(&20));
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 20)
                            .expect("tamer")
                            .suspended
                    );
                    assert!(
                        !crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Restrict(Restriction::Unsuspend))
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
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
                .find(|i| i.iid == 20)
                .expect("tamer")
                .suspended,
            "the Tamer was suspended"
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the Digimon can't unsuspend (lock applied to the independent target)"
        );
    }

    // Inherited [All Turns][OPT]: when the carrier deletes an opponent Digimon in battle, trash the
    // opponent's top security card.
    #[test]
    fn inherited_battle_win_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &CORE, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        // Groundramon buried under a strong attacker (its inherited box is live).
        g.players[0]
            .battle
            .push(inst(1, &["BT20-042", "T-CORE"], false));
        g.players[1].battle.push(inst(20, &["T-WEAK"], true)); // a weak suspended target the attacker deletes
        g.players[1].security = vec![SecCard::down("T-WEAK".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the weak opponent was deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security was trashed"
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
                Some(&*LOCK_PICK)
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
