//! Card-display enrichment + the wire `MatchState` — the DB-touching presentation layer
//! shared by the hotseat HTTP handlers and the online WS delivery. Everything
//! here is projection/lookup; no game rules.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use domain::card_text_notes::{RevisionNote, TextScope};

use redis::IntoConnectionInfo;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};

use serde::{Deserialize, Serialize};

use engine_core::{Action, ActionCost, ClientEvent, Decision, PickIntent, Pid, PlayerView};
use live_match::BoardDelta;

use crate::error::ApiError;
use crate::state::AppState;

/// The full match state handed to a client: one seat's masked board + the engine's
/// step facts, plus display data for every visible card.
#[derive(Debug, Serialize)]
pub(crate) struct MatchState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) revision: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) text_review_required: bool,
    pub(crate) match_id: String,
    /// The seat whose input is expected: the decision's `chooser` while a decision is
    /// pending, otherwise the turn player.
    pub(crate) to_act: Pid,
    /// The board as the receiving seat may see it (opponent hidden info already masked).
    /// The AUTHORITATIVE board of this push: `board_deltas` only ever describes boards this
    /// push passed THROUGH on its way here.
    pub(crate) view: PlayerView,
    /// The board-stream position of `view`.
    pub(crate) board_seq: u64,
    /// The `board_seq` the client should be holding when this push arrives. A
    /// mismatch means a push went missing — the client's board, log and animation queue are
    /// all short, so it re-fetches instead of animating onto a board that never existed.
    /// `0` = this payload IS a full snapshot and claims no predecessor (it re-bases the client).
    pub(crate) board_base_seq: u64,
    /// The INTERMEDIATE boards this push passed through, each a patch on `view`
    /// (masked for the same seat). The player's board steps through these as the animation
    /// explaining each one plays, instead of jumping to `view` once the whole push has been
    /// told. Empty on snapshots and on any push that settled only once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) board_deltas: Vec<BoardDelta>,
    /// Exact outgoing-seat boards for a local human handover; never sent online or to bots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) handover: Option<HandoverView>,
    /// The open decision, present iff the engine is paused AND the receiving seat is the
    /// chooser (online gates this per seat; hotseat's single seat is always the chooser).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) decision: Option<Decision>,
    /// While the engine is paused: WHO is choosing (identity only — never the choice). NOT
    /// per-seat gated, so the watching client can show "opponent is deciding…" instead of
    /// dead air while a multi-step effect resolves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) pending_chooser: Option<Pid>,
    /// Public attack lifecycle, independent of who may see the choice payload.
    pub(crate) pending_attack: bool,
    /// The chooser's pending intent. Only public mulligan status also reaches the other seat;
    /// a private effect's question shape can reveal eligibility without naming any card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) pending_intent: Option<PickIntent>,
    /// Legal top-level actions — empty while a `decision` is pending, and empty for the seat
    /// that is not to act (online).
    pub(crate) legal_actions: Vec<Action>,
    /// The engine-computed cost preview per legal action, index-aligned with
    /// `legal_actions` (`None` entry = the action pays no memory) — so the client can show
    /// "this costs N / memory lands at X" while dragging, without re-deriving cost rules.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) action_costs: Vec<Option<ActionCost>>,
    pub(crate) winner: Option<Pid>,
    pub(crate) result: Option<engine_core::GameResult>,
    /// Display data for every card number visible in `view` (+ a pending card choice
    /// and any card named in `events`).
    pub(crate) cards: HashMap<String, CardDisplay>,
    /// The step-by-step facts the engine produced resolving the last action (effects
    /// activating, deletions, draws, attacks …), for the UI to replay in order.
    /// each push carries only the action's NEW facts — pause pushes stream the run-so-far
    /// suffix, the commit push the remainder; read/snapshot responses carry none (nothing
    /// to animate). Carries only public board facts (see `live_match::seat_view`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) events: Vec<ClientEvent>,
    /// Authorized full pending history; independent of the incremental animation stream.
    pub(crate) in_flight_events: Vec<ClientEvent>,
    /// The index in `events` where the CURRENT (uncommitted) action's tail
    /// starts — everything before it belongs to log entries this push appended; the
    /// client's "in progress" buffer takes only `events[in_flight_from..]`.
    pub(crate) in_flight_from: usize,
    /// How many log entries this push appended — the client clears its
    /// "in progress" buffer whenever non-zero (explicit, so a zero-event commit clears too).
    pub(crate) steps_committed: u32,
    /// When a bot opponent auto-played several steps in THIS request, the
    /// player-perspective snapshot of EACH bot step (board view after the step + that step's
    /// events), so the client can replay the bot's turn one step at a time. The board must
    /// advance step by step for `MoveLayer`/`CutInLayer`'s fly-ghost anchors to line up. Empty
    /// for human-vs-human and for requests where no bot ran. The final state above is the last
    /// step's result (where the human acts next).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) bot_steps: Vec<BotStep>,
    /// Set ONLY on the response for the step a hotseat match just finished — the id of
    /// the replay that was persisted, so the client can offer "watch replay" right away (a
    /// hotseat replay is anonymous, so this inline id is its sole entry point). `None` otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) replay_id: Option<String>,
    /// Whether the §5-2 opening has committed. Before it does, there is no game to
    /// concede (the server refuses with 409) — the client offers "leave" instead of "concede".
    /// NOT derivable from `steps_committed`, which counts the steps of THIS response only.
    pub(crate) opening_committed: bool,
    /// A step the engine ABANDONED, reported INSIDE the body instead of in place of it. Set by
    /// the paths whose success answer is a board the player still needs: match CREATION (the
    /// match really was created — the record holds the recovery, so a 500 would deny a match that
    /// exists, while a silent 201 opens the table on a board nobody was told about) and the GET
    /// heal (a read is not the player's move; failing it would strand every later reload too).
    /// Absent on every other response — which is also how a client that predates it reads the
    /// body unchanged. See [`MatchState::with_fault`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) fault: Option<FaultMarker>,
}

