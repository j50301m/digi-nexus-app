//! Auto-driving the bot seat after a human step.
//!
//! `api` is the seam that joins `live-match`'s one-step [`advance_record`] with `match-ai`'s
//! brain: after a human action/answer (or at creation when the bot moves first), this steps the
//! bot for as long as IT is the seat to act, so the response handed back to the human is already
//! "your turn / game over". Deliberately NOT in `live-match` (which stays a transport-free,
//! one-step core) nor in `match-ai` (pure strategy) — the multi-step "auto-play a seat" policy
//! is delivery, which is `api`'s job.

use std::collections::HashSet;

use engine_core::{Action, DecisionKind, EngineFault, Pid, Registry};
use live_match::{BotSeat, MatchRecord, StepOp, StepProjection, advance_record};
use match_ai::{BotBrain, BotChoice, BotInput, Difficulty, SplitMix64, make_brain};

use super::display::BotStep;

/// Defensive hard cap on bot steps per drive. Each step normally advances the board (every
/// choice is a real legal move), so this only backstops a pathological loop.
const MAX_BOT_STEPS: u32 = 300;

/// Guard ⑤: how many times the SAME action may commit producing NO facts (a no-op, e.g.
/// a `[Main]` whose combo can't assemble) before it is dead-listed and withheld from the brain —
/// so the bot picks a different move (typically ending its turn) instead of looping forever on it.
const NOOP_LIMIT: u32 = 3;

/// The outcome of driving the bot seat: the advanced record + final projection, plus the
/// per-step player-perspective snapshots and the union of card ids they reference
/// (so the caller enriches them into the one display map).
pub(crate) struct BotDriveOut {
    pub record: MatchRecord,
    pub proj: StepProjection,
    pub steps: Vec<BotStep>,
    pub card_ids: HashSet<String>,
}

/// Drive the configured bot seat (if any) until it is no longer the seat to act. Resolves the
/// difficulty to a brain, then runs the step loop. DB-free — the caller persists the record.
pub(crate) fn auto_drive_bot(
    registry: &Registry,
    record: MatchRecord,
    proj: StepProjection,
) -> Result<BotDriveOut, live_match::StepError> {
    let Some(bot) = record.origin.bot else {
        // human-vs-human: nothing to drive, no replay steps.
        return Ok(BotDriveOut {
            record,
            proj,
            steps: Vec::new(),
            card_ids: HashSet::new(),
        });
    };
    let battle_cards = proj.views.get(bot.seat).map_or(0, |seat| {
        seat.view
            .players
            .iter()
            .map(|player| player.battle.len())
            .sum()
    });
    let brain = make_brain(Difficulty::from_u8(bot.difficulty), battle_cards);
    drive(brain.as_ref(), bot.seat, registry, record, proj)
}

/// A drive break that leaves the BOT's own decision pending strands it in the
/// stored record. Log the kind for diagnosis; transport gates the private decision and
/// get_state can retry the drive using public pending metadata.
fn warn_stranded(proj: &StepProjection) {
    if let Some(d) = &proj.output.decision {
        // Variant tag only — a ChooseCards/ChooseGrouped debug dump can be kilobytes.
        let kind = match &d.kind {
            DecisionKind::Optional { .. } => "Optional",
            DecisionKind::Confirm => "Confirm",
            DecisionKind::ChooseDigimon { .. } => "ChooseDigimon",
            DecisionKind::ChooseDigimonMulti { .. } => "ChooseDigimonMulti",
            DecisionKind::ChooseDigimonSumCapped { .. } => "ChooseDigimonSumCapped",
            DecisionKind::ChooseCards { .. } => "ChooseCards",
            DecisionKind::ChooseCardsSumCapped { .. } => "ChooseCardsSumCapped",
            DecisionKind::ChooseGrouped { .. } => "ChooseGrouped",
            DecisionKind::ChooseMaterials { .. } => "ChooseMaterials",
            DecisionKind::OrderCards { .. } => "OrderCards",
            DecisionKind::ChooseNumber { .. } => "ChooseNumber",
            DecisionKind::DeclareLoopCount => "DeclareLoopCount",
            DecisionKind::ChooseMode { .. } => "ChooseMode",
            DecisionKind::YesNo => "YesNo",
            DecisionKind::ChoosePendingEffect { .. } => "ChoosePendingEffect",
            DecisionKind::ChooseReaction { .. } => "ChooseReaction",
            DecisionKind::ChooseRevealedRoles { .. } => "ChooseRevealedRoles",
        };
        tracing::warn!(
            chooser = d.chooser,
            kind,
            "bot drive breaking on the bot's own pending decision"
        );
    }
}

/// Is this projection stranded on the BOT's own pending decision? The single
/// predicate shared by the `get_state` heal and its unit test.
pub(crate) fn stranded_on_bot(bot: Option<BotSeat>, output: &live_match::StepOutput) -> bool {
    bot.is_some_and(|b| {
        output.result.is_none() && output.decision.as_ref().map(|d| d.chooser) == Some(b.seat)
    })
}

/// A board the human cannot play: nobody has won, there is no decision to answer, and it is
/// still the BOT's move. A drive that faulted and ends here has handed the human a dead table.
fn dead_ends_on_bot(bot_seat: Pid, output: &live_match::StepOutput) -> bool {
    output.result.is_none() && output.decision.is_none() && output.to_act == bot_seat
}

