//! Battle playground: build a playable mid-game [`MatchRecord`] from a
//! hand-authored board scenario, so a card effect/chain can be debugged without playing a
//! whole match up to the interesting board. The productised twin of engine-core's test
//! fixture pattern (tests assemble a `Game` literal); every rule still comes from
//! engine-core — this module only assembles state and validates the input at the trust
//! boundary. The resulting record drives through the ordinary `advance_record` path
//! (actions, answers, log), exactly like a hotseat match.

use engine_core::{Continuation, Game, Iid, Instance, Phase, Pid, Registry, SecCard};
use serde::{Deserialize, Serialize};

use crate::record::{BotSeat, LogEntry, MatchOrigin, MatchRecord};

/// §1-4-2 memory bounds: a scenario's marker is clamped to the board's physical range.
const MEMORY_CAP: i32 = 10;
/// A generous sanity cap on the scenario's total card count — far above any real board,
/// only there so a hostile/buggy request can't allocate an absurd game state.
const MAX_CARDS: usize = 500;

/// The card an EMPTY scenario deck is filled with. §1-2-3-2 makes an empty deck a loss at the
/// next draw phase, so a hand-authored board with no deck would end the moment the turn changed
/// hands — and cross-turn paths are exactly what the playground exists to exercise. A
/// French-vanilla Lv.3 (no effect, no inherited effect, no security effect) adds nothing to the
/// board but the card drawn each turn. An authored deck is used verbatim; only the playground
/// builds boards this way.
pub const PLAYGROUND_FILLER_CARD: &str = "ST1-02";
/// How many copies of [`PLAYGROUND_FILLER_CARD`] an empty scenario deck receives.
pub const PLAYGROUND_FILLER_DECK_SIZE: usize = 30;

/// One battle/breeding-area stack: `stack` is bottom..top (tail = top, the engine
/// convention — the top card is the acting card, the rest its digivolution cards).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScenarioInstance {
    pub stack: Vec<String>,
    #[serde(default)]
    pub suspended: bool,
    /// Explicit history for a battle Option placed by an effect; omitted means unmarked.
    #[serde(default)]
    pub effect_placed_option: bool,
    /// Face-down cards placed under this stack (a Tamer's stored cards, a Digimon's face-down
    /// digivolution cards), listed top to bottom — the last entry is the very bottom.
    #[serde(default)]
    pub stored_facedown: Vec<String>,
    /// Cards linked to this Digimon (§8-4). Without these a scenario cannot stage anything that
    /// READS a link — App Fusion's special digivolution condition, the ＜Link＞ effects, or the
    /// ~110 cards that count `inst.links` — so those paths had no playground at all and could
    /// only ever be checked by unit test.
    #[serde(default)]
    pub links: Vec<String>,
}

/// One player's side of the scenario. Every list is card numbers; ordered lists follow
/// the engine convention (tail = top for deck and security).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScenarioSide {
    #[serde(default)]
    pub hand: Vec<String>,
    /// Empty → filled with [`PLAYGROUND_FILLER_DECK_SIZE`] × [`PLAYGROUND_FILLER_CARD`] when the
    /// record is built; anything authored is used as-is.
    #[serde(default)]
    pub deck: Vec<String>,
    #[serde(default)]
    pub egg_deck: Vec<String>,
    #[serde(default)]
    pub trash: Vec<String>,
    /// Placed face-down (the §5-2-1-6 default).
    #[serde(default)]
    pub security: Vec<String>,
    #[serde(default)]
    pub battle: Vec<ScenarioInstance>,
    #[serde(default)]
    pub breeding: Vec<ScenarioInstance>,
}

/// A hand-authored mid-game board. `memory` is signed toward player 0 (the engine
/// convention, §4-1) — the caller converts from any "N on the turn player's side" UI.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scenario {
    #[serde(default)]
    pub turn: Pid,
    #[serde(default = "default_phase")]
    pub phase: Phase,
    #[serde(default)]
    pub memory: i32,
    /// Defaults to 1: a mid-game turn, so first-turn restrictions (§6-3-1-1 draw 0)
    /// don't apply and pre-placed Digimon are attack-ready (`entered_turn` = 0 < 1).
    #[serde(default = "default_turn_count")]
    pub turn_count: u32,
    /// Optional server-driven bot on one seat — lets the playground reproduce bot
    /// behaviour (drive, replay pacing, answer policies) on a hand-authored board.
    /// `None` = the plain hotseat playground, unchanged.
    #[serde(default)]
    pub bot: Option<BotSeat>,
    /// Match rng seed (bot decisions derive from it) — settable so a bot's choice on a
    /// given board is reproducible. 0 (the default) matches the old behaviour.
    #[serde(default)]
    pub seed: u64,
    pub players: [ScenarioSide; 2],
}