/// The `fault` marker: the same string every other abandoned-step path sends, so one
/// client-side translation covers all of them.
#[derive(Debug, Serialize)]
pub(crate) struct FaultMarker {
    pub(crate) error: String,
}

impl MatchState {
    pub(crate) fn with_revision(mut self, revision: u64) -> Self {
        self.revision = Some(revision);
        self
    }

    pub(crate) fn with_text_review_required(mut self, required: bool) -> Self {
        self.text_review_required = required;
        self
    }

    /// Attach an abandoned step's marker to a response that is otherwise a success.
    pub(crate) fn with_fault(mut self, fault: Option<engine_core::EngineFault>) -> Self {
        if let Some(f) = fault {
            tracing::error!(fault = ?f, "a bot step was abandoned; its marker rides in the body");
            self.fault = Some(FaultMarker {
                error: crate::error::ENGINE_STEP_FAILED.to_string(),
            });
        }
        self
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct HandoverView {
    pub(crate) view: PlayerView,
    pub(crate) board_deltas: Vec<BoardDelta>,
}

/// One auto-played bot step, from the human player's perspective. `cards` for
/// every id these reference is enriched into [`MatchState::cards`] (one merged map).
#[derive(Debug, Serialize)]
pub(crate) struct BotStep {
    pub(crate) pending_attack: bool,
    /// The board as the human sees it AFTER this bot step (drives the board re-render so anchors
    /// update before the step's animations play).
    pub(crate) view: PlayerView,
    /// This step's board-stream position and the intermediate boards it passed
    /// through — the same contract as [`MatchState`], so a bot step animates at the same
    /// granularity a human's own does.
    pub(crate) board_seq: u64,
    pub(crate) board_base_seq: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) board_deltas: Vec<BoardDelta>,
    /// The public facts this bot step produced (for `MoveLayer`/`CutInLayer` to animate).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) events: Vec<ClientEvent>,
    /// The match log's tail `seq` as of this step's commit — the client reveals its
    /// buffered log up to here while replaying the step, keeping the log in lockstep with the
    /// board animation instead of arriving all at once after the whole bot turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) log_seq: Option<u32>,
    /// Whether this step COMMITTED its action (appended a log entry). A step that paused
    /// mid-resolution carries a stale `log_seq` (the previous commit), so the client cannot
    /// infer commitment from the seq alone — it needs this to route the step's events into
    /// either the revealed log (committed) or the "in progress" buffer (paused).
    pub(crate) committed: bool,
    /// The index in `events` where the step's uncommitted tail starts (a step can
    /// commit the bot's action AND pause inside the chained turn-opening) — the part before
    /// it lives in the revealed log entries, the part after feeds the "in progress" buffer.
    pub(crate) in_flight_from: usize,
}

/// Per-card display fields for the UI, in the requested language. `Deserialize` because the cache
/// round-trips these through Redis; every optional field carries `#[serde(default)]` since
/// `skip_serializing_if` omits it on the way out.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct CardDisplay {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(crate) text_origins:
        std::collections::BTreeMap<engine_core::TextField, engine_core::TextOrigin>,
    #[serde(default)]
    pub(crate) text_language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) effect_note: Option<RevisionNote>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub(crate) effect_texts: HashMap<String, EffectTextDisplay>,
    pub(crate) name: String,
    pub(crate) image_path: Option<String>,
    pub(crate) level: Option<i32>,
    pub(crate) dp: Option<i32>,
    pub(crate) colors: serde_json::Value,
    pub(crate) card_type: String,
    /// Card-identity fields shown in the inspector: attribute (Vaccine/Data/Virus…) and form
    /// (Rookie/Champion…) come from the language-NEUTRAL `cards` table (written by the `en` crawl,
    /// so they read English in every locale); type(s) / trait(s) ("種族", e.g. ["Beast"]) ARE
    /// localized (from `card_localizations`). Empty/absent omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) attribute: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) form: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) digi_types: Option<Vec<String>>,
    /// Printed base play cost and the cheapest printed digivolve cost, read from the engine
    /// registry (`CardDef`) — the simulator's source of truth — NOT the dynamic per-action cost
    /// (that is). `None` when the card has neither (e.g. a Digi-Egg has no play cost).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) play_cost: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) digivolve_cost: Option<i32>,
    /// Printed effect text in the requested language (the decision/effect popup shows
    /// this so the player can read what an effect does). `None` when the card has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) effect: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) inherited_effect: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) security_effect: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct EffectTextDisplay {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<engine_core::TextOrigin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<RevisionNote>,
    #[serde(skip_serializing_if = "Option::is_none")]
    heading: Option<String>,
    text: String,
}

