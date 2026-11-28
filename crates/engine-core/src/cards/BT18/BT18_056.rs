//! BT18-056 TigerVespamon（タイガーヴェスパモン） — Digimon / Green·Black / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Cyborg]·[X Antibody]·[Royal Base].
//! Digivolve: Green·Black Lv.5: Cost 4.
//! [Effect] [Special Digivolution Condition] [Digivolve] Lv.5 w/[Royal Base] trait: Cost 3
//!   ＜Piercing＞ ＜Reboot＞
//!   [On Play] [When Digivolving] For each of your face-up security cards, suspend 1 of your
//!     opponent's Digimon. Then, none of their Digimon can unsuspend until the end of their turn.
//!   [All Turns] [Once Per Turn] When other Digimon are deleted in battle, this Digimon may unsuspend.
//!   (Rule) Trait: Has [Insectoid] Type.
//! [Inherited] (none)
//! [Security] (none)
//! Whole-side period restrictions re-read recipients (§15-11-2-2/3).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_056::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt18_056::UNSUSPEND_GATE;

fn play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "For each of your face-up security cards, suspend 1 of your opponent's Digimon."
    let faceup = ctx.game.security_face_up(ctx.controller).count();
    let mut ops: Vec<Op> = Vec::new();
    let mut chosen: Vec<Iid> = Vec::new();
    let mut batch_targets = Vec::new();
    for _ in 0..faceup {
        let cands: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| !chosen.contains(iid))
            .collect();
        if cands.is_empty() {
            break;
        }
        if let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        {
            chosen.push(iid.clone());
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
        then_lock_opponents(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            then_lock_opponents(ctx)
        }))
    }
}