fn default_phase() -> Phase {
    Phase::Main
}

fn default_turn_count() -> u32 {
    1
}

/// Why a scenario was refused. All input-validation errors (the caller maps them to 400s).
#[derive(Debug, thiserror::Error)]
pub enum ScenarioError {
    #[error("scenario contains {} card(s) the engine doesn't support: {}", .0.len(), .0.join(", "))]
    UnknownCards(Vec<String>),
    #[error("turn must be 0 or 1")]
    BadTurn,
    #[error("bot seat must be 0 or 1")]
    BadBotSeat,
    #[error("a battle/breeding instance must have at least one card in its stack")]
    EmptyInstanceStack,
    #[error("at most one breeding-area instance per player (§6-4)")]
    TooManyBreeding,
    #[error("scenario exceeds {MAX_CARDS} total cards")]
    TooManyCards,
    #[error("effect_placed_option requires an Option top in the battle area")]
    BadOptionPlacement,
}

/// Validate `sc` and assemble it into a fresh, drivable [`MatchRecord`] (committed game,
/// nothing in flight, empty tape). The origin is marked `playground` so downstream
/// consumers (replay persistence) know there are no deck codes to re-run from.
pub fn scenario_record(registry: &Registry, sc: &Scenario) -> Result<MatchRecord, ScenarioError> {
    validate(registry, sc)?;

    let mut players: [engine_core::Player; 2] = Default::default();
    let mut next_iid: Iid = 1;
    for (side, player) in sc.players.iter().zip(players.iter_mut()) {
        player.hand = side.hand.iter().cloned().map(Into::into).collect();
        player.deck = deck_or_filler(&side.deck)
            .into_iter()
            .map(Into::into)
            .collect();
        player.egg_deck = side.egg_deck.iter().cloned().map(Into::into).collect();
        player.trash = side.trash.iter().cloned().map(Into::into).collect();
        player.security = side
            .security
            .iter()
            .map(|c| SecCard::down(c.clone().into()))
            .collect();
        player.battle = side
            .battle
            .iter()
            .map(|i| build_instance(&mut next_iid, i))
            .collect();
        player.breeding = side
            .breeding
            .iter()
            .map(|i| build_instance(&mut next_iid, i))
            .collect();
    }
    let mut game = Game::from_players(players);
    game.turn = sc.turn;
    game.phase = sc.phase;
    game.memory = sc.memory.clamp(-MEMORY_CAP, MEMORY_CAP);
    game.turn_count = sc.turn_count;

    game.ensure_next_iid(next_iid);

    let cont = Continuation {
        committed: game,
        in_flight: None,
        answers: Vec::new(),
        pregame: None,
    };
    Ok(MatchRecord {
        cont,
        // Seed the log with an opening entry (mirrors a no-decision match opening), so the
        // log timeline starts at the scenario board.
        log: vec![LogEntry {
            seq: 0,
            turn_count: sc.turn_count,
            actor: sc.turn,
            action: None,
            events: Default::default(),
        }],
        next_seq: 1,
        inputs: Vec::new(),
        events_delivered: 0,
        board_seq: 0,
        origin: MatchOrigin {
            deck_a: String::new(),
            deck_b: String::new(),
            first: sc.turn,
            seed: sc.seed,
            bot: sc.bot,
            // Playground plays like a production match: breeding pauses for a manual skip.
            manual_breeding_skip: true,
            playground: true,
            // Playground is an internal dev tool — never member-owned.
            owner: None,
        },
        replay_id: None,
        recording: None,
    })
}

/// The deck the board starts with: the authored one verbatim, or the filler stack when none was
/// authored (see [`PLAYGROUND_FILLER_CARD`]).
fn deck_or_filler(authored: &[String]) -> Vec<String> {
    if authored.is_empty() {
        vec![PLAYGROUND_FILLER_CARD.to_string(); PLAYGROUND_FILLER_DECK_SIZE]
    } else {
        authored.to_vec()
    }
}

