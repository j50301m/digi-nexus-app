//! Bot-vs-bot soak harness: whole random-deck games driven end-to-end through the SAME
//! `advance_record` path production uses, asserting the cross-cutting invariants a
//! spec-scoped test never sees (a real player plays whole games; specs verify slices):
//!
//! 1. the engine never panics (`StepError::Panicked` fails the game with its seed);
//! 2. every surfaced decision is EXPLAINED (`Decision::is_explained` — the rule
//!    the in-engine construction gate enforces for unit tests; this covers the
//!    integration path where that `cfg(test)` gate is compiled out);
//! 3. a brain always has a legal choice and the game progresses (step cap = stall);
//! 4. a finished game materializes a non-empty replay from its tape.
//!
//! `#[ignore]` — run explicitly (pre-merge convention: one default run):
//!   cargo test -p live-match --test soak -- --ignored --nocapture
//! Env: `SOAK_GAMES` (default 30), `SOAK_SEED` (base seed, default 1; game i plays
//! seed base+i). Failures report their seed so any game replays deterministically.

use engine_core::{CardType, HandView, Pid, Registry, card_registry};
use live_match::{
    EngineInput, MatchOrigin, MatchRecord, Replay, StepOp, advance_record,
    append_completed_entries, materialize_replay, run_step,
};
use match_ai::{BotChoice, BotInput, Difficulty, SplitMix64, make_brain};
use std::collections::{HashMap, HashSet};

/// Hard per-game step bound. A random-deck game ends by security/deck-out well under this;
/// hitting the cap means a stall (a rejected answer re-raising forever, or a rules loop).
const STEP_CAP: u32 = 4000;

/// A random LEGAL deck over the whole registered pool: 50 main-deck cards (any non-egg,
/// non-token card, ≤4 copies per rule card number) + 5 Digi-Eggs. Wide random coverage is the point —
/// decks a human would never build still must not panic, stall, or raise unexplained asks.
fn random_deck(registry: &Registry, rng: &mut SplitMix64) -> deck_codec::Deck {
    let mains: Vec<&str> = registry
        .all()
        .iter()
        .filter(|c| !c.token && c.card_type != CardType::DigiEgg)
        .map(|c| c.number)
        .collect();
    let eggs: Vec<&str> = registry
        .all()
        .iter()
        .filter(|c| !c.token && c.card_type == CardType::DigiEgg)
        .map(|c| c.number)
        .collect();
    let mut pick = |pool: &[&str], want: u32| {
        let mut counts: HashMap<&str, u32> = HashMap::new();
        let mut rule_counts: HashMap<&str, u32> = HashMap::new();
        let mut order: Vec<&str> = Vec::new();
        let mut total = 0u32;
        while total < want {
            let n = pool[(rng.next_u64() % pool.len() as u64) as usize];
            let c = counts.entry(n).or_insert(0);
            if registry
                .rule_numbers(n)
                .all(|number| rule_counts.get(number).copied().unwrap_or(0) < 4)
            {
                for number in registry.rule_numbers(n) {
                    *rule_counts.entry(number).or_default() += 1;
                }
                if *c == 0 {
                    order.push(n);
                }
                *c += 1;
                total += 1;
            }
        }
        order
            .into_iter()
            .map(|n| deck_codec::Card {
                number: n.to_string(),
                count: counts[n],
                parallel_id: 0,
            })
            .collect::<Vec<_>>()
    };
    let deck = pick(&mains, 50);
    let digi_eggs = pick(&eggs, 5);
    deck_codec::Deck {
        name: "soak".to_string(),
        language: "en".to_string(),
        icon: None,
        digi_eggs,
        deck,
        sideboard: Vec::new(),
    }
}