pub(super) fn revision_note(
    number: &str,
    lang: &str,
    scope: TextScope<'_>,
    text: Option<&str>,
) -> Option<RevisionNote> {
    match domain::card_text_notes::note_for(number, lang, scope, text) {
        Ok(note) => note,
        Err(_) => {
            tracing::warn!(
                card = number,
                language = lang,
                "card revision text changed; review note snapshot"
            );
            None
        }
    }
}

fn attach_effect_texts(
    cards: &mut HashMap<String, CardDisplay>,
    registry: &engine_core::Registry,
    lang: &str,
) -> Result<(), ApiError> {
    let localized = |text: &engine_core::PromptText| match lang {
        "ja" => text.ja.to_string(),
        "zh-Hant" => text.zh_hant.to_string(),
        "zh-Hans" => text.zh_hans.to_string(),
        _ => text.en.to_string(),
    };
    for (number, display) in cards {
        display.effect_note = revision_note(
            number,
            &display.text_language,
            TextScope::MainField,
            display.effect.as_deref(),
        );
        display.effect_texts = registry
            .get(number)
            .into_iter()
            .flat_map(|card| card.effect_texts)
            .map(|effect| {
                Ok((
                    effect.id.to_owned(),
                    EffectTextDisplay {
                        origin: effect
                            .origin(number, lang)
                            .map_err(|_| crate::error::unreviewed_card_text())?,
                        note: revision_note(
                            number,
                            lang,
                            TextScope::Effect(effect.id),
                            Some(&localized(&effect.text)),
                        ),
                        heading: effect.heading.as_ref().map(localized),
                        text: localized(&effect.text),
                    },
                ))
            })
            .collect::<Result<_, ApiError>>()?;
    }
    Ok(())
}

/// Cached card faces expire after a week as a fallback when invalidation is missed.
const CARD_TTL_SECS: u64 = 7 * 24 * 60 * 60;

const CARD_KEY_PREFIX: &str = "dm:carddisp:v2:";

fn card_key(lang: &str, number: &str) -> String {
    format!("{CARD_KEY_PREFIX}{lang}:{number}")
}

