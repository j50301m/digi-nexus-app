//! BT16-025 Paildramon（パイルドラモン） — Digimon / Blue,Green / Lv.5 / DP 8000 / play 8 / Ultimate / Free
//! Traits: Dragonkin
//! Digivolve: Blue,Green Lv.4: Cost 4.
//! [Special Digivolution Condition] [DNA Digivolution] Blue Lv.4 + green Lv.4: Cost 0 — digivolve
//!   unsuspended with the 2 specified Digimon stacked on top of each other.
//! [Effect]
//!   ＜Partition (blue Lv.4 & green Lv.4)＞
//!   [When Digivolving] Suspend all of your opponent's Digimon with as many or fewer digivolution
//!     cards as this Digimon. Then, if DNA digivolving, none of their Digimon can unsuspend until the
//!     end of their turn.
//!   [When Attacking] [Once Per Turn] Suspend 1 of your opponent's unsuspended Digimon. If this
//!     effect didn't suspend, unsuspend this Digimon.
//! [Inherited] ＜Partition (blue Lv.4 & green Lv.4)＞ (…replay both specified cards on a non-effect /
//!   non-battle leave.)
//! [Security] (none)
//! Q&A: Q2622 — the "suspend all opponent Digimon with ≤ this Digimon's digivolution cards" part
//!   activates EVEN if not DNA digivolving; only the "can't unsuspend until end of turn" part requires
//!   DNA digivolving.

use crate::cards::prelude::*;

/// The ＜Partition＞ spec-set — shared by the printed top icon and the inherited
/// keyword grant (one source of truth for both boxes).
static SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[Color::Blue],
        level: Some(4),
        name: None,
    },
    PartitionSpec {
        colors: &[Color::Green],
        level: Some(4),
        name: None,
    },
];

use crate::decision::prompt::catalog::bt16_025::SUSPEND_PICK;

/// Number of digivolution cards under `iid` (its stack height minus the top).
fn digivolution_count(ctx: &Ctx, iid: Iid) -> usize {
    ctx.game
        .instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

/// `[When Digivolving]`: suspend all opponent Digimon with ≤ this Digimon's digivolution cards; if
/// DNA digivolving, also lock them from unsuspending until their turn ends.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mine = digivolution_count(ctx, me);
    let dna = matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. });
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend all of your opponent's Digimon with as many or fewer digivolution cards as this
    // Digimon." (Q2622: fires even when not DNA digivolving.)
    let mut batch_targets = Vec::new();
    for iid in ctx.all_digimons(Filter::opponent_digimon()) {
        if digivolution_count(ctx, iid.clone()) <= mine {
            batch_targets.push(iid);
        }
    }
    ops.extend(
        Simultaneous::Suspend {
            targets: batch_targets,
        }
        .into_ops(),
    );
    if ops.is_empty() {
        return dna_unsuspend_lock(ctx, dna);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        dna_unsuspend_lock(ctx, dna)
    }))
}

fn dna_unsuspend_lock(ctx: &Ctx, dna: bool) -> RunResult {
    Ok(if dna {
        Outcome::Sequence(vec![Op::AddTimedDigimonAura {
            max_level: None,
            suspended: None,
            controller: ctx.controller,
            dp: 0,
            restriction: Some(Restriction::Unsuspend),
            max_digivolution_cards: None,
            side: AuraSide::Opponent,
            duration: until_their_turn_end(ctx),
        }])
    } else {
        Outcome::Nothing
    })
}