#[test]
fn random_decks_respect_shared_rule_numbers_across_reprints() {
    let registry = card_registry();
    let pool = [
        "RB1-004", "P-009", "RB1-006", "P-058", "RB1-007", "P-010", "BT26-008", "BT26-009",
        "BT26-010", "BT26-011", "BT26-012", "BT26-013", "BT26-014", "BT26-015", "BT26-016",
        "BT26-017", "BT26-018", "BT26-019", "BT26-001", "BT26-002",
    ];
    let registry = Registry::new(pool.into_iter().map(|n| registry.get(n).unwrap()).collect());
    for seed in 0..32 {
        let deck = random_deck(&registry, &mut SplitMix64::seeded(seed));
        assert_eq!(
            live_match::construction_violation(&registry, &live_match::to_engine_deck(&deck)),
            None,
            "seed {seed}"
        );
    }
}

/// Play one full game; `Err` carries the seed + step so the failure replays exactly.
fn play_one(game_seed: u64, registry: &Registry) -> Result<(), String> {
    let mut rng = SplitMix64::seeded(game_seed);
    let deck_a = random_deck(registry, &mut rng);
    let deck_b = random_deck(registry, &mut rng);
    let first: Pid = (rng.next_u64() % 2) as Pid;
    play_decks(game_seed, registry, [deck_a, deck_b], first, rng).map(|_| ())
}

#[derive(serde::Serialize)]
struct PlayedGame {
    steps: u32,
    replay: Replay,
}