/// Card display data keyed by `(lang, card_number)`. A card's printed face cannot change while a
/// crawl isn't running, yet [`enrich`] ran a Postgres query on EVERY match response, re-reading
/// the same handful of cards for every action of every match (~7-8ms of each).
///
/// Using Redis lets `api reindex` invalidate cached card faces across all instances.
///
/// It shares one Redis with the live match state, and that has an eviction consequence worth
/// knowing: these keys are read on every match response, so under `volatile-lru` they always look
/// fresher than an idle match and would be evicted LAST — backwards, since a card face rebuilds
/// from Postgres while a match cannot. See the note in `docker-compose.yml`; the answer is memory
/// headroom (or a separate instance in production), not a policy setting.
pub(crate) struct CardDisplayCache(ConnectionManager);

impl CardDisplayCache {
    /// Fatal on failure: Redis is required infrastructure here (see `AppState::from_config`), so a
    /// bad URL must stop the server rather than quietly serve a per-pod cache. A Redis that dies
    /// LATER still degrades gracefully — `get_many`/`put_many` log and fall through to Postgres,
    /// because a cache must never turn an outage into failed requests.
    pub(crate) async fn connect(url: &str) -> Result<Self, redis::RedisError> {
        let info = url.into_connection_info()?.set_tcp_settings(
            redis::io::tcp::TcpSettings::default()
                .set_keepalive(redis::io::tcp::socket2::TcpKeepalive::new()),
        );
        let client = redis::Client::open(info)?;
        let config = ConnectionManagerConfig::new()
            // Preserve the old client's effective connection backoff.
            .set_exponent_base(100.0)
            .set_min_delay(Duration::from_secs(1))
            .set_max_delay(Duration::from_secs(60))
            .set_connection_timeout(Some(Duration::from_secs(5)))
            .set_number_of_retries(3)
            // Keep the existing budget so a stalled connected cache can fall through to DB.
            .set_response_timeout(Some(Duration::from_millis(400)));
        Ok(Self(
            ConnectionManager::new_with_config(client, config).await?,
        ))
    }

    /// Liveness probe for the Redis this process depends on. Lives here because the cache owns the
    /// api's only directly-held Redis handle (the stores keep theirs behind their traits).
    pub(crate) async fn ping(&self) -> Result<(), redis::RedisError> {
        redis::cmd("PING")
            .query_async::<()>(&mut self.0.clone())
            .await
    }

    /// The cached subset of `ids`. A miss — including any Redis failure — simply yields fewer
    /// entries, and the caller reads those from Postgres.
    async fn get_many(&self, lang: &str, ids: &[String]) -> HashMap<String, CardDisplay> {
        let mut out = HashMap::new();
        if ids.is_empty() {
            return out;
        }
        let keys: Vec<String> = ids.iter().map(|id| card_key(lang, id)).collect();
        // One MGET for the whole batch: a per-card round trip would hand back the latency this
        // cache exists to remove.
        let blobs: Vec<Option<String>> = match redis::cmd("MGET")
            .arg(&keys)
            .query_async(&mut self.0.clone())
            .await
        {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("card display cache read failed ({e}) — falling back to DB");
                return out;
            }
        };
        for (id, blob) in ids.iter().zip(blobs) {
            // A blob that no longer parses (an older shape) counts as a miss and is overwritten
            // by the fresh DB read.
            if let Some(d) = blob.as_deref().and_then(|b| serde_json::from_str(b).ok()) {
                out.insert(id.clone(), d);
            }
        }
        out
    }

    /// Store freshly-read faces. Best effort: a failure here only costs the next request a
    /// re-read, so it is logged and swallowed rather than surfaced.
    async fn put_many(&self, lang: &str, entries: &[(String, CardDisplay)]) {
        if entries.is_empty() {
            return;
        }
        // Pipelined SET .. EX: MSET cannot carry a TTL, and an entry without one would outlive a
        // missed invalidation forever.
        let mut pipe = redis::pipe();
        for (id, d) in entries {
            let Ok(blob) = serde_json::to_string(d) else {
                continue;
            };
            pipe.cmd("SET")
                .arg(card_key(lang, id))
                .arg(blob)
                .arg("EX")
                .arg(CARD_TTL_SECS)
                .ignore();
        }
        if let Err(e) = pipe.query_async::<()>(&mut self.0.clone()).await {
            tracing::warn!("card display cache write failed ({e})");
        }
    }

    /// Drop every cached face — the corpus was rewritten under us.
    ///
    /// The sweep is NOT atomic (the in-process cache it replaced dropped its map under one lock):
    /// a request landing mid-sweep can still read a key this loop hasn't reached, so invalidation
    /// is eventually consistent across the sweep rather than instant. Acceptable here — the worst
    /// case is one crawl-generation-old face for a fraction of a second, and every response is
    /// still internally consistent.
    pub(crate) async fn clear(&self) -> Result<(), redis::RedisError> {
        let mut conn = self.0.clone();
        let pattern = format!("{CARD_KEY_PREFIX}*");
        let mut cursor: u64 = 0;
        loop {
            let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(&pattern)
                .arg("COUNT")
                .arg(500)
                .query_async(&mut conn)
                .await?;
            if !keys.is_empty() {
                redis::cmd("UNLINK")
                    .arg(&keys)
                    .query_async::<()>(&mut conn)
                    .await?;
            }
            cursor = next;
            if cursor == 0 {
                return Ok(());
            }
        }
    }
}