/// `[When Attacking][Once Per Turn]`: suspend 1 opp unsuspended Digimon; if the suspend did NOT
/// actually happen (none to suspend, or the chosen target could not be rotated), unsuspend this
/// Digimon instead.
fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if cands.is_empty() {
        // "If this effect didn't suspend, unsuspend this Digimon." (no unsuspended opp to suspend)
        return Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]));
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // "If this effect didn't suspend" — read from the applied report of the `Op::Suspend`.
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        move |_ctx, applied| {
            Ok(if applied.took_effect(0) {
                Outcome::Nothing
            } else {
                Outcome::Sequence(vec![Op::Unsuspend { iid: me }])
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-025",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::Partition { specs: &SPECS }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend all of your opponent's Digimon with as many or fewer digivolution cards as this Digimon. Then, if DNA digivolving, none of their Digimon can unsuspend until the end of their turn.",
                "【進化時】進化元の枚数がこのデジモン以下の相手のデジモン全てをレストさせる。その後、ジョグレス進化していたなら、相手のターン終了まで、相手のデジモン全てはアクティブにならない。",
                "【進化時】使對方進化元卡張數少於等於此數碼寶貝的數碼寶貝全數休息。之後，若進行合體進化，在對方回合結束前，對方全體數碼寶貝無法為活動狀態。",
                "【进化时】将对方所有进化源张数不多于此数码宝贝进化源张数的数码宝贝转换为休息状态。此后，若进行了合步进化，则直到对方的回合结束为止，对方所有的数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Suspend 1 of your opponent's unsuspended Digimon. If this effect didn't suspend, unsuspend this Digimon.",
                "【アタック時】[ターンに1回]アクティブ状態の相手のデジモン1体をレストさせる。この効果でレストしなかったなら、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］使對方1隻活動狀態的數碼寶貝休息。若以此效果沒有使數碼寶貝休息，將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]将对方1只活跃状态的数码宝贝转换为休息状态。若通过此效果没有转换为休息状态，则将此数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    // [Inherited] ＜Partition＞ — the keyword grant onto the HOST (the same `SPECS` as the
    // printed icon), so the reaction still fires while this card is a digivolution card.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Partition { specs: &SPECS })],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GRN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BARE: CardDef = CardDef {
        number: "T-OBARE",
        name: "OppBare",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // DNA digivolve: suspend all opp Digimon with ≤ this Digimon's digivolution cards + lock them.
    #[test]
    fn dna_digivolve_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &GRN4, &OPP_BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"], false)); // blue Lv.4 source
        g.players[0].battle.push(inst(2, &["T-G4"], false)); // green Lv.4 source
        g.players[0].hand = vec!["BT16-025".into()];
        g.players[0].deck = vec!["T-B4".into(); 3];
        // Paildramon after DNA digivolve has 2 digivolution cards; this bare opp has 0 ≤ 2 → suspended.
        g.players[1].battle.push(inst(9, &["T-OBARE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("opp present");
        assert!(opp.suspended, "the opp Digimon was suspended");
        assert!(
            crate::collect_modifiers(c, &reg, 9)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "DNA → locked from unsuspending"
        );
    }

    // [When Attacking]: with NO unsuspended opponent Digimon, the effect "didn't suspend" → unsuspend
    // this Digimon. Build it so Paildramon attacks while suspended (it shouldn't normally, but the
    // box's self-unsuspend is the tested branch); here it attacks a player and there's no unsuspended
    // opp, so the box unsuspends itself.
    #[test]
    fn when_attacking_no_target_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &GRN4, &OPP_BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // Paildramon attacker (unsuspended top, but with a §16-style buff to allow the self-unsuspend
        // branch to be observable). Only a SUSPENDED opp exists → no unsuspended target to suspend.
        g.players[0]
            .battle
            .push(inst(1, &["T-B4", "BT16-025"], false));
        g.players[1].battle.push(inst(9, &["T-OBARE"], true)); // already suspended → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // The attack suspended Paildramon on declaration; the box found no unsuspended opp → it
        // unsuspended Paildramon (net: unsuspended after its own attack).
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the box unsuspended Paildramon (no opponent to suspend)"
        );
    }

    // (§15-15-5, Q1814's family for the suspend shape): the opponent's only unsuspended
    // Digimon isn't affected by the opponent's Digimon effects — the pick is still mandatory, the
    // `Op::Suspend` is blocked, and "this effect didn't suspend" is read from the applied report ⇒
    // Paildramon unsuspends itself.
    #[test]
    fn when_attacking_unsuspends_self_when_the_only_target_is_immune_to_the_suspend() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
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
        // An inert security Option: no [Security] effect, no battle — the check just trashes it,
        // so the player attack doesn't end the game outright.
        static SEC_INERT: CardDef = CardDef {
            number: "T-SECI",
            name: "T-SECI",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4, &IMMUNE, &SEC_INERT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-B4", "BT16-025"], false));
        g.players[1].battle.push(inst(9, &["T-IMM"], false)); // unsuspended ⇒ the forced target
        g.players[1].security = vec!["T-SECI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut picked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![9], "the immune target is still offered");
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            picked,
            "the suspend pick is mandatory even for an immune target"
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| !i.suspended),
            "the immune target was not suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "chosen but not suspended ⇒ Paildramon unsuspended itself"
        );
    }

    // ＜Partition＞: a non-effect / non-battle leave (opponent bounce) replays both materials.
    #[test]
    fn partition_replays_both_materials() {
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4, &GRN4, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1's effect bounces p0's Paildramon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-B4", "T-G4", "BT16-025"], false));
        g.players[1].battle.push(inst(20, &["T-BNC"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Paildramon still left"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B4".to_string()]),
            "blue material back"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-G4".to_string()]),
            "green material back"
        );
    }

    // box3 [Inherited]＜Partition＞: fires the same way when Paildramon is buried under another card.
    #[test]
    fn partition_inherited_fires_when_buried() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4, &GRN4, &BOUNCER, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1's effect bounces p0's host
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-B4", "T-G4", "BT16-025", "T-TOP"], false));
        g.players[1].battle.push(inst(20, &["T-BNC"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut partition_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseMaterials { optional: true, .. }
            ) {
                partition_gate_seen = true;
            }
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            partition_gate_seen,
            "the ＜Partition＞ replay gate was offered while buried"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B4".to_string()]),
            "blue material back"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-G4".to_string()]),
            "green material back"
        );
    }
    #[test]
    fn dna_lock_covers_unselected_and_later_digimon_but_not_tamers() {
        static DRIVER: CardDef = CardDef {
            number: "T-WAKE89",
            name: "Wake driver",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let mut ops = Vec::new();
                        if let Some(source) = ctx
                            .game
                            .battle(0)
                            .find(|i| Some(i.iid()) != ctx.self_iid.clone())
                        {
                            ops.push(crate::OpData::Delete { iid: source.iid() });
                        }
                        ops.extend(
                            ctx.game
                                .battle(1)
                                .map(|i| crate::OpData::Unsuspend { iid: i.iid() }),
                        );
                        if ctx.game.hand_len(1) > 0 {
                            ops.push(crate::OpData::PlayCardFromZone {
                                player: 1,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: true,
                            });
                        }
                        Ok(crate::OutcomeData::Sequence(ops))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for dna in [false, true] {
            let reg = Registry::new(vec![&CARD, &BLUE4, &GRN4, &OPP_BARE, &DRIVER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0].battle = vec![
                inst(1, &[BLUE4.number], false),
                inst(3, &[DRIVER.number], false),
            ];
            if dna {
                g.players[0].battle.push(inst(2, &[GRN4.number], false));
            }
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![BLUE4.number.into(); 3];
            g.players[1].deck = vec![OPP_BARE.number.into(); 3];
            // Three sources exceed both normal and DNA source counts: no first-step target.
            g.players[1].battle = vec![
                inst(9, &[OPP_BARE.number; 4], true),
                inst(10, &[DRIVER.number], true),
            ];
            g.players[1].hand = vec![OPP_BARE.number.into()];
            let mut e = Engine::new(g, &reg);
            let action = if dna {
                Action::DnaDigivolve {
                    player: 0,
                    hand_idx: 0,
                    sources: [1, 2],
                }
            } else {
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            };
            assert_eq!(e.act(action), StepResult::Idle);
            assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
            assert_eq!(
                e.game().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 9)
                    .unwrap()
                    .suspended,
                dna
            );
            assert!(
                !e.game().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "ordinary Tamers are outside this Digimon-only restriction"
            );
            assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
            let later = e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid > 10)
                .unwrap();
            assert_eq!(
                later.suspended, dna,
                "later entrants get the same live restriction"
            );
            assert!(
                e.game().players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == &CARD.number.to_string())
            );
            let mut result = e.act(Action::Pass);
            assert_eq!(e.game().turn, 1);
            if result == StepResult::AwaitDecision {
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseNumber { .. }
                ));
                result = e.answer_choice(Answer::Number(0));
            }
            if e.game().phase == Phase::Breeding {
                result = e.act(Action::AdvancePhase);
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(e.game().phase, Phase::Main);
            let _ = e.act(Action::Pass);
            assert_eq!(e.game().turn, 0);
            assert!(
                !crate::collect_modifiers(e.game(), &reg, 9)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "the restriction ends with the opponent's turn"
            );
        }
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT16025A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT16025A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT16025B",
            name: "Partmon5B",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT16025F",
            name: "Partmon5F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT16025BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT16025F",
                "PBT16025A1",
                "PBT16025A2",
                "PBT16025B",
                "BT16-025",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT16025BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PBT16025A1".to_string())
                    && options.contains(&"PBT16025A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT16025A1" || card.as_str() == "PBT16025A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT16025A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT16025A1".to_string(), "PBT16025A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16025A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16025A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16025B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