fn play_decks(
    game_seed: u64,
    registry: &Registry,
    [deck_a, deck_b]: [deck_codec::Deck; 2],
    first: Pid,
    mut rng: SplitMix64,
) -> Result<PlayedGame, String> {
    let fail = |step: u32, what: String| format!("seed {game_seed} step {step}: {what}");
    // Real deck codes in the origin: `materialize_replay` re-runs the tape from them. The
    // LIVE game must begin from the DECODED codes too — the codec normalizes card order, so
    // beginning from the raw built deck would shuffle differently than the replay re-run.
    let code_a = deck_codec::encode(&deck_a).map_err(|e| fail(0, format!("encode A: {e}")))?;
    let code_b = deck_codec::encode(&deck_b).map_err(|e| fail(0, format!("encode B: {e}")))?;
    let dec_a = deck_codec::decode(&code_a).map_err(|e| fail(0, format!("decode A: {e}")))?;
    let dec_b = deck_codec::decode(&code_b).map_err(|e| fail(0, format!("decode B: {e}")))?;
    for deck in [&dec_a, &dec_b] {
        let engine_deck = live_match::to_engine_deck(deck);
        if let Some(reason) = live_match::construction_violation(registry, &engine_deck) {
            return Err(fail(0, reason));
        }
        let unsupported = live_match::unsupported_cards(registry, &[&engine_deck]);
        if !unsupported.is_empty() {
            return Err(fail(0, format!("unsupported cards: {unsupported:?}")));
        }
    }
    let (cont, mut proj) = run_step(
        registry,
        EngineInput::Begin {
            d0: live_match::to_engine_deck(&dec_a),
            d1: live_match::to_engine_deck(&dec_b),
            first,
            seed: game_seed,
        },
    )
    .map_err(|e| fail(0, format!("begin: {e:?}")))?;
    let mut log = Vec::new();
    let next_seq = append_completed_entries(&proj.output, &mut log, 0);
    let mut record = MatchRecord {
        cont,
        log,
        next_seq,
        inputs: Vec::new(),
        origin: MatchOrigin {
            deck_a: code_a,
            deck_b: code_b,
            first,
            seed: game_seed,
            bot: None,
            // Production parity: real matches pause every breeding phase for a manual skip.
            manual_breeding_skip: true,
            playground: false,
            owner: None,
        },
        events_delivered: 0,
        board_seq: 0,
        replay_id: None,
        recording: None,
    };
    // Medium (heuristic) drives the game toward an end; Easy (uniform random) sprays the
    // decision space. Both are deterministic from `rng`.
    let brains = [
        make_brain(Difficulty::Medium, 0),
        make_brain(Difficulty::Easy, 0),
    ];
    let mut steps = 0u32;
    // The api bot-drive's guard ⑤, mirrored: an action that COMMITS but produces no facts
    // (a no-op [Main] whose combo can't assemble) is dead-listed after a few repeats and
    // withheld from the brain — a deterministic brain would otherwise loop on it all game.
    // Reset per turn: what is a no-op now can be productive later.
    const NOOP_LIMIT: u32 = 3;
    let mut noop_counts: HashMap<String, u32> = HashMap::new();
    let mut deadlist: HashSet<String> = HashSet::new();
    let mut last_turn = record.cont.committed.turn_count;
    loop {
        if let Some(fault) = &proj.fault {
            return Err(fail(steps, format!("abandoned step: {fault:?}")));
        }
        for seat in [0, 1] {
            let view = &proj.views[seat].view;
            if view.viewer != seat
                || !view.players[seat].is_viewer
                || view.players[1 - seat].is_viewer
                || !matches!(view.players[1 - seat].hand, HandView::Hidden { .. })
            {
                return Err(fail(
                    steps,
                    format!("seat {seat} lost its privacy boundary"),
                ));
            }
        }
        if let Some(result) = proj.output.result {
            let replay = materialize_replay(registry, &record, Some(result))
                .map_err(|e| fail(steps, format!("replay materialization: {e}")))?;
            if replay.frames.is_empty() {
                return Err(fail(steps, "replay has zero frames".to_string()));
            }
            for frame in &replay.frames {
                for board in &frame.boards {
                    let mut value = serde_json::to_value(&frame.board)
                        .map_err(|e| fail(steps, e.to_string()))?;
                    live_match::apply(&mut value, &board.patch);
                    if live_match::board_hash(&value) != board.board_hash {
                        return Err(fail(
                            steps,
                            format!("replay frame {} has a corrupt board", frame.seq),
                        ));
                    }
                }
            }
            if replay.frames.last().and_then(|frame| frame.board.result) != Some(result) {
                return Err(fail(
                    steps,
                    "replay did not reach the actual terminal result".into(),
                ));
            }
            return Ok(PlayedGame { steps, replay });
        }
        steps += 1;
        if steps > STEP_CAP {
            let turn = record.cont.committed.turn_count;
            let pending = proj
                .output
                .decision
                .as_ref()
                .map(|d| format!("{:?}", d.kind))
                .unwrap_or_else(|| {
                    format!(
                        "no decision; {} legal actions",
                        proj.output.legal_actions.len()
                    )
                });
            return Err(fail(
                steps,
                format!("stalled (cap reached, no winner) at turn {turn}; pending: {pending}"),
            ));
        }
        let op = if let Some(d) = &proj.output.decision {
            // Harvest mode: report every predicted trap choice the pool surfaces — the
            // audit list of real-world traps, gathered by playing instead of enumerating.
            if std::env::var("SOAK_TRAP_REPORT").is_ok() {
                for w in &d.prompt.warnings {
                    eprintln!(
                        "TRAP seed {game_seed} step {steps}: source={:?} {:?} card={:?} option={:?}",
                        d.prompt.source, w.kind, w.card, w.option
                    );
                }
            }
            if !d.is_explained() {
                return Err(fail(
                    steps,
                    format!(
                        "UNEXPLAINED decision: chooser={} prompt={:?}",
                        d.chooser, d.prompt
                    ),
                ));
            }
            let seat = d.chooser;
            let view = &proj
                .views
                .get(seat)
                .ok_or_else(|| fail(steps, format!("bad chooser {seat}")))?
                .view;
            let choice = brains[seat]
                .decide_with_cont(
                    BotInput::Answer { view, decision: d },
                    Some(&record.cont),
                    registry,
                    &mut rng,
                )
                .ok_or_else(|| fail(steps, format!("brain stranded on decision {:?}", d.kind)))?;
            match choice {
                BotChoice::Answer(a) => StepOp::Resume(a),
                BotChoice::Act(_) => {
                    return Err(fail(
                        steps,
                        "brain answered a decision with an Act".to_string(),
                    ));
                }
            }
        } else {
            let seat = proj.output.to_act;
            let view = &proj
                .views
                .get(seat)
                .ok_or_else(|| fail(steps, format!("bad to_act {seat}")))?
                .view;
            let legal: Vec<engine_core::Action> = proj
                .output
                .legal_actions
                .iter()
                .filter(|a| !deadlist.contains(&format!("{a:?}")))
                .cloned()
                .collect();
            let choice = brains[seat]
                .decide_with_cont(
                    BotInput::Act {
                        view,
                        legal: &legal,
                    },
                    Some(&record.cont),
                    registry,
                    &mut rng,
                )
                .ok_or_else(|| fail(steps, "brain stranded with no legal action".to_string()))?;
            match choice {
                BotChoice::Act(a) => StepOp::Act(a),
                BotChoice::Answer(_) => {
                    return Err(fail(
                        steps,
                        "brain acted while no decision pending".to_string(),
                    ));
                }
            }
        };
        let acted = match &op {
            StepOp::Act(a) => Some(format!("{a:?}")),
            _ => None,
        };
        let saved = serde_json::to_vec(&record).map_err(|e| fail(steps, e.to_string()))?;
        let restored = serde_json::from_slice(&saved).map_err(|e| fail(steps, e.to_string()))?;
        let (rec, p) = advance_record(registry, record, op.clone())
            .map_err(|e| fail(steps, format!("engine step: {e:?}")))?;
        let (restored, repeated) = advance_record(registry, restored, op)
            .map_err(|e| fail(steps, format!("restored step: {e:?}")))?;
        let same = serde_json::to_value(&rec).map_err(|e| fail(steps, e.to_string()))?
            == serde_json::to_value(&restored).map_err(|e| fail(steps, e.to_string()))?
            && serde_json::to_value(&p.output).map_err(|e| fail(steps, e.to_string()))?
                == serde_json::to_value(&repeated.output)
                    .map_err(|e| fail(steps, e.to_string()))?;
        if !same {
            return Err(fail(
                steps,
                "serialized restoration changed the record or output".into(),
            ));
        }
        for seat in [0, 1] {
            if p.views[seat].card_ids != repeated.views[seat].card_ids
                || p.views[seat].board_card_ids != repeated.views[seat].board_card_ids
                || serde_json::to_value((&p.views[seat].view, &p.views[seat].deltas))
                    .map_err(|e| fail(steps, e.to_string()))?
                    != serde_json::to_value((
                        &repeated.views[seat].view,
                        &repeated.views[seat].deltas,
                    ))
                    .map_err(|e| fail(steps, e.to_string()))?
            {
                return Err(fail(
                    steps,
                    format!("restoration changed seat {seat} projection"),
                ));
            }
        }
        record = rec;
        proj = p;
        if record.cont.committed.turn_count != last_turn {
            last_turn = record.cont.committed.turn_count;
            noop_counts.clear();
            deadlist.clear();
        }
        if let Some(key) = acted {
            // A committed Act with zero new facts and nothing pending = a no-op.
            if proj.output.decision.is_none()
                && proj.output.result.is_none()
                && !proj.output.events.has_processing()
            {
                let c = noop_counts.entry(key.clone()).or_insert(0);
                *c += 1;
                if *c >= NOOP_LIMIT {
                    deadlist.insert(key);
                }
            } else {
                noop_counts.remove(&key);
            }
        }
    }
}