/// A committed board or frozen history must survive a display-only source review failure.
pub(super) fn recover_card_delivery(
    result: Result<HashMap<String, CardDisplay>, ApiError>,
) -> Result<(HashMap<String, CardDisplay>, bool), ApiError> {
    match result {
        Ok(cards) => Ok((cards, false)),
        Err(error) if error.1 == crate::error::CARD_TEXT_REVIEW_REQUIRED => {
            tracing::warn!("card text requires review; delivering committed facts without text");
            Ok((HashMap::new(), true))
        }
        Err(error) => Err(error),
    }
}

pub(super) async fn enrich_committed(
    s: &AppState,
    ids: &HashSet<String>,
    lang: &str,
) -> Result<(HashMap<String, CardDisplay>, bool), ApiError> {
    recover_card_delivery(enrich(s, ids, lang).await)
}

/// Enrich the visible card numbers with display data, reading the cache first and querying
/// Postgres only for the misses. Cards absent from the DB are simply omitted (the UI falls back
/// to the bare number).
pub(crate) async fn enrich(
    s: &AppState,
    ids: &HashSet<String>,
    lang: &str,
) -> Result<HashMap<String, CardDisplay>, ApiError> {
    // Normalize HERE rather than at each `?lang=` extraction point: this is the single place the
    // value becomes a cache key, and an unrecognized one is a lever on shared, memory-capped
    // Redis that also holds live match state — a client cycling `?lang=<random>` would miss the
    // cache every time (a guaranteed Postgres read) AND write unbounded new keys next to matches
    // that cannot be rebuilt if evicted. `pick_localization` already treats anything unknown as
    // English, so folding it to `en` up front changes no response, only the key space.
    let lang = normalize_lang(lang);
    let wanted: Vec<String> = ids.iter().cloned().collect();
    let mut out = s.card_display.get_many(lang, &wanted).await;
    let mut missing: Vec<String> = wanted
        .into_iter()
        .filter(|id| !out.contains_key(id))
        .collect();
    for id in ids {
        if !engine_core::reviewed_card_texts(id)
            .map_err(|_| crate::error::unreviewed_card_text())?
            .is_empty()
            && !missing.contains(id)
        {
            missing.push(id.clone());
        }
    }
    for id in &missing {
        out.remove(id);
    }
    if missing.is_empty() {
        attach_effect_texts(&mut out, &s.registry, lang)?;
        return Ok(out);
    }
    let rows = s
        .uow
        .card_repo()
        .find_many_with_localizations(&missing)
        .await?;
    let mut fresh: Vec<(String, CardDisplay)> = Vec::with_capacity(rows.len());
    for (card, locs) in rows {
        let resolved = super::card_text::resolve(&card.card_number, locs)?;
        let locs: Vec<_> = resolved.iter().map(|entry| entry.loc.clone()).collect();
        let loc = pick_localization(&locs, lang);
        let text_origins = resolved
            .iter()
            .find(|entry| {
                loc.is_some_and(|chosen| {
                    chosen.language == entry.loc.language
                        && chosen.parallel_id == entry.loc.parallel_id
                })
            })
            .map(|entry| entry.origins.clone())
            .unwrap_or_default();
        // Cost is the simulator's, so it comes from the engine registry (CardDef), not the DB row.
        // `digivolve_cost` = the cheapest printed digivolve line (a representative when a card has
        // several lines); `&'static CardDef` outlives `card`, so holding `def` across the moves
        // below is fine.
        let def = s.registry.get(&card.card_number);
        let display = CardDisplay {
            text_origins,
            text_language: loc.map(|l| l.language.clone()).unwrap_or_default(),
            effect_note: None,
            effect_texts: HashMap::new(),
            name: loc.map(|l| l.name.clone()).unwrap_or_default(),
            image_path: loc.and_then(|l| l.image_path.clone()),
            level: card.level,
            dp: card.dp,
            colors: card.colors,
            card_type: card.card_type,
            attribute: card.attribute,
            form: card.form,
            // digi_types is a localized Json array of trait strings; skip when absent/empty.
            digi_types: loc
                .and_then(|l| serde_json::from_value::<Vec<String>>(l.digi_types.clone()).ok())
                .filter(|v| !v.is_empty()),
            play_cost: s
                .registry
                .display_stats(&card.card_number)
                .and_then(|d| d.play_cost),
            digivolve_cost: def.and_then(|d| d.digivolve.iter().map(|r| r.cost).min()),
            effect: loc.and_then(|l| l.effect.clone()),
            inherited_effect: loc.and_then(|l| l.inherited_effect.clone()),
            security_effect: loc.and_then(|l| l.security_effect.clone()),
        };
        fresh.push((card.card_number.clone(), display.clone()));
        out.insert(card.card_number, display);
    }
    s.card_display.put_many(lang, &fresh).await;
    attach_effect_texts(&mut out, &s.registry, lang)?;
    Ok(out)
}

