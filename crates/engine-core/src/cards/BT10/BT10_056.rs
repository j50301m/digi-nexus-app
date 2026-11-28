//! BT10-056 Lotosmon（ロトスモン） — Green Digimon, Lv.6, DP 11000, play cost 11, Mega, [Fairy], Data.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [When Digivolving] Suspend 1 of your opponent's Digimon. It doesn't unsuspend during your
//!           opponent's next unsuspend phase.
//!         [Opponent's Turn] All of your other Digimon with [Vegetation], [Plant], or [Fairy] in one
//!           of their traits gain "[On Deletion] Gain 2 memory, and return 1 Digimon card with 3000
//!           DP or less from your trash to your hand."
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt10_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_056::GRANTED_RETURN_PICK;
use crate::decision::prompt::catalog::bt10_056::SUSPEND_PICK;

/// The granted-recipient predicate: a Digimon with [Vegetation], [Plant], or [Fairy] in its traits.
/// Q1971-precedent: any trait CONTAINING "Plant" counts. The "OTHER" half is NOT here — it is
/// `GrantSide::YourOther`, which the engine honours by skipping the granting instance.
///
/// Asked of the recipient AS IT STANDS — the card type included (§4-3: a Tamer the board
/// treats as a Digimon is one).
fn veg_plant_or_fairy(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        // 「特徴に「植物型」か「妖精型」を含む」
        && (d.matches_trait(&query::PRINTED_1) || d.matches_trait(&query::PRINTED_2))
}

fn when_digivolving_suspend_lock(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Suspend {
            iid: target.clone(),
        },
        Op::SkipNextUnsuspend { iid: target },
    ]))
}