#[test]
#[ignore = "long-running soak — run explicitly: cargo test -p live-match --test soak -- --ignored --nocapture"]
fn soak_bot_vs_bot_random_decks() {
    let games: u32 = std::env::var("SOAK_GAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let base: u64 = std::env::var("SOAK_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let registry = card_registry();
    let mut failures: Vec<String> = Vec::new();
    for i in 0..games {
        let seed = base + i as u64;
        match play_one(seed, &registry) {
            Ok(()) => eprintln!("soak game {}/{games} (seed {seed}): ok", i + 1),
            Err(e) => {
                eprintln!("soak game {}/{games} FAILED: {e}", i + 1);
                failures.push(e);
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{}/{games} soak games failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[derive(serde::Deserialize)]
struct CampaignDeck {
    id: String,
    deck: deck_codec::Deck,
}

#[derive(serde::Deserialize)]
struct Campaign {
    decks: Vec<CampaignDeck>,
}

fn series_decks() -> Campaign {
    serde_json::from_str(include_str!("fixtures/four-series-decks.json"))
        .expect("committed campaign deck inventory")
}

fn validate_series_decks(registry: &Registry, campaign: &Campaign) {
    assert_eq!(campaign.decks.len(), 4);
    for row in &campaign.decks {
        let deck = live_match::to_engine_deck(&row.deck);
        assert_eq!(
            live_match::construction_violation(registry, &deck),
            None,
            "{}",
            row.id
        );
        assert!(
            live_match::unsupported_cards(registry, &[&deck]).is_empty(),
            "{}",
            row.id
        );
        assert!(
            restriction::check_numbers(deck.main.iter().chain(&deck.eggs).map(String::as_str))
                .is_empty(),
            "{}",
            row.id
        );
    }
}

#[test]
fn four_series_decks_pass_real_construction_and_restriction_gates() {
    validate_series_decks(&card_registry(), &series_decks());
}

#[test]
#[ignore = "complete fixed-deck games; run explicitly with --ignored --nocapture"]
fn four_series_complete_games_restore_and_repeat_with_the_same_seed() {
    let registry = card_registry();
    let campaign = series_decks();
    validate_series_decks(&registry, &campaign);
    let registry_report = audited_registry(&registry);
    let output = std::env::var_os("SERIES_CAMPAIGN_DIR").map(std::path::PathBuf::from);
    if let Some(path) = &output {
        std::fs::create_dir_all(path).expect("campaign output directory");
        use std::io::Write;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join("registry.json"))
            .expect("fresh runtime registry export")
            .write_all(&serde_json::to_vec(&registry_report).unwrap())
            .unwrap();
    }
    let mut summary = Vec::new();
    for a in 0..campaign.decks.len() {
        for b in a + 1..campaign.decks.len() {
            for first in [0, 1] {
                let seed = 542_000 + (a * 10 + b) as u64 * 2 + first as u64;
                let run = || {
                    play_decks(
                        seed,
                        &registry,
                        [
                            campaign.decks[a].deck.clone(),
                            campaign.decks[b].deck.clone(),
                        ],
                        first,
                        SplitMix64::seeded(seed),
                    )
                };
                let played = run().unwrap_or_else(|error| {
                    panic!(
                        "{} vs {}: {error}",
                        campaign.decks[a].id, campaign.decks[b].id
                    )
                });
                let repeated = run().expect("same-seed repeated game");
                assert_eq!(
                    serde_json::to_value(&played).unwrap(),
                    serde_json::to_value(&repeated).unwrap(),
                    "seed {seed}"
                );
                let id = format!(
                    "{}--{}--first{first}",
                    campaign.decks[a].id, campaign.decks[b].id
                );
                if let Some(path) = &output {
                    use std::io::Write;
                    let mut file = std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(path.join(format!("{id}.json")))
                        .expect("fresh campaign evidence file");
                    file.write_all(&serde_json::to_vec(&played).unwrap())
                        .expect("campaign replay output");
                }
                let item = serde_json::json!({"id":id,"seed":seed,"first":first,
                    "decks":[campaign.decks[a].id,campaign.decks[b].id],"result":played.replay.result,
                    "steps":played.steps,"restored_steps":played.steps*2,"repeated_games":2,
                    "frames":played.replay.frames.len(),"replay_board_hash":live_match::board_hash(&serde_json::to_value(&played.replay).unwrap())});
                eprintln!("{item}");
                summary.push(item);
            }
        }
    }
    assert_eq!(summary.len(), 12);
    if let Some(path) = output {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join("summary.json"))
            .expect("fresh campaign summary");
        file.write_all(
            &serde_json::to_vec_pretty(
                &serde_json::json!({"status":"passed","cases":summary,"complete_game_runs":24}),
            )
            .unwrap(),
        )
        .unwrap();
    }
}

fn audited_registry(registry: &Registry) -> serde_json::Value {
    let manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../../engine-core/data/text-sources/reviewed-corpus/manifest.json"
    ))
    .unwrap();
    let bindings: serde_json::Value = serde_json::from_str(include_str!(
        "../../engine-core/data/effect-text-bindings.json"
    ))
    .unwrap();
    let frozen = manifest["cards"].as_array().unwrap();
    let numbers: HashSet<_> = frozen
        .iter()
        .map(|row| row["card_number"].as_str().unwrap())
        .collect();
    assert_eq!(frozen.len(), 492);
    assert_eq!(numbers.len(), 492);
    for number in numbers {
        let card = registry
            .get(number)
            .unwrap_or_else(|| panic!("frozen card {number} is not registered"));
        let expected = bindings[number]["effects"].as_array().unwrap();
        assert_eq!(
            card.effect_texts.len(),
            expected.len(),
            "{number} frame count"
        );
        for frame in card.effect_texts {
            let row = expected
                .iter()
                .find(|row| row["id"].as_str() == Some(frame.id))
                .unwrap_or_else(|| panic!("{number}/{} has no reviewed binding", frame.id));
            assert_eq!(
                row["section"],
                format!("{:?}", frame.section),
                "{number}/{} role",
                frame.id
            );
            assert_eq!(
                row["registrations"],
                serde_json::json!(frame.registrations),
                "{number}/{} registrations",
                frame.id
            );
            let passive: Vec<_> = frame
                .passive
                .iter()
                .map(|item| format!("{item:?}"))
                .collect();
            let declared: Vec<_> = row["passive"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|item| {
                    format!(
                        "{}({})",
                        item[0].as_str().unwrap(),
                        item[1].as_u64().unwrap()
                    )
                })
                .collect();
            assert_eq!(passive, declared, "{number}/{} passive bindings", frame.id);
        }
    }
    let cards:Vec<_>=registry.all().iter().map(|card| {
        let frames:Vec<_>=card.effect_texts.iter().map(|frame|serde_json::json!({
            "id":frame.id,"section":format!("{:?}",frame.section),"registrations":frame.registrations,
            "passive":frame.passive.iter().map(|item|format!("{item:?}")).collect::<Vec<_>>(),
            "text":{"en":frame.text.en,"ja":frame.text.ja,"zh-Hant":frame.text.zh_hant,"zh-Hans":frame.text.zh_hans}
        })).collect();
        serde_json::json!({"number":card.number,"token":card.token,"event_registrations":card.effects.len(),"frames":frames})
    }).collect();
    serde_json::json!({"frozen_card_count":492,"cards":cards})
}

#[test]
fn frozen_series_registry_matches_each_reviewed_frame_and_registration() {
    let report = audited_registry(&card_registry());
    assert_eq!(report["frozen_card_count"], 492);
}

#[test]
fn a_complete_series_game_keeps_its_record_views_and_terminal_replay() {
    let registry = card_registry();
    let campaign = series_decks();
    validate_series_decks(&registry, &campaign);
    let game = play_decks(
        542_002,
        &registry,
        [
            campaign.decks[0].deck.clone(),
            campaign.decks[1].deck.clone(),
        ],
        0,
        SplitMix64::seeded(542_002),
    )
    .expect("complete game with per-step restoration");
    assert!(game.steps > 0 && game.steps < STEP_CAP);
    assert!(game.replay.result.is_some());
}