/// Pick the print to display: the base print (`parallel_id == 0`) in the requested
/// language, then any print in it, then English, then anything.
/// The four languages `card_localizations` actually carries (`entity::card_localizations`).
const LANGS: [&str; 4] = ["en", "ja", "zh-Hant", "zh-Hans"];

/// Fold a client-supplied language to one of [`LANGS`], defaulting to English — matching what
/// `pick_localization` would serve anyway, so this bounds the cache key space without changing
/// any response body.
fn normalize_lang(lang: &str) -> &'static str {
    LANGS
        .iter()
        .find(|l| l.eq_ignore_ascii_case(lang))
        .copied()
        .unwrap_or("en")
}

fn pick_localization<'a>(
    locs: &'a [entity::card_localizations::Model],
    lang: &str,
) -> Option<&'a entity::card_localizations::Model> {
    locs.iter()
        .find(|l| l.language == lang && l.parallel_id == 0)
        .or_else(|| locs.iter().find(|l| l.language == lang))
        .or_else(|| {
            locs.iter()
                .find(|l| l.language == "en" && l.parallel_id == 0)
        })
        .or_else(|| locs.iter().find(|l| l.language == "en"))
        .or_else(|| locs.first())
}

#[cfg(test)]
mod redis_tests {
    use super::*;
    use sea_orm::{ActiveModelTrait, Set};