/// M6 granted body: "[On Deletion] Gain 2 memory, and return 1 ≤3000-DP Digimon from your trash to
/// your hand." `ctx.controller` is the deleted recipient's controller (the granted-effect owner).
fn granted_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }],
        |ctx, _| {
            let p = ctx.controller;
            let mut ops = Vec::new();
            // "return 1 Digimon card with 3000 DP or less from your trash" — mandatory when a candidate exists.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry.get(c).is_some_and(|d| {
                        d.printed_card_type() == CardType::Digimon && d.is_dp_at_most(3000)
                    })
                })
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if !cands.is_empty() {
                let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
                if let Some(&pos) = ctx
                    .pick_from_cards_prompt(opts, 1, 1, &GRANTED_RETURN_PICK)?
                    .first()
                    && let Some((idx, _)) = cands.get(pos)
                {
                    ops.push(Op::MoveToHand {
                        player: p,
                        zone: CardZone::Trash,
                        indices: vec![*idx],
                    });
                }
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-056",
    name: "ロトスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 1 of your opponent's Digimon. It doesn't unsuspend during your opponent's next unsuspend phase.",
                "【進化時】相手のデジモン1体をレストさせる。そのデジモンは次の相手のアクティブフェイズではアクティブにならない。",
                "【進化時】使對方1隻數碼寶貝休息。該數碼寶貝在對方下一個活動階段無法為活動狀態。",
                "【进化时】将对方的1只数码宝贝转换为休息状态。该数码宝贝在下个对方的激活阶段中无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 2 memory, and return 1 Digimon card with 3000 DP or less from your trash to your hand.",
                "【消滅時】メモリー+2し、自分のトラッシュから、DP3000以下のデジモンカード1枚を手札に戻す。",
                "【消滅時】記憶體+2，並從我方廢卡區中，將1張DP值3000以下的數碼寶貝卡放回手牌。",
                "【消灭时】内存值+2，并从我方的废弃区中将1张DP不高于3000的数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| when_digivolving_suspend_lock(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion(ctx),
            },
        ),
    ],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        side: GrantSide::YourOther, // "your OTHER Digimon" — the engine skips the granter
        recipient: veg_plant_or_fairy,
        grant_effect_idx: 1, // the granted [On Deletion] body above
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A friendly [Vegetation] Digimon (a granted-[On Deletion] recipient).
    static VEG: CardDef = CardDef {
        number: "T-VEG",
        name: "Vegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: suspends an opponent Digimon and marks it to skip its next unsuspend.
    #[test]
    fn when_digivolving_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].hand = vec!["BT10-056".into()];
        g.players[0].deck = vec!["T-FOE".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    // [Opponent's Turn] M6 grant: a friendly [Vegetation] Digimon deleted on the opponent's turn fires
    // the granted [On Deletion] — gain 2 memory + return a ≤3000-DP Digimon from trash.
    #[test]
    fn granted_on_deletion_fires_for_veg_recipient() {
        let reg = Registry::new(vec![&CARD, &VEG, &SMALL, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the grant is live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT10-056"], false)); // the granter (Lotosmon)
        g.players[0].battle.push(inst(2, &["T-VEG"], true)); // a suspended [Vegetation] ally (target)
        g.players[0].trash = vec!["T-SML".into()]; // a ≤3000-DP Digimon to return
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // attacker
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(
                        crate::memory_from(e.game(), 0),
                        before + 2,
                        "gain before return question"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Vegetation] ally was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            2,
            "granted [On Deletion] gained 2 memory"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SML".to_string()),
            "returned the ≤3000-DP Digimon"
        );
    }

    /// The granted `[On Deletion]` acts as the RECIPIENT's own effect (§15-15-2), so the log line
    /// must name the recipient and credit the granter — not name the granter, who is usually still
    /// standing when the line appears.
    #[test]
    fn the_granted_on_deletion_is_logged_as_the_recipients_effect() {
        let reg = Registry::new(vec![&CARD, &VEG, &SMALL, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT10-056"], false));
        g.players[0].battle.push(inst(2, &["T-VEG"], true));
        g.players[0].trash = vec!["T-SML".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::EffectActivated {
                    source,
                    inherited_from: Some(from),
                    granted: true,
                    ..
                } if source.card.as_deref() == Some("T-VEG")
                    && from.card.as_deref() == Some("BT10-056")
            )),
            "the granted [On Deletion] is logged as the deleted recipient's, credited to the \
             granter: {:#?}",
            e.events()
        );
    }

    // "your OTHER Digimon" is `GrantSide::YourOther`, so the predicate is only the
    // trait test — and a SECOND Lotosmon is a recipient of the first one's grant (each is "other"
    // from where the other stands). The card used to spell "other" as "not named [Lotosmon]", which
    // silently dropped exactly this board.
    //
    // Revert proof: put the name stand-in back in `veg_plant_or_fairy` —
    //   `!d.name_is("ロトスモン")` as the first conjunct — and this test goes red (the dying Lotosmon
    // fails its sibling's recipient predicate, so no memory is gained).
    #[test]
    fn a_second_lotosmon_is_the_first_ones_other_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the grant is live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT10-056"], false)); // granter A (survives)
        g.players[0].battle.push(inst(2, &["BT10-056"], true)); // granter B (the attack target)
        g.players[0].trash = vec!["T-SML".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // attacker (12000 DP)
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the second Lotosmon was deleted in battle"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            2,
            "the SURVIVING Lotosmon's grant fired for it — it is 'your other Digimon'"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SML".to_string()),
            "and returned the ≤3000-DP Digimon"
        );
    }

    #[test]
    fn grant_reaches_a_tamer_the_board_treated_as_a_digimon_when_it_dies() {
        static FAIRY_TAMER: CardDef = CardDef {
            number: "T-FTAM56",
            name: "Fairytamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::FAIRY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FAIRY_TAMER, &SMALL, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the grant is live
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // memory on the attacking player's side (§16-16)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT10-056"], false)); // the granter
        let mut tamer = inst(2, &["T-FTAM56"], true); // suspended, so it can be attacked
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].trash = vec!["T-SML".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // 12000 DP attacker
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the treated Tamer lost the battle and was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            2,
            "the granted [On Deletion] fired for it — it WAS a [Fairy] Digimon while it stood"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SML".to_string()),
            "and returned the ≤3000-DP Digimon"
        );
    }

    #[test]
    fn a_lone_lotosmon_does_not_grant_itself_the_on_deletion() {
        let reg = Registry::new(vec![&CARD, &SMALL, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the grant is live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT10-056"], true)); // the only granter, and the target
        g.players[0].trash = vec!["T-SML".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // 12000 DP attacker
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "Lotosmon lost the battle and was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            0,
            "it is not one of its own 'other' Digimon — no granted [On Deletion]"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-SML".to_string(), "BT10-056".to_string()],
            "and nothing was returned to hand"
        );
    }

    // (§17-1-3 "processed simultaneously", §15-4-3): one §17-1-3-1 sweep that puts the
    // GRANTER and a granted RECIPIENT on the same doomed list must give the same answer whichever
    // order they happen to sit in `battle`. The engine deletes the list one instance at a time, so
    // the grant has to be captured for the whole frame BEFORE any of it leaves — otherwise a
    // granter that happens to be earlier in the `Vec` is already gone when the recipient's deletion
    // choke asks, and the granted `[On Deletion]` silently never fires.
    //
    // Revert proof: in `Sim::rule_check_step` (`sim/deletion.rs`) hand the sweep's members no frame
    // snapshot — `self.delete_in_frame(iid, Cause::DpZero, None, None, 0, None)` in place of
    // `…, frame_grants)` — and the `granter_first` half goes red (memory +0, T-SML still in the
    // trash) while `recipient_first` stays green: the exact order-dependence this pins down.
    #[test]
    fn a_simultaneous_sweep_fires_the_grant_in_either_array_order() {
        // p1's `[Main]`: −11000 on the granter (iid 1) and −5000 on the recipient (iid 2), so both
        // reach 0 DP inside ONE §17-1-3-1 sweep. Keyed by iid, so swapping their `battle` slots
        // moves nothing but the array order.
        static SWEEPER: CardDef = CardDef {
            number: "T-SWP56",
            name: "Sweepermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(11),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -11000,
                                duration: crate::DurationData::ThisTurn,
                            },
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(2),
                                delta: -5000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };

        for granter_first in [true, false] {
            let reg = Registry::new(vec![&CARD, &VEG, &SMALL, &SWEEPER]);
            let mut g = Game::new();
            g.turn = 1; // opponent's turn — the grant is live
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = -3; // p1 is acting
            g.next_iid = 30;
            let granter = inst(1, &["BT10-056"], false);
            let recipient = inst(2, &["T-VEG"], false);
            if granter_first {
                g.players[0].battle.push(granter);
                g.players[0].battle.push(recipient);
            } else {
                g.players[0].battle.push(recipient);
                g.players[0].battle.push(granter);
            }
            g.players[0].trash = vec!["T-SML".into()];
            g.players[1].battle.push(inst(10, &["T-SWP56"], false));
            g.players[1].deck = vec!["T-SWP56".into(); 2];
            let before = crate::memory_from(&g, 0);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 10 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            let order = if granter_first {
                "granter_first"
            } else {
                "recipient_first"
            };
            assert!(
                c.players[0].battle.is_empty(),
                "{order}: both hit 0 DP in the same sweep"
            );
            assert_eq!(
                crate::memory_from(c, 0) - before,
                2,
                "{order}: the granted [On Deletion] gained 2 memory"
            );
            assert!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-SML".to_string()),
                "{order}: and returned the ≤3000-DP Digimon"
            );
        }
    }

    // The predicate itself is now only the trait test — the "other" half moved to the engine.
    #[test]
    fn recipient_predicate_is_the_trait_test_only() {
        let matches_field = |def: &'static CardDef| {
            let registry = Registry::new(vec![def]);
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![def.number.to_owned()]));
            let field = FieldCard::at(&game, &registry, 1).expect("field instance");
            veg_plant_or_fairy(&field)
        };

        assert!(
            matches_field(&CARD),
            "Lotosmon is a [Fairy]: it passes the PREDICATE; `GrantSide::YourOther` is what keeps \
             it out of its own grant"
        );
        assert!(matches_field(&VEG));
        assert!(!matches_field(&FOE), "no matching trait");
    }

    #[test]
    fn already_rested_target_still_receives_phase_lock() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            for p in &mut game.players {
                p.deck = vec!["ST1-03".into(); 12];
            }
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["BT3-054".into()]));
            game.players[0].hand.push("BT10-056".into());

            game.players[1]
                .battle
                .push(Instance::new(10, vec!["ST1-03".into()]).with_suspended(true));
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            assert_eq!(
                engine.act(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision,
                "already-rested targets remain selectable for the separate lock"
            );
            assert_eq!(
                engine.decision().unwrap().kind.selection_kind(),
                &DecisionKind::ChooseDigimon {
                    options: vec![10],
                    min: 1,
                    max: 1,
                    allow_none: false,
                }
            );
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert!(
                engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "the selected target stays rested through its named phase"
            );
        }
    }
}