fn then_lock_opponents(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Unsuspend),
        max_digivolution_cards: None,
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[All Turns][OPT]` (`When::OnAnyDeletion`): when an OTHER Digimon is deleted IN BATTLE, this Digimon
/// may unsuspend (Q2988 — any owner, just not self).
fn other_deleted_in_battle(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.cause == Cause::Battle
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-056",
    name: "タイガーヴェスパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Green·Black Lv.5 cost-4 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "Lv.5 w/[Royal Base]: Cost 3" (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    // X-Antibody canonical trait spelling uses a HYPHEN.
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
    ],
    rule_traits: &["昆虫型"],
    properties: &[Property::Piercing, Property::Reboot],
    effect_texts: &[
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
                "[On Play] [When Digivolving] For each of your face-up security cards, suspend 1 of your opponent's Digimon. Then, none of their Digimon can unsuspend until the end of their turn.",
                "【登場時】【進化時】自分の表向きのセキュリティ1枚ごとに、相手のデジモン1体をレストさせる。その後、相手のターン終了まで、相手のデジモン全てはアクティブにならない。",
                "【登場時】【進化時】我方安全區每有1張正面朝上的卡片，使對方1隻數碼寶貝休息。之後，在對方回合結束前，對方全數數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】我方每持有1张正面朝上的安防卡牌，将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，对方的所有数码宝贝无法转换为活跃状态。",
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
                "[All Turns] [Once Per Turn] When other Digimon are deleted in battle, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]他のデジモンがバトルで消滅したとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］其他的數碼寶貝在對戰中消滅時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当其它的数码宝贝因战斗被消灭时，可以将此数码宝贝转换为活跃状态。",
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
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| other_deleted_in_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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

    // [On Play]: 2 face-up security cards → suspend 2 opponent Digimon, then lock all of them.
    #[test]
    fn on_play_suspends_one_per_faceup_sec_and_locks() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-056".into()];
        // 2 face-up + 1 face-down security cards → suspend up to 2 opponents.
        g.players[0].security = vec![
            SecCard {
                card: "T-OPP".into(),
                faceup: true,
            },
            SecCard {
                card: "T-OPP".into(),
                faceup: true,
            },
            SecCard {
                card: "T-OPP".into(),
                faceup: false,
            },
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        g.players[1].battle.push(inst(12, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut suspended = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    suspended += 1;
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            suspended, 2,
            "one suspend pick per face-up security card (2)"
        );
        let c = e.committed();
        let n_susp = c.players[1].battle.iter().filter(|i| i.suspended).count();
        assert_eq!(n_susp, 2, "exactly 2 opponent Digimon were suspended");
        // All 3 opponent Digimon carry the unsuspend lock.
        for iid in [10, 11, 12] {
            assert!(
                crate::collect_modifiers(c, &reg, iid)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "all opponent Digimon are unsuspend-locked"
            );
        }
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve.
    #[test]
    fn when_digivolving_suspends_one_per_faceup_sec_and_locks() {
        static SRC5: CardDef = CardDef {
            number: "T-S5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S5"], false));
        g.players[0].hand = vec!["BT18-056".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[0].security = vec![SecCard {
            card: "T-OPP".into(),
            faceup: true,
        }];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // Resolve pending effects in queue order.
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
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the opponent Digimon was suspended (1 face-up security)"
        );
    }

    // [All Turns][OPT]: when ANOTHER Digimon is deleted in battle, TigerVespamon may unsuspend.
    // Driven through a real battle: TigerVespamon (suspended) survives while another of its own
    // Digimon is deleted in the battle.
    #[test]
    fn unsuspends_when_other_digimon_deleted_in_battle() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1 attacks p0's weak Digimon
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        // TigerVespamon (p0), suspended; another p0 Digimon (weak) that will lose the battle.
        g.players[0].battle.push(inst(1, &["BT18-056"], true)); // suspended observer
        let mut weak = inst(2, &["T-OPP"], false); // 5000, will be deleted in battle
        weak.suspended = true; // §11-2-7: a Digimon can only be attacked while suspended
        g.players[0].battle.push(weak);
        // p1 attacker strong enough to delete the weak p0 Digimon (a §11-2-7 attack on a Digimon).
        let mut big = inst(10, &["T-OPP"], false);
        big.buffs_mut().push(Buff::rule(
            BuffKind::Dp(20000),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // unsuspend
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the weak Digimon was deleted in battle"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "TigerVespamon unsuspended when another Digimon was deleted in battle (Q2988)"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_face_up_count_can_select_rested_opponents_and_keeps_lock()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for rested in [false, true] {
            // Trusted snapshot: Lillymon supplies a green Lv.5 evolution line and two security cards are face up.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![state_instance(1, &["ST4-10"], false)];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].security =
                vec![SecCard::up("ST1-03".into()), SecCard::up("ST1-03".into())];
            game.players[1].battle = vec![
                state_instance(10, &["ST1-03"], rested),
                state_instance(11, &["ST1-03"], false),
                state_instance(12, &["ST1-03"], true),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1
                    })
                ),
                StepResult::AwaitDecision
            );
            for (chosen, expected) in [(10, vec![10, 11, 12]), (11, vec![11, 12])] {
                let d = engine.decision().ok_or("counted suspend selection")?;
                let DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } = d.kind.selection_kind()
                else {
                    return Err("opponent selection".into());
                };
                assert_eq!(options, &expected);
                assert_eq!((*min, *max), (1, 1));
                let result =
                    state_selection_answer(&mut engine, &registry, Answer::Iids(vec![chosen]))?;
                assert_eq!(
                    result,
                    if chosen == 10 {
                        StepResult::AwaitDecision
                    } else {
                        StepResult::Idle
                    }
                );
            }
            assert_eq!(engine.committed().memory, 6);
            for iid in [10, 11, 12] {
                assert_eq!(
                    engine.committed().players[1]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(true)
                );
                assert!(
                    crate::collect_modifiers(engine.committed(), &registry, iid)
                        .contains(&Modifier::Restrict(Restriction::Unsuspend))
                );
            }
        }
        Ok(())
    }

    #[test]
    fn state_selection_active_self_can_accept_or_decline_battle_deletion_opt()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept) in [(false, true), (true, true), (false, false)] {
            // Trusted snapshot: old opposing Lillymon defeats a rested Agumon; TigerVespamon is another Digimon.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.turn = 1;
            game.memory = -5;
            game.players[0].battle = vec![
                state_instance(1, &[CARD.number], rested),
                state_instance(2, &["ST1-03"], true),
                state_instance(3, &["ST1-03"], true),
            ];
            game.players[1].battle = vec![
                state_instance(10, &["ST4-10"], false),
                state_instance(11, &["ST4-10"], false),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Digimon(2)
                    })
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine
                    .decision()
                    .ok_or("self optional activation")?
                    .prompt
                    .label
                    .as_ref(),
                Some(&*UNSUSPEND_GATE)
            );
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Bool(accept))?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .map(|i| i.suspended),
                Some(rested && !accept)
            );
            assert_eq!(
                engine
                    .committed()
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == CARD.number)
                    .map(|(_, count)| *count)
                    .sum::<u8>(),
                u8::from(accept)
            );
            let second = state_input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 11,
                    target: crate::AttackTargetData::Digimon(3),
                }),
            );
            if accept {
                assert_eq!(
                    second,
                    StepResult::Idle,
                    "the accepted no-op spent this turn's use"
                );
            } else {
                assert_eq!(
                    second,
                    StepResult::AwaitDecision,
                    "declining preserved this turn's use"
                );
                assert_eq!(
                    state_selection_answer(&mut engine, &registry, Answer::Bool(true))?,
                    StepResult::Idle
                );
            }
        }
        Ok(())
    }
}