/// The brain-agnostic step loop: while `bot_seat` is the one to act, ask `brain` and apply its
/// choice. Never panics and never loops forever — five guards:
///   ① a hard step cap,
///   ② a panicking card (`advance_record`'s `Err`) ends the drive at the last good state; an
///      abandoned step (a `fault` on the projection) adopts the RECOVERY the engine handed back
///      — the board without the action — and, if the step committed NOTHING, WITHHOLDS that
///      action and drives on, giving up only once every legal move has been abandoned; a step
///      that committed before faulting ends the drive on that board instead,
///   ③ a brain that returns `None` (no legal choice) ends the drive,
///   ④ a no-progress check (a rejected answer that doesn't advance the record),
///   ⑤ a repeated no-op Act (commits but produces no facts NOOP_LIMIT times) is dead-listed and
///      withheld from the brain, so it switches to a productive move / ends its turn.
/// Split out (brain injected) so the guards are unit-testable with a deliberately broken brain.
fn drive(
    brain: &dyn BotBrain,
    bot_seat: Pid,
    registry: &Registry,
    mut record: MatchRecord,
    mut proj: StepProjection,
) -> Result<BotDriveOut, live_match::StepError> {
    // The human seat is the other one; snapshot ITS view after each committed bot step.
    let player_seat = if bot_seat == 0 { 1 } else { 0 };
    let seed = record.origin.seed;
    let mut steps = 0u32;
    let mut out_steps: Vec<BotStep> = Vec::new();
    let mut card_ids: HashSet<String> = HashSet::new();
    // The HUMAN step that triggered this drive, as a replayable step of its own. Once the
    // drive runs, the response's final projection is the LAST bot step's — the human step's
    // events (its own effect activating, the deletions it caused) would otherwise never reach
    // the client's animation layers, only the log. Prepended after the loop iff the drive
    // produced steps and the entry actually carried events to show.
    let entry_step = proj.views.get(player_seat).map(|pv| {
        (
            BotStep {
                pending_attack: proj
                    .output
                    .decision
                    .as_ref()
                    .is_some_and(|d| d.prompt.attack.is_some()),
                view: pv.view.clone(),
                board_seq: proj.output.board_seq,
                board_base_seq: proj.output.board_base_seq,
                board_deltas: pv.deltas.clone(),
                events: proj
                    .output
                    .events
                    .project(engine_core::EventViewer::Seat(player_seat)),
                log_seq: record.log.last().map(|e| e.seq),
                committed: proj.output.steps_committed > 0,
                in_flight_from: proj.output.in_flight_from,
            },
            pv.card_ids.clone(),
        )
    });
    // Guard ⑤ state (reset per drive): per-action "committed-but-produced-nothing"
    // streaks, and the actions withheld from the brain once a streak reaches NOOP_LIMIT.
    let mut noop_counts: Vec<(Action, u32)> = Vec::new();
    let mut dead: Vec<Action> = Vec::new();
    // Guard ② state (reset per drive): the actions the engine ABANDONED. Withheld like a
    // dead-listed no-op, but never handed back by the empty-list fallback below — re-picking one
    // only faults again.
    let mut abandoned: Vec<Action> = Vec::new();
    // The fault of the LAST abandoned step of this drive. `proj.fault` only ever describes the
    // step that produced it, so a later step that succeeds clears it — and the drive can still
    // end on a board only the abandoned action could have moved past. Reconciled at the one exit
    // below, so no `break` has to remember to do it. Seeded from the step that HANDED the drive
    // this board: a creation whose opening was abandoned passes that projection straight in, and
    // the first successful bot step would otherwise wipe the only record of it.
    let mut last_fault: Option<EngineFault> = proj.fault;
    // A last-resort retry per stuck DECISION with the random (difficulty-0)
    // brain before a guard-③/④ break (a ③-then-④ chain can spend two random attempts —
    // each seeded differently; strictly safer than stranding). Breaking on the bot's own pending decision strands
    // it in the stored record. Transport hides that decision from the human; a legal fallback
    // lets the match continue without another heal request.
    let mut force_fallback = false;
    let mut fallback_spent = false;
    loop {
        if proj.output.result.is_some() {
            break;
        }
        // While paused the chooser acts; otherwise the turn player. Stop as soon as it is NOT
        // the bot — that is the human's cue.
        let chooser = proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(proj.output.to_act);
        if chooser != bot_seat {
            break;
        }
        if steps >= MAX_BOT_STEPS {
            warn_stranded(&proj);
            break; // guard ①
        }
        steps += 1;

        let Some(seat_view) = proj.views.get(bot_seat) else {
            break; // out-of-range seat → nothing to drive
        };
        // Guards ② and ⑤ both WITHHOLD actions from the brain, and differ in what happens when
        // withholding leaves nothing: a no-op is harmless to re-offer, but an ABANDONED action
        // only faults again — so a board where every legal move has been abandoned has nothing
        // left for the bot to do and the drive stops on the last fault.
        let offerable: Vec<Action> = proj
            .output
            .legal_actions
            .iter()
            .filter(|a| !abandoned.contains(a))
            .cloned()
            .collect();
        if offerable.is_empty() && !proj.output.legal_actions.is_empty() {
            break; // guard ②
        }
        let live: Vec<Action> = offerable
            .iter()
            .filter(|a| !dead.contains(a))
            .cloned()
            .collect();
        let legal_for_brain: &[Action] = if live.is_empty() { &offerable } else { &live };
        let input = match &proj.output.decision {
            Some(d) => BotInput::Answer {
                view: &seat_view.view,
                decision: d,
            },
            None => BotInput::Act {
                view: &seat_view.view,
                legal: legal_for_brain,
            },
        };
        // Deterministic per-step seed derived from the match seed + progress counters.
        let mut rng =
            SplitMix64::seeded(seed ^ (record.next_seq as u64).rotate_left(17) ^ steps as u64);
        // The continuation feeds simulating brains (hard); view-only brains ignore it.
        let primary = if force_fallback {
            force_fallback = false;
            make_brain(Difficulty::from_u8(0), 0).decide_with_cont(
                input,
                Some(&record.cont),
                registry,
                &mut rng,
            )
        } else {
            brain.decide_with_cont(input, Some(&record.cont), registry, &mut rng)
        };
        // guard ③ + : a brain with no choice for the bot's own DECISION falls back to
        // the random brain once (`BotInput` is `Copy`); only an Act-phase None still breaks.
        let choice = match primary {
            Some(c) => c,
            None if proj.output.decision.is_some() => {
                tracing::warn!(
                    "bot brain had no answer for its own decision; using the random fallback"
                );
                match make_brain(Difficulty::from_u8(0), 0).decide_with_cont(
                    input,
                    Some(&record.cont),
                    registry,
                    &mut rng,
                ) {
                    Some(c) => c,
                    None => {
                        warn_stranded(&proj);
                        break;
                    }
                }
            }
            None => break, // guard ③
        };
        // Capture an Act choice for guard ⑤ before `choice` is moved into `op`.
        let acted_action = match &choice {
            BotChoice::Act(a) => Some(a.clone()),
            BotChoice::Answer(_) => None,
        };
        let op = match choice {
            BotChoice::Act(a) => StepOp::Act(a),
            BotChoice::Answer(a) => StepOp::Resume(a),
        };

        let prev_seq = record.next_seq;
        let prev_answers = record.cont.answers.len();
        let resumed = matches!(op, StepOp::Resume(_));
        // A resume abandons the action it was RESOLVING, which the recovery drops — so read it
        // off the pre-step record while it is still there.
        let in_flight = record.cont.in_flight.clone();
        // Clone so the rare `Err` (a panicking card, or a step the engine abandoned) leaves
        // the LAST good state to hand back.
        let (next_rec, next_proj) = match advance_record(registry, record.clone(), op) {
            // guard ② (abandoned): the engine gave up on this step but still handed back the
            // board WITHOUT the action. Adopt it either way — keeping the pre-step record would
            // store an in-flight action that faults again on every later request — and then
            // split on how far the step got.
            Ok((r, p)) if p.fault.is_some() => {
                // Something COMMITTED before the fault (an action that chained the system
                // `OpenTurn` into it): the board moved on, the record kept that commit, and the
                // action is not one to withhold — re-offering the board without it is a lie.
                // Stop and hand the human the half that stuck, failure included.
                if !p.output.completed.is_empty() {
                    warn_stranded(&p);
                    record = r;
                    proj = p;
                    break;
                }
                // Nothing committed: withhold the action that faulted and keep driving. Stopping
                // here instead left the recovery with the BOT still to act and no decision
                // pending, which is a table the human cannot play and the `get_state` heal
                // cannot reach.
                last_fault = p.fault;
                tracing::warn!(
                    fault = ?p.fault,
                    "bot step abandoned; withholding that action and driving on"
                );
                if let Some(a) = acted_action.or(in_flight)
                    && !abandoned.contains(&a)
                {
                    abandoned.push(a);
                }
                record = r;
                proj = p;
                continue;
            }
            Ok(v) => v,
            Err(live_match::StepError::Faulted(fault)) => {
                proj.fault = Some(fault);
                tracing::warn!(?fault, "bot step could not return a recovery projection");
                warn_stranded(&proj);
                break;
            }
            Err(live_match::StepError::Recording(error)) => {
                return Err(live_match::StepError::Recording(error));
            }
            Err(live_match::StepError::Panicked) => {
                warn_stranded(&proj); // guard ② — a resume that fails must be diagnosable
                break;
            }
        };
        // guard ④: no progress — the bot's answer was REJECTED. The engine drops an
        // unconsumed answer at pause, so acceptance always grows the retained list; a
        // same-length list with no commit means the resume bounced. (Decision equality was
        // the old signal and misfired when a card queues two IDENTICAL serial gates —
        // EX12-034's double ask — reading the bot's accepted "no" as a rejection and
        // stranding the match.) : retry the SAME decision once with the random
        // brain; a second rejection breaks for real.
        if resumed && next_rec.next_seq == prev_seq && next_rec.cont.answers.len() == prev_answers {
            if next_proj.output.decision.is_some() && !force_fallback && !fallback_spent {
                fallback_spent = true;
                force_fallback = true;
                continue;
            }
            warn_stranded(&proj);
            break;
        }
        fallback_spent = false;
        // guard ⑤: an Act that COMMITTED (no pending decision) but produced NO facts did
        // nothing. If the same action no-ops NOOP_LIMIT times it is dead-listed and withheld next
        // iteration, so the bot picks a different move (typically ending its turn) instead of
        // looping forever on a no-op activation. A run that DID produce facts resets the streak.
        if let Some(a) = &acted_action {
            let produced_nothing =
                next_proj.output.decision.is_none() && !next_proj.output.events.has_processing();
            let count = match noop_counts.iter_mut().find(|(act, _)| act == a) {
                Some((_, c)) => {
                    *c = if produced_nothing { *c + 1 } else { 0 };
                    *c
                }
                None => {
                    let c = u32::from(produced_nothing);
                    noop_counts.push((a.clone(), c));
                    c
                }
            };
            if count >= NOOP_LIMIT && !dead.contains(a) {
                dead.push(a.clone());
            }
        }
        // Did THIS step commit its action? One committed action appends exactly one log
        // entry, so the seq counter advancing is the commit signal; a step that paused
        // mid-resolution (an answered pick inside a still-pending effect) appends nothing.
        let committed = next_rec.next_seq != prev_seq;
        record = next_rec;
        // B2: snapshot this bot step from the human's perspective for client replay.
        if let Some(pv) = next_proj.views.get(player_seat) {
            out_steps.push(BotStep {
                pending_attack: next_proj
                    .output
                    .decision
                    .as_ref()
                    .is_some_and(|d| d.prompt.attack.is_some()),
                view: pv.view.clone(),
                board_seq: next_proj.output.board_seq,
                board_base_seq: next_proj.output.board_base_seq,
                board_deltas: pv.deltas.clone(),
                events: next_proj
                    .output
                    .events
                    .project(engine_core::EventViewer::Seat(player_seat)),
                // This step's committed log high-water. A committing step appends one entry
                // per completed action (a turn-ending action plus its chained
                // OpenTurn can land together), so the tail is the HIGHEST seq this step wrote;
                // a non-committing intermediate step (an answered pick inside a still-pending
                // effect) appends nothing, so the tail is the PREVIOUS commit's seq — the FE
                // reveal is idempotent for stale seqs.
                log_seq: record.log.last().map(|e| e.seq),
                committed,
                in_flight_from: next_proj.output.in_flight_from,
            });
            card_ids.extend(pv.card_ids.iter().cloned());
        }
        proj = next_proj;
    }
    // The drive's single exit: withholding an abandoned action is only a recovery while the bot
    // goes on to move. Ending with the bot still to act and nothing pending means the withheld
    // action is why the table is stuck, so the fault travels with the board instead of the reply
    // reading as a success and leaving the human with no move and no reason.
    if proj.fault.is_none()
        && let Some(f) = last_fault
        && dead_ends_on_bot(bot_seat, &proj.output)
    {
        proj.fault = Some(f);
    }
    if !out_steps.is_empty()
        && let Some((entry, entry_cards)) = entry_step
        && !entry.events.is_empty()
    {
        out_steps.insert(0, entry);
        card_ids.extend(entry_cards);
    }
    Ok(BotDriveOut {
        record,
        proj,
        steps: out_steps,
        card_ids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn drive(
        brain: &dyn BotBrain,
        seat: Pid,
        registry: &Registry,
        record: MatchRecord,
        projection: StepProjection,
    ) -> BotDriveOut {
        super::drive(brain, seat, registry, record, projection)
            .expect("the drive is not capture-limited")
    }
    mod reported_corpus {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../match-ai/src/test_corpus.rs"
        ));
    }

    #[test]
    #[ignore = "host-dependent complete API bot-drive latency acceptance"]
    fn real_card_expert_api_drive_latency() {
        let registry = engine_core::card_registry();
        let positions = reported_corpus::reported_positions(&registry);
        let mut failures = Vec::new();
        for (index, _) in reported_corpus::RESPONSE_CASES {
            let (_, cont) = positions
                .iter()
                .find(|(position, _)| *position == index)
                .unwrap();
            let (mut record, _) = fresh(
                668 ^ index as u64,
                Some(BotSeat {
                    seat: 1,
                    difficulty: 3,
                }),
            );
            record.cont = cont.clone();
            record.origin.manual_breeding_skip = record.cont.committed.manual_breeding_skip;
            let (record, projection) = start_from(&registry, record);
            let battle_cards: usize = projection.views[1]
                .view
                .players
                .iter()
                .map(|player| player.battle.len())
                .sum();
            assert_eq!(
                battle_cards >= 5,
                reported_corpus::response_target(index).as_secs() == 10,
                "fixed classification changed for case {index}"
            );
            let start = std::time::Instant::now();
            let out = auto_drive_bot(&registry, record, projection).unwrap();
            let elapsed = start.elapsed();
            let target = reported_corpus::response_target(index);
            println!(
                "api_case={index} drive_ms={:.3} target_ms={} within_target={} bot_inputs={}",
                elapsed.as_secs_f64() * 1000.,
                target.as_millis(),
                elapsed <= target,
                out.record.inputs.len()
            );
            assert!(
                out.proj.fault.is_none(),
                "case {index}: {:?}",
                out.proj.fault
            );
            assert!(
                !out.record.inputs.is_empty(),
                "case {index} did not progress"
            );
            let chooser = out
                .proj
                .output
                .decision
                .as_ref()
                .map(|decision| decision.chooser)
                .unwrap_or(out.proj.output.to_act);
            assert!(
                out.proj.output.result.is_some() || chooser == 0,
                "case {index} stranded the bot"
            );
            let saved = serde_json::to_value(&out.record.cont).unwrap();
            let roundtrip: engine_core::Continuation =
                serde_json::from_value(saved.clone()).unwrap();
            assert_eq!(serde_json::to_value(roundtrip).unwrap(), saved);
            if elapsed > target {
                failures.push((index, elapsed));
            }
        }
        assert!(
            failures.is_empty(),
            "API responses exceeded fixed targets: {failures:?}"
        );
    }
    use engine_core::{
        Answer, CardDef, CardNumber, CardType, Color, Continuation, Deck, Effect, EffectBox,
        EffectLocation, Game, Iid, Instance, Phase, When, card_registry,
    };
    use live_match::test_cards::registry_with_fault_cards;
    use live_match::{BotSeat, EngineInput, MatchOrigin, MatchRecord, run_step};

    #[test]
    #[ignore = "paired complete-drive Expert strength calibration"]
    fn paired_real_card_expert_api_games() {
        let raw: serde_json::Value = serde_json::from_str(reported_corpus::CORPUS_JSON).unwrap();
        let manual_skip = raw["manual_breeding_skip"].as_bool().unwrap();
        run_paired_expert_games(
            "reported",
            || {
                let deck = |key: &str| Deck {
                    main: serde_json::from_value(raw[key]["main"].clone()).unwrap(),
                    eggs: serde_json::from_value(raw[key]["eggs"].clone()).unwrap(),
                };
                [deck("deck_a"), deck("deck_b")]
            },
            manual_skip,
        );
    }

    #[test]
    #[ignore = "paired starter-deck Expert strength calibration"]
    fn paired_starter_expert_api_games() {
        run_paired_expert_games(
            "starter",
            || {
                let deck = |set: &str| Deck {
                    main: [4u8, 4, 4, 4, 4, 4, 4, 2, 2, 2, 4, 4, 2, 2, 4]
                        .into_iter()
                        .enumerate()
                        .flat_map(|(index, count)| {
                            std::iter::repeat_n(
                                format!("{set}-{:02}", index + 2),
                                usize::from(count),
                            )
                        })
                        .collect(),
                    eggs: vec![format!("{set}-01"); 4],
                };
                [deck("ST1"), deck("ST2")]
            },
            false,
        );
    }

    fn run_paired_expert_games(matchup: &str, decks: impl Fn() -> [Deck; 2], manual_skip: bool) {
        let registry = engine_core::card_registry();
        let candidate_mode =
            std::env::var("BOT_BENCH_MODE").unwrap_or_else(|_| "production".into());
        let mut candidate_wins = 0;
        let mut control_wins = 0;
        for seed in [1, 17, 59, 101] {
            let mut first_tape: Option<Vec<u8>> = None;
            for candidate_seat in 0..2 {
                let [a, b] = decks();
                for deck in [&a, &b] {
                    assert_eq!(deck.main.len(), 50);
                    assert!(live_match::construction_violation(&registry, deck).is_none());
                }
                let (engine, _) = engine_core::Engine::begin(a, b, 0, seed, &registry);
                let (mut record, _) = fresh(seed, None);
                record.cont = engine.snapshot();
                record.origin.manual_breeding_skip = manual_skip;
                record.cont.committed.manual_breeding_skip = record.origin.manual_breeding_skip;
                let (mut record, mut projection) = start_from(&registry, record);
                let start = std::time::Instant::now();
                for response in 0..1000 {
                    if projection.output.result.is_some() {
                        break;
                    }
                    let chooser = projection
                        .output
                        .decision
                        .as_ref()
                        .map(|decision| decision.chooser)
                        .unwrap_or(projection.output.to_act);
                    let battle_cards = projection
                        .views
                        .get(chooser)
                        .unwrap()
                        .view
                        .players
                        .iter()
                        .map(|player| player.battle.len())
                        .sum();
                    let brain: Box<dyn BotBrain> = if chooser != candidate_seat {
                        Box::new(
                            match_ai::SearchBot::expert()
                                .with_time_limit(std::time::Duration::from_secs(30)),
                        )
                    } else {
                        match candidate_mode.as_str() {
                            "production" => make_brain(Difficulty::Expert, battle_cards),
                            "clock-4s" => Box::new(
                                match_ai::SearchBot::expert()
                                    .with_time_limit(std::time::Duration::from_secs(4)),
                            ),
                            _ => panic!("unknown paired candidate: {candidate_mode}"),
                        }
                    };
                    let previous_inputs = record.inputs.len();
                    let out = drive(brain.as_ref(), chooser, &registry, record, projection);
                    assert!(
                        out.proj.fault.is_none(),
                        "seed={seed} seat={candidate_seat} response={response}: {:?}",
                        out.proj.fault
                    );
                    assert!(
                        out.record.inputs.len() > previous_inputs,
                        "paired drive made no progress"
                    );
                    record = out.record;
                    projection = out.proj;
                    println!(
                        "paired_response matchup={matchup} seed={seed} candidate_seat={candidate_seat} response={response} chooser={chooser} turn={} inputs={}",
                        record.cont.committed.turn_count,
                        record.inputs.len()
                    );
                }
                let result = projection
                    .output
                    .result
                    .expect("do not count a truncated game as a draw");
                let tape = serde_json::to_vec(&record.inputs).unwrap();
                if let Some(first) = &first_tape {
                    println!(
                        "paired_tape matchup={matchup} mode={candidate_mode} seed={seed} equal_between_assignments={}",
                        *first == tape
                    );
                } else {
                    first_tape = Some(tape);
                }

                if let engine_core::GameResult::Win { player } = result {
                    if player == candidate_seat {
                        candidate_wins += 1;
                    } else {
                        control_wins += 1;
                    }
                }
                println!(
                    "paired_api matchup={matchup} mode={candidate_mode} seed={seed} candidate_seat={candidate_seat} result={result:?} inputs={} elapsed_s={:.3}",
                    record.inputs.len(),
                    start.elapsed().as_secs_f64()
                );
            }
        }
        println!(
            "paired_api matchup={matchup} mode={candidate_mode} games=8 candidate_wins={candidate_wins} control_wins={control_wins} draws={}",
            8 - candidate_wins - control_wins
        );
    }

    #[test]
    fn persistent_dependency_bot_reports_the_cancelled_projection() {
        struct ActivateAndAccept;
        impl BotBrain for ActivateAndAccept {
            fn decide(
                &self,
                input: BotInput<'_>,
                _: &Registry,
                _: &mut SplitMix64,
            ) -> Option<BotChoice> {
                match input {
                    BotInput::Act { legal, .. }
                        if legal.contains(&Action::ActivateMain { iid: 81 }) =>
                    {
                        Some(BotChoice::Act(Action::ActivateMain { iid: 81 }))
                    }
                    BotInput::Answer { .. } => Some(BotChoice::Answer(Answer::Bool(true))),
                    _ => None,
                }
            }
        }
        let registry = registry_with_fault_cards();
        let scenario = live_match::Scenario {
            turn: 1,
            phase: Phase::Main,
            memory: -10,
            turn_count: 2,
            bot: Some(BotSeat {
                seat: 1,
                difficulty: 0,
            }),
            seed: 3,
            players: [Default::default(), Default::default()],
        };
        let (mut record, _) = scenario_start(&registry, &scenario);
        record.cont =
            engine_core::Engine::new(live_match::test_cards::query_cycle_board(1), &registry)
                .snapshot();
        record.cont.committed.manual_breeding_skip = record.origin.manual_breeding_skip;
        let before = serde_json::to_value(&record.cont.committed).unwrap();
        let before_log = serde_json::to_value(&record.log).unwrap();
        let (record, projection) = start_from(&registry, record);
        let output = drive(&ActivateAndAccept, 1, &registry, record, projection);
        assert_eq!(
            output.proj.fault,
            Some(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(
            serde_json::to_value(&output.record.cont.committed).unwrap(),
            before
        );
        assert!(output.record.cont.in_flight.is_none());
        assert!(output.record.cont.answers.is_empty());
        assert!(output.proj.output.decision.is_none());
        assert_eq!(
            serde_json::to_value(&output.record.log).unwrap(),
            before_log
        );
    }

    fn deck() -> Deck {
        Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        }
    }

    /// A fresh match (paused on the first player's mulligan) wrapped in a record with `bot`.
    fn fresh(seed: u64, bot: Option<BotSeat>) -> (MatchRecord, StepProjection) {
        fresh_first(seed, 0, bot)
    }

    /// Like [`fresh`] but with an explicit first player — to cover a bot on seat 1 going first.
    fn fresh_first(seed: u64, first: Pid, bot: Option<BotSeat>) -> (MatchRecord, StepProjection) {
        let reg = card_registry();
        let (cont, proj) = run_step(
            &reg,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first,
                seed,
            },
        )
        .expect("begin");
        let rec = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first,
                seed,
                bot,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        (rec, proj)
    }

    #[test]
    fn no_bot_is_a_noop() {
        let reg = card_registry();
        let (rec, proj) = fresh(1, None);
        let to_act = proj.output.to_act;
        let decision = proj.output.decision.clone();
        let out = auto_drive_bot(&reg, rec, proj).unwrap();
        assert!(
            out.steps.is_empty() && out.card_ids.is_empty(),
            "human-vs-human collects no replay steps / card ids (B2)"
        );
        assert_eq!(
            out.proj.output.to_act, to_act,
            "human-vs-human is untouched"
        );
        assert_eq!(out.proj.output.decision, decision);
    }

    #[test]
    fn bots_finish_private_inspection_without_leaking_ineligible_cards() {
        let registry = card_registry();
        for difficulty in 0..=3 {
            for eligible in 0..=2 {
                let bot = Some(BotSeat {
                    seat: 0,
                    difficulty,
                });
                let (mut record, _) = fresh(7, bot);
                // Scenario fixture: real BT18 search, independent of normal deck setup.
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.turn_count = 3;
                game.memory = 5;
                crate::edit_players(&mut game, |players| {
                    players[0].battle = vec![Instance::new(1, vec!["ST3-04".into()])];
                });
                crate::edit_players(&mut game, |players| {
                    players[0].hand = vec!["BT18-037".into()];
                });
                crate::edit_players(&mut game, |players| {
                    players[0].deck = vec!["ST1-02".into(); 5];
                });
                crate::edit_players(&mut game, |players| {
                    players[1].deck = vec!["ST1-02".into(); 5];
                });
                crate::edit_players(&mut game, |players| {
                    players[1].security = vec!["ST1-02".into(); 5];
                });
                crate::edit_players(&mut game, |players| {
                    players[0].security = vec!["BT18-037".into(); eligible];
                });
                crate::edit_players(&mut game, |players| {
                    players[0].security.push("ST2-13".into());
                });
                record.cont = Continuation {
                    committed: game,
                    in_flight: None,
                    answers: vec![],
                    pregame: None,
                };
                let (record, projection) = advance_record(
                    &registry,
                    record,
                    StepOp::Act(Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }),
                )
                .expect("digivolve");
                let decision = projection
                    .output
                    .decision
                    .as_ref()
                    .expect("inspection pause");
                assert!(
                    matches!(&decision.kind, DecisionKind::ChooseCards { options, min: 0, .. } if options.len() == eligible)
                );
                assert_eq!(
                    decision.prompt.inspection.as_ref().unwrap().cards.len(),
                    eligible + 1
                );
                let output = auto_drive_bot(&registry, record, projection).unwrap();
                assert!(
                    !stranded_on_bot(bot, &output.proj.output),
                    "difficulty {difficulty}, eligible {eligible}"
                );
                assert!(
                    output.record.cont.in_flight.is_none()
                        || output
                            .proj
                            .output
                            .decision
                            .as_ref()
                            .is_some_and(|d| d.chooser == 1)
                );
                assert!(!output.card_ids.contains("ST2-13"));
                assert!(
                    !serde_json::to_string(&output.steps)
                        .unwrap()
                        .contains("ST2-13"),
                    "private sentinel in human playback"
                );
                assert!(
                    !serde_json::to_string(
                        &output
                            .record
                            .log
                            .iter()
                            .map(|entry| entry.project(engine_core::EventViewer::Seat(1)))
                            .collect::<Vec<_>>()
                    )
                    .unwrap()
                    .contains("ST2-13"),
                    "private sentinel in log"
                );
            }
        }
    }

    #[test]
    fn bot_drive_collects_player_perspective_replay_steps() {
        // B2: each auto-played bot step is snapshotted from the HUMAN's perspective (never the
        // bot's — no hidden-info leak) for the client to replay. Reverting the `out_steps.push`
        // collection in `drive` leaves `steps` empty → this fails.
        let reg = card_registry();
        // Bot on seat 0 (the first player) drives its opening; the human is seat 1.
        let (rec, proj) = fresh(
            2,
            Some(BotSeat {
                seat: 0,
                difficulty: 0,
            }),
        );
        let out = auto_drive_bot(&reg, rec, proj).unwrap();
        assert!(
            !out.steps.is_empty(),
            "the bot's auto-played steps must be collected for replay"
        );
        for step in &out.steps {
            assert_eq!(
                step.view.viewer, 1,
                "replay snapshots must use the HUMAN's masked view, not the bot's"
            );
        }
    }

    #[test]
    fn each_replayed_bot_step_carries_its_own_board_stream() {
        // A replayed step's `board_deltas` are patches on THAT step's `view`. If every
        // step were stamped with the drive's final position instead, the client would apply each
        // step's patches to a board it is not showing, fail every hash, and resync the match on
        // every bot turn. The shape that makes that impossible is the one asserted here: a
        // strictly increasing cursor, each step continuing from the previous step's board.
        // A real bot turn (activate, then pass) rather than the opening drive — several steps,
        // each committing, which is what makes a per-step cursor meaningful.
        let reg = Registry::new(vec![&NOOP_TAMER, &VANILLA]);
        let (rec, proj) = noop_board(&reg);
        let out = drive(&NoopThenPassBrain { noop_iid: 7 }, 1, &reg, rec, proj);
        assert!(
            out.steps.len() > 1,
            "this test needs a MULTI-step drive to say anything"
        );
        let mut previous: Option<u64> = None;
        for (i, step) in out.steps.iter().enumerate() {
            assert!(
                step.board_seq > 0,
                "step {i} carries no board-stream position"
            );
            if let Some(prev) = previous {
                assert!(
                    step.board_seq > prev,
                    "step {i} did not advance the board cursor ({} after {prev}) — it is wearing \
                     another step's position",
                    step.board_seq
                );
                assert_eq!(
                    step.board_base_seq, prev,
                    "step {i} must continue from the board the previous step left the client on"
                );
            }
            for d in &step.board_deltas {
                assert_eq!(
                    d.base_seq, step.board_seq,
                    "step {i}'s deltas must patch that step's own view"
                );
                assert!(d.seq < step.board_seq && d.seq > step.board_base_seq);
            }
            previous = Some(step.board_seq);
        }
        // The response the steps are replayed against ends where the last step did — otherwise
        // the settle after the replay claims a board the client has already consumed.
        assert_eq!(out.proj.output.board_seq, previous.unwrap_or(0));
    }

    #[test]
    fn committed_flag_matches_log_advancement() {
        // The FE routes each step's events by `committed` (revealed log entry vs the
        // "in progress" buffer), because a paused step carries a STALE log_seq — so the
        // flag must agree with the log actually growing. Two fixtures cover both values:
        // the opening drive (the bot answers its mulligan, then pauses on the HUMAN's —
        // nothing commits) and a real bot turn (activations + pass all commit). Inverting
        // the `committed` computation in `drive` fails both.
        let reg = card_registry();
        let (rec, proj) = fresh(
            2,
            Some(BotSeat {
                seat: 0,
                difficulty: 0,
            }),
        );
        let out = auto_drive_bot(&reg, rec, proj).unwrap();
        assert!(!out.steps.is_empty());
        assert!(
            out.steps.iter().all(|s| !s.committed),
            "the pregame drive ends paused on the human's mulligan — no step commits"
        );

        let reg = Registry::new(vec![&NOOP_TAMER, &VANILLA]);
        let (rec, proj) = noop_board(&reg);
        let out = drive(&NoopThenPassBrain { noop_iid: 7 }, 1, &reg, rec, proj);
        assert!(
            out.steps.iter().any(|s| s.committed),
            "a real bot turn commits at least one action"
        );
        let mut high: Option<u32> = None;
        for (i, step) in out.steps.iter().enumerate() {
            let advanced = match (step.log_seq, high) {
                (Some(seq), Some(h)) => seq > h,
                (Some(_), None) => true,
                (None, _) => false,
            };
            assert_eq!(
                step.committed, advanced,
                "step {i}: committed must match the log high-water advancing (log_seq {:?}, high {:?})",
                step.log_seq, high
            );
            if advanced {
                high = step.log_seq;
            }
        }
    }

    #[test]
    fn bot_first_player_drives_its_opening_then_stops_at_human() {
        // Bot on seat 0 (the first player). The drive must play out the bot's mulligan and stop
        // when it becomes the human (seat 1)'s turn to act.
        let reg = card_registry();
        let (rec, proj) = fresh(
            2,
            Some(BotSeat {
                seat: 0,
                difficulty: 0,
            }),
        );
        assert_eq!(proj.output.to_act, 0, "begin pauses on the bot's mulligan");
        let proj = auto_drive_bot(&reg, rec, proj).unwrap().proj;
        assert!(proj.output.result.is_none());
        assert_eq!(
            proj.output.to_act, 1,
            "drive hands control to the human seat"
        );
    }

    /// A broken brain that answers every decision with an out-of-range pick — the engine cannot
    /// accept it, so the decision never advances (exercises guard ④).
    struct IllegalAnswerBrain;
    impl BotBrain for IllegalAnswerBrain {
        fn decide(
            &self,
            input: BotInput<'_>,
            _registry: &Registry,
            _rng: &mut SplitMix64,
        ) -> Option<BotChoice> {
            match input {
                BotInput::Answer { .. } => Some(BotChoice::Answer(Answer::Iids(vec![999_999]))),
                BotInput::Act { legal, .. } => legal.first().cloned().map(BotChoice::Act),
            }
        }
    }

    #[test]
    fn illegal_answer_recovers_via_fallback_without_hanging() {
        // The bot is the chooser on its mulligan; the illegal answer can't advance it. The
        // drive must return (reaching the assertion proves no infinite loop) — and since
        // Guard ④ retries the stuck DECISION once with the random fallback
        // instead of stranding it: the mulligan gets answered and the drive moves on.
        let reg = card_registry();
        let (rec, proj) = fresh(
            3,
            Some(BotSeat {
                seat: 0,
                difficulty: 0,
            }),
        );
        let pending = proj.output.decision.clone();
        assert!(pending.is_some());
        let proj = drive(&IllegalAnswerBrain, 0, &reg, rec, proj).proj;
        assert_ne!(
            proj.output.decision, pending,
            "the fallback must answer the stuck decision instead of stranding it"
        );
    }

    #[test]
    fn hard_bot_drives_its_opening_then_stops_at_human() {
        // Difficulty 2 (SearchBot) through the real drive loop: the pre-game falls
        // back to the heuristic, the searched turn terminates, and control lands on the human.
        let reg = card_registry();
        let (rec, proj) = fresh(
            4,
            Some(BotSeat {
                seat: 0,
                difficulty: 2,
            }),
        );
        assert_eq!(proj.output.to_act, 0, "begin pauses on the bot's mulligan");
        let proj = auto_drive_bot(&reg, rec, proj).unwrap().proj;
        assert!(proj.output.result.is_none());
        assert_eq!(
            proj.output.to_act, 1,
            "drive hands control to the human seat"
        );
    }

    #[test]
    fn expert_bot_drives_its_opening_then_stops_at_human() {
        // Difficulty 3 (SearchBot::expert) through the real drive loop — pins the
        // from_u8(3) wiring end to end.
        let reg = card_registry();
        let (rec, proj) = fresh(
            6,
            Some(BotSeat {
                seat: 0,
                difficulty: 3,
            }),
        );
        assert_eq!(proj.output.to_act, 0, "begin pauses on the bot's mulligan");
        let proj = auto_drive_bot(&reg, rec, proj).unwrap().proj;
        assert!(proj.output.result.is_none());
        assert_eq!(
            proj.output.to_act, 1,
            "drive hands control to the human seat"
        );
    }

    #[test]
    fn bot_on_seat1_as_first_player_drives_then_stops_at_human() {
        // The frontend always puts the bot on seat 1; if the human picks `first = 1` the bot is
        // the first player. Drive must play the bot's opening and stop at the human (seat 0).
        let reg = card_registry();
        let (rec, proj) = fresh_first(
            5,
            1,
            Some(BotSeat {
                seat: 1,
                difficulty: 1,
            }),
        );
        assert_eq!(
            proj.output.to_act, 1,
            "begin pauses on the first player (bot, seat 1)"
        );
        let proj = auto_drive_bot(&reg, rec, proj).unwrap().proj;
        assert!(proj.output.result.is_none());
        assert_eq!(
            proj.output.to_act, 0,
            "drive hands control to the human (seat 0)"
        );
    }

    /// Counts `decide` calls so a test can prove guard ④ stops after ONE rejected answer rather
    /// than spinning to the step cap.
    struct CountingIllegalBrain {
        calls: std::sync::atomic::AtomicU32,
    }
    impl BotBrain for CountingIllegalBrain {
        fn decide(
            &self,
            input: BotInput<'_>,
            _registry: &Registry,
            _rng: &mut SplitMix64,
        ) -> Option<BotChoice> {
            self.calls
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            match input {
                BotInput::Answer { .. } => Some(BotChoice::Answer(Answer::Iids(vec![999_999]))),
                BotInput::Act { legal, .. } => legal.first().cloned().map(BotChoice::Act),
            }
        }
    }

    #[test]
    fn no_progress_guard_breaks_after_one_step_not_the_step_cap() {
        // Empirical guard-④ test: with an always-rejected answer the drive must stop after the
        // FIRST step (no progress), not loop to MAX_BOT_STEPS. Delete guard ④ and the loop spins
        // to the cap, so the call count jumps from 1 to MAX_BOT_STEPS → this assertion fails.
        let reg = card_registry();
        let (rec, proj) = fresh(
            3,
            Some(BotSeat {
                seat: 0,
                difficulty: 0,
            }),
        );
        assert!(proj.output.decision.is_some());
        let brain = CountingIllegalBrain {
            calls: std::sync::atomic::AtomicU32::new(0),
        };
        let _ = drive(&brain, 0, &reg, rec, proj);
        assert_eq!(
            brain.calls.load(std::sync::atomic::Ordering::Relaxed),
            1,
            "guard ④ must break after one no-progress step, not rely on the step cap"
        );
    }

    // Guard ⑤: a Tamer whose [Main] does nothing (Outcome::Nothing) but is
    // unconditionally offered — exactly the shape that hung a bot (it kept activating it).
    static NOOP_TAMER: CardDef = CardDef {
        number: "T-NOOP",
        name: "Noop",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(engine_core::CardOutcome::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Van",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    /// A brain that prefers the no-op activation WHILE it is offered, else ends the turn — so it
    /// loops on the no-op until guard ⑤ withholds it.
    struct NoopThenPassBrain {
        noop_iid: Iid,
    }
    impl BotBrain for NoopThenPassBrain {
        fn decide(
            &self,
            input: BotInput<'_>,
            _registry: &Registry,
            _rng: &mut SplitMix64,
        ) -> Option<BotChoice> {
            match input {
                BotInput::Act { legal, .. } => {
                    let noop = Action::ActivateMain { iid: self.noop_iid };
                    if legal.contains(&noop) {
                        Some(BotChoice::Act(noop))
                    } else if legal.contains(&Action::Pass) {
                        Some(BotChoice::Act(Action::Pass))
                    } else {
                        legal.first().cloned().map(BotChoice::Act)
                    }
                }
                BotInput::Answer { .. } => None,
            }
        }
    }

    /// A mid-game board where the bot (seat 1) is to act with the no-op Tamer on its
    /// field — shared by the guard-⑤ test and the `committed`-flag test.
    fn noop_board(reg: &Registry) -> (MatchRecord, StepProjection) {
        let mut g = Game::new();
        g.turn = 1; // the bot (seat 1) is to act
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10; // on the bot's (p1) side (+ = p0), so its turn doesn't end immediately
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["T-VAN".into(); 5];
        }); // human draws next turn → no deck-out
        crate::edit_players(&mut g, |players| {
            players[1]
                .battle
                .push(Instance::new(7, vec!["T-NOOP".into()]));
        });
        let cont = Continuation {
            committed: g,
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        let (cont, proj) = run_step(reg, EngineInput::step(cont, StepOp::Read)).expect("read");
        assert_eq!(proj.output.to_act, 1, "the bot is to act");
        assert!(
            proj.output
                .legal_actions
                .contains(&Action::ActivateMain { iid: 7 }),
            "precondition: the no-op [Main] must be offered (else the loop never happens)"
        );
        let rec = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 1,
                seed: 1,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty: 0,
                }),
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        (rec, proj)
    }

    #[test]
    fn human_step_events_are_prepended_when_a_drive_follows() {
        // The response's final projection is the LAST bot step's, so without the prepend the
        // human step's events (their play, the effects it fired) never reach the client's
        // animation layers — only the log. Revert the `out_steps.insert(0, entry)` and
        // steps[0] becomes the bot's first step (different events) → this fails.
        let reg = Registry::new(vec![&NOOP_TAMER, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0; // the HUMAN (seat 0) is to act
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 2; // playing a cost-3 card lands at -1 → the turn flips to the bot
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-VAN".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["T-VAN".into(); 5];
        });
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["T-VAN".into(); 5];
        });
        let cont = Continuation {
            committed: g,
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        let (cont, proj) = run_step(&reg, EngineInput::step(cont, StepOp::Read)).expect("read");
        assert_eq!(proj.output.to_act, 0, "the human is to act");
        let rec = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 1,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty: 0,
                }),
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        // The human's own step: play the vanilla — memory crosses, the bot is next to act.
        let (rec, proj) = advance_record(
            &reg,
            rec,
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .expect("human play");
        let entry_events = proj.output.events.clone();
        assert!(
            !entry_events.is_empty(),
            "precondition: the human step produced events"
        );
        let out = auto_drive_bot(&reg, rec, proj).unwrap();
        assert!(
            !out.steps.is_empty(),
            "the bot turn drove at least one step"
        );
        assert_eq!(
            out.steps[0].events, entry_events,
            "steps[0] must be the HUMAN step (its events preserved for the replay pacing)"
        );
        assert!(
            out.steps[0].committed,
            "the human's play committed — its step must carry the committed flag"
        );
    }

    /// Probe: the human attacks the bot player; the security check fires the bot's
    /// suspended EX12-019 Nezhamon's optional "[All Turns] unsuspend?" gate (chooser = bot).
    /// The drive must ANSWER it — a break here strands the BOT's decision in the stored
    /// record, and the fixed-viewer bot client then shows the human their opponent's gate.
    fn nezha_attack_board(difficulty: u8) -> (MatchRecord, StepProjection, &'static Registry) {
        let reg: &'static Registry = Box::leak(Box::new(card_registry()));
        let mut g = Game::new();
        g.turn = 0; // the human (seat 0) is attacking
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["ST1-03".into(); 3];
        });
        crate::edit_players(&mut g, |players| {
            players[0].security = vec!["ST1-03".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(probe_inst(1, "ST1-07", false));
        });
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["ST1-03".into(); 3];
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec!["ST1-03".into(), "ST1-03".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(probe_inst(2, "EX12-019", true));
        });
        let cont = Continuation {
            committed: g,
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        let (cont, proj) = run_step(reg, EngineInput::step(cont, StepOp::Read)).expect("read");
        assert_eq!(proj.output.to_act, 0);
        let rec = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 7,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty,
                }),
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        // The human's attack — pauses on the BOT's Nezhamon gate (chooser 1).
        let (rec, proj) = advance_record(
            reg,
            rec,
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: engine_core::AttackTarget::Player,
            }),
        )
        .expect("attack");
        assert_eq!(
            proj.output.decision.as_ref().map(|d| d.chooser),
            Some(1),
            "precondition: paused on the bot's own optional gate"
        );
        (rec, proj, reg)
    }

    fn probe_inst(iid: Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    /// The redirect board: the human's BT4-075 Blastmon attacks the bot player; the bot
    /// (seat 1) holds the defender-side min-0 redirect pick with a 15000-DP BT1-084 on its
    /// field. Redirecting wins the battle outright (Blastmon deleted, security untouched);
    /// declining eats two security checks.
    fn redirect_attack_board(difficulty: u8) -> (MatchRecord, StepProjection, &'static Registry) {
        let reg: &'static Registry = Box::leak(Box::new(card_registry()));
        let mut g = Game::new();
        g.turn = 0; // the human (seat 0) is attacking
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        crate::edit_players(&mut g, |players| {
            players[0].security = vec!["ST1-03".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(probe_inst(1, "BT4-075", false));
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec!["ST1-03".into(), "ST1-03".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(probe_inst(2, "BT1-084", false));
        });
        let cont = Continuation {
            committed: g,
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        let (cont, proj) = run_step(reg, EngineInput::step(cont, StepOp::Read)).expect("read");
        assert_eq!(proj.output.to_act, 0);
        let rec = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 7,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty,
                }),
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        let (rec, proj) = advance_record(
            reg,
            rec,
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: engine_core::AttackTarget::Player,
            }),
        )
        .expect("attack");
        assert!(
            matches!(
                proj.output.decision.as_ref().map(|d| (&d.kind, d.chooser)),
                Some((DecisionKind::ChooseDigimon { min: 0, max: 1, .. }, 1))
            ),
            "precondition: paused on the bot's defender-side redirect pick, got {:?}",
            proj.output.decision
        );
        (rec, proj, reg)
    }

    /// The search bot must take a clearly winning redirect through the REAL drive path
    /// (record continuation + projected decision), not just in match-ai's unit fixture.
    #[test]
    fn hard_bot_takes_a_clearly_favorable_redirect_via_the_drive() {
        let (rec, proj, reg) = redirect_attack_board(2);
        let out = auto_drive_bot(reg, rec, proj).unwrap();
        // The switch is a public display fact: the switched re-announce in the drive's events.
        let switched = out
            .record
            .log
            .iter()
            .flat_map(|e| e.events.iter())
            .any(|ev| {
                matches!(
                    ev,
                    engine_core::ClientEvent::AttackDeclared { switched: true, .. }
                )
            });
        assert!(
            switched,
            "the hard bot must redirect the attack onto its bigger Digimon; log = {:?}",
            out.record.log
        );
    }

    #[test]
    fn bot_answers_its_own_reactive_gate_mid_human_attack_medium() {
        let (rec, proj, reg) = nezha_attack_board(1);
        assert!(
            proj.output
                .decision
                .as_ref()
                .unwrap()
                .prompt
                .attack
                .is_some()
        );
        let out = auto_drive_bot(reg, rec, proj).unwrap();
        assert!(out.steps.first().unwrap().pending_attack);
        assert!(out.steps.iter().any(|step| !step.pending_attack));
        let chooser = out
            .proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(out.proj.output.to_act);
        assert_ne!(
            chooser, 1,
            "the drive must answer the bot's own gate — a stall leaks the decision to the human"
        );
    }

    #[test]
    fn bot_answers_its_own_reactive_gate_mid_human_attack_hard() {
        let (rec, proj, reg) = nezha_attack_board(2);
        let out = auto_drive_bot(reg, rec, proj).unwrap();
        let chooser = out
            .proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(out.proj.output.to_act);
        assert_ne!(
            chooser, 1,
            "the drive must answer the bot's own gate — a stall leaks the decision to the human"
        );
    }

    /// Probe #2 — the user's actual board shape: EX12-060 Chaosdramon (Piercing +
    /// SecurityAttack+1) attacks the bot's suspended EX12-048; the battle win pierces into
    /// TWO security checks, each firing the bot's suspended EX12-019 gate family.
    fn chaos_attack_board(difficulty: u8) -> (MatchRecord, StepProjection, &'static Registry) {
        let reg: &'static Registry = Box::leak(Box::new(card_registry()));
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["ST1-03".into(); 5];
        });
        crate::edit_players(&mut g, |players| {
            players[0].security = vec!["ST1-03".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(Instance::new(
                1,
                vec!["EX12-015".into(), "EX12-015".into(), "EX12-060".into()],
            ));
        });
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["ST1-03".into(); 5];
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec!["ST1-03".into(), "ST1-03".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(probe_inst(2, "EX12-048", true));
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(probe_inst(3, "EX12-019", true));
        });
        let cont = Continuation {
            committed: g,
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        let (cont, proj) = run_step(reg, EngineInput::step(cont, StepOp::Read)).expect("read");
        assert_eq!(proj.output.to_act, 0);
        let rec = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 11,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty,
                }),
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        let (rec, proj) = advance_record(
            reg,
            rec,
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: engine_core::AttackTarget::Digimon(2),
            }),
        )
        .expect("attack");
        // Equal printed inherited cards are now separate choices. Finish the human's ordering
        // window before exercising the defender bot's security-check decisions.
        let (rec, proj) =
            if let Some(decision) = proj.output.decision.as_ref().filter(|d| d.chooser == 0) {
                let DecisionKind::ChoosePendingEffect { options } = &decision.kind else {
                    panic!("unexpected human decision: {decision:?}");
                };
                assert_eq!(
                    options
                        .iter()
                        .filter(|o| o.inherited_from.as_deref() == Some("EX12-015"))
                        .count(),
                    2,
                    "both physical inherited copies are offered alongside the top card"
                );
                let answer = Answer::Number(options.len() as i32);
                advance_record(reg, rec, StepOp::Resume(answer)).expect("human ordering")
            } else {
                (rec, proj)
            };
        (rec, proj, reg)
    }

    #[test]
    fn bot_answers_the_chaos_pierce_chain_hard() {
        let (rec, proj, reg) = chaos_attack_board(2);
        let paused_on_bot = proj.output.decision.as_ref().map(|d| d.chooser) == Some(1);
        assert!(
            paused_on_bot,
            "precondition: the pierce chain must pause on the bot's own decision \
             (a fixture drift here makes the probe vacuous)"
        );
        let out = auto_drive_bot(reg, rec, proj).unwrap();
        let chooser = out
            .proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(out.proj.output.to_act);
        assert!(
            !paused_on_bot || chooser != 1,
            "the drive stalled on the bot's own decision: {:?}",
            out.proj.output.decision
        );
    }

    #[test]
    fn bot_answers_the_chaos_pierce_chain_expert() {
        let (rec, proj, reg) = chaos_attack_board(3);
        let paused_on_bot = proj.output.decision.as_ref().map(|d| d.chooser) == Some(1);
        assert!(
            paused_on_bot,
            "precondition: the pierce chain must pause on the bot's own decision \
             (a fixture drift here makes the probe vacuous)"
        );
        let out = auto_drive_bot(reg, rec, proj).unwrap();
        let chooser = out
            .proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(out.proj.output.to_act);
        assert!(
            !paused_on_bot || chooser != 1,
            "the drive stalled on the bot's own decision: {:?}",
            out.proj.output.decision
        );
    }

    #[test]
    fn get_state_heal_predicate_and_drive_resolve_a_stranded_record() {
        // Heal: the shared `stranded_on_bot` predicate must spot a record paused
        // on the bot's own decision, and driving it must hand control back to the human.
        let (rec, proj, reg) = nezha_attack_board(1);
        let bot = rec.origin.bot;
        assert!(
            stranded_on_bot(bot, &proj.output),
            "precondition: the paused record reads as stranded"
        );
        let out = auto_drive_bot(reg, rec, proj).unwrap();
        assert!(
            !stranded_on_bot(bot, &out.proj.output),
            "the heal drive must clear the stranded state"
        );
    }

    #[test]
    fn answerless_brain_falls_back_instead_of_stranding_the_gate() {
        // `NoopThenPassBrain` returns None for every Answer — pre-fix, guard ③
        // broke the drive right on the bot's own gate, stranding it in the stored record
        // (the human client would then show the opponent's choice). The random fallback
        // must answer it instead. Revert the guard-③ fallback → this fails.
        let (rec, proj, reg) = nezha_attack_board(1);
        let out = drive(&NoopThenPassBrain { noop_iid: 999 }, 1, reg, rec, proj);
        let chooser = out
            .proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(out.proj.output.to_act);
        assert_ne!(
            chooser, 1,
            "the fallback must answer the bot's own gate when the primary brain cannot"
        );
    }

    #[test]
    fn noop_activation_is_dead_listed_then_bot_ends_turn() {
        // The drive must dead-list the repeated no-op (guard ⑤) and let the bot end its turn,
        // handing control back to the human — NOT loop to MAX_BOT_STEPS with control stuck on the
        // bot. Revert guard ⑤ → the no-op is offered forever → the final assertion fails.
        let reg = Registry::new(vec![&NOOP_TAMER, &VANILLA]);
        let (rec, proj) = noop_board(&reg);
        let out = drive(&NoopThenPassBrain { noop_iid: 7 }, 1, &reg, rec, proj);
        let chooser = out
            .proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(out.proj.output.to_act);
        assert_ne!(
            chooser, 1,
            "guard ⑤ must withhold the no-op so the bot ends its turn (control back to the human), \
             not loop on it to the step cap"
        );
    }

    // ── guard ② : an abandoned bot step is withheld, not the end of the drive ──────────────

    /// A brain that takes `preferred` while it is OFFERED, else ends the turn — the shape that
    /// keeps choosing one move until a guard withholds it.
    struct PreferThenPassBrain {
        preferred: Action,
    }
    impl BotBrain for PreferThenPassBrain {
        fn decide(
            &self,
            input: BotInput<'_>,
            _registry: &Registry,
            _rng: &mut SplitMix64,
        ) -> Option<BotChoice> {
            match input {
                BotInput::Act { legal, .. } => {
                    if legal.contains(&self.preferred) {
                        Some(BotChoice::Act(self.preferred.clone()))
                    } else if legal.contains(&Action::Pass) {
                        Some(BotChoice::Act(Action::Pass))
                    } else {
                        legal.first().cloned().map(BotChoice::Act)
                    }
                }
                BotInput::Answer { .. } => None,
            }
        }
    }

    /// Counts `decide` calls so a test can prove WHICH guard stopped the drive: the all-abandoned
    /// break costs one call, the step cap costs MAX_BOT_STEPS.
    struct CountingFirstLegalBrain {
        calls: std::sync::atomic::AtomicU32,
    }
    impl BotBrain for CountingFirstLegalBrain {
        fn decide(
            &self,
            input: BotInput<'_>,
            _registry: &Registry,
            _rng: &mut SplitMix64,
        ) -> Option<BotChoice> {
            self.calls
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            match input {
                BotInput::Act { legal, .. } => legal.first().cloned().map(BotChoice::Act),
                BotInput::Answer { .. } => None,
            }
        }
    }

    fn plain_side() -> live_match::ScenarioSide {
        live_match::ScenarioSide {
            deck: vec![live_match::test_cards::CHAIN_PLAIN.number.to_string(); 200],
            security: vec![live_match::test_cards::CHAIN_PLAIN.number.to_string(); 3],
            ..live_match::ScenarioSide::default()
        }
    }

    /// Project a scenario the way the creation paths do, so `drive` gets the same pair a live
    /// request would hand it.
    fn scenario_start(reg: &Registry, sc: &live_match::Scenario) -> (MatchRecord, StepProjection) {
        start_from(
            reg,
            live_match::scenario_record(reg, sc).expect("the scenario is legal"),
        )
    }

    /// The read that turns a built record into the pair `drive` takes — split out so a test can
    /// adjust the record's origin first.
    fn start_from(reg: &Registry, rec: MatchRecord) -> (MatchRecord, StepProjection) {
        let (_c, mut proj) =
            run_step(reg, EngineInput::step(rec.cont.clone(), StepOp::Read)).expect("read");
        proj.as_snapshot(rec.board_seq);
        (rec, proj)
    }

    /// A mid-game board where the bot (seat 1) holds a card whose play the engine ABANDONS
    /// (`CHAIN_FAULT` overflows its `Then` chain on play, committing nothing) and can otherwise
    /// end its turn.
    fn faulting_play_board(reg: &Registry) -> (MatchRecord, StepProjection) {
        let bot = live_match::ScenarioSide {
            hand: vec![live_match::test_cards::CHAIN_FAULT.number.to_string()],
            ..plain_side()
        };
        scenario_start(
            reg,
            &live_match::Scenario {
                turn: 1,
                phase: engine_core::Phase::Main,
                memory: -10, // on the bot's (seat 1) side, so its turn doesn't end at once
                turn_count: 5,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty: 0,
                }),
                seed: 3,
                players: [plain_side(), bot],
            },
        )
    }

    /// A board where ending the turn is abandoned (`CHAIN_FAULT_ON_END`'s `[End of Your Turn]`
    /// box overflows inside the turn-end processing the pass runs through, so the pass never
    /// commits), with `hand` as the bot's only other material.
    fn pass_faults_board(reg: &Registry, hand: Vec<String>) -> (MatchRecord, StepProjection) {
        let bot = live_match::ScenarioSide {
            hand,
            battle: vec![live_match::ScenarioInstance {
                stack: vec![
                    live_match::test_cards::CHAIN_FAULT_ON_END
                        .number
                        .to_string(),
                ],
                suspended: true, // a rested Digimon cannot attack, so Pass is all that is left
                ..live_match::ScenarioInstance::default()
            }],
            ..plain_side()
        };
        scenario_start(
            reg,
            &live_match::Scenario {
                turn: 1,
                phase: engine_core::Phase::Main,
                memory: -10,
                turn_count: 5,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty: 0,
                }),
                seed: 3,
                players: [plain_side(), bot],
            },
        )
    }

    /// A board where the bot's ONLY move is to end its turn — and that move is abandoned too.
    fn every_move_faults_board(reg: &Registry) -> (MatchRecord, StepProjection) {
        pass_faults_board(reg, Vec::new())
    }

    /// A board where the bot's turn-ending step COMMITS and only then faults, and the fault
    /// leaves the bot still to act: the human's `[Start of Your Turn]` hands the gauge straight
    /// back (`TURN_BOUNCER`), so the bot's pass commits two handovers, and the opening of the
    /// bot's own next turn overflows (`CHAIN_FAULT_ON_TURN`) and is abandoned.
    fn commits_then_faults_board(reg: &Registry) -> (MatchRecord, StepProjection) {
        let human = live_match::ScenarioSide {
            battle: vec![live_match::ScenarioInstance {
                stack: vec![live_match::test_cards::TURN_BOUNCER.number.to_string()],
                ..live_match::ScenarioInstance::default()
            }],
            ..plain_side()
        };
        let bot = live_match::ScenarioSide {
            battle: vec![live_match::ScenarioInstance {
                stack: vec![
                    live_match::test_cards::CHAIN_FAULT_ON_TURN
                        .number
                        .to_string(),
                ],
                ..live_match::ScenarioInstance::default()
            }],
            ..plain_side()
        };
        let sc = live_match::Scenario {
            turn: 1,
            phase: engine_core::Phase::Main,
            memory: -10,
            turn_count: 5,
            bot: Some(BotSeat {
                seat: 1,
                difficulty: 0,
            }),
            seed: 3,
            players: [human, bot],
        };
        let mut rec = live_match::scenario_record(reg, &sc).expect("the scenario is legal");
        // The turn opening has to run all the way to Main for the bounce to hand the turn back;
        // the playground's manual breeding pause would stop the chain at the empty breeding area.
        rec.origin.manual_breeding_skip = false;
        start_from(reg, rec)
    }

    #[test]
    fn an_abandoned_bot_action_is_withheld_and_the_drive_carries_on() {
        // A bot step that commits NOTHING before faulting leaves the recovery with the bot still
        // to act and no decision pending — the human is shown a table with no move of their own.
        // Guard ② must withhold that action and let the bot choose again.
        //
        // REVERT-PROOF: restore the `break` in guard ② and the drive stops on the fault: the
        // final projection carries it and control never reaches the human → both assertions fail.
        let reg = registry_with_fault_cards();
        let (rec, proj) = faulting_play_board(&reg);
        let play = Action::PlayFromHand { player: 1, idx: 0 };
        assert!(
            proj.output.legal_actions.contains(&play),
            "precondition: the faulting play is offered to the bot"
        );
        let out = drive(
            &PreferThenPassBrain {
                preferred: play.clone(),
            },
            1,
            &reg,
            rec,
            proj,
        );
        assert!(
            out.proj.fault.is_none(),
            "the drive recovered, so the human's own step did not fail: {:?}",
            out.proj.fault
        );
        let chooser = out
            .proj
            .output
            .decision
            .as_ref()
            .map(|d| d.chooser)
            .unwrap_or(out.proj.output.to_act);
        assert_ne!(
            chooser, 1,
            "guard ② must withhold the abandoned play so the bot ends its turn instead"
        );
        // The abandoned step commits nothing and leaves no snapshot; the pass that followed does.
        assert!(
            !out.steps.is_empty(),
            "the steps that DID run are still replayed to the client"
        );
        assert!(
            !out.record
                .inputs
                .iter()
                .any(|i| matches!(i, live_match::MatchInput::Act(a) if *a == play)),
            "the abandoned action stays off the replay tape"
        );
    }

    #[test]
    fn a_board_where_every_bot_move_is_abandoned_still_reports_the_failure() {
        // The extreme: withholding leaves the bot nothing. The drive must stop on the fault (so
        // the human gets the 500 + recovered board) instead of re-picking an abandoned move until
        // the step cap.
        //
        // REVERT-PROOF: drop the all-abandoned break and the bot is asked once more, with an
        // EMPTY list of moves, so it is guard ③ that ends the drive — a second call, and a stop
        // that depends on every brain answering `None` to a list with nothing in it.
        let reg = registry_with_fault_cards();
        let (rec, proj) = every_move_faults_board(&reg);
        assert_eq!(
            proj.output.legal_actions,
            vec![Action::Pass],
            "precondition: ending the turn is the bot's only move"
        );
        let brain = CountingFirstLegalBrain {
            calls: std::sync::atomic::AtomicU32::new(0),
        };
        let out = drive(&brain, 1, &reg, rec, proj);
        assert_eq!(
            brain.calls.load(std::sync::atomic::Ordering::Relaxed),
            1,
            "the drive must stop once every legal move has been abandoned"
        );
        assert!(
            out.proj.fault.is_some(),
            "the failure still travels to the human"
        );
        assert_eq!(
            out.proj.output.to_act, 1,
            "and the board it hands back is still waiting on the bot — the human has no move"
        );
    }

    #[test]
    fn a_drive_that_moves_on_and_still_dead_ends_on_the_bot_reports_the_failure() {
        // Withholding is only a recovery while the bot goes on to hand the turn back. Here the
        // bot plays its one card AFTER its pass is abandoned, so the LAST step succeeded and the
        // projection carries no fault — yet the board is the bot's to act on with nothing
        // pending, which is a table the human cannot play and the `get_state` heal cannot reach.
        // The fault of the withheld step is what makes that answer a failure instead of a 200.
        //
        // REVERT-PROOF: drop the fault reconcile at the drive's single exit and `fault` is None.
        let reg = registry_with_fault_cards();
        let (rec, proj) = pass_faults_board(
            &reg,
            vec![live_match::test_cards::CHAIN_PLAIN.number.to_string()],
        );
        let play = Action::PlayFromHand { player: 1, idx: 0 };
        assert!(
            proj.output.legal_actions.contains(&play),
            "precondition: the bot has a move left once its pass is withheld"
        );
        let out = drive(
            &PreferThenPassBrain {
                preferred: Action::Pass,
            },
            1,
            &reg,
            rec,
            proj,
        );
        assert_eq!(
            out.proj.output.to_act, 1,
            "precondition: the drive still ends with the bot to act"
        );
        assert!(
            out.proj.output.decision.is_none(),
            "precondition: and with nothing for the human to answer"
        );
        assert!(
            out.proj.fault.is_some(),
            "so the withheld step's failure must travel back with the board"
        );
    }

    #[test]
    fn a_bot_step_that_committed_before_faulting_ends_the_drive() {
        // An abandoned step is not always an empty one: a turn-ending action that chained the
        // system opening into the fault keeps its own commit, on the board and on the tape. That
        // action is not one to withhold — the board has already moved past it — so the drive
        // stops and hands the human the half that stuck.
        //
        // REVERT-PROOF: drop the `completed.is_empty()` split and the committed action is
        // withheld instead, the drive carries on, and the brain is asked again.
        let reg = registry_with_fault_cards();
        let (rec, proj) = commits_then_faults_board(&reg);
        let brain = CountingFirstLegalBrain {
            calls: std::sync::atomic::AtomicU32::new(0),
        };
        let out = drive(&brain, 1, &reg, rec, proj);
        assert!(
            !out.record.log.is_empty(),
            "precondition: the abandoned step committed something first"
        );
        assert_eq!(
            out.proj.output.to_act, 1,
            "precondition: and the fault left the bot still to act"
        );
        assert_eq!(
            brain.calls.load(std::sync::atomic::Ordering::Relaxed),
            1,
            "the drive stops on a step that already committed"
        );
        assert!(
            out.proj.fault.is_some(),
            "the failure travels with the committed half"
        );
    }

    /// A brain that makes exactly one move — `first` while it is offered, nothing afterwards. The
    /// shape that lets a drive advance the board and THEN dead-end on the bot (guard ③).
    struct PlayOnceThenNothingBrain {
        first: Action,
    }
    impl BotBrain for PlayOnceThenNothingBrain {
        fn decide(
            &self,
            input: BotInput<'_>,
            _registry: &Registry,
            _rng: &mut SplitMix64,
        ) -> Option<BotChoice> {
            match input {
                BotInput::Act { legal, .. } if legal.contains(&self.first) => {
                    Some(BotChoice::Act(self.first.clone()))
                }
                _ => None,
            }
        }
    }

    /// A mid-game board where the bot (seat 1) holds one plain card and nothing faults — so the
    /// only fault a drive over it can report is the one it was HANDED.
    fn plain_play_board(reg: &Registry) -> (MatchRecord, StepProjection) {
        let bot = live_match::ScenarioSide {
            hand: vec![live_match::test_cards::CHAIN_PLAIN.number.to_string()],
            ..plain_side()
        };
        scenario_start(
            reg,
            &live_match::Scenario {
                turn: 1,
                phase: engine_core::Phase::Main,
                memory: -10, // on the bot's (seat 1) side, so its turn doesn't end at once
                turn_count: 5,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty: 0,
                }),
                seed: 3,
                players: [plain_side(), bot],
            },
        )
    }

    #[test]
    fn capture_exhaustion_rejects_the_whole_unstored_bot_drive() {
        let registry = registry_with_fault_cards();
        let (mut record, projection) = plain_play_board(&registry);
        let mut recording =
            live_match::Recording::new(std::array::from_fn(|_| live_match::SeatIdentity {
                token: String::new(),
                display_name: String::new(),
            }));
        recording.exhaust_capture_budget_for_test();
        record.recording = Some(recording);
        let action = Action::PlayFromHand { player: 1, idx: 0 };
        assert!(projection.output.legal_actions.contains(&action));
        let result = super::drive(
            &PlayOnceThenNothingBrain { first: action },
            1,
            &registry,
            record,
            projection,
        );
        assert!(
            matches!(result, Err(live_match::StepError::Recording(_))),
            "capture failure cannot return a successful partial BOT record"
        );
    }

    /// The fault the set-up step of a creation hands the drive, standing in for a `Begin` the
    /// engine abandoned.
    fn entry_fault() -> EngineFault {
        EngineFault::ThenChainTooLong {
            box_id: None,
            limit: 64,
        }
    }

    #[test]
    fn a_fault_handed_to_the_drive_survives_the_steps_that_succeed_after_it() {
        // The step BEFORE the drive can be the abandoned one: a creation projects the opening and
        // feeds that projection straight to the drive. One successful bot step overwrites `proj`,
        // so unless the entry fault is carried, a drive that then dead-ends on the bot answers
        // 201/200 with no marker at all and the human is left on a table they cannot play.
        //
        // REVERT-PROOF: seed `last_fault` with `None` again and the play clears the only copy of
        // the fault → the final assertion fails.
        let reg = registry_with_fault_cards();
        let (rec, mut proj) = plain_play_board(&reg);
        let play = Action::PlayFromHand { player: 1, idx: 0 };
        assert!(
            proj.output.legal_actions.contains(&play),
            "precondition: the bot has a move that succeeds"
        );
        proj.fault = Some(entry_fault());
        let out = drive(
            &PlayOnceThenNothingBrain {
                first: play.clone(),
            },
            1,
            &reg,
            rec,
            proj,
        );
        assert!(
            out.record
                .inputs
                .iter()
                .any(|i| matches!(i, live_match::MatchInput::Act(a) if *a == play)),
            "precondition: the bot's play committed, so the entry projection is gone"
        );
        assert_eq!(
            out.proj.output.to_act, 1,
            "precondition: the drive ends with the bot still to act"
        );
        assert!(
            out.proj.output.decision.is_none(),
            "precondition: and with nothing for the human to answer"
        );
        assert!(
            out.proj.fault.is_some(),
            "the fault the drive was handed must travel with the board it dead-ends on"
        );
    }

    /// A Tamer whose `[Main]` never runs out of questions: it asks its controller a yes/no,
    /// then another, for longer than any drive may run. Bounded (never a live loop) but well
    /// past [`MAX_BOT_STEPS`], so a drive over it can only leave by the step cap — with the
    /// BOT's own decision still open, which is the board this fixture exists to build.
    static ASKS_FOREVER: CardDef = CardDef {
        number: "T-ASKS",
        name: "Asks",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    for _ in 0..(MAX_BOT_STEPS * 4) {
                        ctx.pick_yesno_prompt(&engine_core::PromptRef::position(1))?;
                    }
                    Ok(engine_core::CardOutcome::Nothing)
                },
            },
        )],
        ..CardDef::EMPTY
    };

    /// A brain that opens with `act` and then says yes to everything it is asked.
    struct ActThenAlwaysYesBrain {
        act: Action,
    }
    impl BotBrain for ActThenAlwaysYesBrain {
        fn decide(
            &self,
            input: BotInput<'_>,
            _registry: &Registry,
            _rng: &mut SplitMix64,
        ) -> Option<BotChoice> {
            match input {
                BotInput::Act { legal, .. } if legal.contains(&self.act) => {
                    Some(BotChoice::Act(self.act.clone()))
                }
                BotInput::Act { legal, .. } => legal.first().cloned().map(BotChoice::Act),
                BotInput::Answer { .. } => Some(BotChoice::Answer(Answer::Bool(true))),
            }
        }
    }

    /// A mid-game board where the bot (seat 1) can activate a `[Main]` that keeps asking.
    fn asks_forever_board(reg: &Registry) -> (MatchRecord, StepProjection) {
        let mut g = Game::new();
        g.turn = 1; // the bot (seat 1) is to act
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10; // on the bot's (p1) side (+ = p0), so its turn doesn't end immediately
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["T-VAN".into(); 5];
        });
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["T-VAN".into(); 5];
        });
        crate::edit_players(&mut g, |players| {
            players[1]
                .battle
                .push(Instance::new(7, vec!["T-ASKS".into()]));
        });
        let cont = Continuation {
            committed: g,
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        let (cont, proj) = run_step(reg, EngineInput::step(cont, StepOp::Read)).expect("read");
        let rec = MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 1,
                seed: 1,
                bot: Some(BotSeat {
                    seat: 1,
                    difficulty: 0,
                }),
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            events_delivered: 0,
            board_seq: 0,
            replay_id: None,
            recording: None,
        };
        (rec, proj)
    }

    #[test]
    fn a_drive_stranded_on_the_bots_own_decision_does_not_report_the_fault() {
        // The third case the exit has to tell apart: the drive ends with the bot to act, but on
        // a decision of ITS own. That is not a dead end — `stranded_on_bot` drives it on and the
        // read answers 200 — so a fault carried from an earlier abandoned step must NOT be
        // attached, or every stranded gate turns into a 500 on a board that heals itself.
        //
        // REVERT-PROOF: drop `decision.is_none()` from `dead_ends_on_bot` and a board merely
        // waiting on the bot reads as a dead end → the fault is attached → the last assert fails.
        let reg = Registry::new(vec![&ASKS_FOREVER, &VANILLA]);
        let (rec, mut proj) = asks_forever_board(&reg);
        let gate = Action::ActivateMain { iid: 7 };
        assert!(
            proj.output.legal_actions.contains(&gate),
            "precondition: the never-ending [Main] is offered to the bot"
        );
        proj.fault = Some(entry_fault());
        let out = drive(&ActThenAlwaysYesBrain { act: gate }, 1, &reg, rec, proj);
        assert_eq!(
            out.proj.output.decision.as_ref().map(|d| d.chooser),
            Some(1),
            "precondition: the drive ends on the bot's own open decision"
        );
        assert!(
            out.proj.fault.is_none(),
            "a board the heal can drive on must not answer as a failure: {:?}",
            out.proj.fault
        );
    }

    #[test]
    fn a_fault_handed_to_the_drive_is_not_reported_once_the_human_can_move() {
        // The other half of the contract: the marker says "you have no move and here is why", so
        // a drive that hands control back has nothing to report — even carrying an entry fault.
        let reg = registry_with_fault_cards();
        let (rec, mut proj) = plain_play_board(&reg);
        proj.fault = Some(entry_fault());
        let out = drive(
            &PreferThenPassBrain {
                preferred: Action::Pass,
            },
            1,
            &reg,
            rec,
            proj,
        );
        assert_eq!(
            out.proj.output.to_act, 0,
            "precondition: the bot ended its turn, so the human is to act"
        );
        assert!(
            out.proj.fault.is_none(),
            "a playable table must not answer as a failure: {:?}",
            out.proj.fault
        );
    }
}
