//! [`ClientEvent`] — the player-facing "what just happened" stream the engine records
//! as it resolves one action, for the UI to replay step-by-step (draws, deletions,
//! attacks, and the [`ClientEvent::EffectActivated`] chain spine).
//!
//! This is purely an OUTPUT projection: the engine only ever *pushes* events while
//! simulating and hands the list out on commit (see [`crate::Engine::events`]). Nothing
//! in the rules ever reads it back — the log is write-only within the simulation, so it
//! cannot affect legality, the answer cursor, or replay determinism. Distinct from the
//! internal trigger type [`crate::Event`] (which drives `When` matching); this is the
//! display-facing fact stream and is named `ClientEvent` to keep the two apart.
//!
//! ## Authoring convention (so the log stays complete + extensible)
//! Every event is a COMPLETE structured fact — it carries every named piece its log line
//! needs, so the UI never has to re-derive anything from a later (changed) board:
//! - a card is always a [`CardRef`] (name + optional instance + hidden flag), never a bare
//!   `iid` or a bare count when the identity is known;
//! - the actor is a [`Pid`], zones are [`Zone`], amounts are counts.
//!
//! Build a `CardRef` for a field instance with `Sim::card_ref(iid)` (the single source). To
//! add a new event: add a rich variant here, emit it via `card_ref`, add one `describeEvent`
//! arm + one i18n key on the web side. A new CARD usually just reuses existing events.

use crate::*;
use serde::{Deserialize, Serialize};

/// A reference to a card in a log event: its name and, when it is a field instance, its id
/// (for linking the line back to the board / animation). `card` is the printed number —
/// the display name — and is `None` only when the card is genuinely hidden (face-down). The
/// single, uniform way every event names a card.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct CardRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iid: Option<Iid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<CardId>,
}

impl CardRef {
    /// A reference to a known card with no live field instance (a hand/used/revealed card).
    pub fn named(card: CardId) -> Self {
        CardRef {
            iid: None,
            card: Some(card),
        }
    }
    /// A face-down / hidden card (no name to reveal).
    pub fn hidden() -> Self {
        CardRef::default()
    }
}

/// Why a field card moved without being deleted.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum LeaveReason {
    EffectMove,
    EffectTrash,
    OptionOnTop,
    DigimonWithoutDp,
    FaceDown,
}