    #[tokio::test]
    #[ignore = "requires dedicated DATABASE_URL and disposable REDIS_FAULT_TEST_URL; pauses Redis"]
    async fn redis_cache_preserves_ttl_invalidation_and_database_fallback() {
        let url = std::env::var("REDIS_FAULT_TEST_URL").expect("disposable Redis instance");
        let mut cfg = config::AppConfig::init();
        cfg.erasure_journal_dir = crate::state::test_erasure_journal();
        cfg.database_url = std::env::var("DATABASE_URL").expect("dedicated database");
        cfg.redis_url = url.clone();
        cfg.smtp_url.clear();
        let state = AppState::from_config(&cfg).await.unwrap();
        let number = format!("redis-{}", uuid::Uuid::new_v4());
        entity::cards::ActiveModel {
            card_number: Set(number.clone()),
            colors: Set(serde_json::json!(["red"])),
            card_type: Set("digimon".into()),
            digivolve_requirements: Set(serde_json::json!([])),
            ..Default::default()
        }
        .insert(state.uow.db())
        .await
        .unwrap();
        entity::card_localizations::ActiveModel {
            card_number: Set(number.clone()),
            language: Set("en".into()),
            parallel_id: Set(0),
            name: Set("Database face".into()),
            digi_types: Set(serde_json::json!([])),
            ..Default::default()
        }
        .insert(state.uow.db())
        .await
        .unwrap();
        let face: CardDisplay = serde_json::from_value(serde_json::json!({
            "name": "Cached face", "colors": ["red"], "card_type": "digimon"
        }))
        .unwrap();
        state
            .card_display
            .put_many("en", &[(number.clone(), face.clone())])
            .await;
        let ids = vec![number.clone()];
        assert_eq!(
            state.card_display.get_many("en", &ids).await[&number].name,
            "Cached face"
        );
        let mut conn = redis::Client::open(url)
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        let key = card_key("en", &number);
        let ttl: i64 = redis::cmd("TTL")
            .arg(&key)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert!((604790..=604800).contains(&ttl));
        let _: () = redis::cmd("SET")
            .arg(&key)
            .arg("invalid-json")
            .arg("EX")
            .arg(60)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert!(state.card_display.get_many("en", &ids).await.is_empty());
        state
            .card_display
            .put_many("en", &[(number.clone(), face)])
            .await;
        let _: () = redis::cmd("CLIENT")
            .arg("PAUSE")
            .arg(900)
            .arg("ALL")
            .query_async(&mut conn)
            .await
            .unwrap();
        let displayed = tokio::time::timeout(
            Duration::from_secs(5),
            enrich(&state, &HashSet::from([number.clone()]), "en"),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            displayed[&number].name, "Database face",
            "a connected but stalled cache falls back to the real database"
        );
        tokio::time::sleep(Duration::from_millis(1000)).await;
        state.card_display.ping().await.unwrap();
        let _: i64 = redis::cmd("EXPIRE")
            .arg(&key)
            .arg(1)
            .query_async(&mut conn)
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(1100)).await;
        assert!(state.card_display.get_many("en", &ids).await.is_empty());
        let sentinel = format!("dm:match:cache-test-{number}");
        let _: () = redis::cmd("SET")
            .arg(&sentinel)
            .arg("preserve")
            .arg("EX")
            .arg(60)
            .query_async(&mut conn)
            .await
            .unwrap();
        let face = displayed[&number].clone();
        state
            .card_display
            .put_many("en", &[(number.clone(), face)])
            .await;
        state.card_display.clear().await.unwrap();
        assert!(state.card_display.get_many("en", &ids).await.is_empty());
        let untouched: String = redis::cmd("GET")
            .arg(&sentinel)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert_eq!(
            untouched, "preserve",
            "cache invalidation cannot remove match keys"
        );
    }
}

#[cfg(test)]
mod revision_tests {
    use super::*;
    use domain::card_text_notes::RevisionKind;

    #[test]
    fn cached_faces_get_current_notes_on_the_exact_engine_effect() {
        let registry = engine_core::card_registry();
        for lang in ["en", "ja", "zh-Hant", "zh-Hans"] {
            let mut cards = HashMap::from([
                ("BT9-092".to_owned(), serde_json::from_value::<CardDisplay>(serde_json::json!({
                    "name": "Cool Boy", "colors": ["white"], "card_type": "tamer", "text_language": lang
                })).unwrap()),
                ("EX4-073".to_owned(), serde_json::from_value::<CardDisplay>(serde_json::json!({
                    "name": "Omnimon Alter-B", "colors": ["black"], "card_type": "digimon", "text_language": lang
                })).unwrap()),
            ]);
            attach_effect_texts(&mut cards, &registry, lang).unwrap();
            assert!(cards["BT9-092"].effect_texts["main-r0"].note.is_none());
            assert!(
                cards["BT9-092"].effect_texts["security-play"]
                    .note
                    .is_none()
            );
            assert_eq!(
                cards["BT9-092"].effect_texts["main-r1"]
                    .note
                    .as_ref()
                    .unwrap()
                    .kind,
                RevisionKind::DrawMemoryOrder
            );
            assert!(cards["EX4-073"].effect_texts["main-2"].note.is_none());
            assert_eq!(
                cards["EX4-073"].effect_texts["main-3"]
                    .note
                    .as_ref()
                    .unwrap()
                    .kind,
                RevisionKind::Ex4_073Repeat
            );
            // A Redis round trip must retain the real face language; attachment is repeatable.
            let encoded = serde_json::to_string(&cards).unwrap();
            let mut cached: HashMap<String, CardDisplay> = serde_json::from_str(&encoded).unwrap();
            attach_effect_texts(&mut cached, &registry, lang).unwrap();
            assert_eq!(cached["BT9-092"].text_language, lang);
            assert_eq!(
                serde_json::to_value(&cached["BT9-092"]).unwrap(),
                serde_json::to_value(&cards["BT9-092"]).unwrap()
            );
        }
    }
}