fn build_instance(next_iid: &mut Iid, sc: &ScenarioInstance) -> Instance {
    let iid = *next_iid;
    *next_iid = next_iid.saturating_add(1);
    // Pre-placed → no summoning sickness (the engine-test fixture convention), which is
    // `Instance::new`'s default.
    let instance = if sc.effect_placed_option {
        Instance::new(iid, sc.stack.clone()).with_effect_placement()
    } else {
        Instance::new(iid, sc.stack.clone())
    };
    instance
        .with_links(sc.links.clone())
        .with_suspended(sc.suspended)
        .with_stored_facedown(sc.stored_facedown.clone())
}

fn validate(registry: &Registry, sc: &Scenario) -> Result<(), ScenarioError> {
    if sc.turn >= 2 {
        return Err(ScenarioError::BadTurn);
    }
    // An out-of-range bot seat would underflow the drive's "other seat" math downstream —
    // reject it at the trust boundary like `turn` (the deck-code create path's validate_bot
    // enforces the same bound).
    if sc.bot.is_some_and(|b| b.seat >= 2) {
        return Err(ScenarioError::BadBotSeat);
    }
    let mut total = 0usize;
    let mut unknown: Vec<String> = Vec::new();
    let check = |cards: &[String], unknown: &mut Vec<String>, total: &mut usize| {
        *total += cards.len();
        for c in cards {
            if registry.get(c).is_none() {
                unknown.push(c.clone());
            }
        }
    };
    for side in &sc.players {
        for list in [
            &side.hand,
            &side.deck,
            &side.egg_deck,
            &side.trash,
            &side.security,
        ] {
            check(list, &mut unknown, &mut total);
        }
        if side.breeding.len() > 1 {
            return Err(ScenarioError::TooManyBreeding);
        }
        for (breeding, inst) in side
            .battle
            .iter()
            .map(|i| (false, i))
            .chain(side.breeding.iter().map(|i| (true, i)))
        {
            if inst.effect_placed_option
                && (breeding
                    || !inst
                        .stack
                        .last()
                        .and_then(|number| registry.get(number))
                        .is_some_and(|card| card.card_type == engine_core::CardType::Option))
            {
                return Err(ScenarioError::BadOptionPlacement);
            }
            if inst.stack.is_empty() {
                return Err(ScenarioError::EmptyInstanceStack);
            }
            check(&inst.stack, &mut unknown, &mut total);
            check(&inst.stored_facedown, &mut unknown, &mut total);
            check(&inst.links, &mut unknown, &mut total);
        }
    }
    if total > MAX_CARDS {
        return Err(ScenarioError::TooManyCards);
    }
    if !unknown.is_empty() {
        unknown.sort();
        unknown.dedup();
        return Err(ScenarioError::UnknownCards(unknown));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine_step::{StepOp, advance_record};
    use engine_core::{Action, Answer, BoardRead, CardType, card_registry};

    fn side(hand: &[&str], battle: &[&[&str]]) -> ScenarioSide {
        ScenarioSide {
            hand: hand.iter().map(|s| s.to_string()).collect(),
            battle: battle
                .iter()
                .map(|stack| ScenarioInstance {
                    stack: stack.iter().map(|s| s.to_string()).collect(),
                    suspended: false,
                    effect_placed_option: false,
                    stored_facedown: Vec::new(),
                    links: Vec::new(),
                })
                .collect(),
            ..Default::default()
        }
    }

    fn scenario(p0: ScenarioSide, p1: ScenarioSide) -> Scenario {
        Scenario {
            turn: 0,
            phase: Phase::Main,
            memory: 3,
            turn_count: 1,
            bot: None,
            seed: 0,
            players: [p0, p1],
        }
    }

    ///  record invariant (`MatchRecord::validate`) says "no pregame ⇒ the opening
    /// committed". A playground scenario has NO pregame (the board is authored, not dealt), so it
    /// only satisfies that because `scenario_record` seeds the opening log entry. Pin it: drop
    /// that seeded entry and every playground match would start answering 500.
    #[test]
    fn a_scenario_record_satisfies_the_started_match_invariant() {
        let reg = card_registry();
        let sc = scenario(side(&["ST1-03"], &[&["ST1-03"]]), side(&[], &[&["ST1-02"]]));
        let rec = scenario_record(&reg, &sc).expect("valid scenario");
        assert!(
            rec.cont.pregame.is_none(),
            "precondition: an authored board has no pregame"
        );
        assert_eq!(rec.validate(), Ok(()), "the playground must stay loadable");
    }

    #[test]
    fn builds_board_with_distinct_iids_and_reserved_next_iid() {
        let reg = card_registry();
        let sc = scenario(
            side(&["ST1-03"], &[&["ST1-03", "ST1-07"]]),
            side(&[], &[&["ST1-06"], &["ST1-02"]]),
        );
        let mut sc = sc;
        sc.players[0].security = vec!["ST1-02".into()];
        let rec = scenario_record(&reg, &sc).expect("valid scenario");
        let g = &rec.cont.committed;
        assert_eq!(g.turn, 0);
        // §5-2-1-6: scenario security cards are placed face-down.
        assert!(g.players[0].security.iter().all(|c| !c.faceup));
        assert_eq!(g.memory, 3);
        assert_eq!(g.players[0].hand, vec!["ST1-03".to_string()]);
        assert_eq!(g.players[0].battle.len(), 1);
        // A field instance's stack is engine-internal; ask the public window instead.
        let inst = g.battle(0).next().expect("the pre-placed instance");
        assert_eq!(inst.stack_len(), 2, "stack order preserved (tail = top)");
        let view = engine_core::player_view(g, 0, &reg).expect("board query settles");
        let engine_core::StackView::Visible { stack } = &view.players[0].battle[0].stack;
        assert_eq!(
            stack[0].card.as_deref(),
            Some("ST1-03"),
            "the digivolution card is the one placed first"
        );
        assert_eq!(
            stack.last().and_then(|card| card.card.as_deref()),
            Some("ST1-07"),
            "the tail of the scenario stack is the active top"
        );
        let mut iids: Vec<Iid> = g.players[0]
            .battle
            .iter()
            .chain(&g.players[1].battle)
            .map(|i| i.iid)
            .collect();
        iids.sort();
        iids.dedup();
        assert_eq!(iids.len(), 3, "every instance gets a distinct iid");
        assert!(rec.origin.playground);
        assert!(rec.origin.manual_breeding_skip);
        assert_eq!(rec.log.len(), 1, "opening log entry seeded");
    }

    // The reserved-iid guarantee end-to-end: playing a card AFTER the scenario must mint an
    // iid none of the pre-placed instances use. (Revert `ensure_next_iid` → the new play
    // collides with pre-placed iid 1 → fails.)
    #[test]
    fn played_card_gets_fresh_iid_above_preplaced() {
        let reg = card_registry();
        let sc = scenario(side(&["ST1-03"], &[&["ST1-06"]]), side(&[], &[&["ST1-02"]]));
        let rec = scenario_record(&reg, &sc).expect("valid scenario");
        let preplaced: Vec<Iid> = rec.cont.committed.players[0]
            .battle
            .iter()
            .chain(&rec.cont.committed.players[1].battle)
            .map(|i| i.iid)
            .collect();
        let (rec, proj) = advance_record(
            &reg,
            rec,
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .expect("play drives normally");
        assert!(proj.output.decision.is_none());
        // The seeded opening entry (seq 0) is followed gap-free by the first real action.
        assert_eq!(rec.log.len(), 2);
        assert_eq!(rec.log[1].seq, 1);
        let g = &rec.cont.committed;
        assert_eq!(g.players[0].battle.len(), 2);
        let view = engine_core::player_view(g, 0, &reg).expect("board query settles");
        let new = view.players[0]
            .battle
            .iter()
            .find(|instance| {
                let engine_core::StackView::Visible { stack } = &instance.stack;
                stack.len() == 1 && stack[0].card.as_deref() == Some("ST1-03")
            })
            .expect("played card on the field");
        assert!(
            !preplaced.contains(&new.iid),
            "fresh iid must not collide with pre-placed ones"
        );
    }

    /// A scenario can pre-link cards. Without this the playground could not stage
    /// anything that READS a link — App Fusion's special digivolution condition among them — so
    /// those paths had no manual verification at all.
    #[test]
    fn links_reach_the_board_and_are_validated_like_any_other_card() {
        let reg = card_registry();
        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.players[0].battle = vec![ScenarioInstance {
            stack: vec!["ST1-03".into()],
            suspended: false,
            effect_placed_option: false,
            stored_facedown: Vec::new(),
            links: vec!["ST1-02".into()],
        }];
        let rec = scenario_record(&reg, &sc).expect("a linked instance is a legal board");
        assert_eq!(
            rec.cont
                .committed
                .battle(0)
                .next()
                .map(|i| i.link_ids().to_vec())
                .unwrap_or_default(),
            vec!["ST1-02".to_string()],
            "the link card reaches the instance the engine reads"
        );

        // An unknown link card is refused at the trust boundary, like every other list.
        sc.players[0].battle[0].links = vec!["ZZ9-999".into()];
        assert!(matches!(
            scenario_record(&reg, &sc).map(|_| ()),
            Err(ScenarioError::UnknownCards(_))
        ));
    }

    #[test]
    fn unknown_cards_are_rejected_with_the_full_list() {
        let reg = card_registry();
        let sc = scenario(side(&["ZZ9-999", "ST1-03"], &[]), side(&["YY0-000"], &[]));
        match scenario_record(&reg, &sc).map(|_| ()) {
            Err(ScenarioError::UnknownCards(list)) => {
                assert_eq!(list, vec!["YY0-000".to_string(), "ZZ9-999".to_string()]);
            }
            other => panic!("expected UnknownCards, got {other:?}"),
        }
    }

    #[test]
    fn empty_stack_and_bad_turn_and_extra_breeding_are_rejected() {
        let reg = card_registry();
        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.players[0].battle.push(ScenarioInstance::default());
        assert!(matches!(
            scenario_record(&reg, &sc),
            Err(ScenarioError::EmptyInstanceStack)
        ));

        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.turn = 2;
        assert!(matches!(
            scenario_record(&reg, &sc),
            Err(ScenarioError::BadTurn)
        ));

        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.players[0].breeding = vec![
            ScenarioInstance {
                stack: vec!["ST1-01".into()],
                suspended: false,
                effect_placed_option: false,
                stored_facedown: Vec::new(),
                links: Vec::new(),
            };
            2
        ];
        assert!(matches!(
            scenario_record(&reg, &sc),
            Err(ScenarioError::TooManyBreeding)
        ));
    }

    #[test]
    fn memory_is_clamped_to_the_board_range() {
        let reg = card_registry();
        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.memory = 25;
        let rec = scenario_record(&reg, &sc).expect("valid");
        assert_eq!(rec.cont.committed.memory, 10);
    }

    #[test]
    fn bot_and_seed_reach_the_origin() {
        let reg = card_registry();
        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.bot = Some(BotSeat {
            seat: 1,
            difficulty: 2,
        });
        sc.seed = 42;
        let rec = scenario_record(&reg, &sc).expect("valid");
        assert_eq!(
            rec.origin.bot,
            Some(BotSeat {
                seat: 1,
                difficulty: 2
            })
        );
        assert_eq!(rec.origin.seed, 42);
    }

    #[test]
    fn out_of_range_bot_seat_is_rejected() {
        let reg = card_registry();
        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.bot = Some(BotSeat {
            seat: 7,
            difficulty: 0,
        });
        assert!(matches!(
            scenario_record(&reg, &sc),
            Err(ScenarioError::BadBotSeat)
        ));
    }

    #[test]
    fn botless_scenario_stays_a_plain_hotseat_record() {
        let reg = card_registry();
        // The wire default: a request without `bot`/`seed` deserializes to None/0.
        let sc: Scenario = serde_json::from_value(serde_json::json!({
            "players": [{}, {}],
        }))
        .expect("defaults fill in");
        assert_eq!(sc.bot, None);
        assert_eq!(sc.seed, 0);
        let rec = scenario_record(&reg, &sc).expect("valid");
        assert_eq!(rec.origin.bot, None);
        assert_eq!(rec.origin.seed, 0);
    }

    // REVERT-PROOF: hand the authored (empty) deck through verbatim → both decks stay empty.
    #[test]
    fn an_empty_deck_is_filled_with_the_filler_card() {
        let reg = card_registry();
        let sc = scenario(side(&[], &[]), side(&[], &[]));
        let rec = scenario_record(&reg, &sc).expect("valid");
        for player in &rec.cont.committed.players {
            assert_eq!(player.deck.len(), PLAYGROUND_FILLER_DECK_SIZE);
            assert!(
                player.deck.iter().all(|c| c == PLAYGROUND_FILLER_CARD),
                "every filler card is the same one"
            );
        }
        // The filler has to be a card the real registry knows, and one that does nothing but
        // sit in the hand: a Digimon with no effect box of any kind.
        let def = reg
            .get(PLAYGROUND_FILLER_CARD)
            .expect("the filler is a real card");
        assert_eq!(def.card_type, CardType::Digimon);
        assert_eq!(def.level, 3);
        assert!(
            def.effects.is_empty() && def.persistent.is_empty() && def.battle_mods.is_empty(),
            "the filler must not bring any effect onto the board"
        );
    }

    #[test]
    fn an_authored_deck_is_used_verbatim() {
        let reg = card_registry();
        let mut sc = scenario(side(&[], &[]), side(&[], &[]));
        sc.players[0].deck = vec!["ST1-03".into(), "ST1-02".into(), "ST1-06".into()];
        // A single card is still an authored deck — nothing is topped up.
        sc.players[1].deck = vec!["ST1-04".into()];
        let rec = scenario_record(&reg, &sc).expect("valid");
        let g = &rec.cont.committed;
        assert_eq!(
            g.players[0].deck,
            vec!["ST1-03".to_string(), "ST1-02".into(), "ST1-06".into()],
            "order and content untouched (tail = top)"
        );
        assert_eq!(g.players[1].deck, vec!["ST1-04".to_string()]);
    }

    // The wire default every playground board starts from — no decks, `turn_count` 1 — must
    // survive a handover: §1-2-3-2 would otherwise decide the game at p1's first draw phase.
    // REVERT-PROOF: hand the authored (empty) deck through verbatim → the pass decks p1 out,
    // the game is decided (winner p0) and the opening never reaches the breeding pause.
    #[test]
    fn a_handover_on_the_default_board_draws_the_filler_instead_of_decking_out() {
        let reg = card_registry();
        let sc: Scenario = serde_json::from_value(serde_json::json!({
            "players": [{}, {}],
        }))
        .expect("defaults fill in");
        assert_eq!(sc.turn_count, 1, "precondition: the wire default");
        let rec = scenario_record(&reg, &sc).expect("valid");
        let (rec, proj) =
            advance_record(&reg, rec, StepOp::Act(Action::Pass)).expect("the pass drives normally");
        assert_eq!(proj.output.winner(), None, "p1's draw phase found a card");
        // The playground pauses at p1's breeding phase (manual skip); a decided game never asks.
        assert!(
            proj.output.decision.is_some(),
            "the opening reached the breeding pause"
        );
        let (rec, proj) = advance_record(&reg, rec, StepOp::Resume(Answer::Number(0)))
            .expect("the breeding skip drives normally");
        assert!(proj.output.decision.is_none());
        let g = &rec.cont.committed;
        assert_eq!(g.winner(), None, "the match goes on");
        assert_eq!(
            (g.turn, g.phase),
            (1, Phase::Main),
            "p1's turn opened normally"
        );
        assert_eq!(
            g.players[1].hand,
            vec![PLAYGROUND_FILLER_CARD.to_string()],
            "the turn draw came from the filler stack"
        );
        assert_eq!(g.players[1].deck.len(), PLAYGROUND_FILLER_DECK_SIZE - 1);
    }
    #[test]
    fn option_setup_requires_explicit_placement_and_survives_restore() {
        let reg = card_registry();
        let mut sc = scenario(side(&[], &[&["BT7-092"]]), side(&[], &[]));
        let unmarked = scenario_record(&reg, &sc).unwrap();
        assert!(
            !engine_core::query_board(&unmarked.cont.committed, 0, |board| board
                .is_battle_option(&reg, 1))
            .expect("board query settles")
        );
        sc.players[0].battle[0].effect_placed_option = true;
        let record = scenario_record(&reg, &sc).unwrap();
        let restored: Continuation =
            serde_json::from_slice(&serde_json::to_vec(&record.cont).unwrap()).unwrap();
        assert!(
            engine_core::query_board(&restored.committed, 0, |board| board
                .is_battle_option(&reg, 1))
            .expect("board query settles")
        );
    }

    #[test]
    fn option_setup_rejects_wrong_type_and_breeding() {
        let reg = card_registry();
        for (number, breeding) in [("ST1-03", false), ("BT2-085", false), ("BT7-092", true)] {
            let mut sc = scenario(side(&[], &[]), side(&[], &[]));
            let inst = ScenarioInstance {
                stack: vec![number.into()],
                effect_placed_option: true,
                ..Default::default()
            };
            if breeding {
                sc.players[0].breeding.push(inst);
            } else {
                sc.players[0].battle.push(inst);
            }
            assert!(matches!(
                scenario_record(&reg, &sc),
                Err(ScenarioError::BadOptionPlacement)
            ));
        }
    }
}