/// One viewer-authorized display fact. Private identities are projected by `EventLog`
/// before delivery; public identities describe what was disclosed at event time.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClientEvent {
    /// §18-3-3: equal complete states let a repeated period be recorded compactly.
    LoopStopped { player: Pid, repetitions: String },
    /// A private inspection: identities are delivered only to its viewer or a finished replay.
    /// Other audiences receive the same fact with count-only card slots.
    CardsInspected {
        viewer: Pid,
        player: Pid,
        zone: InspectionZone,
        cards: Vec<Option<CardId>>,
    },
    /// §6-2-1-2: turn-start processing reached the turn-end timing before unsuspending.
    TurnEndBeforeUnsuspend { player: Pid },
    /// §6-6-4: early turn-end processing restored memory; the unsuspend phase continues.
    TurnEndPostponed { player: Pid },
    /// The chain spine: an effect began resolving, including an accepted cost reduction with
    /// no processing-payment ops. `source` is the ACTOR — the acting field instance's current
    /// top card (with its `iid`), or an off-field
    /// card (Option / Security) with no `iid`. `owner` is the player who controls it (the instance's
    /// controller, the security card's defender, or the Option's user) — so the UI can tint the
    /// spotlight by side even when `source` has no field `iid`. `inherited_from` is set ONLY for an
    /// inherited (under-card) effect: the digivolution-source card the effect is printed on — so the
    /// UI can say "<top> (inherited from <under>)".
    EffectActivated {
        #[serde(skip_serializing_if = "Option::is_none")]
        processing_label: Option<PromptText>,
        #[serde(skip_serializing_if = "Option::is_none")]
        effect_ref: Option<EffectRef>,
        source: CardRef,
        owner: Pid,
        #[serde(skip_serializing_if = "Option::is_none")]
        timing: Option<EffectTiming>,
        #[serde(skip_serializing_if = "Option::is_none")]
        inherited_from: Option<CardRef>,
        /// The printed Top box borrowed by the actor. This is not an inherited box.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invoked_from: Option<CardRef>,
        /// The resolving box was GRANTED by `inherited_from`'s effect (an `ActiveAt::Granted`
        /// install), not printed on the actor. The UI must then quote the DONOR's printed
        /// effect (which contains the granted text) — the donor's inherited box is a
        /// different, unrelated box. `#[serde(default)]` keeps older recorded events loadable.
        #[serde(default)]
        granted: bool,
        /// §4-3-5: `inherited_from` is a LINK CARD, not a digivolution source. A `[Link Effect]`
        /// is gained from a card plugged in sideways, never placed under the Digimon, so the UI
        /// must not call it a digivolution source — and must quote the link card's PRINTED
        /// effect (which holds the `[Link Effect]` box; the inherited box never does).
        /// `#[serde(default)]` keeps older recorded events loadable.
        #[serde(default)]
        link: bool,
        /// Set to the FE keyword tag (`play.kw.*`) when this activation is an engine-fixed §16
        /// self-protect prevent KEYWORD (＜Evade＞/＜Barrier＞/＜Armor Purge＞/＜Scapegoat＞/
        /// ＜Fragment＞). These carry NO printed box text — a bare `timing: Prevent` line surfaced
        /// only "X's effect" with an empty box, so the player couldn't tell WHICH keyword saved
        /// the Digimon (the 122.mov ＜Fragment＞ report). The UI keys off this to name the keyword
        /// and show its glossary reminder. `None` for card-effect prevents (they have real box text).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prevent_kw: Option<String>,
    },
    /// `card` remained in place because it is unaffected by `source`'s current effect.
    /// This is a public rule result, not an attempted movement: the client uses it to explain
    /// why a targeted card is still a legal attacker after the resolving effect finishes.
    EffectUnaffected { card: CardRef, source: CardRef },
    /// `source`'s "by X" processing condition was not met: the cost it named could not be
    /// executed (in full), so nothing printed after it happened (§15-7-2). Pushed right after
    /// the cost's own facts and refusals, under the activation line, so the log reads "X
    /// resolves / X's cost was not met — the rest did not happen". `owner` controls `source`.
    ProcessingConditionUnmet { source: CardRef, owner: Pid },
    /// §15-7-5: the opposite fact — `source`'s "by X" content WAS executed in full, and the
    /// processing after it then did nothing. The board after such a run (the cost gone, nothing
    /// gained) cannot be told apart from a cost that bought something invisible, so the log is the
    /// only place the difference exists. Mutually exclusive with
    /// [`ClientEvent::ProcessingConditionUnmet`] by construction — one says the cost failed, this
    /// one says it went through. `owner` controls `source`.
    PaidForNothing { source: CardRef, owner: Pid },
    /// §8-1-2-6: the player had already chosen a digivolution line and the §15-8-5 Would window
    /// then took it away, so `card` went back to `origin` and no digivolution happened. NOT
    /// [`ClientEvent::ProcessingConditionUnmet`]: no cost went unpaid — a REQUIREMENT stopped
    /// holding, which is a different sentence and a different card. `source` is the effect that
    /// tried to digivolve (its actor, with its iid); `owner` controls it.
    DigivolutionRequirementLost {
        source: CardRef,
        /// The Digimon that was digivolving — two same-name sources are told apart by its iid.
        from: CardRef,
        card: CardRef,
        owner: Pid,
    },
    /// `player` played `card` onto the field (Digimon/Tamer from hand, an effect-driven play,
    /// or a DigiXros result).
    Played { player: Pid, card: CardRef },
    /// `card` digivolved — `card` is the new top; `from` is the card it digivolved FROM (the
    /// previous top, now a digivolution source). Covers every digivolve family.
    Digivolved {
        card: CardRef,
        #[serde(skip_serializing_if = "Option::is_none")]
        from: Option<CardId>,
    },
    /// `host` gained `card` as a digivolution source by an effect (it did NOT digivolve — its
    /// top is unchanged). `card.card` is `None` when the source was placed face-down / hidden.
    DigivolutionAdded {
        host: CardRef,
        card: CardRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<CardRef>,
    },
    /// `player` drew `n` cards (always from the top of their deck).
    Drew { player: Pid, n: u8 },
    /// The shared memory marker settled at `to` (positive = player 0's side, §6-2).
    MemoryChanged { to: i32 },
    /// `card` left the battle area by deletion (battle / effect / §17 rule check).
    /// `by` names the deleting effect's SOURCE card for an effect deletion (`None` for a
    /// battle / rule-check deletion, or a path that threads no source) — so the log says
    /// WHOSE effect deleted it, not a bare "(effect)" the player misattributes.
    Deleted {
        card: CardRef,
        cause: Cause,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<CardId>,
        /// The in-flight attack that directly caused this public result, when any. Presentation
        /// metadata only; absent in legacy replays and all non-attack deletions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attack_id: Option<u64>,
        /// DISPLAY ONLY: every card whose effect reduced this Digimon's DP when a
        /// §17-1-3-1 rule check deleted it — the answer to "why did my Digimon just die?".
        /// Empty for any other cause, and for a rule deletion the engine could not attribute.
        /// Fed from `Game::dp_attribution`, NEVER from `by` above: that one is the rules
        /// channel and stays `None` for a rule deletion.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        by_cards: Vec<CardId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dp_explanation: Option<DpExplanation>,
    },
    /// `card`'s effective DP after the change; `None` means it has no DP (§2-5-3).
    DpChanged { card: CardRef, to: Option<i32> },
    /// `card` rotated suspended (`true`) or unsuspended (`false`).
    SuspendChanged { card: CardRef, suspended: bool },
    /// A field instance left the battle area to a non-field zone: a §4-7-8 bounce to hand,
    /// a return to the deck bottom, a field→security placement, or a placed Option trashed.
    /// `to` is the destination zone. The under-cards / link cards trashed alongside the top
    /// (§4-7-8) are not separately logged. Emitted only once the instance has actually left
    /// (an immune target that no-ops produces no event).
    LeftField {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<LeaveReason>,
        card: CardRef,
        to: Zone,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attack_id: Option<u64>,
    },
    /// `card` gained `keyword` from an effect ("1 of your Digimon gains ＜Blocker＞", a freshly
    /// played Digimon granted ＜Rush＞, …). Emitted once per target that actually received it —
    /// a §15-1-3-immune target is skipped (no event). Duration is irrelevant to the log line.
    KeywordChanged { card: CardRef, keyword: Kw },
    /// `card` ACTIVATED `keyword` (the accepted ＜Alliance＞ suspend-and-pump, …) —
    /// the attribution line for the keyword's follow-on facts (the ally's suspend, the DP
    /// pump, the ＜Security A. +1＞ grant), which otherwise read as causeless in the log.
    /// `inherited_from` names the digivolution-source card whose INHERITED keyword box this is
    /// (an inherited ＜Decode＞ under an Omnimon), so the log reads "X (inherited from Y)
    /// activated ＜Decode＞" — parity with `EffectActivated.inherited_from`. `None`
    /// for a keyword printed on the acting top card.
    KeywordActivated {
        card: CardRef,
        keyword: Kw,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        inherited_from: Option<CardRef>,
        /// The attack which activated this display-only keyword. This lets presentation place
        /// ＜Piercing＞ / ＜Engage＞ exactly within that attack's event chain.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attack_id: Option<u64>,
    },
    /// `card` was restricted by an effect — it can't attack (§11-1-2) or can't be declared as a
    /// blocker (§12-1), for some duration. Like [`ClientEvent::KeywordChanged`], emitted only
    /// when the restriction actually applied (an immune target produces no event).
    Restricted {
        card: CardRef,
        restriction: Restriction,
    },
    /// The turn player declared an attack with `attacker`. `target` is the attacked Digimon,
    /// or `None` for a direct attack on the opponent (player). `switched` marks a §11-2-7-2/3
    /// RE-announcement of the in-flight attack's new target (＜Raid＞ / effect switch) — the
    /// client renders those as a target update, not a second attack (defaulted so frozen
    /// replays recorded before the field keep deserializing).
    AttackDeclared {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attack_id: Option<u64>,
        /// Controller captured when the attack was declared. The attacker may leave before the
        /// client renders this step, so presentation must not infer ownership from the settled board.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        owner: Option<Pid>,
        attacker: CardRef,
        target: Option<CardRef>,
        #[serde(default)]
        switched: bool,
        #[serde(default)]
        by_blitz: bool,
    },
    /// `attacker`'s attack was redirected to `blocker` by a ＜Blocker＞ (§12).
    Blocked {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attack_id: Option<u64>,
        attacker: CardRef,
        blocker: CardRef,
    },
    /// An effect initiated this battle. References are captured before battle deletion;
    /// the comparison describes this battle, and subsequent facts report its outcome.
    BattleByEffect {
        attacker: CardRef,
        target: CardRef,
        #[serde(default)]
        comparison: BattleComparison,
    },
    /// §15-15-3: only the actual top Security card is publicly held, without a check.
    SecurityCardPubliclyRevealed {
        player: Pid,
        card: CardRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<CardRef>,
        controller: Pid,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effect_ref: Option<EffectRef>,
    },
    /// The same held card was explicitly returned to its owner's top, face down.
    RevealedSecurityReturnedFaceDown {
        player: Pid,
        card: CardRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<CardRef>,
        controller: Pid,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effect_ref: Option<EffectRef>,
    },
    /// A security card was revealed during a check (§13-1).
    SecurityChecked {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attack_id: Option<u64>,
        player: Pid,
        revealed: CardRef,
    },
    /// The checked card's final public move after its reveal/battle. This is distinct from a
    /// generic `Moved` fact because it carries the attack transaction explicitly; matching by
    /// card number is ambiguous when another security card with the same number moves first.
    SecurityCardMoved {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attack_id: Option<u64>,
        player: Pid,
        card: CardId,
        to: Zone,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_iid: Option<Iid>,
    },
    /// Cards moved between non-field zones (search / trash / mill / recovery). `cards` names
    /// each moved card where known (public destination); a hidden one is `None`, so the UI
    /// can fall back to a count.
    Moved {
        player: Pid,
        from: Zone,
        to: Zone,
        cards: Vec<Option<CardId>>,
        /// The battle-area instance these cards left (`from: BattleArea` only). The battle area
        /// is the one zone with no single position — each instance has its own — so a client has
        /// no way to animate the move without being told WHICH Digimon shed the cards, and
        /// `cards` is often count-only here (§3-1-3-5 face-down placements). Every other `from`
        /// leaves it `None`, unchanged.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from_iid: Option<Iid>,
    },
    /// `player` publicly revealed the top `cards` of their deck (in top→bottom order). The
    /// reveal itself is public, so every revealed card is named; where each one then goes
    /// (hand / deck bottom / trash / played) is conveyed by the surrounding events or this
    /// one's own meaning. Covers ＜reveal the top N＞ effects (owned reveal routing / -ToTrash) and the
    /// "play one of the revealed cards" family (owned reveal routing).
    Revealed { player: Pid, cards: Vec<CardId> },
    /// Public source identity retained even when the declared placement is cancelled.
    CardDeclared {
        /// Owner of the original zone.
        player: Pid,
        card: CardId,
        from: crate::CardZone,
    },
    /// Cards were trashed from `card`'s digivolution stack or link cards by an effect:
    /// a ＜De-Digivolve＞ (from the top), "trash the bottom digivolution card" (from the
    /// bottom), or "trash N link cards". `card` stays on the field — its `CardRef` reads the
    /// settled top, so a de-digivolve shows the NEW face. `cards` names each trashed card.
    /// `de_digivolve` marks the ＜De-Digivolve＞ case — the only one whose top face CHANGES —
    /// so the client can log the peel chain (old top → … → new top) instead of "trashed
    /// from ⟨new top⟩" (defaulted so frozen replays recorded before the field deserialize).
    StackTrashed {
        card: CardRef,
        cards: Vec<CardId>,
        #[serde(default)]
        de_digivolve: bool,
    },
    /// A ＜De-Digivolve＞ resolved on `card` but trashed nothing — §16-12: the target has no
    /// digivolution cards (or its top is already level 3 or lower), so the effect legally does
    /// nothing. Surfaced so the resolution never reads as a silent failure.
    DeDigivolveNoEffect { card: CardRef },
    /// §13: a security-stack DP modifier applied to `player`'s security Digimon (ST19
    /// `SecurityMod`) — a public effect fact with no field instance to hang a DpChanged on.
    SecurityDpModified { player: Pid, delta: i32 },
    /// `player`'s security stack was shuffled (order re-randomised; contents unchanged).
    SecurityShuffled { player: Pid },
    /// M6 (BT10-086 Omnimon X Antibody): `player`'s ENTIRE security stack was revealed
    /// at once (§3-1-3 — the reveal makes every card public for the choice that follows). `cards`
    /// names every revealed card in stack bottom→top order. Distinct from [`ClientEvent::Revealed`]
    /// (a top-N-of-DECK reveal) and [`ClientEvent::SecurityChecked`] (one card during a §13 check) —
    /// this is the whole-security-stack reveal of a `reveal all security, trash 1, restore the rest`
    /// effect. The subsequent trash of the chosen card is the separate `Moved { Security → Trash }`,
    /// and the restore + re-shuffle reuse the existing security-shuffle path.
    SecurityRevealedAll { player: Pid, cards: Vec<CardId> },
    /// N5 (BT20-050/052/055/086; Q4370): `player`'s topmost FACE-DOWN security card was
    /// flipped FACE UP by an effect — a hidden card became PUBLIC (§3-7 / §15-14-5: its
    /// `{Security}` effects are now live). `card` names the now-revealed card (its identity is public
    /// once face up). Distinct from [`ClientEvent::SecurityChecked`] (a §13 check pops a card) — the
    /// card stays in the stack, only its face flips. Emitted ONLY when a face-down card was actually
    /// flipped (a no-op flip — empty / all-face-up stack — produces no event).
    SecurityCardFlippedFaceUp { player: Pid, card: CardRef },
    /// N1 (BT23-043/045): `player`'s topmost FACE-UP security card was flipped FACE
    /// DOWN by an effect — the mirror of [`ClientEvent::SecurityCardFlippedFaceUp`]. `card` names
    /// the card that got hidden (it was public while face up, §3-7, so naming it leaks nothing
    /// new; going forward its identity is private again and its `{Security}` effects are dormant,
    /// §15-14-5). Emitted ONLY when a face-up card was actually flipped (a no-op flip — empty /
    /// all-face-down stack — produces no event).
    SecurityCardFlippedFaceDown { player: Pid, card: CardRef },
    /// §10-1: a link card was attached to `host` (public field change).
    LinkAdded { host: CardRef, card: CardRef },
    /// M1 (BT11-043 KingSukamon): `card`'s ORIGINAL card info was OVERRIDDEN by an effect
    /// (Q2080: "changes into a Digimon whose original name is [Sukamon], original colour is white,
    /// original DP is 3000"). `card` is the affected field instance (its printed top stays — the
    /// override is an instance overlay), and the rich fields carry the NEW effective facts the UI
    /// shows: `name` the overridden original name (`None` = name unchanged), `colors` the overridden
    /// original colour set (empty = colour unchanged), `dp` the new effective DP after the base-DP
    /// override (`None` = DP unchanged, e.g. the top is a DP-less Tamer/Digi-Egg, Q2084). The DP
    /// number duplicates what a `DpChanged` would say, so this ONE rich event carries the whole
    /// change (name + colour + DP) — no separate `DpChanged` is emitted for the override.
    CardInfoChanged {
        card: CardRef,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "Vec::is_empty", default)]
        colors: Vec<Color>,
        #[serde(skip_serializing_if = "Option::is_none")]
        dp: Option<i32>,
    },
    /// The attack reached resolution with its final target, or ended before doing so.
    /// Display-only: effect battles never emit this boundary.
    AttackReady {
        attack_id: u64,
        attacker: CardRef,
        target: Option<CardRef>,
        proceeds: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_placement_source_loads_legacy_and_preserves_known_pile() {
        let old = r#"{"DigivolutionAdded":{"host":{"iid":1,"card":"BT12-074"},"card":{"card":"BT12-075"}}}"#;
        let event: ClientEvent = serde_json::from_str(old).unwrap();
        assert!(matches!(
            &event,
            ClientEvent::DigivolutionAdded { from: None, .. }
        ));
        assert_eq!(serde_json::to_string(&event).unwrap(), old);
        let mut sourced = event;
        if let ClientEvent::DigivolutionAdded { from, .. } = &mut sourced {
            *from = Some(CardRef {
                iid: Some(2),
                card: Some("BT12-087".into()),
            });
        }
        assert_eq!(
            serde_json::from_slice::<ClientEvent>(&serde_json::to_vec(&sourced).unwrap()).unwrap(),
            sourced
        );
    }

    #[test]
    fn battle_comparison_loads_legacy_logs_and_roundtrips_explicit_counts() {
        let old = r#"[{"BattleByEffect":{"attacker":{"iid":1,"card":"BT25-057"},"target":{"iid":2,"card":"BT1-084"}}}]"#;
        let log: EventLog = serde_json::from_str(old).unwrap();
        assert!(matches!(
            &log[0],
            ClientEvent::BattleByEffect {
                comparison: BattleComparison::Rules,
                ..
            }
        ));
        for comparison in [BattleComparison::Rules, BattleComparison::DigivolutionCards] {
            let mut event = log[0].clone();
            let ClientEvent::BattleByEffect {
                comparison: axis, ..
            } = &mut event
            else {
                panic!("battle fact");
            };
            *axis = comparison;
            let encoded = serde_json::to_string(&event).unwrap();
            assert!(encoded.contains(if comparison == BattleComparison::Rules {
                "Rules"
            } else {
                "DigivolutionCards"
            }));
            let decoded: ClientEvent = serde_json::from_str(&encoded).unwrap();
            assert_eq!(decoded, event);
        }
    }

    #[test]
    fn dp_fact_roundtrip_preserves_absence_zero_and_legacy_numbers() {
        for to in ["null", "0", "4000"] {
            let json =
                format!(r#"{{"DpChanged":{{"card":{{"iid":5,"card":"BT24-085"}},"to":{to}}}}}"#);
            let event: ClientEvent = serde_json::from_str(&json).unwrap();
            let ClientEvent::DpChanged { to: dp, .. } = &event else {
                panic!("DP fact")
            };
            assert_eq!(
                *dp,
                if to == "null" {
                    None
                } else {
                    Some(to.parse().unwrap())
                }
            );
            let restored: ClientEvent =
                serde_json::from_slice(&serde_json::to_vec(&event).unwrap()).unwrap();
            assert_eq!(restored, event);
            assert_eq!(
                serde_json::to_value(&event).unwrap(),
                serde_json::from_str::<serde_json::Value>(&json).unwrap()
            );
        }
    }

    #[test]
    fn attack_declared_without_switched_deserializes_as_declaration() {
        // Frozen replays recorded before the `switched` field must keep deserializing —
        // and read as a plain declaration (the pre-field behavior).
        let old = r#"{"AttackDeclared":{"attacker":{"card":"ST1-03","iid":1},"target":null}}"#;
        let ev: ClientEvent = serde_json::from_str(old).unwrap();
        assert!(matches!(
            ev,
            ClientEvent::AttackDeclared {
                attack_id: None,
                owner: None,
                switched: false,
                ..
            }
        ));
    }

    #[test]
    fn stack_trashed_without_de_digivolve_deserializes_as_plain_trash() {
        // Frozen replays recorded before the `de_digivolve` field must keep deserializing —
        // and read as a plain (non-peeling) stack trash.
        let old = r#"{"StackTrashed":{"card":{"card":"ST1-07","iid":2},"cards":["ST1-03"]}}"#;
        let ev: ClientEvent = serde_json::from_str(old).unwrap();
        assert!(matches!(
            ev,
            ClientEvent::StackTrashed {
                de_digivolve: false,
                ..
            }
        ));
    }

    #[test]
    fn moved_without_from_iid_deserializes_and_re_serializes_byte_identically() {
        // Two things at once, because they are the same guarantee read from both ends: a frozen
        // replay recorded before `from_iid` (`replays` rows) must still deserialize, AND
        // the move sites that never name an instance — every `from` but the battle area — must
        // keep producing the exact bytes they produced before the field existed.
        let old =
            r#"{"Moved":{"player":0,"from":"Trash","to":"DeckBottom","cards":["ST1-03",null]}}"#;
        let ev: ClientEvent = serde_json::from_str(old).unwrap();
        assert!(matches!(ev, ClientEvent::Moved { from_iid: None, .. }));
        assert_eq!(serde_json::to_string(&ev).unwrap(), old);
    }

    #[test]
    fn moved_off_the_battle_area_names_the_instance_it_left() {
        let ev = ClientEvent::Moved {
            player: 1,
            from: Zone::BattleArea,
            to: Zone::Security,
            cards: vec![None],
            from_iid: Some(9),
        };
        let json = serde_json::to_string(&ev).unwrap();
        assert_eq!(
            json,
            r#"{"Moved":{"player":1,"from":"BattleArea","to":"Security","cards":[null],"from_iid":9}}"#
        );
        assert!(matches!(
            serde_json::from_str::<ClientEvent>(&json).unwrap(),
            ClientEvent::Moved {
                from_iid: Some(9),
                ..
            }
        ));
    }

    #[test]
    fn keyword_activated_without_attack_id_deserializes_as_legacy_event() {
        let old = r#"{"KeywordActivated":{"card":{"card":"EX12-019","iid":1},"keyword":"Piercing","inherited_from":null}}"#;
        let ev: ClientEvent = serde_json::from_str(old).unwrap();
        assert!(matches!(
            ev,
            ClientEvent::KeywordActivated {
                keyword: Kw::Piercing,
                attack_id: None,
                ..
            }
        ));
    }
}
