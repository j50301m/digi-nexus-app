//! The serializable runtime state ([`Game`] and friends) the pausable engine
//! clones, mutates, and round-trips. Holds no `fn` pointers — effects are handles.

use crate::card_def::{RawCardFacts as _, RawCardTraits as _};
use crate::internals::loop_references::{LoopMapper, LoopReferences, Uncertified};

#[cfg(test)]
use super::card_instance::Cid;
use crate::card_def::identity::CardIdentity;
use crate::*;
use serde::{Deserialize, Serialize};
mod game;
mod game_result;
mod read_cache;
pub(in crate::internals) use game::{FieldArrival, GameRestore, zones};
pub use game::{Game, OwnedBoard, setup};
pub(crate) use game::{pregame_preview, setup_with_decisions};
#[cfg(test)]
pub(crate) use game::{test_event_from_save, test_pending_from_save};
pub use game_result::GameResult;
pub(in crate::internals) use read_cache::ReadCache;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

/// The incoming card's actual origin for one digivolution declaration.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum DigivolveOrigin {
    #[default]
    Hand,
    Trash,
    Revealed,
    Security,
    UnderTamer,
}

/// The selected route's temporary source information during one digivolution.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct DigivolveSourceTreatmentData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub card_type: CardType,
    pub level: u8,
    /// None retains the source's live colours (ordinary Spirit effects specify only a level).
    pub colors: Option<Vec<Color>>,
}

pub type DigivolveSourceTreatment = DigivolveSourceTreatmentData<crate::RuntimeIdentities>;

fn deserialize_digivolve_origin<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<DigivolveOrigin, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SavedOrigin {
        Origin(DigivolveOrigin),
        LegacyTrash(bool),
    }
    Ok(match SavedOrigin::deserialize(deserializer)? {
        SavedOrigin::Origin(origin) => origin,
        SavedOrigin::LegacyTrash(true) => DigivolveOrigin::Trash,
        SavedOrigin::LegacyTrash(false) => DigivolveOrigin::Hand,
    })
}

/// One in-flight public reveal or Security inspection; slots stay stable after a card leaves.
/// The root is the existing execution RunScope, not a player, card name, or op-batch frame.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(in crate::internals) struct OwnedReveal {
    pub requested: usize,
    pub root: Option<usize>,
    pub player: Pid,
    pub slots: Vec<Option<CardInstance>>,
    #[serde(default)]
    pub from_hand: bool,
    #[serde(default)]
    pub security: Option<OwnedSecurityInspection>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(in crate::internals) struct OwnedSecurityInspection {
    #[serde(default)]
    pub kind: SecurityRevealKind,
    pub viewer: Pid,
    pub known: Vec<crate::decision::information::KnownIdentity>,
    pub faces: Vec<bool>,
    pub return_at: usize,
}

/// The optional disclosure is absent in legacy reservation receipts.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(in crate::internals) struct DeclaredCard(
    pub CardRefId,
    pub ZoneId,
    #[serde(default)] pub Option<(CardId, Pid, crate::decision::information::KnownIdentity)>,
);

impl DeclaredCard {
    pub(in crate::internals) fn public_card(&self) -> Option<(Pid, &CardId, CardZone)> {
        let (card, owner, known) = self.2.as_ref()?;
        if !known.is_public() {
            return None;
        }
        let from = match self.1 {
            ZoneId::Hand(_) => CardZone::Hand,
            ZoneId::Trash(_) => CardZone::Trash,
            ZoneId::Deck(_) => CardZone::Deck,
            ZoneId::EggDeck(_) => CardZone::EggDeck,
            ZoneId::Security(_) => CardZone::Security,
            ZoneId::Under(_, UnderPile::Stack) => CardZone::Under,
            ZoneId::Under(_, UnderPile::Links) => CardZone::Link,
        };
        Some((*owner, card, from))
    }
}

impl LoopReferences for DeclaredCard {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        let Self(identity, zone, _) = self;
        identity.map_loop_references(mapper)?;
        zone.map_loop_references(mapper)
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(in crate::internals) enum SecurityRevealKind {
    #[default]
    PrivateInspection,
    PublicSingle,
}

/// The return attached to the Digimon that consumed a digivolution discount.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(crate) struct PendingReturn {
    pub(crate) iid: Iid,
    pub(crate) controller: Pid,
    pub(crate) by: Option<EventEffect>,
}

/// A memory change retained until the end of the turn.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(crate) struct PendingMemory {
    pub(crate) player: Pid,
    pub(crate) delta: i32,
    pub(crate) by: Option<EventEffect>,
}

/// The printed lifetime of a scheduled turn-end deletion.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum EndOfTurnDuration {
    ThisTurn,
    EveryTurn,
}

/// An end-of-turn deletion with the effect that scheduled it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(crate) struct PendingEotDelete {
    pub(crate) expires_turn: Option<u32>,
    pub(crate) iid: Iid,
    pub(crate) by_player: Option<Pid>,
    pub(crate) by: Option<EventEffect>,
}

/// A2 (BT13-089 Ravemon): one scheduled future "you may play 1 named card from `zones`
/// for free" — drained at a specific opponent turn-end. A pure data record (no `fn` pointers), so it
/// round-trips through the pause/resume serde model like every other `Game` field.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(crate) struct FuturePlay {
    /// WHO may play (the scheduling effect's controller — the non-turn player at drain time).
    pub(crate) controller: Pid,
    /// The `turn_count` of the turn at whose END this fires (Ravemon's controller's NEXT opponent
    /// turn = the turn after scheduling). Drained only when `game.turn_count == when_turn_count`.
    pub(crate) when_turn_count: u32,
    /// The card to play — matched by NAME (alias-aware) among `from_zones` ("1 [Ravemon]").
    pub(crate) card: CardId,
    /// The zones to search for a matching card (BT13-089: just the trash). Only Hand/Trash are
    /// scanned (mirroring `cards::common::play_one_card_from_zones`).
    pub(crate) from_zones: Vec<Zone>,
    /// 「登場させる」: no "you may" question at drain time (EX4-058/071). `#[serde(default)]`:
    /// entries saved before the field existed were all BT13-089's 「登場できる」.
    #[serde(default)]
    pub(crate) mandatory: bool,
    /// The card whose effect scheduled this play — what the drain's prompts name as their source
    /// (`card` is a NAME, not a number). `None` on entries saved before the field existed.
    #[serde(default)]
    pub(crate) source: Option<CardId>,
    pub(crate) by: Option<EventEffect>,
}

/// A field instance's reserved processing at an eligible turn-end timing (§18-1).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(crate) struct FutureLeave {
    pub(crate) repeat: bool,
    /// The original effect controller determines whose turn-end is eligible.
    pub(crate) controller: Pid,
    /// Earliest eligible turn; a later matching timing can process an overdue entry.
    pub(crate) when_turn_count: u32,
    /// The played field instance; an earlier departure invalidates the target (Q2771).
    pub(crate) iid: Iid,
    /// How the target leaves.
    pub(crate) kind: FutureLeaveKind,
    /// Older saves without this field retain the original opponent-end guard.
    #[serde(default)]
    pub(crate) at: FutureLeaveAt,
    pub(crate) by: Option<EventEffect>,
}

/// Whose turn-end can process a [`FutureLeave`] after its earliest eligible turn.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum FutureLeaveAt {
    /// The controller's opponent's turn-end; the original serialized default.
    #[default]
    OpponentTurnEnd,
    /// The controller's own turn-end (EX10-072, Q5744).
    OwnTurnEnd,
}

/// G2: the leave shape a [`FutureLeave`] performs at the scheduled turn-end.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum FutureLeaveKind {
    /// "delete it" (BT16-074 ≤3 branch / BT16-089 [On Deletion]) — routed through the normal delete
    /// path (emits `ClientEvent::Deleted`, fires `[On Deletion]` / `When::OnAnyDeletion`).
    Delete,
    /// "return it to the hand" (BT16-084/085/088 DNA tamers, Q2675/Q2677/Q2681) — the instance's TOP
    /// card returns to its owner's hand; its digivolution (under) cards are trashed. Reuses
    /// [`crate::Op::ReturnToHand`].
    ReturnTopToHand,
}

/// M13 (BT4-098) + M8 (BT5-103): one SOURCELESS timed aura
/// ([`Game::timed_auras`]) — applies period modifiers on its chosen side, including later
/// entrants (Q1255), until `until` ages out. Recipient gates share the budgeted reader;
/// play-cost adjustments apply only to battle Digimon. Serializable (it rides in [`Game`]); `until` is a resolved
/// [`Duration`] (the `UntilEndOfYourNextTurn` authoring value is resolved at apply time, like a buff).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimedAura {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) display_origin: Option<FieldEffectOrigin>,
    #[serde(default)]
    pub recipient: Option<AuraRecipient>,
    /// A recipient orientation requirement, re-read whenever the effect is consulted.
    #[serde(default)]
    pub suspended: Option<bool>,
    pub(crate) id: u64,
    pub controller: Pid,
    /// M8: the DP bonus granted to each gated recipient (`0` = no DP). BT4-098 = 0.
    /// `#[serde(default)]` keeps a pre-M8 save (which had no `dp` field) loadable (resume as 0).
    #[serde(default)]
    pub dp: i32,
    /// A period play-cost adjustment; absent in older saves.
    #[serde(default)]
    pub play_cost: i32,
    /// Restrict this period effect to battle Digimon; older auras retain their original scope.
    #[serde(default)]
    pub digimon_only: bool,
    /// M8: the keyword granted (`None` = no keyword). Was the pre-M8 `kw: Kw`; renamed +
    /// optionalised. `#[serde(rename = "kw", default)]` reads a pre-M8 save's `kw` value (always
    /// present then) into `Some(..)`, and emits under the legacy `kw` key — so an old all-keyword
    /// save round-trips, and a new DP-only aura simply carries `None`.
    #[serde(rename = "kw", default)]
    pub keyword: Option<Kw>,
    /// Required keyword for every aura payload. The shared recipient predicate reads one
    /// level down, allowing conditional grants while terminating at the static layer.
    /// Absent in older saves means unconditional.
    #[serde(default)]
    pub requires_keyword: Option<Kw>,
    /// M12 (BT10-016 Jesmon (X Antibody)): if `Some`, the aura ALSO grants
    /// `Modifier::AttackUnsuspended(scope)` to every (gated) controller Digimon for the window — the
    /// SAME `Modifier` the per-instance `BuffKind::AttackUnsuspended` and the BT2-051 board-static
    /// `Persistent` grant surface, so `Sim::may_attack_unsuspended` reads it through the single
    /// `collect_modifiers` fold (no new reader). Sourceless + aura-scoped means a Digimon entering
    /// LATER in the window also gains the permission (Q1255). `None` = no permission (BT4-098/BT5-103).
    /// `#[serde(default)]` keeps pre-M12 saves loadable (resume as `None`).
    #[serde(default)]
    pub attack_unsuspended_scope: Option<AttackUnsuspendedScope>,
    /// (BT25-028 Dianamon, Q6294/Q6295): if `Some(r)`, the aura ALSO bars every gated
    /// recipient DIGIMON from taking action `r` while it lives — surfaced as the SAME
    /// `Modifier::Restrict(r)` a per-instance `BuffKind::Restrict` contributes, so the single
    /// `restriction_active` read (the §11-2-5 attack declaration, the §12-1-4 blocker filter,
    /// every suspend-as-cost candidate filter, and the `Sim::suspend` hard backstop) picks the
    /// aura up with no new choke. Digimon-scoped: the printed restriction-aura text names
    /// "Digimon" ("none of your opponent's DIGIMON … can suspend"), which ADR-0010 reads as the
    /// CURRENT-state question — a plain Tamer / face-down recipient never receives it, but a Tamer
    /// the board treats as a Digimon does (§4-3-1, Q2228/Q2229). A Tamer-targeted lock is still the
    /// per-instance `Op::Restrict`, e.g. BT25-028's inherited box. `#[serde(default)]` keeps
    /// legacy saves loadable (resume as `None` = no restriction).
    #[serde(default)]
    pub restriction: Option<Restriction>,
    /// NEW-3' (EX12-059, Q6859): if `Some(i)`, the aura ALSO grants every gated
    /// recipient the protection `i` — surfaced as the SAME `Modifier::Immune(i)` a per-instance
    /// `BuffKind::Immune` contributes (no new reader; later entrants covered, Q6294 discipline).
    /// `#[serde(default)]` keeps legacy saves loadable (resume as `None`).
    #[serde(default)]
    pub immunity: Option<Immunity>,
    /// (BT25-028, Q6294/Q6295): if `Some(n)`, the aura lands ONLY on a recipient with
    /// `n` or fewer §4-3-2 digivolution cards ("with 1 or fewer digivolution cards") — the
    /// dvc-shaped sibling of `requires_keyword`. Re-read at every `collect_modifiers` fold, so
    /// a later ≤n entrant is covered (Q6294) and a recipient stacking past `n` mid-window is
    /// freed live (Q6295). `None` = unconditional. `#[serde(default)]` keeps legacy saves
    /// loadable (resume as `None`).
    #[serde(default)]
    pub max_digivolution_cards: Option<usize>,
    /// A live play-cost threshold. Missing costs do not match; derived reads spend one fold level.
    #[serde(default)]
    pub max_play_cost: Option<i32>,
    /// (BT9-102 Attack of the Heavy Mobile Digimon!, Q1907): if `Some(n)`, the aura lands
    /// ONLY on a recipient whose top card is level `n` or higher ("all of your LEVEL 6 Digimon …").
    /// Read from the top card's printed level, the `Filter::min_level` convention — a level-LESS
    /// top is outside the level continuum and never matches. `#[serde(default)]` keeps every
    /// legacy save loadable (resume as `None` = unconditional).
    #[serde(default)]
    pub min_level: Option<u8>,
    /// (BT9-102, Q1907): the upper half of the level criterion — `Some(n)` = level `n` or
    /// LOWER. Paired with `min_level` it pins an EXACT level ("all of your LEVEL 6 Digimon" is
    /// `min_level: Some(6), max_level: Some(6)`; Lv.7 Digimon exist, so the lower bound alone would
    /// over-cover). Same `Filter::max_level` reading of a level-LESS top: never a match.
    /// `#[serde(default)]` keeps every legacy save loadable (resume as `None`).
    #[serde(default)]
    pub max_level: Option<u8>,
    /// Q1907: re-read the recipient's current traits, including active grants, each fold.
    /// Derived reads spend one level; the static layer reads only base traits.
    #[serde(default)]
    pub required_trait: Option<String>,
    /// (BT23-035 Dynasmon, Q5293): which SIDE the aura lands on, relative to
    /// `controller` — `Own` (the original behaviour: the controller's battle Digimon) or
    /// `Opponent` ("all of your OPPONENT's Digimon get -6000 DP for the turn", covering opponent
    /// Digimon that enter LATER in the window, the Q1255 mirror). `#[serde(default)]` keeps every
    /// legacy save loadable (resume as `Own`).
    #[serde(default)]
    pub side: AuraSide,
    /// NEW-2 (EX1-068 Ice Wall!, Q3255/Q3256): if `Some((source, idx))`, the aura ALSO
    /// grants that TRIGGERED `(card, effect-index)` effect to every gated recipient — surfaced by
    /// `collect_responders` (NOT `collect_modifiers`, which reads the DP/keyword/restriction parts).
    /// The one aura concept now covers a granted continuous modifier AND/OR a granted triggered
    /// effect, side-scoped for a duration, sourceless — so a later entrant also gains the effect
    /// (Q3256). `None` = no granted effect (every pre-NEW-2 aura). `#[serde(default)]` keeps pre-NEW-2
    /// saves loadable (resume as `None`).
    #[serde(default)]
    pub effect: Option<(CardId, usize)>,
    /// (§15-15-5): who applied this aura — the same two values a [`Buff`] records, so
    /// the ONE read-time dormancy gate can judge the aura's continuous payloads exactly as it
    /// judges a per-instance buff (a recipient unaffected by the aura's effect reads nothing from
    /// it, and starts reading it the instant the immunity lapses, Q6275/Q6276). Recorded at the
    /// single apply site (`Sim::op_add_timed_aura`) from the resolving `EffectSource`, never by
    /// card files. `None` = no effect was resolving, OR a save written before this field existed —
    /// both fail OPEN (the aura is never dormant), the same reason `Buff::by_effect` does.
    /// `#[serde(default)]` keeps every legacy save loadable (resume as the old behaviour).
    #[serde(default)]
    pub provenance: Option<EffectProvenance>,
    pub until: Duration,
    /// Display-only origin of the DP payload, independent of its live recipients.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dp_source: Option<DpReduction>,
}

/// Additional live recipient predicates used by whole-side period effects.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum AuraRecipient {
    AnyKeyword(Vec<Kw>),
    AnyTrait(Vec<String>),
    ColorOrTrait { color: Color, trait_name: String },
    DigiBurst,
}

/// (BT23-035, Q5293): the side a [`TimedAura`] lands on, relative to its `controller`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum AuraSide {
    /// The controller's own battle Digimon (the legacy behaviour — the serde default).
    #[default]
    Own,
    /// The controller's OPPONENT's battle Digimon ("all of your opponent's Digimon …").
    Opponent,
}

/// The live field roles affected by a whole-side period restriction.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum FieldRecipient {
    #[default]
    All,
    Tamer,
    Suspended,
}

impl FieldRecipient {
    pub(in crate::internals) fn is_all(&self) -> bool {
        matches!(self, Self::All)
    }
}

/// A sourceless restriction that follows its live recipients while it lasts.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimedFieldRestriction {
    #[serde(default)]
    pub(in crate::internals) origin: Option<FieldEffectOrigin>,
    pub controller: Pid,
    pub restriction: Restriction,
    pub side: AuraSide,
    #[serde(default, skip_serializing_if = "FieldRecipient::is_all")]
    pub recipient: FieldRecipient,
    pub provenance: Option<EffectProvenance>,
    pub until: Duration,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct TimedOptionLock(
    pub Pid,
    pub Duration,
    #[serde(default)] pub Option<FieldEffectOrigin>,
);

/// A player-scoped lock consumed by that player's next unsuspend phase.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NextUnsuspendPhaseLock {
    #[serde(default)]
    pub digimon_only: bool,
    #[serde(default)]
    pub(in crate::internals) origin: Option<FieldEffectOrigin>,
    pub player: Pid,
    pub provenance: Option<EffectProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) phase_turn: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_dp: Option<i32>,
}

impl NextUnsuspendPhaseLock {
    pub(in crate::internals) fn due(&self, turn_count: u32) -> bool {
        self.phase_turn.is_none_or(|turn| turn <= turn_count)
    }
}

/// A next-digivolution offer, retained after its source Option leaves play.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DigisorptionWindow<P = PromptText> {
    pub color: Option<Color>,
    pub from_level: Option<u8>,
    pub to_level: Option<u8>,
    pub reduce: i32,
    pub source: CardId,
    pub gate: P,
    pub pick: P,
    #[serde(default)]
    pub cost: DigisorptionCost,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum DigisorptionCost {
    #[default]
    SuspendDigimon,
    /// Q3263: either source's colour qualifies for a DNA digivolution.
    TrashHandDigimonMatchingColor,
}

/// G: the stored condition of a one-shot conditional digivolve-cost discount —
/// matched against the in-flight digivolve's SOURCE top def (`from`) and TARGET hand def
/// (`into`). A `None` field is unconstrained (`is_none_or`). Serializable because it rides
/// in [`Game::next_digivolve_discount_cond`].
// NEW-4: no longer `Copy` — the `to_traits` list is an owned `Vec<String>` (a serialized
// cond can't hold a borrowed `&'static [&'static str]`), so the two read sites clone it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DigivolveDiscountCond {
    /// The source must have this colour among its top card's colours.
    pub color: Option<Color>,
    /// The source's (the digivolved-FROM card's) level.
    pub from_level: Option<u8>,
    /// The target's (the digivolved-INTO card's) level.
    pub to_level: Option<u8>,
    /// NEW-4 (EX1-033 Tentomon, Q3218): the TARGET (digivolved-INTO) card must carry one
    /// of these traits ("digivolve … into a Digimon card with [Insectoid] or [Ancient Insect]
    /// traits") — matched via `into.effective_traits`. Empty = no trait constraint (BT1-109/BT5-109).
    /// `#[serde(default)]` keeps pre-NEW-4 saves loadable (resume as empty = unconstrained).
    #[serde(default)]
    pub to_traits: Vec<String>,
    /// How much to subtract from each qualifying line's cost (floored at 0).
    pub delta: i32,
    /// M9 (BT5-109 Mega Digimon Fusion!): when the discount is actually CONSUMED by a
    /// matching digivolve, queue the resulting Digimon (the digivolved-INTO instance) for
    /// return-to-deck-bottom at the genuine turn handover ("at the end of the turn, return the
    /// Digimon that digivolved this way to the bottom of your deck"). `false` = the plain G discount
    /// (BT1-109), no deferred return. `#[serde(default)]` keeps pre-M9 saves loadable (resume false).
    #[serde(default)]
    pub return_at_eot: bool,
}

impl DigivolveDiscountCond {
    /// Match the selected route's source facts and the incoming card's printed information.
    pub(crate) fn matches_source(
        &self,
        colors: &[Color],
        level: Option<u8>,
        into: &CardDef,
    ) -> bool {
        self.color.is_none_or(|c| colors.contains(&c))
            && self.from_level.is_none_or(|l| level == Some(l))
            && self.to_level.is_none_or(|l| into.level.raw() == Some(l))
            // NEW-4 (EX1-033): the INTO card carries one of the required traits (empty = any).
            && (self.to_traits.is_empty()
                || self
                    .to_traits
                    .iter()
                    .any(|t| crate::card_def::base_traits(into).any(|x| x == t.as_str())))
    }
}

/// JSON maps require string keys; persist the identity/count pairs directly.
mod used_counts_serde {
    use super::*;
    type Key = (EffectOrigin, CardId, usize);
    pub(super) fn serialize<S: serde::Serializer>(
        map: &BTreeMap<Key, u8>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        map.iter().collect::<Vec<_>>().serialize(s)
    }
    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<Key, u8>, D::Error> {
        let entries = Vec::<(Key, u8)>::deserialize(d)?;
        let mut map = BTreeMap::new();
        for (key, count) in entries {
            if map.insert(key, count).is_some() {
                return Err(serde::de::Error::custom("duplicate effect allowance"));
            }
        }
        Ok(map)
    }
}

/// The standard initial PRNG seed (used by [`Game::new`] and as the serde fallback
/// for saves predating the `rng` field).
pub(crate) fn default_rng_seed() -> u64 {
    0x9E37_79B9_7F4A_7C15
}

pub(crate) fn default_next_attack_id() -> u64 {
    1
}

/// Older paused saves omitted the cause, so resume their implicit effect deletion.
pub(crate) fn default_cause_effect() -> Cause {
    Cause::Effect
}

/// SplitMix64 — one step of a fast, deterministic, serializable PRNG. Advancing a
/// `&mut u64` state means the caller can split the borrow of [`Game`] (rng vs the
/// shuffled zone) without aliasing. (No external `rand` crate — keeps `Game` purely
/// serializable and the engine no-panic.)
pub(crate) fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Fisher-Yates in-place shuffle driven by a SplitMix64 `state` (§5-2-1-1). The
/// modulo bias is negligible for deck-sized slices. No-panic: a 0/1-length slice is
/// left as-is. Generic so it serves both decks (`CardId`) and the security stack
/// ([`SecCard`] — whose face-up flags must be cleared FIRST, §1-3-10; see
/// `Op::ShuffleSecurity`).
pub(crate) fn shuffle<T>(state: &mut u64, cards: &mut [T]) {
    let n = cards.len();
    if n < 2 {
        return;
    }
    for i in (1..n).rev() {
        let j = (next_u64(state) % (i as u64 + 1)) as usize;
        cards.swap(i, j);
    }
}

/// One player's starting cards for [`setup`].
#[derive(Clone, Debug, Default)]
pub struct Deck {
    /// The main deck (Digimon/Tamer/Option cards).
    pub main: Vec<CardId>,
    /// The Digi-Egg deck (§3-3) — may be empty.
    pub eggs: Vec<CardId>,
}

/// B7 §5-2-1-4/-5: the serializable pre-game configuration the engine resolves into a
/// [`Game`] via the **mulligan decision flow** (Method B) — it shuffles both decks with
/// `seed`, deals opening hands, then asks the first player and then the opponent whether
/// to mulligan, applying each answer before building the security stacks. Held by
/// [`crate::Engine`] while the pre-game is in flight; not part of a started game.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreGame {
    pub d0_main: Vec<CardId>,
    pub d0_eggs: Vec<CardId>,
    pub d1_main: Vec<CardId>,
    pub d1_eggs: Vec<CardId>,
    pub first: Pid,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum AbsorptionSlot {
    Acquisition(usize),
    Succession(usize),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AcquisitionStep {
    absorber: CardRefId,
    donor: CardRefId,
    grant: AbsorptionSlot,
}

/// The owner of one effect allowance. Printed cards retain this across same-area reordering.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum EffectOrigin {
    Card(CardRefId),
    Absorbed {
        host: Iid,
        absorber: CardRefId,
        donor: CardRefId,
        grant: AbsorptionSlot,
        #[serde(default)]
        via: Vec<AcquisitionStep>,
    },
    Granted {
        host: Iid,
        id: u64,
    },
    BoardGrant {
        host: Iid,
        #[serde(default)]
        actor: Option<Iid>,
        donor: CardRefId,
        #[serde(default)]
        acquisition: Option<Box<EffectOrigin>>,
        grant: usize,
    },
}

/// §15-4-4: a triggered effect awaiting activation, resolved in §15-4-3 order. The
/// effect is a **handle** — `registry.get(source).effects[effect_idx]` — and the
/// SAME resolution serves printed effects (source = the card) and granted/installed
/// effects (source = the granting card). No `fn` pointer is stored, so `Game` stays
/// serializable across a pause/resume.
pub(crate) type PendingEffect = PendingEffectData<Event>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename = "PendingEffect")]
pub(crate) struct PendingEffectData<E> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) display_grant: Option<FieldEffectOrigin>,
    pub(crate) processing: Option<PendingProcessing>,
    /// Public source position captured before deletion; never follows the card into another area.
    pub(crate) prior_position: Option<PromptText>,
    pub(crate) origin: Option<EffectOrigin>,
    /// Enqueue identity, independent of printed box/card identity. Zero is an old save
    /// or an unqueued synchronous invocation; the queue assigns it before execution.
    #[serde(default)]
    pub(crate) sequence: u64,
    pub(crate) iid: Option<Iid>,
    pub(crate) source: CardId,
    pub(crate) effect_idx: usize,
    pub(crate) controller: Pid,
    pub(crate) event: E,
    pub(crate) generation: u32,
    /// Revalidate the exact card or grant source and its current recipient
    /// before activation (§15-4-4). Off-field snapshots and explicitly
    /// invoked boxes follow their captured anchor instead.
    #[serde(default)]
    pub(crate) owned_scan: bool,
    /// The additional trigger text used to enqueue this effect; rechecked before activation.
    #[serde(default)]
    pub(crate) added_timing: Option<When>,
    /// (§15-15-5, Q5014/Q5015/Q4587): the player whose effect GRANTED this box to `iid`
    /// — `Some` only for the three grant paths (an `Installed` record, a `granted_board_effects`
    /// broadcast, a `TimedAura.effect`), `None` for a box the card owns itself. `controller` stays
    /// the RECIPIENT (§15-15-2: the target gains and is affected by the effect), so the granter's
    /// SIDE has nowhere else to live, and it is what "is this my opponent's effect?" is measured
    /// against when deciding whether the recipient is considered to HAVE the box at all.
    ///
    /// Captured at enqueue rather than looked up at activation because the board-grant path leaves
    /// no record to look up: only the collecting scan knows the donor, and re-deriving it later
    /// would make the side depend on what is still on the board.
    ///
    /// `None` fails OPEN (no gate) — it means both "not a granted box" and "an old paused save
    /// that predates this field", and neither should lose a trigger. `default` keeps such a save
    /// loadable with exactly its previous behaviour.
    #[serde(default)]
    pub(crate) granter: Option<Pid>,
    #[serde(default)]
    pub(crate) granted_source: Option<GrantedSource>,
    /// Current off-field source position, maintained by the zone owner across moves and
    /// permutations. Never locate it by card number: another copy must not stand in for it.
    /// `None` also covers field sources, synthetic carriers and legacy snapshots.
    #[serde(default)]
    pub(crate) anchor: Option<ZoneAnchor>,
    /// Round 2 (Q6866/Q6815/Q3648): WHAT this pending is. Almost every pending is a
    /// card's effect box (`Effect`, resolved by `(source, effect_idx)`). The two §16 trigger-type
    /// keywords that react to their own Digimon's deletion — ＜Fortitude＞ (§16-27) and
    /// ＜Ascension＞ (§16-43) — queue here too, so the §15-4-3 picker orders them WITH the
    /// deletion's other pendings ("the player can choose the activation order", Q6866) instead
    /// of the engine resolving them first, which force-killed the same card's anchored
    /// `[On Deletion]`. Their bodies are engine-fixed (no `effects[]` box exists); the card they
    /// act on is the `anchor`'s trash slot. `default` keeps an old paused save loadable
    /// (`Effect` — every pre-fix pending was one).
    #[serde(default)]
    pub(crate) kind: PendingKind,
}

/// The original public source of one burst-evolution reservation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(from = "SavedPendingBurst")]
pub(crate) struct PendingBurst {
    pub(crate) iid: Iid,
    pub(crate) origin: Option<FieldEffectOrigin>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedPendingBurst {
    Legacy(Iid),
    Current {
        iid: Iid,
        origin: Option<FieldEffectOrigin>,
    },
}

impl From<SavedPendingBurst> for PendingBurst {
    fn from(value: SavedPendingBurst) -> Self {
        match value {
            SavedPendingBurst::Legacy(iid) => Self { iid, origin: None },
            SavedPendingBurst::Current { iid, origin } => Self { iid, origin },
        }
    }
}

impl From<Iid> for PendingBurst {
    fn from(iid: Iid) -> Self {
        Self { iid, origin: None }
    }
}

impl LoopReferences for PendingBurst {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        let Self { iid, origin } = self;
        *origin = None;
        *iid = mapper.instance(*iid)?;
        Ok(())
    }
}

/// §18-1: processing retained until its specified timing, independent of its source's area.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(crate) enum PendingProcessing {
    Burst {
        iid: Iid,
        controller: Pid,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origin: Option<FieldEffectOrigin>,
    },
    Play(FuturePlay),
    Memory(PendingMemory),
    Return(PendingReturn),
    Leave(FutureLeave),
    Delete(PendingEotDelete),
}

impl PendingProcessing {
    pub(in crate::internals) fn label(&self) -> PromptText {
        match self {
            PendingProcessing::Burst { .. } => {
                crate::decision::prompt::catalog::engine_sim_pending_processing::BURST_TOP
                    .text()
                    .clone()
            }
            PendingProcessing::Return(_) => {
                crate::decision::prompt::catalog::engine_sim_pending_processing::RETURN_BOTTOM
                    .text()
                    .clone()
            }
            PendingProcessing::Play(_) => {
                crate::decision::prompt::catalog::engine_sim_pending_processing::PLAY_SCHEDULED
                    .text()
                    .clone()
            }
            PendingProcessing::Leave(leave) if leave.kind == FutureLeaveKind::ReturnTopToHand => {
                crate::decision::prompt::catalog::engine_sim_pending_processing::RETURN_HAND
                    .text()
                    .clone()
            }
            PendingProcessing::Leave(_) | PendingProcessing::Delete(_) => {
                crate::decision::prompt::catalog::engine_sim_pending_processing::DELETE
                    .text()
                    .clone()
            }
            PendingProcessing::Memory(memory) => {
                let delta = memory.delta;
                PromptText::owned(
                    format!("Memory {delta:+}"),
                    format!("メモリー{delta:+}"),
                    format!("記憶體{delta:+}"),
                    format!("内存值{delta:+}"),
                )
            }
        }
    }
}

/// Round 2: the discriminant behind [`PendingEffect::kind`] — see its doc.
/// (`Ord` only for use inside sortable identity keys — the variant order carries no meaning.)
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub(crate) enum PendingKind {
    /// An `effects[]` box, resolved by `(source, effect_idx)`.
    #[default]
    Effect,
    Processing,
    /// §16-27 ＜Fortitude＞: mandatorily play the deleted top card (which HAD digivolution
    /// cards) from its anchored trash slot, free.
    Fortitude,
    /// §16-43 ＜Ascension＞: optionally place the deleted card from its anchored trash slot
    /// on top of its owner's security stack, face down.
    Ascension,
    /// A Piercing trigger belonging to one in-flight attack.
    Piercing {
        attack_id: u64,
    },
    /// The deleted battler's effect, anchored to its top card in the trash.
    Retaliation {
        target: Iid,
    },
    Alliance {
        attack_id: u64,
        copy: KeywordCopy,
        active_at: ActiveAt,
    },
    Raid {
        attack_id: u64,
        copy: KeywordCopy,
        active_at: ActiveAt,
    },
    Vortex {
        copy: KeywordCopy,
        active_at: ActiveAt,
    },
    Overclock {
        copy: KeywordCopy,
        active_at: ActiveAt,
    },
    Execute {
        copy: KeywordCopy,
        active_at: ActiveAt,
    },
    Engage {
        copy: KeywordCopy,
        active_at: ActiveAt,
    },
}

impl PendingKind {
    pub(crate) fn keyword_location(self) -> Option<ActiveAt> {
        match self {
            Self::Alliance { active_at, .. }
            | Self::Raid { active_at, .. }
            | Self::Vortex { active_at, .. }
            | Self::Overclock { active_at, .. }
            | Self::Execute { active_at, .. }
            | Self::Engage { active_at, .. } => Some(active_at),
            _ => None,
        }
    }

    pub(crate) fn keyword_copy(self) -> Option<KeywordCopy> {
        match self {
            Self::Alliance { copy, .. }
            | Self::Raid { copy, .. }
            | Self::Vortex { copy, .. }
            | Self::Overclock { copy, .. }
            | Self::Execute { copy, .. }
            | Self::Engage { copy, .. } => Some(copy),
            _ => None,
        }
    }
}

/// ADR 0009: which under-pile of a field instance an anchored card sits in — the one
/// stack (§4-3-2 digivolution cards under a Digimon, or the cards stored under a Tamer, which §4-8
/// keeps apart; a slot may lie face down) or the §4-3-5 link cards beside it.
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub(crate) enum UnderPile {
    Stack,
    Links,
}

/// A pending source's current position, not its physical identity or activation eligibility.
/// The zone owner remaps positions on same-area reorder/shuffle and invalidates departures
/// (§3-1-3-1 / §15-4-4 / Q6819). A departed pending never follows a card back into the area.
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub(crate) enum ZoneAnchor {
    Trash {
        owner: Pid,
        ix: usize,
    },
    Hand {
        owner: Pid,
        ix: usize,
    },
    Deck {
        owner: Pid,
        ix: usize,
    },
    EggDeck {
        owner: Pid,
        ix: usize,
    },
    Security {
        owner: Pid,
        ix: usize,
    },
    /// A card under another card. The host is a FIELD instance, so host departure kills the
    /// pending via the host-liveness prune (`prune_dead_pending`); `ix` tracks the slot within
    /// the host's pile while the host stands.
    Under {
        host: Iid,
        pile: UnderPile,
        ix: usize,
    },
    /// The pending is DEAD: its card left the anchored slot. Kept in place (not removed by the
    /// choke) so the exit never reorders `Game::pending` mid-resolution; `prune_dead_pending`
    /// sweeps it, and `run_effect` refuses it even before a sweep.
    Departed,
}

/// A zone the exit choke can remove from / insert into — [`ZoneAnchor`] minus
/// `Departed`, keyed the same way so an anchor and a choke call name the same slot space.
/// Also identifies the retained source of an in-flight declaration.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(crate) enum ZoneId {
    Trash(Pid),
    Hand(Pid),
    Deck(Pid),
    EggDeck(Pid),
    Security(Pid),
    Under(Iid, UnderPile),
}

impl ZoneAnchor {
    pub(in crate::internals) fn without_position(self) -> Self {
        match self {
            Self::Trash { owner, .. } => Self::Trash { owner, ix: 0 },
            Self::Hand { owner, .. } => Self::Hand { owner, ix: 0 },
            Self::Deck { owner, .. } => Self::Deck { owner, ix: 0 },
            Self::EggDeck { owner, .. } => Self::EggDeck { owner, ix: 0 },
            Self::Security { owner, .. } => Self::Security { owner, ix: 0 },
            Self::Under { host, pile, .. } => Self::Under { host, pile, ix: 0 },
            Self::Departed => Self::Departed,
        }
    }

    /// The anchor naming slot `ix` of `zone`.
    pub(crate) fn at(zone: ZoneId, ix: usize) -> ZoneAnchor {
        match zone {
            ZoneId::Trash(owner) => ZoneAnchor::Trash { owner, ix },
            ZoneId::Hand(owner) => ZoneAnchor::Hand { owner, ix },
            ZoneId::Deck(owner) => ZoneAnchor::Deck { owner, ix },
            ZoneId::EggDeck(owner) => ZoneAnchor::EggDeck { owner, ix },
            ZoneId::Security(owner) => ZoneAnchor::Security { owner, ix },
            ZoneId::Under(host, pile) => ZoneAnchor::Under { host, pile, ix },
        }
    }

    /// The `(zone, slot)` this anchor names — `None` for [`ZoneAnchor::Departed`].
    pub(crate) fn slot(self) -> Option<(ZoneId, usize)> {
        match self {
            ZoneAnchor::Trash { owner, ix } => Some((ZoneId::Trash(owner), ix)),
            ZoneAnchor::Hand { owner, ix } => Some((ZoneId::Hand(owner), ix)),
            ZoneAnchor::Deck { owner, ix } => Some((ZoneId::Deck(owner), ix)),
            ZoneAnchor::EggDeck { owner, ix } => Some((ZoneId::EggDeck(owner), ix)),
            ZoneAnchor::Security { owner, ix } => Some((ZoneId::Security(owner), ix)),
            ZoneAnchor::Under { host, pile, ix } => Some((ZoneId::Under(host, pile), ix)),
            ZoneAnchor::Departed => None,
        }
    }
}

/// §6-1-2: a turn has exactly these four phases, in order. There is NO "battle"
/// phase — attacking is a Main-phase **action** (§6-5-1), and "end of turn" is a
/// timing/check (§6-6), not a phase. `[Start of Your Turn]` (§6-2-1-1) fires at
/// the very start of Unsuspend, before unsuspending.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Unsuspend,
    Draw,
    Breeding,
    Main,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[cfg_attr(test, derive(PartialEq))]
pub struct Player {
    pub hand: Vec<CardInstance>,
    pub deck: Vec<CardInstance>,
    /// §3-3: the Digi-Egg deck — hatched one at a time into the breeding area (§6-4).
    pub egg_deck: Vec<CardInstance>,
    pub trash: Vec<CardInstance>,
    /// The security stack; tail = top (what a §13 check pops). M8: each card carries its
    /// face-up flag ([`SecCard`]) — face-down by default (§5-2-1-6 / §3-1-3-5).
    pub security: Vec<SecCard>,
    pub battle: Vec<Instance>,
    pub breeding: Vec<Instance>,
    /// A5: temporary DP modifiers applied to the cards in the SECURITY stack (the
    /// face-down Security Digimon). They have no `Instance`/`Iid`, so the buff lives on
    /// the player; a §13-1-8-3 Security-Digimon battle adds the active total to the
    /// revealed card's printed DP. Aged on turn transitions like instance buffs.
    #[serde(default)]
    pub security_buffs: Vec<SecurityBuff>,
    /// A7 hidden-info: a private "set-aside / removed face-down" zone (§: cards set aside
    /// face-down by effects). Contents are not referenceable; only the owner may view.
    #[serde(default)]
    pub hidden: Vec<CardInstance>,
}

impl Player {
    /// Structural equality for one side of the board — see [`Game::board_eq`] for why the
    /// `PartialEq` derive is `cfg(test)`-only. Exhaustive destructuring: a field added to
    /// [`Player`] fails to compile here rather than dropping out of the comparison.
    pub(in crate::internals) fn board_eq(&self, other: &Player) -> bool {
        let Player {
            hand,
            deck,
            egg_deck,
            trash,
            security,
            battle,
            breeding,
            security_buffs,
            hidden,
        } = self;
        *hand == other.hand
            && *deck == other.deck
            && *egg_deck == other.egg_deck
            && *trash == other.trash
            && *security == other.security
            && battle.len() == other.battle.len()
            && battle.iter().zip(&other.battle).all(|(a, b)| a.board_eq(b))
            && breeding.len() == other.breeding.len()
            && (breeding.iter())
                .zip(&other.breeding)
                .all(|(a, b)| a.board_eq(b))
            && *security_buffs == other.security_buffs
            && *hidden == other.hidden
    }
}

/// M8 (ST20-15): one card in the security stack — its id plus whether it lies face UP.
/// §15-14-5: a face-up security card's `{Security}` effects are live; §3-7 ("A face-up card
/// placed here becomes public info."): it is public information to both players. Cards are
/// placed face down by default (§5-2-1-6 / §3-1-3-5), and §1-3-10 flips face-up cards back face
/// down before any shuffle.
///
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecCard {
    pub card: CardInstance,
    pub faceup: bool,
}

impl SecCard {
    /// A face-down security card (the §3-1-3-5 default placement).
    pub fn down(card: CardInstance) -> Self {
        SecCard {
            card,
            faceup: false,
        }
    }

    /// A face-up security card (public; its `{Security}` effects are live, §15-14-5).
    pub fn up(card: CardInstance) -> Self {
        SecCard { card, faceup: true }
    }
}

/// A bare card id reads as a FACE-DOWN security card — mirrors the serde shape and keeps
/// `security = vec!["ST1-01".into()]` test fixtures working unchanged.
impl From<&str> for SecCard {
    fn from(card: &str) -> Self {
        SecCard::down(card.into())
    }
}

impl From<CardId> for SecCard {
    fn from(card: CardId) -> Self {
        SecCard::down(card.into())
    }
}

// Card-id comparisons ("is this card X?") — the face state is irrelevant to identity
// checks, so these compare `card` only (a full `SecCard == SecCard` still compares both).
impl PartialEq<str> for SecCard {
    fn eq(&self, other: &str) -> bool {
        self.card == other
    }
}
impl PartialEq<&str> for SecCard {
    fn eq(&self, other: &&str) -> bool {
        self.card == *other
    }
}
impl PartialEq<String> for SecCard {
    fn eq(&self, other: &String) -> bool {
        &self.card == other
    }
}

/// A5: one temporary DP modifier on a player's whole security stack (§15-12-style). Aged
/// like an instance [`Buff`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SecurityBuff {
    #[serde(default)]
    pub(in crate::internals) origin: Option<FieldEffectOrigin>,
    pub delta: i32,
    pub duration: Duration,
    /// Whose effect granted it — needed to age the "your/opponent NEXT turn" durations
    /// against the right turn (A3).
    pub controller: Pid,
}

/// A live stack of cards on the field. `stack.last()` is the top (printed
/// effects, `ActiveAt::Top`); the rest are inherited (`ActiveAt::Inherited`).
///
/// The fields that CARRY CARD IDENTITY are `pub(in crate::internals)` — the engine
/// reads them, `crate::cards` cannot. `Registry::get` accepts any `&str`, so a card file
/// holding the top card's id holds its printed `CardDef`, and the printed def is exactly the
/// wrong answer for a field Digimon whose name / colour / DP an effect has changed under it
/// (the read closed at `top_card_def`, reachable again through `stack.last`).
/// Rust cannot say "visible to everyone except `crate::cards`"; gathering the engine under
/// `crate::internals` makes it able to say the equivalent, and this is the line it draws.
///
/// What a card file gets instead: [`InstanceRead`]'s window (`stack_len`, `digivolution_len`,
/// `under*`, `link_*`, the face-down COUNTS) for the buried cards, and
/// [`BoardRead::live_top`] — which answers as a [`LiveCard`], current-state by default — for
/// the top. Constructing an `Instance` stays public (see `impl Instance` below): supplying
/// values is not learning them, and a pure `Effect` has no `&mut Game` to place one with.
/// One card in a field instance's pile: its identity and whether it lies face down. §4-7-9: a
/// face-down card under another card has no card information — readers that need an identity
/// ask [`StackCard::face_up`] and get `None` for it; counts and positions see every slot.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StackCard {
    pub card: CardInstance,
    #[serde(default)]
    pub face_down: bool,
}

impl StackCard {
    pub fn up(card: CardInstance) -> Self {
        StackCard {
            card,
            face_down: false,
        }
    }
    pub fn down(card: CardInstance) -> Self {
        StackCard {
            card,
            face_down: true,
        }
    }
    pub(in crate::internals) fn face_up_copy(&self) -> Option<&CardInstance> {
        (!self.face_down).then_some(&self.card)
    }

    /// The identity, when the card shows one (§4-7-9).
    pub fn face_up(&self) -> Option<&CardId> {
        (!self.face_down).then_some(self.card.number())
    }
}

impl From<CardId> for StackCard {
    fn from(card: CardId) -> Self {
        StackCard::up(card.into())
    }
}

impl From<&str> for StackCard {
    fn from(card: &str) -> Self {
        StackCard::up(card.into())
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(PartialEq))]
pub struct Instance {
    pub iid: Iid,
    /// The pile, bottom to top (tail = the top). Every card under the top is a digivolution card
    /// (§4-3-2, face-down ones included); under a Tamer they are the cards stored there, which
    /// §4-8 keeps apart from digivolution cards. The top may be face down while an effect resolves (a top was removed and a
    /// face-down card is next) — it has no card information then, and the next rule check trashes
    /// the instance (§17-1-3-2-4).
    pub(in crate::internals) stack: Vec<StackCard>,
    pub(in crate::internals) links: Vec<CardInstance>,
    pub suspended: bool,
    /// §7-1-2-1: set when this instance is played, cleared at the start of its
    /// controller's next turn. A Digimon **can't attack the turn it was played**
    /// unless it has `<Rush>` (§16-15 / §1-3-1). (Digivolving an existing Digimon
    /// does NOT set this — the instance persists; only a fresh play does.)
    pub played_this_turn: bool,
    /// Effects GAINED from other cards (§15-13), materialized here at grant time.
    /// Each is a handle to a static [`Effect`] (`source` card + index) plus its
    /// expiry — scanned alongside printed effects, no back-reference channel.
    pub(in crate::internals) installed: Vec<Installed>,
    /// Temporary stat modifiers applied by effects (§15-12), e.g. "+3000 DP until
    /// end of turn". Recomputed into [`Reader::effective_dp`] / [`Reader::collect_modifiers`]
    /// like persistent modifiers, but they live on the *instance* (not the card) and
    /// are cleared on expiry — unlike [`Persistent`], which is card-defined and
    /// recomputed purely from board position.
    pub(in crate::internals) buffs: Vec<Buff>,
    // There is deliberately NO `facedown: bool` on a field instance (round 5, user
    // ruling U3). The A7 placeholder that used to sit here had zero production writers — no card
    // in the pool places a face-down card as a FIELD INSTANCE (every printed "face down" is a
    // digivolution card, a security card, or a card under a Tamer) — and §17-1-3-2-4 makes a
    // face-down card on the field a TRASH TARGET at the next rules check, so it is not a state
    // that can persist. While the flag existed, `top_card_def` still answered the card number of
    // a "face-down" instance and `collect_modifiers` did not filter it: a type-level hole in the
    // wall for a state the engine could not produce. The face-down things an instance CAN carry
    // are face-down SLOTS of its pile, count- and position-only through the window.
    /// The [`Game::turn_count`] when this instance entered the battle area (set at every
    /// creation/placement site). §16-17 ＜Delay＞ reads it for the precise "can't activate
    /// the same turn the card entered" lock — unlike `played_this_turn` (which clears only
    /// at the OWNER's unsuspend), `entered_turn != turn_count` is true from the very next
    /// turn on, including the opponent's turn right after a `[Main]` placement. Old saves
    /// deserialize to 0 = "entered long ago" (never re-locks an existing instance).
    #[serde(default)]
    pub entered_turn: u32,
    /// A4 (BT25-077/080/084): this instance ENTERED the battle area via a card
    /// EFFECT's play (§7-1 play caused by an effect — exactly the sites that emit
    /// [`Event::PlayedByEffect`]: `enter_played_card`, token creation,
    /// `play_under_card_as_digimon`, the `[Security]` self-play), never by a normal
    /// play-from-hand / DigiXros / Assembly / digivolution. Persists for the instance's lifetime
    /// so an attack-time rider ("After, if played by an effect, …" inside an
    /// `[On Play][When Attacking]` box, BT25-080) can re-read the provenance long after the play
    /// event is gone. Old saves deserialize to `false` (a normal entry — the common case).
    #[serde(default)]
    pub entered_by_effect: bool,
    /// A4 (BT25-077/084): the provenance of the CURRENT top card's arrival — `true`
    /// iff the most recent battle-area digivolution of this instance was EFFECT-driven (the
    /// `Op::DigivolveFrom*` family / ＜Blast Digivolve＞ / granted DNA — see
    /// `Sim::emit_digivolved`'s `by_effect`), `false` after a player-action digivolve / player
    /// DNA / burst / app-fusion RE-SETS it (a later normal digivolve puts a new, normally-arrived
    /// top on the stack, superseding the old provenance). Chosen semantics: "the current top was
    /// digivolved into by an effect"; a top-card trash reverting the stack does NOT recompute it
    /// (no card observes that edge — the BT25 riders read it at attack/trigger time on the top
    /// that digivolved). Never set by a play (plays set [`Self::entered_by_effect`]). Old saves
    /// deserialize to `false`.
    #[serde(default)]
    pub digivolved_by_effect: bool,
}

/// The ONE way anything outside `crate::internals` builds a field instance.
///
/// The wall makes `Instance { … }` unwritable outside the engine, which is the point — a
/// hand-written literal is a place where a fixture can quietly disagree with what the engine
/// would actually have produced (a `stack` with no top, a `buffs` entry no effect granted).
///
/// This builder is PUBLIC while the reads are not, and that asymmetry is the whole design:
/// building an `Instance` tells a card file nothing it did not already know (it supplies every
/// value itself), and a pure `Effect` never receives a `&mut Game`, so an instance a card file
/// builds can never reach the board. Reading a field is the opposite — it is how a card file
/// learns the TOP card's id, which is what this spec closes.
///
/// `live-match`'s playground scenario builder is the production caller.
impl Instance {
    /// Structural equality for one instance — the sealed half of what `#[derive(PartialEq)]` used
    /// to provide. See [`Game::board_eq`] for why the derive is `cfg(test)`-only.
    ///
    /// Exhaustive destructuring, deliberately: a field added to [`Instance`] fails to compile HERE
    /// rather than dropping silently out of every board comparison in the engine.
    pub(in crate::internals) fn board_eq(&self, other: &Instance) -> bool {
        let Instance {
            iid,
            stack,
            links,
            suspended,
            played_this_turn,
            installed,
            buffs,
            entered_turn,
            entered_by_effect,
            digivolved_by_effect,
        } = self;
        *iid == other.iid
            && *stack == other.stack
            && *links == other.links
            && *suspended == other.suspended
            && *played_this_turn == other.played_this_turn
            && *installed == other.installed
            && *buffs == other.buffs
            && *entered_turn == other.entered_turn
            && *entered_by_effect == other.entered_by_effect
            && *digivolved_by_effect == other.digivolved_by_effect
    }

    /// A field instance with `stack` (bottom-to-top, tail = the active top) and everything else
    /// at its rules default: unsuspended, no links, nothing stored, not summoning-sick.
    pub fn new(iid: Iid, stack: Vec<CardId>) -> Self {
        Instance {
            iid,
            stack: stack
                .into_iter()
                .map(|card| StackCard::up(card.into()))
                .collect(),
            links: Vec::new(),
            suspended: false,
            played_this_turn: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    /// Trusted setup for a card explicitly placed in its field position by an effect.
    pub fn with_effect_placement(mut self) -> Self {
        if let Some(top) = self.stack.last_mut() {
            top.card.effect_placed = true;
        }
        self
    }

    /// The top card's identity — `None` when there is no card or the top lies face down (§4-7-9).
    pub(in crate::internals) fn top(&self) -> Option<&CardId> {
        self.stack.last().and_then(StackCard::face_up)
    }

    /// The identities the pile shows, bottom to top: face-up cards only (§4-7-9).
    pub(in crate::internals) fn face_up_ids(&self) -> impl Iterator<Item = &CardId> + '_ {
        self.stack.iter().filter_map(StackCard::face_up)
    }

    /// Every card in the pile, bottom to top, face-down ones included — for moving the pile as a
    /// whole (§4-7-8) and for counting.
    pub(in crate::internals) fn all_ids(&self) -> impl Iterator<Item = &CardId> + '_ {
        self.stack.iter().map(|c| c.card.number())
    }

    /// The cards under the top (§4-3-2 digivolution cards under a Digimon; under a Tamer the
    /// stored pile, which §4-8 keeps apart), face-down ones included.
    pub(in crate::internals) fn under_len(&self) -> usize {
        self.stack.len().saturating_sub(1)
    }

    /// §10 the link cards attached to it.
    pub fn with_links(mut self, v: Vec<CardId>) -> Self {
        self.links = v.into_iter().map(CardInstance::from).collect();
        self
    }

    /// §4-13 suspended.
    pub fn with_suspended(mut self, v: bool) -> Self {
        self.suspended = v;
        self
    }

    /// §7-1-2-1 summoning sickness — set when the instance was PLAYED this turn.
    pub fn with_played_this_turn(mut self, v: bool) -> Self {
        self.played_this_turn = v;
        self
    }

    /// §15-12 instance-local stat modifiers.
    pub fn with_buffs(mut self, v: Vec<Buff>) -> Self {
        self.buffs = v;
        self
    }

    /// The `Game::turn_count` it entered on — §16-17 ＜Delay＞ reads it. `0` = "entered long ago".
    pub fn with_entered_turn(mut self, v: u32) -> Self {
        self.entered_turn = v;
        self
    }

    /// Face-down cards placed at the BOTTOM of the pile, `v` listed top to bottom (§4-4-2: a new
    /// card goes under the ones already there). Under a Tamer: the stored pile (§4-8 keeps it
    /// apart from digivolution cards).
    pub fn with_stored_facedown(self, v: Vec<CardId>) -> Self {
        self.with_facedown_digivolution(v)
    }

    /// Face-down digivolution cards placed at the BOTTOM of the pile, `v` listed top to bottom.
    pub fn with_facedown_digivolution(mut self, v: Vec<CardId>) -> Self {
        // A detached instance under construction: rebuild the pile rather than edit it in place
        // (the zone-exit door only guards piles that are on the board).
        let mut stack: Vec<StackCard> = v
            .into_iter()
            .rev()
            .map(|card| StackCard::down(card.into()))
            .collect();
        stack.append(&mut self.stack);
        self.stack = stack;
        self
    }

    /// A4 (§7-1) it entered the battle area via a card EFFECT's play.
    pub fn with_entered_by_effect(mut self, v: bool) -> Self {
        self.entered_by_effect = v;
        self
    }
}

/// The TEST-ONLY read surface on the sealed fields.
///
/// A test asserting "the stack is exactly \[egg, top\]" is asserting about the engine's own
/// bookkeeping, which is legitimate — but only a test may. This `impl` does not exist in a
/// production build, so no card file can call any of it, and the guarantee the spec makes is
/// about production code. The `_mut` halves serve the ~450 fixture sites that stage a board by
/// mutating an instance already in `Game::players`.
#[cfg(test)]
impl Instance {
    /// Every card id in the pile, bottom to top, face-down ones included.
    pub fn stack(&self) -> Vec<CardId> {
        self.all_ids().cloned().collect()
    }
    pub fn stack_mut(&mut self) -> &mut Vec<StackCard> {
        &mut self.stack
    }
    pub fn slots(&self) -> &[StackCard] {
        &self.stack
    }
    pub fn links(&self) -> CardNumbers<'_> {
        CardNumbers::new(&self.links)
    }
    pub fn links_mut(&mut self) -> &mut Vec<CardInstance> {
        &mut self.links
    }
    pub fn buffs(&self) -> &[Buff] {
        &self.buffs
    }
    pub fn buffs_mut(&mut self) -> &mut Vec<Buff> {
        &mut self.buffs
    }
    pub fn installed(&self) -> &[Installed] {
        &self.installed
    }
    pub fn installed_mut(&mut self) -> &mut Vec<Installed> {
        &mut self.installed
    }
    /// The face-down cards in the pile, bottom to top.
    pub fn face_down_ids(&self) -> Vec<CardId> {
        self.stack
            .iter()
            .filter(|c| c.face_down)
            .map(|c| c.card.number().clone())
            .collect()
    }
    /// The top slot's identity whatever its face — a test asserts about the bookkeeping.
    pub fn stack_top(&self) -> Option<&CardId> {
        self.stack.last().map(|c| c.card.number())
    }
    pub fn stack_bottom(&self) -> Option<&CardId> {
        self.stack.first().map(|c| c.card.number())
    }
    /// The face-down cards under the top, TOP to bottom.
    pub fn stored_facedown(&self) -> Vec<CardId> {
        let mut v: Vec<CardId> = self
            .stack
            .iter()
            .take(self.under_len())
            .filter(|c| c.face_down)
            .map(|c| c.card.number().clone())
            .collect();
        v.reverse();
        v
    }
    pub fn facedown_digivolution(&self) -> Vec<CardId> {
        self.stored_facedown()
    }
    /// Replace the face-down cards under the top with `v` (listed top to bottom), keeping the
    /// face-up cards where they are.
    pub fn set_stored_facedown(&mut self, v: Vec<CardId>) {
        let mut stack: Vec<StackCard> = v
            .into_iter()
            .rev()
            .map(|card| StackCard::down(card.into()))
            .collect();
        stack.extend(
            std::mem::take(&mut self.stack)
                .into_iter()
                .filter(|c| !c.face_down),
        );
        self.stack = stack;
    }
    pub fn set_facedown_digivolution(&mut self, v: Vec<CardId>) {
        self.set_stored_facedown(v)
    }
    /// A new face-down card at the BOTTOM of the pile (§4-4-2).
    pub fn push_facedown_bottom(&mut self, card: CardId) {
        let mut stack = vec![StackCard::down((card).into())];
        stack.append(&mut self.stack);
        self.stack = stack;
    }
}

/// Active reductions for the death explanation, using the caller's observation budget.
pub(in crate::internals) fn live_dp_reductions<'g>(
    board: impl BoardRead<'g>,
    registry: &Registry,
    iid: Iid,
) -> Vec<DpReduction> {
    let game = board.read_board(board_seal::READ_KEY).raw();
    let here = find_instance(game, iid);
    // The fold has already resolved which protections and reductions are active.
    let mut trace = ModifierTrace::default();
    let mods = collect_modifiers_traced(
        game,
        registry,
        iid,
        board.read_board(board_seal::READ_KEY).budget,
        Some(&mut trace),
    );
    let progress_immune = here.is_some_and(|_| {
        progress_attack_immunity(
            game,
            iid,
            FieldCard::at_budget(
                game,
                registry,
                iid,
                board.read_board(board_seal::READ_KEY).budget,
            ),
            &mods,
        )
    });
    let mut reductions: Vec<DpReduction> = game
        .dp_attribution
        .iter()
        .filter(|a| a.iid == iid && a.delta < 0)
        .filter(|a| match (here, a.by_effect) {
            (Some((owner, _)), Some(prov)) => {
                !effect_is_dormant(&mods, iid, owner, progress_immune, prov)
                    && !immunity_bars_dp_reduction(&mods, granted_by_opponent(owner, prov.granter))
            }
            (Some(_), None) => !immunity_bars_dp_reduction(&mods, false),
            _ => true,
        })
        .map(|a| DpReduction {
            source: a.source.clone(),
            source_owner: a.source_owner,
            effect_ref: a.effect_ref.clone(),
            invoked_from: a.invoked_from.clone(),
            when: a.when,
            inherited: a.inherited,
            link: a.link,
            granted: a.granted,
            delta: a.delta,
            count: 1,
            persistent_index: None,
        })
        .collect();
    reductions.extend(trace.reductions.into_iter().map(|(_, reduction)| reduction));
    reductions
}

/// DISPLAY ONLY: every card whose effect currently REDUCES `iid`'s DP, in the order the
/// reductions were applied. The answer a player wants when their Digimon dies at 0 DP. Reductions
/// only — a card that added DP did not cause the death. Never consulted by rules.
///
/// Sealed to the engine. "Display only" is a promise about the CALLERS, and every caller
/// is inside the wall (the deletion log builds the death-cause line from it). Left `pub`, it hands
/// a card file a `Vec<CardId>` of cards on the board — the printed-def door the wall closes
/// everywhere else, for an answer no rule ever needs.
pub(in crate::internals) fn dp_reducers<'g>(
    game: impl BoardRead<'g>,
    registry: &Registry,
    iid: Iid,
) -> Vec<CardId> {
    live_dp_reductions(game, registry, iid)
        .into_iter()
        .map(|a| a.source.clone())
        .collect()
}

/// DISPLAY ONLY: one DP modifier and who applied it. See [`Game::dp_attribution`]
/// for why this rides beside the buffs rather than on them, and for the rule that no rules
/// logic may read it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DpAttribution {
    #[serde(default)]
    pub granted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_ref: Option<EffectRef>,
    /// The instance whose DP was modified.
    pub iid: Iid,
    /// The card whose effect applied it — what the player is shown.
    pub source: CardId,
    /// Borrowed printed Top text; `source` remains the actor that applied the reduction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoked_from: Option<CardId>,
    /// Which player's card that is, so the sentence can say "the opponent's".
    pub source_owner: Pid,
    /// Signed, as applied. Only reductions are ever blamed for a 0-DP deletion.
    pub delta: i32,
    /// Aged exactly like the buff it describes.
    pub expires: Duration,
    /// Which of `source`'s boxes applied it. Without this the dialog knows the card but has to
    /// guess the box, and it guesses by whatever the extractor returns — for EX12-048 that was a
    /// leave-trigger that cannot change DP, printed under "cause: the opponent's SeitenGokuumon's
    /// effect" beside a Digimon it had just reduced to 0 with a DIFFERENT box.
    #[serde(default)]
    pub when: Option<When>,
    /// `source`'s INHERITED box applied it — the dialog must quote that box, not the printed one.
    #[serde(default)]
    pub inherited: bool,
    /// §4-3-5: `source`'s `[Link Effect]` box applied it — the dialog must quote the link card's
    /// PRINTED effect whole. Its own sibling of [`Self::inherited`], not a refinement of it: a
    /// link card is never placed under the Digimon, and BT24-036 reduces DP from BOTH a printed
    /// `[On Deletion]` and a `[Link Effect][On Deletion]`, so the timing alone cannot tell the
    /// death dialog which of the two took the DP.
    #[serde(default)]
    pub link: bool,
    /// §15-15-5 provenance of the reduction, recorded from the SAME value the buff beside it
    /// carries — so [`dp_reducers`] and the modifier gate answer "is this dormant?" from identical
    /// inputs rather than from two re-derivations that can disagree (`source_owner` above is the
    /// DISPLAY side, which for a granted box is the donor's, not the effect controller's).
    /// `None` ⇒ never dormant, the same fail-open as [`Buff`]'s.
    #[serde(default)]
    pub by_effect: Option<EffectProvenance>,
}

/// §15-2 (ADR-0014): the effect types the game defines. There are THREE, and the list is closed —
/// §15-2-1-1 verbatim: "Digimon effect (**Digimon card / Digimon / Security Digimon**), Tamer
/// effect (Tamer card / Tamer), Option card effect (Option card)". **There is no Digi-Egg effect.**
///
/// Deliberately NOT [`CardType`]: that enum has a `DigiEgg` variant, so any classifier that
/// returns one can spell an effect type the rules do not have — and every "isn't affected by your
/// opponent's Digimon effects" printing (42 cards) misses it. Keeping the fourth value
/// unrepresentable is ADR-0014 red line 3, enforced by the type rather than by a comment.
///
/// The two ways a Digi-Egg's box still classifies: in the digivolution cards §15-3-2 makes it a
/// DIGIMON effect (ADR-0013); standing on the field §4-2-1 makes the card itself a Digimon, and
/// §15-2-1-1's second column ("Digimon", the rules identity, not the card category) types its box
/// the same way.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum EffectType {
    Digimon,
    Tamer,
    Option,
}

/// WHERE the source of an effect stands, which is the ONLY other input §15-2-1-1 classification
/// needs once the card's own category is known. Used for the classification paths that have no
/// live instance to ask (see [`EffectTypeSet::classify`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceStanding {
    /// In a Digimon's digivolution cards. §15-3-2: "an inherited effect gained by a Digimon is
    /// considered an effect activated by a Digimon **regardless of the digivolution card's card
    /// category**" — so the card's own category is not consulted at all (ADR-0013).
    Inherited,
    /// On the field: a battle- or breeding-area top, a link card of a field Digimon, or a face-up
    /// security card (§15-2-1-1's "Security Digimon"). §4-2-1 turns a Digi-Egg card here into a
    /// Digimon.
    OnField,
    /// Nowhere on the field — hand, trash, deck, the security stack, or already gone. The card's
    /// printed category is all there is to go on, and §15-2-1-1 names only three categories: a
    /// Digi-Egg card OFF the field types as nothing at all (the same fail-open an unregistered
    /// card gets), never as a fourth type.
    OffField,
}

/// ADR-0014: which effect types an effect counts as coming from RIGHT NOW — a SET,
/// because §4-3 lets one source be two things at once: Q2228/Q2229 rule that a Tamer an effect
/// treats as a Digimon **is** a Digimon *and* still a Tamer, so "isn't affected by your opponent's
/// Digimon effects" must bar its effects while "…by your opponent's Tamer effects" would also
/// catch them. A single value cannot say that, and picking one half silently loses the other
/// (ADR-0011: the two clauses are ADDITIVE, never an `else if`).
///
/// Named `bool` fields rather than a bit-mask (owner's ruling, 2026-08-25): a save says
/// `{"digimon":true,"tamer":true}` instead of an integer whose meaning is pinned to the order the
/// variants happen to be declared in — reorder them and a mask would change meaning in every
/// stored game with nothing to complain. Still `Copy` and allocation-free, which is the only
/// reason the shape was ever constrained: [`EffectProvenance`] rides every [`Buff`] and
/// `collect_modifiers` folds every buff on every board read.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectTypeSet {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub digimon: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tamer: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub option: bool,
}

impl EffectTypeSet {
    /// No type at all — nothing can be claimed about the source (it is not in the registry, or it
    /// is an off-field Digi-Egg card, which §15-2 gives no effect type). The fail-open value:
    /// [`immunity_bars_source`]'s type clauses all miss it.
    pub const EMPTY: EffectTypeSet = EffectTypeSet {
        digimon: false,
        tamer: false,
        option: false,
    };

    /// The set holding exactly `t`.
    pub fn of(t: EffectType) -> Self {
        Self::EMPTY.with(t)
    }

    /// `self` plus `t`. The exhaustive `match` is the additive door: a new effect type would stop
    /// this compiling instead of being classified as nothing.
    #[must_use]
    pub fn with(self, t: EffectType) -> Self {
        match t {
            EffectType::Digimon => EffectTypeSet {
                digimon: true,
                ..self
            },
            EffectType::Tamer => EffectTypeSet {
                tamer: true,
                ..self
            },
            EffectType::Option => EffectTypeSet {
                option: true,
                ..self
            },
        }
    }

    /// §15-2-1-1 for a source with no live instance to ask: the effect types a card of category
    /// `category` produces from `standing`. The ONE printed→effect-type mapping — the printed
    /// category is a FALLBACK input, never the classifier (ADR-0014 red line 1), and it cannot
    /// produce a fourth type because [`EffectType`] has none.
    pub(crate) fn classify(category: CardType, standing: SourceStanding) -> Self {
        match standing {
            // §15-3-2 / ADR-0013: the digivolution card's own category is not consulted.
            SourceStanding::Inherited => Self::of(EffectType::Digimon),
            SourceStanding::OnField => match category {
                // §4-2-1: a Digi-Egg card ON the field IS a Digimon, and §15-2-1-1 types what a
                // Digimon puts out as a Digimon effect (BT22-007 Mother Eater is the one card in
                // the pool that reaches this arm as a Digi-Egg).
                CardType::Digimon | CardType::DigiEgg => Self::of(EffectType::Digimon),
                CardType::Tamer => Self::of(EffectType::Tamer),
                CardType::Option => Self::of(EffectType::Option),
            },
            SourceStanding::OffField => match category {
                CardType::Digimon => Self::of(EffectType::Digimon),
                CardType::Tamer => Self::of(EffectType::Tamer),
                CardType::Option => Self::of(EffectType::Option),
                // §15-2-1-1 lists Digimon card / Tamer card / Option card and nothing else, so an
                // off-field Digi-Egg card names no effect type. EMPTY, not a fourth value.
                CardType::DigiEgg => Self::EMPTY,
            },
        }
    }

    /// Both sets' types. The additive join ADR-0011 asks for, in the one place a classification
    /// with a live half and a printed half is put together.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        EffectTypeSet {
            digimon: self.digimon || other.digimon,
            tamer: self.tamer || other.tamer,
            option: self.option || other.option,
        }
    }

    /// Does this effect count as a `t` effect?
    pub fn contains(self, t: EffectType) -> bool {
        match t {
            EffectType::Digimon => self.digimon,
            EffectType::Tamer => self.tamer,
            EffectType::Option => self.option,
        }
    }
}

impl SourceStanding {
    /// Where a PERSISTENT box's carrier stands, from the [`ActiveAt`] the persistent scan is
    /// applying it at. Exhaustive: a new zone must decide which side of §4-2-1 it is on.
    pub(crate) fn of_active_at(at: ActiveAt) -> Self {
        match at {
            ActiveAt::Inherited => SourceStanding::Inherited,
            // Security: §15-2-1-1's "Security Digimon" column — a face-up security card puts out a
            // Digimon effect for the same reason a field one does.
            ActiveAt::Top
            | ActiveAt::Link
            | ActiveAt::Breeding
            | ActiveAt::BreedingTop
            | ActiveAt::Security => SourceStanding::OnField,
            ActiveAt::Hand
            | ActiveAt::IncomingDigivolution
            | ActiveAt::IncomingOptionUse
            | ActiveAt::Trash
            | ActiveAt::Deck
            | ActiveAt::Granted => SourceStanding::OffField,
        }
    }
}

/// Who applied a [`Buff`], in exactly the shape the §15-15-5 dormancy gate consumes: the
/// resolving effect's controller and what kinds of card its source counts as. Those are the two
/// things the §15-1-3 immunity criterion asks about (side, and "was it a Digimon / an Option") —
/// and deliberately NOT the source [`CardId`]: `collect_modifiers` folds every buff on every board
/// read, so a `String` here would allocate on the hottest path in the engine.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectProvenance {
    /// The controller of the effect that applied the buff — the same `controller` the apply-time
    /// `Sim::immune_to_current_effect` was asked about, so the read-time gate asks its question
    /// with identical inputs.
    pub granter: Pid,
    /// The actual effect source, not the printed program or another instance of the same card.
    #[serde(default)]
    pub source_iid: Option<Iid>,
    /// Which §15-2 effect types the effect counts as (empty = nothing can be claimed — the source
    /// card is not in the registry, or it is an off-field Digi-Egg card, which §15-2 gives no
    /// type). A DUAL card's Option-side ops are EXACTLY `{option}` whatever the print says
    /// (Q6496/Q6498) — never a union with the printed Digimon, which would start barring them under
    /// "isn't affected by your opponent's Digimon effects". `EffectSource::card_types` is the one
    /// mapping.
    #[serde(default)]
    pub source_types: EffectTypeSet,
}

pub use super::sim::Buff;

/// What a [`Buff`] contributes. Serializable (it lives in [`Game`]) — so granted
/// keywords use [`Kw`], an owned mirror of the simple [`Property`] icons.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum BuffKind {
    Dp(i32),
    Keyword(Kw),
    /// "can't attack / can't block until …" (§11-1-2 / §12-1) applied to this instance.
    Restrict(Restriction),
    /// A one-shot restriction through its owner's named unsuspend phase.
    /// It is spent after the phase, including an early turn end without the automatic sweep.
    SkipUnsuspend,
    /// An instance-scoped phase marker whose DP condition is re-evaluated live (Q2416).
    /// Whole-field conditions use a player phase lock so later arrivals are included (§15-11-2-2).
    SkipUnsuspendIfDpAtMost(i32),
    /// A3 §11-2-7: "this Digimon may also attack the opponent's unsuspended Digimon" for the
    /// turn — a positive permission surfaced as `Modifier::AttackUnsuspended(scope)` and read by
    /// `Reader::can_attack` (relaxing the §11-2-7-1 "suspended only" target rule). Aged like any buff
    /// (ST12-08 SaviorHuckmon grants `Any` with `Duration::ThisTurn`). M7: the
    /// [`AttackUnsuspendedScope`] narrows the opened targets. TWO unit variants (not a payload) so
    /// the SERIALIZED `BuffKind` stays backward-compatible: the legacy `AttackUnsuspended`
    /// unit form (wire string `"AttackUnsuspended"`) deserializes unchanged (a payload would reshape
    /// the existing variant's wire format, breaking a paused save with this buff live). The scope
    /// abstraction lives on the non-serialized [`crate::Op`]/[`Modifier`]; `collect_modifiers` maps
    /// each unit variant to the right `Modifier::AttackUnsuspended(scope)`. `AttackUnsuspended` = the
    /// ＜Any＞ permission (ST12-08/BT2-051/BT4-090/BT5-017/BT6-093).
    AttackUnsuspended,
    /// M7 (BT7-095 Blue Hawaii Death): the ＜NoDigivolutionCards＞-scope permission — a
    /// separate unit variant (see [`BuffKind::AttackUnsuspended`] for why it isn't a payload).
    AttackUnsuspendedNoDigivolutionCards,
    AttackUnsuspendedLevelAtMost(u8),
    /// ST13-14 box1: a TIMED `Immune` grant ("your opponent's effects can't delete this Digimon
    /// or return it … until the end of their turn"). Surfaces as `Modifier::Immune` in
    /// `collect_modifiers`, so every immunity check reads it with no new branch. Granted by
    /// `Op::GrantImmunity`; aged like any other buff.
    Immune(Immunity),
    /// A timed immunity with a live turn condition on its recipient (§15-8-2).
    ImmuneDuring {
        immunity: Immunity,
        turn: TurnScope,
    },
    /// (BT1-105 Blast Fire): "change the original DP of 1 Digimon to N" — an OVERRIDE
    /// of the printed base DP. Surfaces as `Modifier::BaseDp(N)`; `base_dp_from` takes the
    /// §15-12-2-3 WINNER among the `BaseDp` contributions as the base instead of the printed DP
    /// (`winning_card_info`: a persistent override outranks this timed one whichever the
    /// fold collected first, and among timed ones the later still wins), then `effective_dp_from`
    /// adds the `Dp` deltas — so the §17 / filter / view reads all see the changed base through
    /// the one fold. Granted by `Op::SetBaseDp`; aged like any other buff.
    SetBaseDp(i32),
    /// NEW-1 (BT3-097 A Delicate Plan): a TIMED grant of "this Digimon doesn't activate
    /// the [Security] effects of any Option cards it checks" (§13-1-8-2). The grantable mirror of
    /// the printed `Modifier::SuppressCheckedOptionSecurity` (ST13-05 / BT1-025): surfaces as that
    /// same `Modifier` in `collect_modifiers`, so the existing `suppresses_checked_option_security`
    /// reader picks it up with no new branch. Granted by `Op::GrantSuppressCheckedOptionSecurity`;
    /// aged like any other buff (`Duration::ThisTurn` for "for the turn").
    SuppressCheckedOptionSecurity,
    /// M1 (BT8-040 Betsumon): a TIMED "this Digimon is ALSO treated as [colour]" grant
    /// — the grantable mirror of the printed `Persistent`→`Modifier::AddColor` (NEW-5,
    /// BT3-014/040). Surfaces as `Modifier::AddColor` in `collect_modifiers`, so the single-source
    /// `effective_colors` consumes it with no new read path. Like every other `AddColor` (printed
    /// or granted) it emits NO discrete ClientEvent — the visible consequence (e.g. the follow-up
    /// ＜Draw 2＞) carries its own event. Granted by `Op::AddColor`; aged like any other buff
    /// (`Duration::ThisTurn` for "for the turn").
    AddColor(Color),
    /// M9b (BT10-111 Shoutmon (King Version)): "[On Play] until the end of your turn, you
    /// may treat 1 of this Digimon's DigiXros requirements as having been met." — a per-instance,
    /// one-turn permission read ONLY at the DigiXros site (`Sim::digixros_core` allows ONE
    /// [`crate::XrosMaterial::Wildcard`] whose iid carries this buff). Contributes NO continuous
    /// [`Modifier`] (it gates the matcher directly, like [`BuffKind::SkipUnsuspend`]). Granted by
    /// [`crate::Op::GrantXrosWildcard`]; aged like any buff (`Duration::ThisTurn`).
    XrosWildcard,
    /// M1 (BT11-043 KingSukamon): a TIMED override of a Digimon's ORIGINAL card info
    /// (Q2080: name → [Sukamon], colour → white, DP → 3000). All payloads are OWNED so the buff stays
    /// serde-safe (it lives in [`Game`]); a present field surfaces through the single-source reads:
    /// * `base_dp` → [`Modifier::BaseDp`] (REUSE — same precedence as `SetBaseDp`, so +DP buffs still
    ///   stack on top, Q2083);
    /// * `colors` (non-empty) → [`Modifier::OverrideColors`] (a `Copy` [`crate::card_def::ColorSet`]
    ///   bitset, consumed by the REPLACE branch in the single `effective_colors`);
    /// * `name` → [`Modifier::NameOverride`] (a `Copy` handle to the `String` that stays on
    ///   the buff — USED to be read DIRECTLY off the buff by a free `name_override`, with no
    ///   `Modifier` carrier and so no way for the read-time §15-15-5 gate to reach it; now it rides
    ///   the SAME contiguous `out` range the DP/colour halves do, resolved by
    ///   [`crate::name_override_at`] and consumed by `name_matches_is_at`/`name_matches_contains_at`
    ///   — the single source `Filter`'s name match, `Ctx::name_is`/`name_contains`, and
    ///   `PersistentCtx::name_is`/`name_contains` all read through).
    ///
    /// All three ride ONE buff so the override ages as a single unit and survives digivolve /
    /// top-card-trash (Q2083: the override is instance-keyed, carried forward). Granted by
    /// [`crate::Op::OverrideCardInfo`]; aged like any buff. See the buff-fold in
    /// `collect_modifiers_at`.
    OverrideCardInfo {
        name: Option<String>,
        colors: Vec<Color>,
        base_dp: Option<i32>,
    },
    /// N4 (BT12-092 Marcus Damon): a TIMED grant that makes the carrying TAMER instance
    /// "also treated as a `dp`-DP Digimon (that can't digivolve) for the turn" (§4-3). Surfaces as
    /// [`Modifier::TreatedAsDigimon`] in `collect_modifiers`, consumed by the ONE instance-aware
    /// `is_field_digimon` (so the Tamer can attack / be attacked / battle / be §17-deleted) and by
    /// `effective_dp_from` (which uses `dp` as the base when the top card has no printed DP, so a
    /// DP-reduction to 0 deletes it per Q2230). The "can't digivolve" rider is a separate
    /// [`Restriction::Digivolve`] buff (granted alongside by `Op::TreatTamerAsDigimon`), and Q2227's
    /// summoning-sickness (a Tamer played this turn still can't attack) is honoured for free by the
    /// existing `played_this_turn` / `entered_turn` gates — this buff confers no attack permission
    /// beyond making the instance a Digimon. Granted by [`crate::Op::TreatTamerAsDigimon`]; aged like
    /// any buff (`Duration::ThisTurn` for "for the turn").
    TreatTamerAsDigimon {
        dp: i32,
    },
    /// N2 (BT16-060 Tankdramon, Q2647/Q2648): a TIMED play-cost modifier on a battle-area
    /// instance ("reduce the play costs of all of your opponent's Digimon by 1 for the turn"). The
    /// grantable mirror of the printed `Persistent`→[`Modifier::PlayCost`] (the N2 read side built
    /// alongside `effective_play_cost` / `Filter::max_play_cost`): surfaces as that SAME
    /// `Modifier::PlayCost(delta)` in `collect_modifiers`, so `effective_play_cost` (Q2647: floored
    /// at 0) and every `Filter::max_play_cost`/`min_play_cost`/`SumAxis::PrintedPlayCost` reader consume it
    /// with no new branch. Q2648 (battle-area only) holds because it is an INSTANCE buff (hand /
    /// trash / deck cards keep their printed cost — they have no instance to carry it). Granted by
    /// [`crate::Op::ModifyPlayCost`]; aged like any buff (`Duration::ThisTurn` for "for the turn").
    PlayCost(i32),
    /// Additional Alliance copies for the given duration; keep the old save representation.
    AllianceExtra(u8),
}

/// A grantable keyword (the serializable runtime mirror of the simple [`Property`]
/// icons). Maps back to a [`Property`] via [`Kw::to_property`] for keyword queries.
/// (Data-carrying icons like `<Decoy(traits)>` aren't grantable here yet.)
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Kw {
    Blocker,
    SecurityAttack(i32),
    Rush,
    Reboot,
    Jamming,
    Piercing,
    Retaliation,
    Raid,
    Evade,
    Barrier,
    Blitz,
    /// §16-24: granted ＜Alliance＞ ("1 of your Digimon gains ＜Alliance＞ for the turn", ST17-03).
    Alliance,
    /// N1 (BT21-095 Wind Guardians): granted ＜Vortex＞ (§16-33). Previously printed-only
    /// (`Property::Vortex` had no `Kw` mirror); BT21-095's `{Security} [Your Turn]` aura grants all
    /// the controller's [WG] Digimon ＜Vortex＞ for the turn, so `Sim::vortex_step` (which reads
    /// `has_keyword(.., Property::Vortex)`) opens the end-of-turn attack window for them.
    Vortex,
    /// N1 (BT21-077 Regulusmon): granted ＜Collision＞ (§16-30). Previously printed-only
    /// (`Property::Collision` had no `Kw` mirror, though persistent `DpAndKeyword` grants already
    /// emit `Modifier::Keyword(Property::Collision)` directly); BT21-077 grants an OPPONENT Digimon
    /// ＜Collision＞ for the turn via the timed `Op::GrantKeyword` / `BuffKind::Keyword` path, which
    /// needs this `Kw` mirror. The §16-30 force-block reads `has_keyword(attacker, Property::Collision)`.
    Collision,
    Progress,
    /// A1 (BT25-034): granted ＜Ascension＞ ≪天昇≫. The deletion enqueue
    /// (`enqueue_deletion_triggers`, round 2 — the reaction rides the §15-4-3 batch)
    /// reads the EFFECTIVE keyword via the single `has_keyword` (captured while the instance
    /// is live, the ＜Fortitude＞ BUG-8 lesson), so a timed `Op::GrantKeyword` /
    /// `BuffKind::Keyword` grant needs this mirror.
    Ascension,
    /// Round 3: granted/logged ＜Fortitude＞ ≪不屈≫ (§16-27). Added for the
    /// `ClientEvent::KeywordActivated` attribution line the §15-4-3 keyword pending emits
    /// when it replays the deleted card (the log otherwise showed a causeless `Played`);
    /// as a side effect the keyword becomes `Op::GrantKeyword`-grantable like its
    /// ＜Ascension＞ sibling (the enqueue reads the single `has_keyword` either way).
    Fortitude,
    /// NEW-9 (EX12-004 Onibimon): granted ＜Execute＞ (§16-38). Previously printed-only
    /// (`Property::Execute` had no `Kw` mirror); EX12-004's inherited `[Your Turn]` grants the
    /// host ＜Execute＞ while it has the [TB] trait, so `Sim::execute_step` (which reads
    /// `has_keyword(.., Property::Execute)`) opens the end-of-turn attack window for it.
    Execute,
    /// NEW-2 (EX12-072 Metal Empire): granted ＜Guard＞. The would-leave reaction
    /// (`Sim::guard_prevent_leave`) reads the EFFECTIVE keyword via the single `has_keyword`,
    /// so the face-up-security `{Security}[All Turns]` aura grant needs this mirror.
    Guard,
    /// DISPLAY-ONLY — names an accepted §16-36 ＜Decode＞ reaction in the log
    /// (`ClientEvent::KeywordActivated`), so the free play it produces doesn't read as
    /// causeless. Never grantable: the ACTING form is `Property::Decode { spec }`, whose
    /// per-card `&'static` spec a serializable `Kw` cannot carry (`to_property` ⇒ `None`).
    Decode,
    /// DISPLAY-ONLY — names an accepted §16-29 ＜Partition＞ reaction in the log.
    /// Same shape as [`Kw::Decode`] (`Property::Partition { specs }` carries the specs).
    Partition,
    /// DISPLAY-ONLY — names the accepted ＜Engage＞ end-of-turn attack window before
    /// its attack declaration. The printed form is [`Property::Engage`], so this is never a
    /// grantable runtime keyword.
    Engage,
}

impl Kw {
    /// The [`Property`] this granted keyword is equivalent to (for `has_keyword` /
    /// `security_check_count`, which work in terms of printed [`Property`]). `None` for the
    /// display-only log variants ([`Kw::Decode`] / [`Kw::Partition`]) — a (mis-authored)
    /// grant of those contributes no modifier instead of mapping to a wrong keyword.
    pub fn to_property(self) -> Option<Property> {
        Some(match self {
            Kw::Blocker => Property::Blocker,
            Kw::SecurityAttack(v) => Property::SecurityAttack(v),
            Kw::Rush => Property::Rush,
            Kw::Reboot => Property::Reboot,
            Kw::Jamming => Property::Jamming,
            Kw::Piercing => Property::Piercing,
            Kw::Retaliation => Property::Retaliation,
            Kw::Raid => Property::Raid,
            Kw::Evade => Property::Evade,
            Kw::Barrier => Property::Barrier,
            Kw::Blitz => Property::Blitz,
            Kw::Alliance => Property::Alliance,
            Kw::Vortex => Property::Vortex,
            Kw::Collision => Property::Collision,
            Kw::Progress => Property::Progress,
            Kw::Ascension => Property::Ascension,
            Kw::Fortitude => Property::Fortitude,
            Kw::Execute => Property::Execute,
            Kw::Guard => Property::Guard,
            Kw::Decode | Kw::Partition | Kw::Engage => return None,
        })
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Installed {
    pub(crate) id: u64,
    pub source: CardId,
    pub effect_idx: usize,
    pub expires: Duration,
    /// The player whose effect installed this box (the GRANTER). A granted box runs with the
    /// RECIPIENT as its controller, so the run alone cannot tell which SIDE the donor card is
    /// on — this records it at grant time.
    ///
    /// LOAD-BEARING : besides the cause-side stamp (`prompt.cause_owner`) it is
    /// the side §15-15-5 measures against when deciding whether an immune recipient is considered
    /// to HAVE this box (Q5014/Q5015). `None` (records predating the field) fails open.
    #[serde(default)]
    pub granter: Option<Pid>,
    #[serde(default)]
    pub(crate) granted_source: Option<GrantedSource>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) display_origin: Option<FieldEffectOrigin>,
}

/// The actual granting card, independent of the donated effect program (§15-2 / §15-13).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct GrantedSource {
    pub(crate) iid: Option<Iid>,
    /// Off-field fallback; live sources are classified from their current state.
    pub(crate) types: EffectTypeSet,
    #[serde(default)]
    pub(crate) inherited: bool,
}

impl GrantedSource {
    pub(crate) fn capture(board: Board<'_>, registry: &Registry, iid: Iid) -> Option<Self> {
        let card = board.live_field_top(registry, iid)?.into_card();
        Some(Self {
            iid: Some(iid),
            types: EffectTypeSet::classify(card.definition().card_type, SourceStanding::OffField),
            inherited: false,
        })
    }
}

/// N8 (BT20-016 Paildramon / BT20-074 Dinobeemon): the categorical KIND of a §15-8-5
/// would-leave, carried on [`Event::WouldLeave`] so a `When::WouldLeave`/`When::WouldLeaveSelf`
/// reactor can gate on it — BT20-016 fires its DNA rescue only on a `Deleted` leave, BT20-074 only on
/// a `ReturnedToHandOrDeck` leave (so neither fires on the other, nor on a `MovedToSecurity` move).
/// Orthogonal to `Event::WouldLeave`'s `battle` flag: an in-battle deletion is
/// `kind == Deleted && battle == true`, so `battle` stays the §14 in-battle distinction while `kind`
/// separates deleted vs bounced vs moved-to-security (which `battle` alone cannot express).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum LeaveKind {
    /// A §4-15 deletion (battle / effect / §17 DP-zero). The default — an old pending `WouldLeave`
    /// predating this field resumes as `Deleted` (the most common leave; cf. `battle`'s default).
    #[default]
    Deleted,
    /// An effect bounce to hand (`Op::ReturnToHand`) or return to deck bottom (`Op::ReturnToDeckBottom`).
    ReturnedToHandOrDeck,
    /// An effect move to the security stack (`Op::FieldToSecurity`).
    MovedToSecurity,
    MovedToBreeding,
    PlacedUnderCard,
    Linked,
}

/// The source of a played card. Tamer materials and tokens have no digivolution source.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlayedFrom {
    Hand,
    Trash,
    Security,
    Deck,
    DigivolutionCards,
}

/// Round 4: what a security-add batch carried ([`Event::CardAddedToSecurity`]).
///
/// §3-7 ("Private; face-down … A face-up card placed here becomes public info."): a card placed
/// in the security stack face down is private information (only the §15-14-5 reveal makes one
/// public), while a FACE-UP placement is public by that same clause. The old
/// `{ face_up: bool, cards: Vec<CardId> }` pair broadcast the ids of a
/// face-down batch to every listener — a card file destructuring `cards` without checking
/// `face_up` had the printed ids of cards nobody may reference. This enum is the same split the
/// round-3 `PlacedUnderTamer` fix made: the compiler forces the match open, and the arm a
/// face-down placement lands in has no ids to hand out.
#[derive(Clone, Debug, PartialEq)]
pub enum SecurityAdd {
    /// Placed FACE UP: public (§3-7 "A face-up card placed here becomes public info."; its
    /// `{Security}` effects are live §15-14-5), so the ids ride the event in placement order
    /// (§4-27: one event for the whole batch).
    FaceUp(Vec<CardId>),
    /// Placed FACE DOWN — the default: §3-1-3-5 "Placement follows the destination area's rules
    /// unless specified (e.g. 'place at bottom of security stack' ⇒ face down)" for the
    /// deck→security / used-Option redirect ops, and §16-6 for ＜Recovery＞ specifically ("Place
    /// the specified number of cards … face-down on top of the security stack"). Private (§3-7),
    /// so only HOW MANY crosses.
    FaceDown { count: usize },
}

impl SecurityAdd {
    /// The one constructor the emit sites use: a runtime facing plus the ids that moved. A
    /// face-down batch keeps only its length — the ids never reach the event.
    pub(in crate::internals) fn placed(face_up: bool, cards: Vec<CardId>) -> Self {
        if face_up {
            SecurityAdd::FaceUp(cards)
        } else {
            SecurityAdd::FaceDown { count: cards.len() }
        }
    }

    /// The public ids, if the batch was face up.
    pub fn face_up_cards(&self) -> Option<&[CardId]> {
        match self {
            SecurityAdd::FaceUp(cards) => Some(cards),
            SecurityAdd::FaceDown { .. } => None,
        }
    }

    /// How many cards the batch added, either way (§3-1-3-2 "Card count per area is public";
    /// §3-7 spreads the stack "so count is visible").
    pub fn count(&self) -> usize {
        match self {
            SecurityAdd::FaceUp(cards) => cards.len(),
            SecurityAdd::FaceDown { count } => *count,
        }
    }
}

/// The serde form of [`SecurityAdd`]: the OLD `{face_up, cards}` pair plus a `count`. Reading the
/// old pair is the paused-save compatibility: a pre-change face-down entry carried its ids, and
/// they are dropped at load (the count survives); a pre-change face-up entry loads unchanged, and
/// a face-up entry written TODAY is the old pair plus a `count` key an old reader ignores (serde
/// skips unknown fields unless `deny_unknown_fields` is set, which `Event` does not). Every field
/// defaults so a pre-N2 save (neither key) still loads.
#[derive(Serialize, Deserialize)]
struct SecurityAddWire {
    #[serde(default)]
    face_up: bool,
    #[serde(default)]
    cards: Vec<CardId>,
    #[serde(default)]
    count: usize,
}

impl Serialize for SecurityAdd {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let wire = match self {
            SecurityAdd::FaceUp(cards) => SecurityAddWire {
                face_up: true,
                cards: cards.clone(),
                count: cards.len(),
            },
            SecurityAdd::FaceDown { count } => SecurityAddWire {
                face_up: false,
                cards: Vec::new(),
                count: *count,
            },
        };
        wire.serialize(s)
    }
}

impl<'de> Deserialize<'de> for SecurityAdd {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let w = SecurityAddWire::deserialize(d)?;
        Ok(if w.face_up {
            SecurityAdd::FaceUp(w.cards)
        } else {
            // An old face-down entry has `cards` and no `count`; a new one the reverse.
            SecurityAdd::FaceDown {
                count: w.count.max(w.cards.len()),
            }
        })
    }
}

/// Levels at the actual stacking boundary, before any later pending effect can change the stack.
/// DNA preserves both sources; a source without a level remains `None`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DigivolutionLevels {
    pub(in crate::internals) before: Vec<Option<u8>>,
    pub(in crate::internals) after: Option<u8>,
}

impl DigivolutionLevels {
    pub fn before(&self) -> impl ExactSizeIterator<Item = crate::CardNumber<u8>> + '_ {
        self.before
            .iter()
            .copied()
            .map(crate::CardNumber::from_option)
    }

    pub fn after(&self) -> crate::CardNumber<u8> {
        crate::CardNumber::from_option(self.after)
    }

    #[cfg(test)]
    pub fn fixture(before: Vec<Option<u8>>, after: Option<u8>) -> Self {
        Self { before, after }
    }
}

/// A field card actually returned to hand; Tokens and Digi-Eggs never enter this collection.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct ReturnedCardData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub owner: Pid,
    pub card: CardId,
    pub facts: Option<CardAtEventData<I>>,
}

pub type ReturnedCard = ReturnedCardData<crate::RuntimeIdentities>;

/// Facts of one completed departure from the battle area.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct DepartureData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub by_player: Option<Pid>,
    pub battle: bool,
    pub kind: LeaveKind,
    pub facts: Option<CardAtEventData<I>>,
}

pub type Departure = DepartureData<crate::RuntimeIdentities>;

/// One declared or completed link, with its host's owner at that time.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct LinkedCardData<I: crate::IdentityFamily> {
    pub host: I::Instance,
    pub owner: Pid,
    pub card: CardId,
}

pub type LinkedCard = LinkedCardData<crate::RuntimeIdentities>;

/// One effect-placed Option actually trashed from the battle area.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct TrashedOptionData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub owner: Pid,
    pub card: CardId,
    pub(in crate::internals) arrival: Option<I::Card>,
}

pub type TrashedOption = TrashedOptionData<crate::RuntimeIdentities>;

/// A battler's identity and effective facts before either participant leaves.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct BattleCounterpartData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub facts: CardAtEventData<I>,
}
pub type BattleCounterpart = BattleCounterpartData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> BattleCounterpartData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<BattleCounterpartData<J>, M::Error> {
        Ok(BattleCounterpartData {
            iid: mapper.instance(self.iid)?,
            facts: self.facts.map_references(mapper)?,
        })
    }
}

/// Facts of one completed deletion, independent of subsequent zone changes.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct DeletionData<I: crate::IdentityFamily> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battle_opponent: Option<BattleCounterpartData<I>>,
    pub by: Option<EventEffectData<I>>,
    pub facts: Option<CardAtEventData<I>>,
    pub iid: I::Instance,
    pub top: CardId,
    pub owner: Pid,
    pub cause: Cause,
    pub had_digivolution: bool,
    pub digivolution_cards: Vec<CardId>,
}

pub type Deletion = DeletionData<crate::RuntimeIdentities>;

/// One actual orientation change, captured after the batch and modifier refresh.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct SuspensionData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub owner: Pid,
    pub by_effect: bool,
    pub facts: CardAtEventData<I>,
}

pub type Suspension = SuspensionData<crate::RuntimeIdentities>;

/// Effective facts at an event, not a replacement for live cost/target reads.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct CardAtEventData<I: crate::IdentityFamily> {
    pub owner: Pid,
    /// Orientation at capture; older events may not have recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspended: Option<bool>,
    pub(in crate::internals) level: Option<u8>,
    pub(in crate::internals) dp: Option<i32>,
    pub(in crate::internals) play_cost: Option<i32>,
    text_families: Vec<TextFamily>,
    pub colors: Vec<Color>,
    pub is_digimon: bool,
    pub is_tamer: bool,
    #[serde(default)]
    pub(in crate::internals) printed_card_type: Option<CardType>,
    pub has_blocker: bool,
    pub(in crate::internals) trashed_under_cards: Vec<I::Card>,
    names: Vec<(String, bool)>,
    name_fragments: Vec<String>,
    traits: Vec<String>,
}

pub type CardAtEvent = CardAtEventData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> CardAtEventData<I> {
    pub fn level(&self) -> crate::CardNumber<u8> {
        crate::CardNumber::from_option(self.level)
    }

    pub fn dp(&self) -> crate::CardNumber<i32> {
        crate::CardNumber::from_option(self.dp)
    }

    pub fn play_cost(&self) -> crate::CardNumber<i32> {
        crate::CardNumber::from_option(self.play_cost)
    }

    pub fn matches_name(&self, query: &crate::NameRef) -> bool {
        query.matches_event(self)
    }

    pub fn matches_trait(&self, query: &crate::TraitRef) -> bool {
        query.matches_event(self)
    }

    pub(in crate::internals) fn has_text_family(&self, family: TextFamily) -> bool {
        self.text_families.contains(&family)
    }

    pub(in crate::internals) fn name_is_for(&self, referrer: &impl CardFacts, name: &str) -> bool {
        let wanted = crate::card_def::name_identity(name, crate::in_collision_family(referrer));
        self.names
            .iter()
            .any(|(n, family)| crate::card_def::name_identity(n, *family) == wanted)
    }

    pub(in crate::internals) fn name_contains(&self, name: &str) -> bool {
        self.names
            .iter()
            .any(|(n, _)| crate::printed_name_contains(n, name))
            || self.name_fragments.iter().any(|n| n.contains(name))
    }

    pub(in crate::internals) fn has_trait(&self, name: &str) -> bool {
        self.traits.iter().any(|n| n == name)
    }

    pub(in crate::internals) fn has_trait_containing(&self, text: &str) -> bool {
        !text.is_empty() && self.traits.iter().any(|name| name.contains(text))
    }
}

impl CardAtEvent {
    #[cfg(test)]
    pub(crate) fn capture(game: &Game, registry: &Registry, iid: Iid) -> Option<Self> {
        Self::capture_on(Board::full(game, game.turn), registry, iid)
    }

    pub(crate) fn capture_on(board: Board<'_>, registry: &Registry, iid: Iid) -> Option<Self> {
        let game = board.game;
        let (owner, ix) = find_instance(game, iid)?;
        let live = FieldCard::at_budget(game, registry, iid, board.budget)?;
        let names: Vec<(String, bool)> = answered_names_in(game, registry, iid, board.budget)
            .into_iter()
            .map(|(name, family)| (name.to_owned(), family))
            .collect();
        let mut name_fragments = Vec::new();
        if name_override_at(game, registry, iid, board.budget).is_none() {
            name_fragments.extend(live.def.also_having.iter().map(|n| (*n).to_owned()));
        }
        if live.gains_low_level_stack_names() {
            let stack = &game.players[owner].battle[ix].stack;
            for def in stack
                .iter()
                .take(stack.len().saturating_sub(1))
                .filter_map(StackCard::face_up)
                .filter_map(|c| registry.get(c))
                .filter(|d| d.level.raw().is_some_and(|lv| lv <= 3))
            {
                name_fragments.extend(def.also_having.iter().map(|n| (*n).to_owned()));
            }
        }
        Some(Self {
            owner,
            suspended: board.instance(iid).map(|instance| instance.suspended()),
            level: live.effective_level().raw(),
            dp: live.dp().raw(),
            play_cost: live.play_cost().raw(),
            text_families: TextFamily::ALL
                .iter()
                .filter(|family| family.matches(&live))
                .copied()
                .collect(),
            colors: board.effective_colors(registry, iid),
            is_digimon: live.is_digimon(),
            is_tamer: live.is_tamer(),
            printed_card_type: Some(live.printed_card_type()),
            has_blocker: live.has_keyword(Property::Blocker),
            trashed_under_cards: Vec::new(),
            names,
            name_fragments,
            traits: live.effective_traits().map(str::to_owned).collect(),
        })
    }

    #[cfg(test)]
    pub(in crate::internals) fn name_is(&self, name: &str) -> bool {
        self.names.iter().any(|(n, _)| n == name)
    }
}

/// The effect that actually caused an event. Donor and executing host are distinct.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct EventEffectData<I: crate::IdentityFamily> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) display_origin: Option<FieldEffectOrigin>,
    #[serde(default)]
    pub(crate) source_iid: Option<I::Instance>,
    /// The causing effect's types survive pending processing and its actor leaving play.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_types: Option<EffectTypeSet>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_ref: Option<EffectRef>,
    pub(crate) source: CardId,
    pub actor: Option<I::Instance>,
    pub actor_facts: Option<CardAtEventData<I>>,
    pub controller: Pid,
    pub granter: Option<Pid>,
}

pub type EventEffect = EventEffectData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> EventEffectData<I> {
    pub fn printed_source_is(&self, number: &str) -> bool {
        self.source == number
    }
}

/// Frozen provenance shared by every under-card placement producer.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct UnderPlacementOriginData<I: crate::IdentityFamily> {
    pub(in crate::internals) effect: Option<EventEffectData<I>>,
    pub(in crate::internals) field_tops: Vec<CardAtEventData<I>>,
}

pub type UnderPlacementOrigin = UnderPlacementOriginData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> UnderPlacementOriginData<I> {
    pub fn by_digimon_effect(&self, controller: Pid) -> bool {
        self.effect.as_ref().is_some_and(|effect| {
            effect.controller == controller
                && effect
                    .source_types
                    .is_some_and(|types| types.contains(EffectType::Digimon))
        })
    }

    pub fn moved_digimon_top_owned_by(&self, owner: Pid) -> bool {
        self.field_tops
            .iter()
            .any(|card| card.owner == owner && card.is_digimon)
    }
}

/// One actual entry; classification and provenance stay fixed after the card moves.
pub use super::sim::{CardPlay, CardPlayData, CardPlayFacts, CardPlayFactsData};

/// A revealed card whose play has been declared but has not yet entered the field.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PlayDeclaration {
    pub player: Pid,
    pub card: CardId,
    pub from_zone: Option<PlayedFrom>,
}

/// Why cards left security in one processing step. Checked cards are already outside
/// security when their later trash/play processing occurs (§13-1-6).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum SecurityRemovalCause {
    Check,
    EffectTrash,
    EffectOtherRemoval,
}

/// Rules observe receipts, while complete saves restore their serialized facts.
pub type LiveEvent<I> =
    EventData<CardPlayData<I>, crate::CardPlacementReceipt<I>, crate::DeckTrashReceipt<I>, I>;
pub type Event = LiveEvent<crate::RuntimeIdentities>;
pub type CardEvent = LiveEvent<crate::CardIdentities>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename = "Event")]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, P: serde::Serialize, M: serde::Serialize, D: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>, P: serde::Deserialize<'de>, M: serde::Deserialize<'de>, D: serde::Deserialize<'de>"
))]
pub enum EventData<
    P,
    M = CardPlacement,
    D = crate::DeckTrashBatch,
    I: crate::IdentityFamily = crate::RuntimeIdentities,
> {
    /// One completed movement batch; facts are not reconstructed from later zone contents.
    CardsPlaced {
        members: Vec<M>,
    },
    WouldSuspendForDigisorption {
        player: Pid,
        iid: I::Instance,
    },
    PhaseStarted(Phase),
    /// M2 (EX3-024 Slayerdramon): `[Start of Opponent's Main Phase]` — the NON-turn
    /// player's Main-phase-start trigger, emitted to the non-turn player only via
    /// `emit_non_turn_player_trigger` at the Breeding→Main transition (right after the turn player's
    /// [`Self::PhaseStarted(Phase::Main)`]). A DISTINCT event (not a re-emit of `PhaseStarted(Main)`)
    /// so a `[Start of Your Main Phase]` box never fires on the opponent's Main (the
    /// `StartOf(Main)` ≠ `StartOfOpponentMainPhase` separation, mirroring the Unsuspend/Main split).
    OpponentMainPhaseStarted,
    /// NEW (EX5-065 Sayo & Koh): `[Start of Opponent's Turn]` — the NON-turn player's
    /// turn-start trigger, emitted to the non-turn player only via `emit_non_turn_player_trigger` at
    /// the Unsuspend-phase start (right after the turn player's [`Self::PhaseStarted(Phase::Unsuspend)`],
    /// before that player unsuspends, §6-2-1-1). A DISTINCT event (not a re-emit of
    /// `PhaseStarted(Unsuspend)`) so a `[Start of Your Turn]` box never fires on the opponent's turn —
    /// the exact mirror of `OpponentMainPhaseStarted` one phase earlier.
    OpponentTurnStarted,
    /// One actual entry, shared with the board's batch notification.
    Played {
        play: Box<P>,
    },
    /// Running a held OnPlay box does not create a play or inherit its materials.
    InvokedOnPlay {
        iid: I::Instance,
    },
    /// An explicitly invoked Security box has no checked card.
    InvokedSecurity {
        iid: I::Instance,
    },
    /// A Main activation has no play event.
    MainActivated {
        iid: Option<I::Instance>,
    },
    /// D: `dna` = this was a §8-2 DNA digivolution (vs a normal/burst/granted §8-1 digivolve).
    /// Lets a `[When Digivolving]` effect branch on "When DNA digivolving …" (ST9-05/11).
    ///
    /// M8 (BT9-075/078/081): `from_trash` = the digivolving card was placed onto the
    /// stack FROM THE TRASH (the `Sim::digivolve_from_trash` / `Op::EffectDigivolveFromTrash` path) rather
    /// than from the hand. Lets a `[When Digivolving]` effect branch on "… OR is digivolving from the
    /// trash". `#[serde(default)]` keeps every paused save predating the field loadable (resume
    /// `false` = the original hand/standard digivolve — the common case).
    /// A4: `by_effect` = this digivolution was EFFECT-driven (the
    /// `Op::EffectDigivolveFromHand/FromTrash/FromSecurity/FromUnderTamer/FromRevealed/*NormalCost` /
    /// ＜Blast Digivolve＞ / `Op::DigivolveThisSecurityCard`-family / granted-DNA /
    /// `Op::SpiritEvolveByEffect` executors), `false` for the player's own `Action::Digivolve`,
    /// player DNA, burst, app-fusion and ＜Arts Digivolve＞. Lets a board trigger (BT25-058/077)
    /// gate "when EFFECTS digivolve any Digimon" / read the just-fired provenance.
    /// `#[serde(default)]` keeps a paused save predating the field loadable (resume `false` —
    /// a normal digivolve, the common case).
    Digivolved {
        source_was_digimon: bool,
        iid: I::Instance,
        dna: bool,
        #[serde(default)]
        from_trash: bool,
        #[serde(default)]
        by_effect: bool,
        /// Absent in old saves and synthetic invocations, which did not perform a digivolution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        levels: Option<DigivolutionLevels>,
    },
    /// M-A: `target` is the **declared** attack target at declaration time (§11-2-7-6 keys
    /// "if attacking XX" triggers on the declared target — before §16-23 `<Raid>` / §12
    /// block re-targeting). Lets a `[When Attacking]` effect branch on "vs a Digimon" vs
    /// "vs the player" (e.g. ST4-04 Palmon).
    Attacking {
        facts: Option<CardAtEventData<I>>,
        iid: I::Instance,
        target: AttackTargetData<I>,
    },
    Blocked {
        iid: I::Instance,
    },
    /// A battle or direct effect actually deleted another Digimon.
    DeletedAnother {
        iid: I::Instance,
        deleted: Vec<I::Instance>,
        cause: Cause,
    },
    /// M-B: `winner` deleted its opponent in a §14 battle and survived (after §16-13
    /// `<Retaliation>`). A self-trigger consumed by `When::WhenWinningBattle` (ST4-11).
    /// N4 (BT2-046 MetalTyrannomon): `loser_top` = the printed card id of the deleted
    /// opponent's TOP, captured BEFORE the battle deletion, so the winner's reactor can read the
    /// loser's level ("deletes a level 6 or higher Digimon"). `#[serde(default)]` keeps a paused
    /// save predating the field loadable (an empty id reads no level → the gate fails closed).
    WonBattle {
        winner: I::Instance,
        #[serde(default)]
        loser_top: CardId,
    },
    /// D1 (Q6282/Q6283/Q6286): `winner` WON a battle at the win DETERMINATION —
    /// the §14-2-1 comparison verdict (strictly higher DP / ＜Iceclad＞ count) or a §13-1-8-3
    /// Security-Digimon battle win. Emitted REGARDLESS of whether the loser's deletion was
    /// actually carried out (a prevented deletion still fires it, Q6286 — unlike
    /// [`Event::WonBattle`], which stays actual-deletion gated for the older "deletes … in
    /// battle" card family), but ONLY while the winner is still on the field (Q6337: a
    /// simultaneous winner deletion, e.g. §16-13 ＜Retaliation＞ or a §14-2-1 tie, never
    /// fires it).
    ///
    /// `loser` names the beaten instance by [`Iid`], NOT by a frozen printed id (round 3).
    /// The sibling [`Event::WonBattle`] may freeze one because its loser is gone by definition
    /// (deleted in battle) — here the loser is routinely still on the field, a prevented deletion
    /// being exactly the case this event exists for (Q6286), and §15-8-2 (persistent effects
    /// overlap and stay live) + Q2080/Q2081 (BT11-043: a rewrite CHANGES the original name, colour
    /// and DP) say a card on the field must be read in its CURRENT state: a printed id answers the
    /// wrong name, colour and DP. `None` for the §13-1-8-3 Security-Digimon battle, whose loser
    /// is a security card with no `Instance` at all — an honest absence rather than an id
    /// nothing can look up.
    ///
    /// `loser` therefore has THREE states a reader must keep apart (round 4; no
    /// production reader exists today — this is for the first one):
    /// - `None`: a §13-1-8-3 Security-Digimon battle (the loser was never an instance);
    /// - `Some(iid)` and `find_instance` finds it: the loser is STILL on the field — its deletion
    ///   was prevented (Q6286), and it must be read live;
    /// - `Some(iid)` and nothing is found: the loser really was deleted. Its printed id is on the
    ///   sibling [`Event::WonBattle::loser_top`], the one event that may freeze it.
    ///
    /// Serde: the field is an `Option`, and serde's missing-field rule already reads an absent
    /// `loser` as `None`; the `#[serde(default)]` is a redundant guard that only bears weight if
    /// the type ever stops being an `Option` (round 4 correction — the round-3 record called the
    /// attribute load-bearing, and lens 1 showed the round-trip test stays green without it).
    BattleWinDetermined {
        winner: I::Instance,
        #[serde(default)]
        loser: Option<I::Instance>,
    },
    Suspended {
        members: Vec<SuspensionData<I>>,
    },
    Unsuspended {
        members: Vec<SuspensionData<I>>,
    },
    /// N3: `owner`'s Digimon `blocker` was just declared a blocker (§12-1-7 block-cost
    /// suspend). Broadcast to every `When::WhenBlocking` listener, which scopes via `owner`
    /// (e.g. ST5-14 Tai Kamiya reacts to "YOU use ＜Blocker＞"). Distinct from the generic
    /// `Event::Suspended` so a non-block suspend never triggers it.
    Blocking {
        blocker: I::Instance,
        owner: Pid,
    },
    /// M1 (EX4-032/033/034): the ＜Alliance＞ (§16-24) suspend cost was just paid — one of
    /// `owner`'s Digimon was suspended AS the Alliance cost. Broadcast to every
    /// `When::WhenAllianceSuspends` listener, which scopes via `owner` ("one of YOUR Digimon").
    /// Distinct from the generic `Event::Suspended` (which also fires here) so a non-Alliance
    /// suspend never triggers it — the mirror of `Event::Blocking`. Emitted by `alliance_pump_once`.
    AllianceSuspended {
        owner: Pid,
    },
    WouldBeDeleted {
        iid: I::Instance,
        cause: Cause,
    },
    /// Completed battle-area departure, delivered after the move.
    LeftBattle {
        members: Vec<DepartureData<I>>,
    },
    /// Before departure; `by_player` names the effect controller, or None for rules/battle.
    WouldLeave {
        iid: I::Instance,
        by_player: Option<Pid>,
        #[serde(default)]
        battle: bool,
        #[serde(default)]
        kind: LeaveKind,
    },
    /// Declarations share one immediate window; own-card effects receive their own member.
    WouldBePlayed {
        members: Vec<PlayDeclaration>,
    },
    /// G6 (BT12-102 Great Maelstrom): the player is about to USE `card` as an Option (§9-1).
    /// The §9-1 mirror of [`Event::WouldBePlayed`]; the to-be-used card has no field instance, so its
    /// own off-field `When::WouldBeUsed` box (`iid: None`) responds, scoping via `player`/`card`.
    /// B2 (BT25-049/090): battle-area `When::WouldBeUsed` responders (Top + Inherited +
    /// installed, via the standard broadcast sweep) respond too — the M6 `WouldBePlayed` board pool
    /// applied to a use; each `run` scopes own-side via `player == controller` and gates on the used
    /// `card`'s def. Polled ONLY by the option-USE site (`Sim::poll_would_be_used`).
    WouldBeUsed {
        player: Pid,
        card: CardId,
    },
    /// §10-1-2-3: all links declared by this processing share an immediate window.
    WouldLink {
        members: Vec<LinkedCardData<I>>,
    },
    /// Self notifications contain their own member; board observers receive the complete set.
    Deleted {
        members: Vec<DeletionData<I>>,
    },
    TurnEnded,
    /// N2: the turn ended, dispatched to the NON-turn player as `[End of Opponent's Turn]`
    /// (§6-6). Emitted alongside `TurnEnded`; see `Sim::advance_phase`.
    OpponentTurnEnded,
    /// All cards that entered in the same play processing, including dual identities.
    CardsPlayed {
        members: Vec<P>,
    },
    /// A4 (BT13-007 King Drasil_7D6 inherited): an OPTION instance `iid` (owned by `owner`)
    /// just entered the battle area (a ＜Delay＞ place / `Op::PlaceThisOptionInBattle` / a
    /// place-from-trash). Broadcast to every `When::OptionPlacedInBattle` listener (`subject` is
    /// `None`); the `run` scopes via the placed Option's trait ([Royal Knight]) and `owner` ("your"
    /// Option). Emitted ONCE per Option entering the battle area at the single
    /// `Sim::enter_option_in_battle` choke (the ONLY place an Option becomes a battle instance).
    OptionPlacedInBattle {
        iid: I::Instance,
        owner: Pid,
    },
    /// One simultaneous Option disposal; trash-side self effects follow the exact arrivals.
    OptionTrashedFromBattle {
        members: Vec<TrashedOptionData<I>>,
    },
    /// M3 (BT5-056 Rafflesimon): one of `owner`'s Digimon just ACTIVATED ＜Digi-Burst＞
    /// (§16-14). Broadcast to every `When::WhenDigiBurstActivated` listener (`subject` is `None`); the
    /// `run` scopes "your Digimon" via `owner`. Emitted ONCE per activation at the single choke (the
    /// `Op::TrashChosenDigivolution { digiburst: true }` handler — one such op = one activation), so
    /// it carries no card id (the activation itself, not a per-trashed-card fact — that is the
    /// separate `TrashedAsDigiBurstCost`).
    DigiBurstActivated {
        owner: Pid,
    },
    /// M4 (BT4-008/021/052/064/077): the card `card` (owned by `owner`) was just trashed
    /// as a ＜Digi-Burst＞ COST (§16-14). Dispatched ONLY to that just-trashed card's own inherited
    /// `When::TrashedAsDigiBurstCost` reactor (via [`crate::Sim::enqueue_digiburst_trash_triggers`],
    /// scanning the trashed cards themselves — never a field instance), enqueued as PENDING so the
    /// Digi-Burst effect resolves first (Q1155). The reactor's `run` reads `card`/`owner` to return
    /// that exact card from the trash to the hand.
    TrashedAsDigiBurstCost {
        owner: Pid,
        card: CardId,
    },
    /// An effect placed cards under a host, regardless of their source zone.
    UnderPlaced {
        host: I::Instance,
        by: Pid,
        /// The causing effect and the field tops actually moved by this placement.
        #[serde(default)]
        origin: UnderPlacementOriginData<I>,
        /// N3 (BT17-003/006/090): whether the card just placed under `host` is a TAMER.
        /// Lets a card scope "when an effect places a **Tamer** card in this Digimon's digivolution
        /// cards" (the egg evolutions BT17-003/006) vs the generic ST13 "a digivolution card is
        /// placed under this Digimon". The producers are ＜Mind Link＞ (`Op::MindLink`, a Tamer →
        /// Digimon's bottom) and "place 1 Tamer from hand/trash as bottom digivolution card". Set at
        /// the single `Sim::emit_under_placed_typed` choke from the placed card's `card_type`.
        /// `#[serde(default)]` keeps a paused save predating the field loadable (resumes `false` — a
        /// non-Tamer under-card, the common ST13 case).
        #[serde(default)]
        tamer: bool,
        /// G1 (BT22-001/004/043/044/054): the card id(s) just placed under `host` by the
        /// effect. Lets a SELF-reactor gate on the placed card's TRAIT / card-type — "when effects
        /// place Digimon cards with the [CS]/[Aqua]/[Sea Animal] trait in this Digimon's digivolution
        /// cards". Threaded from EVERY place-under choke (the exact card(s) each op added to the
        /// stack). `#[serde(default)]` keeps a pre-field paused save loadable (resumes empty).
        #[serde(default)]
        placed: Vec<CardId>,
        /// How many FACE-DOWN cards the same placement added — never in `placed`, because a
        /// face-down card under another has no card information (§4-7-9). "When face-down cards
        /// are placed" reads this, not `placed.is_empty()`: one ＜Material Save＞ can move a
        /// face-up and a face-down card together. `#[serde(default)]` for older paused saves.
        #[serde(default)]
        face_down: usize,
        /// G2 (BT22-006): `true` ONLY when the placement was
        /// [`crate::Op::PlaceOwnTopStackAsBottomDigivolution`] — `host` cycled its OWN top stacked
        /// card to its OWN bottom digivolution card. Lets BT22-006's self-reactor scope EXACTLY "when
        /// effects place this Digimon's top stacked card as its bottom digivolution card" (a distinct
        /// event from a generic under-placement of an external card, which leaves this `false`).
        /// `#[serde(default)]` = `false` for every other placement / a pre-field paused save.
        #[serde(default)]
        self_cycle: bool,
    },
    /// Owners whose security stacks decreased in one processing step.
    SecurityRemoved {
        players: Vec<Pid>,
        cause: SecurityRemovalCause,
    },
    /// Actual additions in one processing step, aggregated once per owner.
    CardAddedToSecurity {
        members: Vec<(Pid, SecurityAdd)>,
    },
    /// NEW-11 (EX11-004 Kapurimon Q5789): a FACE-DOWN security card of `player` was just
    /// FLIPPED face up (`Op::FlipSecurityFaceUp`). Distinct from [`Self::CardAddedToSecurity`]: Q5788
    /// (EX11-003 "placed") does NOT fire on a flip, while Q5789 (EX11-004 "added") DOES — so a flip is
    /// its OWN broadcast event, reacted to ONLY by the "added ... face up" family (EX11-004), never the
    /// "placed" family. Broadcast (the `run` scopes via `player`).
    SecurityFlippedFaceUp {
        player: Pid,
    },
    /// M1 (ST14 Beelzemon trash-mill): one or more cards were trashed from `player`'s deck
    /// (§4-16 deck→trash). The trash count a `run` needs is read live from `ctx.game`, so the
    /// event itself only carries `player`. Dispatched by `Sim::enqueue_deck_trashed_triggers`
    /// (which also takes the just-trashed card list for the `ActiveAt::Deck` self-reactors),
    /// never by `emit_trigger`. Emitted only by the deck→trash transition (`Op::TrashTopDeck`).
    DeckTrashed {
        by: Option<EventEffectData<I>>,
        player: Pid,
    },
    /// A0 (ST15): the attack by `attacker` had its target SWITCHED (§11-2-7-2/3) — the V5
    /// `Op::SwitchAttackTarget` effect switch (ST18-14), the ＜Raid＞ §16-23 re-target, or the
    /// §12-1-1 block switch. Broadcast to every `When::TargetSwitched` listener (`subject` is
    /// `None`); the `run` scopes via its carrying instance. Emitted only from the three real
    /// target-mutation sites in `Sim::attack`, never the initial declaration.
    TargetSwitched {
        attacker: I::Instance,
    },
    /// A1 (ST16 friendship trash-mill): one of `player`'s effects trashed at least one card from
    /// `player`'s hand (§4-16-2). Broadcast to every `When::HandTrashedByEffect` listener on
    /// `player`'s board (`subject` is `None`); the `run` scopes via its carrying instance. Per
    /// §4-27 / §15-5-2 a single batch trash fires it ONCE. Dispatched by
    /// `Sim::enqueue_hand_trashed_triggers`, never `emit_trigger`; emitted only by the hand→trash
    /// transition (`Op::TrashFromHand`).
    ///
    /// M2 (BT24-007): `cards` = the ids of the cards THIS batch trashed (§4-27 batch
    /// identity), so a "you may play 1 OF THEM" reactor can locate the just-trashed cards in the
    /// trash instead of mis-scanning older residents. `#[serde(default)]` keeps a pre-field paused
    /// save loadable (resume with an empty batch — the reactor then finds no candidate, a no-op).
    HandTrashedByEffect {
        player: Pid,
        #[serde(default)]
        cards: Vec<CardId>,
    },
    /// M10 (BT7-029/087): one of `player`'s EFFECTS just added ≥1 card to `player`'s hand
    /// (§-rule "an effect adds a card to your hand"). The mirror of [`Event::HandTrashedByEffect`]:
    /// broadcast (`subject` is `None`) to every [`When::CardAddedToHand`] reactor on `player`'s
    /// field; the `run` scopes via its carrying instance / `[Once Per Turn]`. Per §4-27 / §15-5-2 a
    /// single op adding a batch of cards fires it ONCE. Dispatched by
    /// `Sim::enqueue_card_added_to_hand_triggers`, never `emit_trigger`; emitted only at the
    /// EFFECT-driven hand-add op chokes (an `Op::Draw`/`MoveToHand`/`ReturnToHand`/reveal-to-hand
    /// whose `source` is `Some`), never by the rule turn-draw / §8-1-3 digivolve draw / mulligan.
    /// Enqueued as PENDING (§15-8-3), resolved at the next §15-4 stable point.
    ///
    /// M8 (BT10-077 MadLeomon): `count` = how many cards THIS one effect added to `player`'s
    /// hand (the §4-27 batch size). BT7 own-side reactors ([`When::CardAddedToHand`]) ignore it; the
    /// opponent-side reactor ([`When::OpponentCardAddedToHand`]) reads it to trash "that many" cards.
    /// `#[serde(default)]` keeps a pre-M8 paused save (no `count`) loadable (resume `count = 0`).
    CardAddedToHand {
        player: Pid,
        #[serde(default)]
        count: usize,
    },
    /// One actual field-to-hand return, with every simultaneous member's frozen facts.
    CardReturnedToHand {
        members: Vec<ReturnedCardData<I>>,
    },
    /// N4 (ST22-01/06): `player` just USED the Option card `card` (§9-1 — declared, paid, its
    /// `[Main]` resolved). Broadcast to every `When::WhenOptionUsed` listener (the `run` scopes
    /// via `player` / the used `card`'s def). Emitted ONLY by the single option-use core
    /// (`Sim::use_option_card`), which both the `Action::UseOption` path and every effect-driven
    /// use (`Op::UseOptionFree`) share — never by a `[Security]` Option resolution or a ＜Delay＞
    /// `ActivateMain` (§4-22: activating an Option's effects without using it).
    OptionUsed {
        player: Pid,
        card: CardId,
        facts: crate::OptionUseFacts,
    },
    /// N1 (ST22-02/03): the Digimon `iid` (owned by `owner`) just MOVED from the breeding area to
    /// the battle area (§4-17-1, the §6-4 breeding-phase move). The event drives TWO dispatches off
    /// the one move:
    /// * the SELF-trigger `When::WhenMoving` (`[When Moving]`, Appendix A) — `subject() == iid`, so
    ///   only the moved Digimon's own box fires (ST22-02/03), via the standard responder sweep, AND
    /// * M2 (BT5-044 Sakuyamon): the BROADCAST `When::WhenDigimonMovesToBattle` — a card in
    ///   play reacts to ANOTHER instance's (incl. the OPPONENT's, Q1328) breeding→battle move,
    ///   delivered by the bespoke [`crate::Sim::enqueue_moved_observers`] sweep over OTHER instances.
    ///   The `run` scopes via `owner`. `subject()` stays `iid` (so the self half is unchanged); the
    ///   broadcast half rides its own sweep, never the subject-keyed responder scan.
    ///
    /// Emitted at BOTH move sites: `Sim::move_breeding_to_battle` (the §6-4 breeding-phase move AND
    /// the BT1-089 `Op::MoveBreedingToBattle` effect). `#[serde(default)]` keeps a paused save with
    /// an `Event::MovedToBattle` predating the `owner` field loadable (resumes as `owner = 0`; the
    /// window is one in-flight action, accepted).
    MovedToBattle {
        iid: I::Instance,
        #[serde(default)]
        owner: Pid,
    },
    /// (BT17-093 Tai & Kari): a Digi-Egg was just HATCHED into `player`'s breeding
    /// area (§6-4, EggDeck→Breeding). Broadcast to every [`When::WhenHatched`] listener (`subject` is
    /// `None`); the `run` scopes "your breeding area" via `player`. Emitted ONCE per successful hatch
    /// at the single hatch choke (`Sim::try_hatch`). Distinct from `Event::MovedToBattle` (the §6-4
    /// Breeding→Battle promotion, a different step).
    Hatched {
        player: Pid,
    },
    /// Just-linked self effects receive their member; host/board effects receive the whole set.
    Linked {
        members: Vec<LinkedCardData<I>>,
    },
    /// NEW-1 (EX10 Appmon): ≥1 of `host`'s link cards (owned by `owner`) were trashed to
    /// the trash pile by an EFFECT — the reactive "when effects trash link cards" trigger. Emitted
    /// ONCE per trashing op from the [`crate::Op::TrashLinks`]/[`crate::Op::TrashLinkAt`] choke (the
    /// only effect-driven link→trash paths; the §17-1-3-2-5 excess-link trim removes links directly,
    /// and a link-swap never routes a link to the trash — so neither false-fires, matching
    /// Q5088/Q5124/Q5188/Q5172 "does NOT trigger on a link-swap"). A SELF-trigger (subject = `host`,
    /// scanned Top + Inherited) consumed by [`When::LinkCardsTrashed`] (EX10-030/043/073 + EX10-001
    /// inherited); the owner-board half (EX10-062 Yujin Ozora Tamer / EX10-070 God Grade Unleashed
    /// Option, [`When::AnyLinkCardsTrashed`]) rides the bespoke `enqueue_link_cards_trashed_observers`
    /// sweep. Enqueued PENDING via `emit_trigger` (§15-8-3).
    LinkCardsTrashed {
        host: I::Instance,
        owner: Pid,
    },
    /// A10 (ST17-08 MegaGargomon): §11-6 end-of-attack timing — emitted after an attack **by**
    /// `attacker` (the per-glossary "after an attack by the card"). A SELF-trigger (subject =
    /// `attacker`, scanned Top + Inherited) so only the attacker's `[End of Attack]` effects fire,
    /// and only if it is still on the field (the emit site gates on survival, per "not if it lost /
    /// left play during the attack"). Emitted once at the tail of `Sim::attack`.
    AttackEnded {
        attacker: I::Instance,
    },
    /// A2 (ST23): a face-down card stored under the Tamer `tamer` (owned by `player`) was
    /// trashed by [`crate::Op::TrashUnderTamerFacedownBottom`] — the "by trashing the bottom
    /// face-down card stored under your Tamer" cost economy. A SELF-trigger (subject = the
    /// Tamer, scanned Top + Inherited) consumed by `When::UnderTamerTrashed`; a listener on a
    /// DIFFERENT Tamer never sees it. Emitted ONLY by that op: the §4-7-8 leave-dump
    /// (`Sim::remove_battle_instance`) does NOT emit it — the Tamer is gone, there is no
    /// instance left to react. Enqueued as PENDING via `emit_trigger` (§15-8-3: the cost is
    /// usually paid mid-resolution of a digivolve/attack settle, so the reactor resolves at
    /// the next §15-4 stable point, never synchronously).
    UnderTamerTrashed {
        tamer: I::Instance,
        player: Pid,
    },
    /// One simultaneous placement under this Tamer (§15-5-2).
    /// Face-down cards have no referenceable identity (§4-7-9).
    PlacedUnderTamer {
        tamer: I::Instance,
        player: Pid,
        cards: Vec<CardId>,
        face_down: usize,
    },
    /// An immediate digivolution window after revealing the incoming card, before payment
    /// and stacking. A source's own responder uses its `iid` as subject; ordinary field and
    /// incoming responders run once with the complete field-source list available.
    /// Hand/Trash DNA keeps both original sources alive throughout this window.
    /// Defaults preserve snapshots created before DNA/source-list support.
    WouldDigivolve {
        iid: I::Instance,
        into: CardId,
        #[serde(
            default,
            alias = "from_trash",
            deserialize_with = "deserialize_digivolve_origin"
        )]
        origin: DigivolveOrigin,
        /// Sources read as Digimon by this declaration, including its chosen treat-as route.
        #[serde(default)]
        digimon_sources: Vec<I::Instance>,
        #[serde(default)]
        source_treatments: Vec<DigivolveSourceTreatmentData<I>>,
        /// All field sources of this one digivolution; `iid` remains this responder's subject.
        #[serde(default)]
        sources: Vec<I::Instance>,
        #[serde(default)]
        dna: bool,
    },
    /// All attempted departures in one processing, captured before immediate reactions.
    WouldLeaveBoard {
        members: Vec<DepartureData<I>>,
    },
    /// One effect-trash batch; each original host appears once with its pre-trash facts.
    DigivolutionCardTrashed {
        hosts: Vec<(I::Instance, CardAtEventData<I>)>,
    },
    /// N4 (BT21-094 Armor Digivolution): the ACTIVE TOP card `card` of a Digimon owned by
    /// `owner` was just trashed by [`crate::Op::TrashTopOfStack`] (BT21-085/088 trash "the top stacked
    /// card of 1 of your [Armor Form] Digimon"). DISTINCT from [`Self::DigivolutionCardTrashed`]
    /// (a §4-3-2 UNDER-card peel): this is the active TOP card itself (the form), which de-forms the
    /// Digimon to the card beneath (or deletes it when it was a lone card). A BROADCAST-shaped event
    /// dispatched ONLY by the bespoke `Sim::enqueue_top_card_trashed_observers` sweep over the OWNER's
    /// board (never `emit_trigger`); the `run` reads `card` to gate "the trashed card had [Armor Form]"
    /// (the host has already de-formed, so the qualifier must come from the trashed card identity).
    TopCardTrashed {
        owner: Pid,
        card: CardId,
    },
    /// A card explicitly trashed from a Digimon's digivolution cards by an effect.
    /// §4-7-8 / Q1037: leaving-top residue does not emit this event.
    ThisDigivolutionCardTrashed {
        by: Option<EventEffectData<I>>,
        owner: Pid,
        card: CardId,
        source_host: CardAtEventData<I>,
    },
    /// M2 (BT10-009/013/024/066/111): `iid` (owned by `owner`) is about to be DELETED —
    /// emitted by `Sim::delete` BEFORE the stack scatters, so a self-reaction (＜Material Save N＞ /
    /// DarkKnightmon's return-and-play) can still read its OWN about-to-leave digivolution stack. A
    /// SELF-trigger (subject = `iid`, scanned Top + Inherited) consumed by `When::WouldBeDeletedSelf`;
    /// its `Outcome::Sequence` are applied THEN the deletion proceeds (it never prevents the leave).
    WouldBeDeletedSelf {
        iid: I::Instance,
        owner: Pid,
        /// (BT17-050 Parasitemon): the deletion's CAUSE — `Cause::Effect` for an
        /// effect deletion, `Cause::Battle` for a §14/§13 battle loss, `Cause::DpZero` for a §17
        /// DP→0 rule check. Lets a self-reaction scope "when an opponent's EFFECT would delete this
        /// Digimon" precisely (§15-8-5). `#[serde(default)]` keeps a paused save predating this field
        /// loadable (resumes as `Cause::Effect`, the original implicit cause).
        #[serde(default = "default_cause_effect")]
        cause: Cause,
        /// Whose effect is causing the deletion (`Some(p)` for an effect deletion,
        /// `None` for a battle/rule/DpZero leave) — the `delete()`-threaded `by_player`. With `cause`,
        /// a self-reaction can scope "by an OPPONENT's effect" (`by_player == Some(opponent)`).
        /// `#[serde(default)]` keeps a paused save loadable (resumes as `None`).
        #[serde(default)]
        by_player: Option<Pid>,
    },
    /// An identified, still-hidden deck batch before any member is moved.
    WouldTrashDeck {
        batch: D,
        by: Option<EventEffectData<I>>,
    },
    /// One simultaneous digivolution-card trash; a redirect replaces the whole processing (Q2004).
    WouldTrashDigivolution {
        targets: Vec<I::Instance>,
        shape: TrashDigivolutionShape,
    },
    /// M3 (BT11-065 Snatchmon): the §4-3-2 digivolution card `card` was just returned from
    /// `host`'s digivolution cards to the BOTTOM of `owner`'s deck (`host == owner` always — a card
    /// returns to ITS owner's deck, and a Digimon's under-cards are its owner's). A SELF trigger
    /// keyed to `host` (the Digimon whose under-card left reacts — Snatchmon's own inherited box),
    /// consumed by [`When::DigivolutionCardReturnedToDeckBottom`]; a listener on another Digimon never
    /// fires. Carries `card` so the reactor gates "[Vemmon] in name". Emitted ONCE PER returned card
    /// at the single choke `Sim::return_digivolution_cards_to_deck_bottom` (`iid: Some(host)`).
    DigivolutionCardReturnedToDeckBottom {
        host: I::Instance,
        owner: Pid,
        card: Option<CardId>,
    },
    /// M4 (BT11-088 Bagramon): the Digimon `digimon` (owned by `owner`) either DIGIVOLVED
    /// or had cards added to its digivolution cards by an effect — the combined carrier for
    /// [`When::WhenOpponentDigivolvesOrStackAdded`]. BROADCAST-shaped (`subject` is `None`):
    /// dispatched ONLY by the bespoke sweep `Sim::enqueue_opponent_digivolve_or_stack_add_observers`
    /// over the OPPONENT-of-`owner`'s board (Bagramon, the observer) — never via the subject-keyed
    /// `emit_trigger` (so it does not widen `Event::Digivolved`/`UnderPlaced`). The `run` scopes "an
    /// OPPONENT's Digimon" by reading `owner` (the reactor matches when `owner != controller`).
    OpponentDigivolvedOrStackAddedTo {
        digimon: I::Instance,
        owner: Pid,
    },
    /// N2 (BT12-088 Takuya Kanbara): the checking Digimon `attacker` (owned by `owner`)
    /// performed a §13 security check on its opponent. A SELF-trigger keyed to the CHECKER (subject
    /// = `attacker`, so only the checker's own `When::SecurityChecked` effects fire). Emitted ONCE
    /// per `Sim::security_check` invocation (Q2222 — after the checked cards' [Security] effects, at
    /// the §13-1-8-3 boundary). `owner` is carried for symmetry with the other self-trigger events
    /// (the `run` self-scopes via `attacker`).
    ///
    /// N6 (BT20-005/052/055): `face_up` = AT LEAST ONE of the cards this check looks at was
    /// ALREADY face up at check time (peeked from the top `count` of the defender's security BEFORE
    /// any card is popped — the §3-1-3 "checks face-up security cards" reading). A card whose own
    /// `When::SecurityChecked` reactor is worded "when this checks FACE-UP security cards" (BT20-005
    /// Kapurimon) gates on `face_up` in its `run`; the BT12-088 reactor ignores it. `face_up` also
    /// drives the N6 board broadcast [`When::WhenYouCheckFaceUpSecurity`]
    /// ([`crate::Sim::enqueue_security_checked_observers`]). `#[serde(default)]` keeps a paused save
    /// predating this field loadable (an old pending `SecurityChecked` resumes as `face_up = false`).
    SecurityChecked {
        attacker: I::Instance,
        owner: Pid,
        #[serde(default)]
        face_up: bool,
    },
    /// NEW-1 (EX5-053 Baihumon): a carrier for the OWNER-side security-check reaction —
    /// `owner`'s security was just checked and the revealed `card` popped (still in check limbo).
    /// Read only by [`When::WhenOwnSecurityChecked`] reactors via the synchronous
    /// [`crate::Sim::poll_own_security_check_reactors`] sweep (never routed through `emit_trigger` /
    /// `collect_responders`), so it is a pure carrier — the reactor gates on the revealed `card`'s
    /// traits + type.
    OwnSecurityCardChecked {
        owner: Pid,
        card: CardId,
    },
}

/// M7: the SHAPE of a "trash digivolution cards" effect — what the engine must
/// reproduce on a [`When::WouldTrashDigivolution`] responder's OWN stack when it redirects the
/// trash (Q2003/2004/2005/2006). One variant per trash-digivolution OP, carried on
/// [`Event::WouldTrashDigivolution`] and threaded into the redirect application so the redirected
/// trash preserves the original op's discipline.
///
/// There is deliberately NO ＜De-Digivolve＞ variant. Q4563 rules that a peel removes
/// the cards 「上に重ねられている」 while an effect that trashes digivolution cards removes the
/// ones 「下に重ねられている」, so `Op::DeDigivolve` is outside the category this replacement
/// (Q2002) applies to and never reaches the poll.
///
/// A Q2006 "by trashing N of
/// its digivolution cards" COST is issued at the op level as a [`Self::Bottom`]/[`Self::Choose`]
/// trash (the ISSUING card's own `run` decides whether its "by" cost was met BEFORE emitting the
/// op). When the redirect moves that trash to the responder, the issuing card's cost-met check was
/// made against the ORIGINAL target, not the responder — so a "by trashing N" benefit can desync
/// from the responder's actual stack size. The op-level shapes below ARE reproduced faithfully;
/// the cross-effect "cost-met ⇒ benefit re-evaluation against the responder" is the narrowed part.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TrashDigivolutionShape {
    /// `Op::TrashBottomDigivolution { count }` — the `count` bottom (oldest) under-cards, with
    /// the declaration the original op carried (ruling 92: the replacement copies what the
    /// effect asked for, judged by the same rule).
    Bottom(Declared),
    /// `Op::TrashTopDigivolution { count }` — the `count` top (newest) under-cards (keep the active top).
    Top(u8),
    /// `Op::TrashDigivolutionAt` / `Op::TrashChosenDigivolution` / "choose N of its digivolution
    /// cards and trash them" — the activating player chooses up to `count` under-cards (Q2005:
    /// chooser = the activating player). routes every 「選んで」 printing here, ＜Digi-Burst＞
    /// included (it used to arrive as [`Self::Bottom`], which made the responder reproduce a
    /// positional trash for a choice-worded effect).
    Choose(Declared),
}

impl<I: crate::IdentityFamily>
    EventData<CardPlayData<I>, crate::CardPlacementReceipt<I>, crate::DeckTrashReceipt<I>, I>
{
    pub fn security_added_to(&self, player: Pid) -> Option<&SecurityAdd> {
        match self {
            Self::CardAddedToSecurity { members } => members
                .iter()
                .find_map(|(owner, added)| (*owner == player).then_some(added)),
            _ => None,
        }
    }

    pub fn single_play_from(&self, source: PlayedFrom) -> Option<(&Pid, &CardId)> {
        let Self::WouldBePlayed { members } = self else {
            return None;
        };
        match members.as_slice() {
            [member] if member.from_zone == Some(source) => Some((&member.player, &member.card)),
            _ => None,
        }
    }

    pub fn single_play(&self) -> Option<(&Pid, &CardId)> {
        match self {
            Self::WouldBePlayed { members } => match members.as_slice() {
                [member] => Some((&member.player, &member.card)),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn plays(&self) -> &[CardPlayData<I>] {
        match self {
            Self::CardsPlayed { members, .. } => members,
            _ => &[],
        }
    }

    pub fn digimon_plays(&self) -> impl Iterator<Item = &CardPlayData<I>> {
        self.plays().iter().filter(|play| play.is_digimon)
    }

    pub fn effect_plays(&self) -> impl Iterator<Item = &CardPlayData<I>> {
        self.digimon_plays().filter(|play| play.by_effect)
    }

    pub fn tamer_plays(&self) -> impl Iterator<Item = &CardPlayData<I>> {
        self.plays().iter().filter(|play| play.is_tamer)
    }

    pub(crate) fn play_timings(&self) -> impl Iterator<Item = When> {
        [
            (self.digimon_plays().next().is_some(), When::WhenPlayed),
            (
                self.effect_plays().next().is_some(),
                When::WhenPlayedByEffect,
            ),
            (self.tamer_plays().next().is_some(), When::WhenTamerPlayed),
        ]
        .into_iter()
        .filter_map(|(present, timing)| present.then_some(timing))
    }

    pub fn placements(&self) -> &[crate::CardPlacementReceipt<I>] {
        match self {
            Self::CardsPlaced { members } => members,
            _ => &[],
        }
    }

    pub fn tamer_stored_trashes(&self) -> impl Iterator<Item = (I::Instance, Pid)> + '_ {
        self.placements()
            .iter()
            .filter_map(crate::CardPlacementReceipt::<I>::trashed_under_tamer)
            .chain(match self {
                Self::UnderTamerTrashed { tamer, player } => Some((tamer.clone(), *player)),
                _ => None,
            })
    }

    pub(crate) fn placement_timings(&self) -> Vec<(When, Option<I::Instance>)> {
        let mut timings = vec![(When::CardPlacedInZone, None)];
        for member in self.placements() {
            if matches!(member.to(), crate::PlacementZoneData::Deck(_)) {
                if !member.deemed() {
                    timings.push((When::DeckIncreased, None));
                }
                if matches!(member.from(), crate::PlacementZoneData::Trash(_)) {
                    timings.push((When::TrashToDeck, None));
                }
            }
            if let Some((host, _)) = member.trashed_under_tamer() {
                timings.push((When::AnyUnderTamerTrashed, None));
                timings.push((When::UnderTamerTrashed, Some(host)));
            }
        }
        let mut unique = Vec::new();
        for timing in timings {
            if !unique.contains(&timing) {
                unique.push(timing);
            }
        }
        unique
    }

    pub(crate) fn matches_effect(&self, when: When) -> bool {
        if matches!(self, Self::CardsPlaced { .. }) {
            return self
                .placement_timings()
                .into_iter()
                .any(|(timing, _)| when.responds_to(timing));
        }
        if matches!(self, Self::CardsPlayed { .. }) {
            self.play_timings().any(|timing| when.responds_to(timing))
        } else {
            when.responds_to(self.matches())
        }
    }

    pub fn deletions(&self) -> &[DeletionData<I>] {
        match self {
            Self::Deleted { members } => members,
            _ => &[],
        }
    }

    /// A self-deletion notification has exactly one subject; never select a batch representative.
    pub fn single_deletion(&self) -> Option<&DeletionData<I>> {
        match self.deletions() {
            [member] => Some(member),
            _ => None,
        }
    }

    pub fn deleted_facts(&self) -> Option<&CardAtEventData<I>> {
        match self {
            Self::Deleted { members } => match members.as_slice() {
                [member] => member.facts.as_ref(),
                _ => None,
            },
            _ => None,
        }
    }

    /// Actual materials for this DigiXros play, absent for other events or legacy play receipts.
    pub fn digixros_material_count(&self) -> Option<usize> {
        match self {
            Self::Played { play, .. } => play.material_count,
            _ => None,
        }
    }

    /// The [`When`] an effect must declare to react to this event.
    pub(crate) fn matches(&self) -> When {
        match self {
            Self::CardsPlaced { .. } => When::CardPlacedInZone,
            Self::PhaseStarted(p) => When::StartOf(*p),
            Self::OpponentMainPhaseStarted => When::StartOfOpponentMainPhase,
            Self::OpponentTurnStarted => When::StartOfOpponentTurn,
            Self::Played { .. } | Self::InvokedOnPlay { .. } => When::OnPlay,
            Self::InvokedSecurity { .. } => When::Security,
            Self::MainActivated { .. } => When::Main,
            Self::Digivolved { .. } => When::WhenDigivolving,
            Self::Attacking { .. } => When::WhenAttacking,
            Self::Blocked { .. } => When::WhenBlocked,
            Self::WonBattle { .. } => When::WhenWinningBattle,
            Self::DeletedAnother { .. } => When::WhenDeletesDigimon,
            Self::BattleWinDetermined { .. } => When::WhenBattleWinDetermined,
            Self::Suspended { .. } => When::WhenSuspended,
            Self::AllianceSuspended { .. } => When::WhenAllianceSuspends,
            Self::Unsuspended { .. } => When::WhenUnsuspended,
            Self::WouldBeDeleted { .. } => When::WouldBeDeleted,
            Self::WouldLeave { .. } => When::WouldLeave,
            Self::LeftBattle { .. } => When::AnyLeftBattle,
            Self::WouldBePlayed { .. } => When::WouldBePlayed,
            Self::WouldBeUsed { .. } => When::WouldBeUsed,
            Self::WouldLink { .. } => When::WouldLink,
            Self::Deleted { .. } => When::OnDeletion,
            Self::TurnEnded => When::EndOfTurn,
            Self::OpponentTurnEnded => When::EndOfOpponentTurn,
            Self::Blocking { .. } => When::WhenBlocking,
            Self::CardsPlayed { .. } => When::WhenAnyCardPlayed,
            Self::OptionPlacedInBattle { .. } => When::OptionPlacedInBattle,
            Self::OptionTrashedFromBattle { .. } => When::OptionTrashedFromBattle,
            Self::DigiBurstActivated { .. } => When::WhenDigiBurstActivated,
            Self::TrashedAsDigiBurstCost { .. } => When::TrashedAsDigiBurstCost,
            Self::UnderPlaced { .. } => When::WhenUnderPlaced,
            Self::SecurityRemoved { .. } => When::WhenSecurityRemoved,
            Self::CardAddedToSecurity { .. } => When::CardAddedToSecurity,
            Self::SecurityFlippedFaceUp { .. } => When::WhenSecurityFlippedFaceUp,
            Self::DeckTrashed { .. } => When::WhenTrashedFromDeck,
            Self::TargetSwitched { .. } => When::TargetSwitched,
            Self::HandTrashedByEffect { .. } => When::HandTrashedByEffect,
            Self::CardAddedToHand { .. } => When::CardAddedToHand,
            Self::CardReturnedToHand { .. } => When::WhenCardReturnedToHand,
            Self::AttackEnded { .. } => When::EndOfAttack,
            Self::OptionUsed { .. } => When::WhenOptionUsed,
            // The self half's canonical `When` (the M2 broadcast half is matched by the bespoke
            // `enqueue_moved_observers` sweep, not `matches`).
            Self::MovedToBattle { .. } => When::WhenMoving,
            Self::Hatched { .. } => When::WhenHatched,
            Self::Linked { .. } => When::WhenLinking,
            // NEW-1: the self/host half; the owner-board `When::AnyLinkCardsTrashed` half is matched
            // by the bespoke `enqueue_link_cards_trashed_observers` sweep, not `matches`.
            Self::LinkCardsTrashed { .. } => When::LinkCardsTrashed,
            Self::UnderTamerTrashed { .. } => When::UnderTamerTrashed,
            Self::PlacedUnderTamer { .. } => When::PlacedUnderTamer,
            Self::WouldDigivolve { .. } => When::WouldDigivolve,
            Self::WouldSuspendForDigisorption { .. } => When::WouldSuspendForDigisorption,
            Self::WouldLeaveBoard { .. } => When::WouldLeaveBoard,
            Self::DigivolutionCardTrashed { .. } => When::DigivolutionCardTrashed,
            Self::TopCardTrashed { .. } => When::TopCardTrashed,
            Self::ThisDigivolutionCardTrashed { .. } => When::ThisDigivolutionCardTrashed,
            Self::WouldBeDeletedSelf { .. } => When::WouldBeDeletedSelf,
            Self::WouldTrashDeck { .. } => When::WouldTrashDeck,
            Self::WouldTrashDigivolution { .. } => When::WouldTrashDigivolution,
            Self::DigivolutionCardReturnedToDeckBottom { .. } => {
                When::DigivolutionCardReturnedToDeckBottom
            }
            Self::OpponentDigivolvedOrStackAddedTo { .. } => {
                When::WhenOpponentDigivolvesOrStackAdded
            }
            Self::SecurityChecked { .. } => When::SecurityChecked,
            Self::OwnSecurityCardChecked { .. } => When::WhenOwnSecurityChecked,
        }
    }

    /// The instance this event is *about*, when it's a self-trigger (e.g. a card's
    /// own `[On Play]` reacts only to ITS being played). `None` for field-wide
    /// timings (phase/turn) which every eligible card sees. (`Deleted` is handled
    /// specially — the instance is already gone — so it returns `None` here.)
    pub(crate) fn subject(&self) -> Option<I::Instance> {
        match self {
            Self::WouldSuspendForDigisorption { .. } => None,
            Self::Played { play, .. } => Some(play.iid.clone()),
            Self::MainActivated { iid } => iid.clone(),
            Self::InvokedOnPlay { iid }
            | Self::InvokedSecurity { iid }
            | Self::Digivolved { iid, .. }
            | Self::Attacking { iid, .. }
            | Self::Blocked { iid }
            | Self::WouldBeDeleted { iid, .. }
            // W6: a self-trigger on the leaving card (only its own `When::WouldLeave` fires).
            | Self::WouldLeave { iid, .. }
            // N1: a self-trigger on the moved Digimon (only its own `[When Moving]` fires). The M2
            // broadcast half rides the bespoke `enqueue_moved_observers` sweep, not this scan.
            | Self::MovedToBattle { iid, .. }
            // A3 (ST23): self-keyed — only the DIGIVOLVING instance's own `When::WouldDigivolve`
            // immediates see the window (the card text is "when THIS Digimon would digivolve").
            | Self::WouldDigivolve { iid, .. }
            // M2: self-keyed — only the about-to-be-deleted instance's own
            // `When::WouldBeDeletedSelf` reaction fires (＜Material Save＞ / DarkKnightmon).
            | Self::WouldBeDeletedSelf { iid, .. } => Some(iid.clone()),
            // M3: host-keyed — only the Digimon whose under-card was returned to deck
            // bottom reacts (Snatchmon's own inherited box), via the standard responder sweep.
            Self::DigivolutionCardReturnedToDeckBottom { host, .. } => Some(host.clone()),
            // B1: host-keyed — only the Digimon being linked TO sees the §10-1-2-3
            // window ("when a … card would link to THIS Digimon"), like `WouldDigivolve`.
            Self::WouldLink { .. } => None,
            // N2: checker-keyed — only the attacking Digimon's own `When::SecurityChecked`
            // reaction fires ("when THIS Digimon checks an opponent's security"), like `WonBattle`.
            Self::SecurityChecked { attacker, .. } => Some(attacker.clone()),
            // A2 (ST23): a self-trigger on the Tamer whose stored card was just trashed —
            // a `When::UnderTamerTrashed` listener on ANOTHER Tamer must not fire.
            Self::UnderTamerTrashed { tamer, .. } => Some(tamer.clone()),
            // M10: a self-trigger on the Tamer a card was placed under — a
            // `When::PlacedUnderTamer` listener on ANOTHER Tamer must not fire.
            Self::PlacedUnderTamer { tamer, .. } => Some(tamer.clone()),
            // L1-5: the host carries the pending trigger (the link card has no instance);
            // dispatch is bespoke in `complete_link` — see the variant doc.
            Self::Linked { .. } => None,
            // NEW-1: host-keyed — only the Digimon whose link cards were trashed reacts (its own
            // `When::LinkCardsTrashed`, Top + Inherited); the owner-board `AnyLinkCardsTrashed`
            // observers ride the bespoke sweep.
            Self::LinkCardsTrashed { host, .. } => Some(host.clone()),
            // M-B: a self-trigger on the surviving winner (scanned Top + Inherited).
            Self::WonBattle { winner, .. } => Some(winner.clone()),
            Self::DeletedAnother { iid, .. } => Some(iid.clone()),
            // D1: like `WonBattle`, a self-trigger on the (on-field) winner.
            Self::BattleWinDetermined { winner, .. } => Some(winner.clone()),
            // A10: a self-trigger on the attacker (only its `[End of Attack]` effects fire).
            Self::AttackEnded { attacker } => Some(attacker.clone()),
            // M-B (ST13): a self-trigger on the HOST that just gained an under-card (Top +
            // Inherited); the `run` scopes the `[Your Turn]`/"by you" via the event's `by`.
            Self::UnderPlaced { host, .. } => Some(host.clone()),
            // M-E: broadcast — every `When::WhenSuspended` listener sees it and scopes
            // via the event's `owner` (≠ a self-trigger on the suspended Digimon).
            // N3 `Blocking` / N2 `OpponentTurnEnded`: broadcast, scoped by the `run`.
            // ST10-06 `PlayedByEffect`: broadcast — every `When::WhenPlayedByEffect` listener
            // sees it and scopes via the event's `player` (≠ a self-trigger on the played card).
            Self::CardsPlaced { .. }
            | Self::Suspended { .. }
            // M1: broadcast — every `When::WhenAllianceSuspends` listener scopes via the
            // event's `owner` ("one of YOUR Digimon"), like `Suspended`/`Blocking`.
            | Self::AllianceSuspended { .. }
            // V4: broadcast — every `When::WhenUnsuspended` listener scopes via the event's
            // `owner` (≠ a self-trigger on the unsuspended Digimon), like `Suspended`.
            | Self::Unsuspended { .. }
            | Self::Blocking { .. }
            | Self::Deleted { .. }
            | Self::PhaseStarted(_)
            // M2: broadcast — every `When::StartOfOpponentMainPhase` listener on the
            // non-turn player's board sees it (the emit is already non-turn-player-scoped).
            | Self::OpponentMainPhaseStarted
            // NEW: broadcast — every `When::StartOfOpponentTurn` listener on the non-turn
            // player's board sees it (the emit is already non-turn-player-scoped), like the Main mirror.
            | Self::OpponentTurnStarted
            | Self::TurnEnded
            | Self::OpponentTurnEnded
            | Self::CardsPlayed { .. }
            // A4: broadcast — every `When::WhenPlayed` listener scopes via the event's `player`.
            // M9: broadcast — every `When::WhenTamerPlayed` listener scopes via `player`.
            // A4: broadcast — every `When::OptionPlacedInBattle` listener scopes via the
            // event's `iid`/`owner` (the placed Option's trait + side). King Drasil's reactor is in
            // breeding, so `collect_responders` also scans the breeding area for this broadcast.
            | Self::OptionPlacedInBattle { .. }
            // N3: broadcast — every `When::OptionTrashedFromBattle` listener scopes via the
            // event's `owner` (the trashed Option's side), the leave mirror of `OptionPlacedInBattle`.
            | Self::OptionTrashedFromBattle { .. }
            // M3: broadcast — every `When::WhenDigiBurstActivated` listener scopes via
            // the event's `owner` ("your Digimon"); emitted by `emit_trigger(Self::DigiBurstActivated)`
            // in the `Op::TrashChosenDigivolution{digiburst}` handler (`sim/ops.rs`).
            | Self::DigiBurstActivated { .. }
            // M4: dispatched specially by `enqueue_digiburst_trash_triggers` over the
            // just-trashed cards' own inherited reactors — never via the `subject`-keyed sweep.
            | Self::TrashedAsDigiBurstCost { .. }
            // M-C (ST13): broadcast — every `When::WhenSecurityRemoved` listener (RagnaLoardmon
            // reacts to EITHER side's security loss) sees it and scopes via the event's `player`.
            | Self::SecurityRemoved { .. }
            // M2: broadcast — every `When::CardAddedToSecurity` listener scopes via the
            // event's `player` ("your security stack"), the ADD mirror of `SecurityRemoved`.
            | Self::CardAddedToSecurity { .. }
            // NEW-11: broadcast — every `When::WhenSecurityFlippedFaceUp` listener scopes
            // via the event's `player`, like `CardAddedToSecurity`.
            | Self::SecurityFlippedFaceUp { .. }
            // M1 (ST14): broadcast — dispatched specially by `enqueue_deck_trashed_triggers`
            // (field reactors + self-in-deck), never via the `subject`-keyed responder sweep.
            | Self::DeckTrashed { .. }
            // A0 (ST15): broadcast — every `When::TargetSwitched` listener scopes via its own
            // carrying instance (`[All Turns]` reactors), like `Suspended`/`SecurityRemoved`.
            | Self::TargetSwitched { .. }
            // A1 (ST16): broadcast — dispatched specially by `enqueue_hand_trashed_triggers` over
            // the trashing player's field, never via the `subject`-keyed responder sweep.
            | Self::HandTrashedByEffect { .. }
            // M10: broadcast — dispatched specially by `enqueue_card_added_to_hand_triggers`
            // over the hand-growing player's field, never via the `subject`-keyed responder sweep.
            | Self::CardAddedToHand { .. }
            // broadcast — dispatched by `enqueue_card_returned_to_hand_triggers` over both
            // fields; the returned Digimon has no instance any more.
            | Self::CardReturnedToHand { .. }
            // M6 (ST20): broadcast — the played card has no field instance yet; every
            // `When::WouldBePlayed` listener scopes via the event's `player`/`card`.
            | Self::WouldBePlayed { .. }
            // G6: broadcast — the used card has no field instance; polled only by the
            // bespoke `poll_would_be_used` (the off-field self-card responder), the `run` scopes via
            // the event's `player`/`card`. (Never reached by `emit_trigger` / the subject sweep.)
            | Self::WouldBeUsed { .. }
            // N4 (ST22): broadcast — the used Option has no field instance; every
            // `When::WhenOptionUsed` listener scopes via the event's `player`/`card`.
            | Self::OptionUsed { .. }
            | Self::LeftBattle { .. }
            // Board-wide preventers are polled before departure, outside emit_trigger.
            | Self::WouldLeaveBoard { .. }
            // N2: broadcast — every `When::DigivolutionCardTrashed` listener (Joe Kido
            // reacts to the OPPONENT's) sees it and scopes via the event's `owner`.
            | Self::DigivolutionCardTrashed { .. }
            // N4: broadcast-shaped — the responder (BT21-094, an Option-in-battle) is a
            // DIFFERENT instance than the de-forming Digimon; dispatched only by the bespoke
            // `enqueue_top_card_trashed_observers` sweep (never `emit_trigger`), the `run` scopes
            // own-side via the event's `owner` + the trashed `card`'s [Armor Form].
            | Self::TopCardTrashed { .. }
            // M1: dispatched specially by `note_digivolution_cards_trashed` over the
            // just-trashed cards' own inherited reactors — never via the `subject`-keyed sweep
            // (mirrors `TrashedAsDigiBurstCost`).
            | Self::ThisDigivolutionCardTrashed { .. }
            // M7: broadcast-shaped — the responder is a DIFFERENT (friendly other)
            // Digimon than `target`; polled only by the bespoke `poll_would_trash_digivolution`
            // (never `emit_trigger`), the `run` scopes via the event's `target`/`shape`.
            | Self::WouldTrashDeck { .. }
            | Self::WouldTrashDigivolution { .. }
            // M4: broadcast-shaped — the responder (Bagramon) is a DIFFERENT instance than
            // the digivolving/added-to opponent Digimon; dispatched only by the bespoke
            // `enqueue_opponent_digivolve_or_stack_add_observers` sweep (never `emit_trigger`), the
            // `run` scopes "an OPPONENT's Digimon" via the event's `owner`.
            | Self::OpponentDigivolvedOrStackAddedTo { .. }
            // Every `When::WhenHatched` listener (BT17-093) scopes via
            // the event's `player` ("YOUR breeding area"). Emitted by `emit_trigger(Self::Hatched)`
            // at the single hatch choke.
            | Self::Hatched { .. }
            // NEW-1: a pure carrier for the owner-side security-check sweep — polled only
            // by the bespoke `poll_own_security_check_reactors` (never `emit_trigger`), the `run`
            // scopes own-side via the event's `owner` + the revealed `card`.
            | Self::OwnSecurityCardChecked { .. } => None,
        }
    }
}

// ─────────────────── shared board read helpers (single source of truth) ───────────────────
//
// Board-state reads over [`Game`] (`game` is the subject), kept here with the board they
// read so "given the board + an iid, what's true" is found in one place. These are the
// canonical §15-8-2 persistent-modifier read paths: both `Sim` (mutating engine) and `Ctx`
// (read-only effect context) delegate here so the "effective DP / keyword / immunity" logic
// exists ONCE — no second copy to drift.

/// §1-4-2: the memory gauge runs 0–10 per side and never exceeds 10 — clamp the p0-signed
/// marker to ±10. Applied at every write site, so over-paying (1 memory, pay 15) hands the
/// opponent 10, not 14. (Paying MORE than you have stays legal per §6-1-4 — only the marker
/// position is capped, never the payment itself.)
pub(crate) fn clamp_memory(v: i32) -> i32 {
    v.clamp(-10, 10)
}

/// A2 (ST15-14): the memory marker from `player`'s point of view (positive = on `player`'s side).
/// The internal `game.memory` is p0-signed (`+` = toward p0, §4-1), so flip it for p1. A
/// `player >= 2` reads as 0 (no-panic). The single source for "memory as this controller sees it",
/// shared by the `Ctx::memory_for` effect read.
pub(crate) fn memory_from<'g>(game: impl BoardRead<'g>, player: Pid) -> i32 {
    match player {
        0 => game.memory(),
        1 => -game.memory(),
        _ => 0,
    }
}

/// Locate a battle-area instance by id: `(player, index)`.
pub(crate) fn find_instance<'g, B: BoardRead<'g>>(
    game: B,
    iid: impl std::borrow::Borrow<<B::Identities as crate::IdentityFamily>::Instance>,
) -> Option<(Pid, usize)> {
    let iid = game
        .read_board(board_seal::READ_KEY)
        .resolve_reference::<B::Identities>(iid.borrow())?;
    // `raw()` is legitimately reachable here — this is the sealing module — and the plain loop
    // keeps the engine's hottest lookup at exactly its legacy cost (measured: the iterator
    // spelling over `battle(p)` cost the SearchBot playout ~5% in the debug-profile suite).
    for (p, player) in game
        .read_board(board_seal::READ_KEY)
        .raw()
        .players
        .iter()
        .enumerate()
    {
        if let Some(ix) = player.battle.iter().position(|i| i.iid == iid) {
            return Some((p, ix));
        }
    }
    None
}

/// A1 §16-28 ＜Mind Link＞ precondition (BT14-086 Satsuki / BT14-087 Eiji): does the
/// BATTLE-area Digimon `host` have any **Tamer** card among its digivolution cards (the whole stack
/// BELOW the top)? A Tamer placed under a Digimon is a digivolution card regardless of category
/// (§4-3-2), so a host that already carries one can't be ＜Mind Link＞'d a second Tamer ("a Digimon
/// that has NO Tamer cards in its digivolution cards"). Whole-stack-below-top scan, mirroring the
/// `prints_save` idiom. `false` for an unknown / non-battle / empty-stack host (no Tamer under it).
pub(crate) fn host_has_tamer_under<'g, B: BoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    host: impl std::borrow::Borrow<<B::Identities as crate::IdentityFamily>::Instance>,
) -> bool {
    // The TOP card is the host itself — `under_cards` yields strictly below it.
    game.instance(host).is_some_and(|inst| {
        inst.under_cards(registry)
            .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
    })
}

/// Which field area a Digimon lives in. Effects lie dormant in the breeding area
/// (§3-4-7), but digivolution — a player **action**, not an effect — may still target it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldZone {
    Battle,
    Breeding,
}

/// Locate a field Digimon in EITHER area by id: `(player, zone, index)` (battle first).
/// Unlike [`find_instance`] (battle-only — used by attack / block / effect targeting,
/// which never reach the breeding area), this also finds breeding-area Digimon, for the
/// one player action allowed to target them: digivolution (§8-1 / §3-4-6).
pub(crate) fn find_field_instance<'g, B: BoardRead<'g>>(
    game: B,
    iid: impl std::borrow::Borrow<<B::Identities as crate::IdentityFamily>::Instance>,
) -> Option<(Pid, FieldZone, usize)> {
    let board = game.read_board(board_seal::READ_KEY);
    let iid = board.resolve_reference::<B::Identities>(iid.borrow())?;
    for p in 0..2usize {
        if let Some(ix) = board.battle(p).position(|i| i.iid() == iid) {
            return Some((p, FieldZone::Battle, ix));
        }
        if let Some(ix) = board.breeding(p).position(|i| i.iid() == iid) {
            return Some((p, FieldZone::Breeding, ix));
        }
    }
    None
}

/// The actual field carrier, without granting an effect permission to target its area.
pub(crate) fn field_instance(game: &Game, iid: Iid) -> Option<&Instance> {
    let (p, zone, index) = find_field_instance(game, iid)?;
    let player = game.players.get(p)?;
    match zone {
        FieldZone::Battle => player.battle.get(index),
        FieldZone::Breeding => player.breeding.get(index),
    }
}

/// §3-4-7-3 — whether the digivolution SOURCE `iid` sits in the breeding area. THE one question
/// every digivolve-PRICING input asks before it contributes: a breeding card can't be affected by
/// effects, so no effect may move the price of a breeding digivolution, and no effect may hand it
/// a line it wouldn't otherwise have. Ruled directly in five different shapes: the source's own
/// reduction box (Q3239/Q3246/Q3845/Q3881/Q4521/Q4573/Q4873/Q5215/Q5630), a granted ignore-reqs
/// line (Q6388), another card's reducer (Q1038), the in-hand card's ignore-reqs line
/// (Q1042/Q1291), and the "next time you digivolve this turn" one-shot (Q979/Q3259). Q979 states
/// the general principle the sixth shape rides on: "since the card doesn't specify breeding areas,
/// the effect doesn't apply to Digimon there" — which is why the opponent's cost INCREASE is gated
/// too, though no Q&A asks about it by name.
///
/// What it does NOT cover: the printed line's own cost and the `[Special Digivolution Condition]`
/// cost are digivolution CONDITIONS, and the §8-1-3 draw is a RULE — neither is an effect, so both
/// still apply in breeding. Effects that explicitly NAME the breeding area (BT13-007's
/// `ActiveAt::Breeding` rule lock, BT18-100's "your breeding Digimon may digivolve into a card in
/// the trash") are §3-4-7-3's own exception and never reach these pricing inputs.
///
/// An unknown iid reads `false`: an off-board source has no zone to be restricted by, and every
/// caller already no-ops on it for its own reasons.
pub(crate) fn digivolve_source_in_breeding(game: &Game, iid: Iid) -> bool {
    matches!(
        find_field_instance(game, iid),
        Some((_, FieldZone::Breeding, _))
    )
}

/// `TurnScope` truth table — is a per-source modifier active this turn, given the source's
/// controller? The ONE copy: every modifier scan (DP/keyword here, battle/security/digivolve
/// bonuses in `Sim`) gates through this so a new `TurnScope` variant is handled in one place.
pub(crate) fn turn_scope_active(turn: Pid, source_player: Pid, scope: TurnScope) -> bool {
    match scope {
        TurnScope::Always | TurnScope::Unmarked => true,
        TurnScope::YourTurn => turn == source_player,
        TurnScope::OpponentTurn => turn != source_player,
    }
}

/// Attribute a `CardDef::rules` record to the card whose lock just CHANGED an outcome.
///
/// Call this only from an execution point — the memory actually paid, the action actually refused,
/// the cost actually suspended — never from a `can_*` predicate: `legal_actions` calls those, so a
/// record raised there says only that the engine listed its options. `pred` is the caller's own
/// lock predicate, passed rather than re-spelt so the attribution cannot drift from the decision.
#[cfg(test)]
pub(crate) fn note_rule_lock(
    game: &Game,
    registry: &Registry,
    pred: impl Fn(&RuleLock, Pid) -> bool,
) {
    if let Some(card) = rule_lock_source(game, registry, pred) {
        crate::trace::record_field("rules", card);
    }
}

/// The card carrying the first live [`RuleEffect`] matching `pred` — the ONE scan behind every
/// rule lock, and the source of the card number an execution site attributes its record to.
///
/// Sealed to the engine, and test-only: the answer is the printed number of a card on the board,
/// and the only caller left is [`note_rule_lock`]'s trace record. The engine's live scans go
/// through [`rule_lock_source_on`]; a card file asks the boolean
/// [`crate::sim::Reader::rule_lock_active`].
#[cfg(test)]
pub(in crate::internals) fn rule_lock_source(
    game: &Game,
    registry: &Registry,
    pred: impl Fn(&RuleLock, Pid) -> bool,
) -> Option<&'static str> {
    rule_lock_source_on(Board::full(game, game.turn), registry, pred)
}

pub(in crate::internals) fn rule_lock_source_on(
    board: Board<'_>,
    registry: &Registry,
    pred: impl Fn(&RuleLock, Pid) -> bool,
) -> Option<&'static str> {
    rule_lock_source_matching_on(board, registry, pred, |_| true)
}

/// Use the actual source/position/turn scan with a restricted set of rule programs.
/// Payment proof admits only unconditional Top locks that its native suffix cannot remove.
pub(in crate::internals) fn rule_lock_source_matching_on(
    board: Board<'_>,
    registry: &Registry,
    pred: impl Fn(&RuleLock, Pid) -> bool,
    accepts: impl Fn(&RuleEffect) -> bool,
) -> Option<&'static str> {
    rule_lock_witness_matching_on(board, registry, pred, accepts).map(|source| source.card)
}

pub(in crate::internals) struct RuleLockWitness {
    pub controller: Pid,
    pub card: &'static str,
    pub turn: TurnScope,
}

impl RuleLockWitness {
    pub fn into_source(self) -> BlockingSource {
        BlockingSource {
            controller: Some(self.controller),
            card: self.card.to_owned(),
            turn: self.turn,
        }
    }
}

pub(in crate::internals) fn rule_lock_witness_matching_on(
    board: Board<'_>,
    registry: &Registry,
    pred: impl Fn(&RuleLock, Pid) -> bool,
    accepts: impl Fn(&RuleEffect) -> bool,
) -> Option<RuleLockWitness> {
    let game = board.raw();
    // The per-source check shared by the battle-top and breeding scans: a card's def has a live
    // `RuleEffect` (matching `want_at`/`turn`/`pred`/`condition`) keyed to `holder`/`self_iid`.
    let live = |rules: &'static [RuleEffect],
                holder: Pid,
                self_iid: Iid,
                want_at: ActiveAt,
                subset: EffectSubset|
     -> Option<TurnScope> {
        rules
            .iter()
            .find(|r| {
                // M4 (BT8-057): a rule may carry an extra board condition ("while all your
                // Digimon are suspended"). Evaluated AFTER the cheap `active_at`/`turn` gate + `pred` (so
                // the closure only runs for a matching live lock), over a `PersistentCtx` keyed to the
                // carrier. Almost every lock uses `RuleEffect::UNCONDITIONAL`.
                accepts(r)
                    && subset.includes(r.turn, None)
                    && r.active_at == want_at
                    && turn_scope_active(game.turn, holder, r.turn)
                    && pred(&r.lock, holder)
                    && {
                        let mut ctx = PersistentCtx::unbudgeted(game, registry, self_iid, holder);
                        ctx.game = ctx
                            .game
                            .with_probe_reads(board.probe_reads())
                            .with_read_fault(board.read_fault());
                        r.condition.is_none_or(|condition| condition(&ctx))
                    }
            })
            .map(|r| r.turn)
    };
    game.players.iter().enumerate().find_map(|(holder, pl)| {
        // Battle-area TOP cards (the common locks).
        pl.battle
            .iter()
            .find_map(|inst| {
                let top = FieldCard::in_battle(game, registry, inst.iid)?;
                live(
                    top.rules(),
                    holder,
                    inst.iid,
                    ActiveAt::Top,
                    EffectSubset::Upper,
                )
                .map(|turn| RuleLockWitness {
                    controller: holder,
                    card: top.number(),
                    turn,
                })
            })
            // §4-3-3: a rule printed in an INHERITED box is live off a DIGIVOLUTION card, so the
            // scan has to visit under-cards too. Without this arm the shape is unrepresentable, and
            // unrepresentable silently: BT17-069 modelled its inherited turn-end override as an
            // `ActiveAt::Top` rule whose condition asked "am I buried?" — a question that is false
            // by construction for every card the scan reaches. found it because the field
            // had no coverage and could not be given any.
            .or_else(|| {
                pl.battle.iter().find_map(|inst| {
                    let top = inst.stack.len().saturating_sub(1);
                    inst.stack
                        .iter()
                        .take(top)
                        .filter_map(StackCard::face_up)
                        .filter_map(|c| registry.get(c))
                        .find_map(|def| {
                            live(
                                def.rules,
                                holder,
                                inst.iid,
                                ActiveAt::Inherited,
                                EffectSubset::Upper,
                            )
                            .map(|turn| RuleLockWitness {
                                controller: holder,
                                card: def.number,
                                turn,
                            })
                        })
                })
            })
            .or_else(|| {
                pl.battle.iter().find_map(|inst| {
                    acquired_effect_sets(&inst.stack, registry, game.turn, holder).find_map(
                        |(_, set)| {
                            live(
                                set.definition.rules,
                                holder,
                                inst.iid,
                                ActiveAt::Top,
                                set.subset,
                            )
                            .map(|turn| RuleLockWitness {
                                controller: holder,
                                card: set.definition.number,
                                turn,
                            })
                        },
                    )
                })
            })
            // A3: breeding-area cards carrying a `{Breeding}` lock, by stack position through
            // `ActiveAt::live_in_breeding_at` (§4-3-3).
            .or_else(|| {
                pl.breeding.iter().find_map(|inst| {
                    let top = inst.stack.len().saturating_sub(1);
                    inst.stack.iter().enumerate().find_map(|(i, c)| {
                        let def = registry.get(c.face_up()?)?;
                        let hit = [ActiveAt::Breeding, ActiveAt::BreedingTop]
                            .into_iter()
                            .filter(|at| at.live_in_breeding_at(i == top))
                            .find_map(|at| {
                                live(def.rules, holder, inst.iid, at, EffectSubset::Upper)
                            });
                        hit.map(|turn| RuleLockWitness {
                            controller: holder,
                            card: def.number,
                            turn,
                        })
                    })
                })
            })
    })
}

/// Walk a digivolution stack top→inherited, invoking `f(def, active_at)` for each card with a
/// registry entry (`ActiveAt::Top` for the last/top card, `ActiveAt::Inherited` below, §4-3-3).
/// The ONE copy of the top/inherited enumeration shared by every per-source modifier scan.
pub(crate) fn for_each_stack_mod<F: FnMut(LiveCard<'static>, ActiveAt, CardRefId)>(
    stack: &[StackCard],
    registry: &Registry,
    mut f: F,
) {
    let top = stack.len().saturating_sub(1);
    for (i, card) in stack.iter().enumerate() {
        let loc = if i == top {
            ActiveAt::Top
        } else {
            ActiveAt::Inherited
        };
        // §4-7-9: a face-down card has no card information — no printed box to read.
        if let Some(card) = card.face_up_copy()
            && let Some(def) = registry.get(card)
        {
            f(LiveCard::loose(def), loc, card.identity);
        }
    }
}

pub(crate) fn for_each_stack_effect_set(
    stack: &[StackCard],
    registry: &Registry,
    turn: Pid,
    owner: Pid,
    host: Iid,
    mut visit: impl FnMut(EffectSet, ActiveAt, EffectOrigin),
) {
    for_each_stack_mod(stack, registry, |def, location, card| {
        visit(
            EffectSet {
                definition: def.definition(),
                subset: EffectSubset::Upper,
            },
            location,
            EffectOrigin::Card(card),
        )
    });
    for (source, set) in acquired_effect_sets(stack, registry, turn, owner) {
        visit(set, ActiveAt::Top, source.origin(host));
    }
}

#[derive(Clone, Copy)]
struct AcquisitionLink<'a> {
    absorber: &'a CardInstance,
    donor: &'a CardInstance,
    grant: AbsorptionSlot,
}

#[derive(Clone)]
pub(crate) struct AbsorbedSource<'a> {
    absorber: &'a CardInstance,
    pub(crate) donor: &'a CardInstance,
    grant: AbsorptionSlot,
    via: Vec<AcquisitionLink<'a>>,
}

impl AbsorbedSource<'_> {
    fn lineage(&self) -> Vec<AcquisitionStep> {
        self.via
            .iter()
            .map(|link| AcquisitionStep {
                absorber: link.absorber.identity,
                donor: link.donor.identity,
                grant: link.grant,
            })
            .collect()
    }
    pub(crate) fn origin(&self, host: Iid) -> EffectOrigin {
        EffectOrigin::Absorbed {
            host,
            absorber: self.absorber.identity,
            donor: self.donor.identity,
            grant: self.grant,
            via: self.lineage(),
        }
    }
}

/// Q1942/1943: read printed upper text, with a distinct allowance for each acquisition path.
pub(crate) fn acquired_effect_sets<'r>(
    stack: &'r [StackCard],
    registry: &'r Registry,
    turn: Pid,
    owner: Pid,
) -> impl Iterator<Item = (AbsorbedSource<'r>, EffectSet)> + 'r {
    acquired_effect_graph(stack, registry, turn, owner)
        .0
        .into_iter()
}

pub(crate) fn acquired_effect_graph<'r>(
    stack: &'r [StackCard],
    registry: &'r Registry,
    turn: Pid,
    owner: Pid,
) -> (Vec<(AbsorbedSource<'r>, EffectSet)>, bool) {
    fn donors<'r>(
        stack: &'r [StackCard],
        registry: &'r Registry,
        absorber: &CardInstance,
        definition: &CardDef,
        gain: &EffectAcquisition,
    ) -> Vec<(&'r CardInstance, &'static CardDef)> {
        stack
            .iter()
            .take(stack.len().saturating_sub(1))
            .filter_map(|slot| {
                let card = slot.face_up_copy()?;
                if std::ptr::eq(card, absorber) {
                    return None;
                }
                let donor = registry.get(card)?;
                let matches = match gain.donors {
                    EffectDonors::Names(AbsorbedNames::Exact(names)) => names
                        .iter()
                        .any(|name| crate::card_def::name_is_for(definition, donor, name)),
                    EffectDonors::Names(AbsorbedNames::Contains(names)) => names
                        .iter()
                        .any(|name| crate::card_def::name_contains(donor, name)),
                    EffectDonors::Traits { traits, level } => {
                        level.is_none_or(|level| donor.level.raw() == Some(level))
                            && crate::card_def::base_traits(donor)
                                .any(|trait_| traits.contains(&trait_))
                    }
                };
                matches.then_some((card, donor))
            })
            .collect()
    }
    let top = stack.len().saturating_sub(1);
    let mut out = Vec::new();
    for (index, slot) in stack.iter().enumerate() {
        let location = if index == top {
            ActiveAt::Top
        } else {
            ActiveAt::Inherited
        };
        let Some(absorber) = slot.face_up_copy() else {
            continue;
        };
        let Some(def) = registry.get(absorber) else {
            continue;
        };
        for (grant, gain) in def.effect_acquisitions.iter().enumerate() {
            if gain.active_at != location || !turn_scope_active(turn, owner, gain.turn) {
                continue;
            }
            for (card, donor) in donors(stack, registry, absorber, def, gain) {
                out.push((
                    AbsorbedSource {
                        absorber,
                        donor: card,
                        grant: AbsorptionSlot::Acquisition(grant),
                        via: Vec::new(),
                    },
                    EffectSet {
                        definition: donor,
                        subset: gain.subset,
                    },
                ));
            }
        }
        if location != ActiveAt::Top {
            continue;
        }
        for (grant, property) in def.properties.iter().enumerate() {
            let Property::Succession { name, level } = property else {
                continue;
            };
            if let Some((card, donor)) = stack
                .iter()
                .take(top)
                .rev()
                .filter_map(StackCard::face_up_copy)
                .find_map(|card| {
                    let donor = registry.get(card)?;
                    (name.matches(donor)
                        && level.is_none_or(|level| donor.level.raw() == Some(level)))
                    .then_some((card, donor))
                })
            {
                out.push((
                    AbsorbedSource {
                        absorber,
                        donor: card,
                        grant: AbsorptionSlot::Succession(grant),
                        via: Vec::new(),
                    },
                    EffectSet {
                        definition: donor,
                        subset: EffectSubset::Upper,
                    },
                ));
            }
        }
    }
    let mut cursor = 0;
    let mut cyclic = false;
    while cursor < out.len() {
        let (source, set) = out[cursor].clone();
        cursor += 1;
        let mut via = source.via.clone();
        via.push(AcquisitionLink {
            absorber: source.absorber,
            donor: source.donor,
            grant: source.grant,
        });
        for (grant, gain) in set.definition.effect_acquisitions.iter().enumerate() {
            if gain.active_at != ActiveAt::Top
                || !set.subset.includes(gain.turn, None)
                || !turn_scope_active(turn, owner, gain.turn)
            {
                continue;
            }
            for (card, donor) in donors(stack, registry, source.donor, set.definition, gain) {
                let step = AcquisitionLink {
                    absorber: source.donor,
                    donor: card,
                    grant: AbsorptionSlot::Acquisition(grant),
                };
                if via.iter().any(|link| {
                    std::ptr::eq(link.absorber, step.absorber)
                        && std::ptr::eq(link.donor, step.donor)
                        && link.grant == step.grant
                }) {
                    cyclic = true;
                    continue;
                }
                out.push((
                    AbsorbedSource {
                        absorber: source.donor,
                        donor: card,
                        grant: step.grant,
                        via: via.clone(),
                    },
                    EffectSet {
                        definition: donor,
                        subset: gain.subset,
                    },
                ));
            }
        }
    }
    (out, cyclic)
}

pub(crate) fn acquired_effects<'r>(
    stack: &'r [StackCard],
    registry: &'r Registry,
    turn: Pid,
    owner: Pid,
) -> impl Iterator<Item = (AbsorbedSource<'r>, usize, &'static Effect)> + 'r {
    acquired_effect_sets(stack, registry, turn, owner).flat_map(|(source, set)| {
        set.effects()
            .map(move |(index, effect)| (source.clone(), index, effect))
    })
}

/// Current battle-area ownership shares the trigger source inventory and the caller's budget.
pub(crate) fn has_effect_timing_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    timing: When,
    budget: ReadBudget<'_>,
) -> bool {
    if find_instance(game, iid).is_none() {
        return false;
    }
    crate::sim::Reader::at_budget(Board::at(game, budget.nested(), game.turn), registry)
        .holds_effect_timing(iid, timing)
}

/// How many further levels of DERIVED board state one [`collect_modifiers`] pass may
/// look through before it has to answer from the printed board.
///
/// §15-8-2-4 ("When multiple persistent effects are activated, they all overlap") together with
/// §15-11-2-3-2/-3-3 and §15-15-5-2 (a card stops being affected the moment it stops qualifying,
/// and starts again the moment it does) define the board as a mutual recurrence, not a pipeline:
/// "while it has ＜Blocker＞, +2000 DP" and "while it has ≥1000 DP, it gains ＜Blocker＞" each have
/// to see the other's answer. The rulebook defines no evaluation order between kinds of
/// information, and no fixed layering can be right — see
/// `dp_threshold_keyword_with_keyword_reader_terminates`, where DP-then-keywords and
/// keywords-then-DP both answer 3000 and the correct answer is 5000.
///
/// So the engine evaluates the recurrence rather than ordering it, and bounds it by DEPTH.
/// [`ReadDepth::STATIC`] is the printed board — printed DP / colours / keyword icons,
/// [`Instance::buffs`], link DP, ungated auras — where NO persistent contributes anything and
/// therefore no closure runs. Each further level re-runs every scope test, apply closure, aura
/// gate and §15-15-5 dormancy gate against the level below it, which is the `S_{k+1}` of a Kleene
/// iteration evaluated on demand: a level costs nothing at all unless something on the board
/// actually asks a derived question.
///
/// The budget strictly decreases across every recursive edge and the floor runs no closure, so the
/// recursion is bounded by construction. That property is the load-bearing one: a stack overflow
/// is the single failure mode the server's `catch_unwind` cannot contain.
///
/// The floor bounds engine reads; it is an execution limit.
///
/// The type is `pub` because [`PersistentCtx`] carries one. The seal is NOT that no value can be
/// made outside this module — `FULL` is `pub(crate)` and a card file can name it (round
/// 4 correction; the earlier doc claimed otherwise, and 11 card files name `FULL`). The seal is
/// that a persistent closure holds a [`Board`], never a `&Game`, and every fold-restarting
/// `_at` read demands `&Game` (E0308, `expected &Game, found Board`): naming a depth is not
/// holding a board, and a budget without a board to spend it on buys nothing. `STATIC` and
/// [`ReadDepth::nested`] stay private here, and `PersistentCtx`'s field is private too.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct ReadDepth(u8);

impl ReadDepth {
    /// Explicit-depth reads keep this budget.
    /// Live root reads use `ReadBudget::FULL`'s convergence mode instead.
    pub(crate) const FULL: ReadDepth = ReadDepth(6);
    /// The printed board: no persistent contributes, so nothing recurses.
    const STATIC: ReadDepth = ReadDepth(0);

    /// The budget a read made FROM this level gets. Saturating, so the floor is a fixed point of
    /// the decrement and never underflows.
    #[must_use]
    fn nested(self) -> ReadDepth {
        ReadDepth(self.0.saturating_sub(1))
    }

    /// At the floor: persistents are not evaluated at all, which is what makes the level
    /// closure-free and therefore recursion-free.
    fn is_static(self) -> bool {
        self == Self::STATIC
    }
}

/// Root-local answers: `(iid, depth)` for explicit reads, or the previous iteration for live reads.
/// Game, registry and observation stay borrowed and unchanged for the whole read.
#[derive(Default)]
pub(crate) struct FoldMemo {
    /// Small dependency sets share modifier vectors without changing the game.
    entries: RefCell<Vec<MemoEntry>>,
    previous: Option<Vec<MemoEntry>>,
    producers: RefCell<Vec<FoldProducer>>,
    protection_cycles: RefCell<Vec<(Iid, Rc<ProtectionCycle>)>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadInformation {
    All,
    Dp,
    DpZeroPresence,
    Colors,
    Name,
    Traits,
    PlayCost,
    CardType,
    #[cfg(test)]
    Protection,
    ProtectionGrant(Modifier),
    ProtectionRead(ProtectionRead),
    ProtectionInputs(ProtectionRead),
    Other,
    AddedTiming,
    Keyword(Property),
    SecurityAttack,
}

impl ReadInformation {
    fn keyword(property: Property) -> Self {
        match property {
            Property::SecurityAttack(_) => Self::SecurityAttack,
            _ => Self::Keyword(property),
        }
    }
}

fn information_overlaps(left: ReadInformation, right: ReadInformation) -> bool {
    use ReadInformation as I;
    match (left, right) {
        (I::All, _) | (_, I::All) => true,
        #[cfg(test)]
        (I::Protection, I::ProtectionGrant(_) | I::ProtectionRead(_) | I::ProtectionInputs(_))
        | (I::ProtectionGrant(_) | I::ProtectionRead(_) | I::ProtectionInputs(_), I::Protection) => {
            true
        }
        (I::ProtectionGrant(modifier), I::ProtectionRead(read) | I::ProtectionInputs(read))
        | (I::ProtectionRead(read) | I::ProtectionInputs(read), I::ProtectionGrant(modifier)) => {
            !read.barred(&[]) && read.barred(&[modifier])
        }
        _ => left == right,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProtectionRead {
    iid: Iid,
    owner: Pid,
    source: Option<EffectProvenance>,
    attacking: bool,
    printed_progress: bool,
    negative_dp: bool,
}

impl ProtectionRead {
    fn source(
        game: &Game,
        registry: &Registry,
        iid: Iid,
        owner: Pid,
        source: EffectProvenance,
    ) -> Self {
        Self::context(game, registry, iid, owner, Some(source), false)
    }

    fn reduction(
        game: &Game,
        registry: &Registry,
        iid: Iid,
        owner: Pid,
        source: Option<EffectProvenance>,
    ) -> Self {
        Self::context(game, registry, iid, owner, source, true)
    }

    fn context(
        game: &Game,
        registry: &Registry,
        iid: Iid,
        owner: Pid,
        source: Option<EffectProvenance>,
        negative_dp: bool,
    ) -> Self {
        Self {
            iid,
            owner,
            source,
            negative_dp,
            attacking: game
                .current_attack
                .as_ref()
                .is_some_and(|attack| attack.attacker == iid),
            printed_progress: FieldCard::in_battle(game, registry, iid)
                .is_some_and(|card| card.printed_properties().contains(&Property::Progress)),
        }
    }

    fn barred(self, modifiers: &[Modifier]) -> bool {
        self.source.is_some_and(|source| {
            effect_is_dormant(
                modifiers,
                self.iid,
                self.owner,
                self.attacking
                    && (self.printed_progress
                        || modifiers.contains(&Modifier::Keyword(Property::Progress))),
                source,
            )
        }) || (self.negative_dp
            && immunity_bars_dp_reduction(
                modifiers,
                self.source
                    .is_some_and(|source| granted_by_opponent(self.owner, source.granter)),
            ))
    }
}

#[derive(Clone, PartialEq, Eq)]
struct ProtectionCycle {
    candidates: Vec<(Modifier, Option<EffectProvenance>)>,
    anchor: Vec<Modifier>,
    iid: Iid,
    owner: Pid,
    attacking: bool,
    printed_progress: bool,
    raw_modifiers: Vec<Modifier>,
    ranges: Vec<(usize, usize, Option<EffectProvenance>)>,
}

impl ProtectionCycle {
    fn next(&self, active: &[Modifier]) -> Vec<Modifier> {
        let progress = self.attacking
            && (self.printed_progress || active.contains(&Modifier::Keyword(Property::Progress)));
        self.candidates
            .iter()
            .filter(|(_, source)| {
                !source.is_some_and(|source| {
                    effect_is_dormant(active, self.iid, self.owner, progress, source)
                })
            })
            .map(|(modifier, _)| *modifier)
            .collect()
    }

    fn answer(&self, read: ProtectionRead) -> Option<bool> {
        self.constant_answer(|active| read.barred(active))
    }

    fn dp(&self, printed: Option<i32>) -> Option<Result<Option<i32>, ()>> {
        self.constant_answer(|active| {
            let mut modifiers = self.raw_modifiers.clone();
            self.drop_dormant(active, &mut modifiers, None);
            dp_from(printed, &modifiers)
        })
    }

    fn constant_answer<T: PartialEq>(&self, query: impl Fn(&[Modifier]) -> T) -> Option<T> {
        let answer = query(&self.anchor);
        let mut active = self.next(&self.anchor);
        // The anchor is inside the detected finite cycle; every phase must give this answer.
        while active != self.anchor {
            if query(&active) != answer {
                return None;
            }
            active = self.next(&active);
        }
        Some(answer)
    }

    fn drop_dormant(
        &self,
        active: &[Modifier],
        out: &mut Vec<Modifier>,
        mut trace: Option<&mut ModifierTrace>,
    ) {
        let progress_immune = self.attacking
            && (self.printed_progress || active.contains(&Modifier::Keyword(Property::Progress)));
        let barred: Vec<_> = self
            .ranges
            .iter()
            .filter_map(|(from, to, prov)| {
                let bar = if prov.is_some_and(|p| {
                    effect_is_dormant(active, self.iid, self.owner, progress_immune, p)
                }) {
                    RangeBar::Whole
                } else if immunity_bars_dp_reduction(
                    active,
                    prov.is_some_and(|p| granted_by_opponent(self.owner, p.granter)),
                ) {
                    RangeBar::NegativeDpOnly
                } else {
                    return None;
                };
                Some((*from, *to, bar))
            })
            .collect();
        if barred.is_empty() {
            return;
        }
        let mut i = 0usize;
        let mut kept = 0usize;
        out.retain(|m| {
            let dormant = barred.iter().any(|(from, to, bar)| {
                i >= *from
                    && i < *to
                    && match bar {
                        RangeBar::Whole => true,
                        RangeBar::NegativeDpOnly => matches!(m, Modifier::Dp(d) if *d < 0),
                    }
            });
            if dormant && let Some(trace) = trace.as_deref_mut() {
                trace.keywords.retain(|(index, _)| *index != i);
                trace.reductions.retain(|(index, _)| *index != i);
                trace.buffs.retain(|(index, _)| *index != i);
            }
            if !dormant {
                if let Some(trace) = trace.as_deref_mut() {
                    for (index, _) in &mut trace.buffs {
                        if *index == i {
                            *index = kept;
                        }
                    }
                }
                kept += 1;
            }
            i += 1;
            !dormant
        });
    }
}

#[derive(Clone, PartialEq, Eq)]
enum ProjectedRead {
    Modifiers(Vec<Modifier>),
    Dp(Option<i32>),
    Protection(bool),
    Inputs,
    Unknown,
}

fn projected_entry(entry: Option<&MemoEntry>, information: ReadInformation) -> ProjectedRead {
    match information {
        ReadInformation::Dp => entry.map_or(ProjectedRead::Dp(None), |entry| {
            let answer = entry.protection_cycle.as_ref().map_or_else(
                || Some(dp_from(entry.printed_dp, &entry.mods)),
                |cycle| cycle.dp(entry.printed_dp),
            );
            match answer {
                Some(Ok(value)) => ProjectedRead::Dp(value),
                _ => ProjectedRead::Unknown,
            }
        }),
        ReadInformation::ProtectionInputs(_) => ProjectedRead::Inputs,
        ReadInformation::ProtectionRead(read) => {
            let answer = entry
                .and_then(|entry| entry.protection_cycle.as_ref())
                .map_or_else(
                    || Some(read.barred(entry.map_or(&[], |entry| &entry.mods))),
                    |cycle| cycle.answer(read),
                );
            answer.map_or(ProjectedRead::Unknown, ProjectedRead::Protection)
        }
        #[cfg(test)]
        ReadInformation::Protection
            if entry.is_some_and(|entry| entry.protection_cycle.is_some()) =>
        {
            ProjectedRead::Unknown
        }
        ReadInformation::All | ReadInformation::ProtectionGrant(_)
            if entry.is_some_and(|entry| entry.protection_cycle.is_some()) =>
        {
            ProjectedRead::Unknown
        }
        _ => ProjectedRead::Modifiers(projected_modifiers(
            entry.map_or(&[], |entry| &entry.mods),
            information,
        )),
    }
}

fn projected_modifiers(mods: &[Modifier], information: ReadInformation) -> Vec<Modifier> {
    mods.iter()
        .copied()
        .filter(|modifier| {
            modifier_information(*modifier)
                .iter()
                .any(|written| information_overlaps(*written, information))
        })
        .collect()
}

fn projected_entries(
    entries: &[MemoEntry],
    required: &[(Iid, ReadInformation)],
) -> Vec<(Iid, ReadInformation, ProjectedRead)> {
    required
        .iter()
        .map(|(iid, information)| {
            (
                *iid,
                *information,
                projected_entry(entries.iter().find(|entry| entry.iid == *iid), *information),
            )
        })
        .collect()
}

struct FoldProducer {
    recipient: Iid,
    writes: Vec<ReadInformation>,
    reads: Vec<(Iid, ReadInformation)>,
    gates: Vec<(Iid, ReadInformation)>,
    finite_output: bool,
    invalid_writes: Vec<ReadInformation>,
}

impl FoldProducer {
    fn dependencies_for(
        &self,
        information: ReadInformation,
        proven_dp: &[Iid],
    ) -> impl Iterator<Item = (Iid, ReadInformation)> + '_ {
        let project_dp = information == ReadInformation::Dp && proven_dp.contains(&self.recipient);
        self.reads
            .iter()
            .copied()
            .chain(self.gates.iter().map(move |(iid, read)| {
                let read = match (information, *read) {
                    (
                        ReadInformation::ProtectionRead(_) | ReadInformation::ProtectionInputs(_),
                        ReadInformation::ProtectionRead(read),
                    ) => ReadInformation::ProtectionInputs(read),
                    (ReadInformation::Dp, ReadInformation::ProtectionRead(read)) if project_dp => {
                        ReadInformation::ProtectionInputs(read)
                    }
                    _ => *read,
                };
                (*iid, read)
            }))
    }
}

fn modifier_information(modifier: Modifier) -> Vec<ReadInformation> {
    use ReadInformation as I;
    match modifier {
        Modifier::Dp(0) => vec![I::DpZeroPresence],
        Modifier::Dp(_) | Modifier::BaseDp(_) | Modifier::MinDp(_) => vec![I::Dp],
        Modifier::Keyword(Property::Progress) => {
            vec![I::Keyword(Property::Progress), I::ProtectionGrant(modifier)]
        }
        Modifier::Keyword(property) => vec![I::keyword(property)],
        Modifier::FlipNegativeSecurityAttack => vec![I::SecurityAttack],
        Modifier::Immune(_) => vec![I::ProtectionGrant(modifier)],
        Modifier::PlayCost(_) => vec![I::PlayCost],
        Modifier::AddColor(_) | Modifier::OverrideColors(_) => vec![I::Colors],
        Modifier::NameOverride(_) => vec![I::Name],
        Modifier::AddTrait(_) => vec![I::Traits],
        Modifier::TreatedAsDigimon(_) => vec![I::CardType, I::Dp],
        Modifier::AddTiming { .. } => vec![I::AddedTiming],
        Modifier::Restrict(_)
        | Modifier::SuppressCheckedOptionSecurity
        | Modifier::AttackUnsuspended(_)
        | Modifier::VortexAttackPlayer
        | Modifier::BlitzAttackUnsuspended
        | Modifier::UnsuspendTax
        | Modifier::DpDeletionCapBonus { .. }
        | Modifier::XrosWildcard
        | Modifier::UnderCardTrashGuard(_) => vec![I::Other],
    }
}

fn persistent_information(apply: &PersistentApply) -> Vec<ReadInformation> {
    use ReadInformation as I;
    match apply {
        PersistentApply::Counted { grants, .. } => grants
            .iter()
            .flat_map(|grant| match grant {
                CountedModifier::Dp(0) => vec![I::DpZeroPresence],
                CountedModifier::Dp(_) => vec![I::Dp, I::DpZeroPresence],
                CountedModifier::SecurityAttack(_) | CountedModifier::SecurityAttackPer { .. } => {
                    vec![I::SecurityAttack]
                }
                CountedModifier::Keyword { property, .. } => {
                    modifier_information(Modifier::Keyword(*property))
                }
            })
            .collect(),
        PersistentApply::RecipientCountedDp { amount: 0, .. } => vec![I::DpZeroPresence],
        PersistentApply::RecipientCountedDp { .. } => vec![I::Dp, I::DpZeroPresence],
        PersistentApply::RecipientCountedSecurityAttack { .. } => vec![I::SecurityAttack],
        PersistentApply::DigivolutionColors => vec![I::Colors],
        #[cfg(test)]
        PersistentApply::DpAndKeyword(_) | PersistentApply::KeywordCounter(_) => vec![I::All],
        #[cfg(test)]
        PersistentApply::KeywordReader(_) => vec![I::Dp, I::Protection, I::Other],
        PersistentApply::RecipientConditional { grants, .. } => grants
            .iter()
            .flat_map(|modifier| modifier_information(modifier.widen()))
            .collect(),
        PersistentApply::KeywordGate { grants, .. }
        | PersistentApply::RecipientKeywordConditional { grants, .. }
        | PersistentApply::DpThresholdKeyword { grants, .. } => grants
            .iter()
            .flat_map(|property| modifier_information(Modifier::Keyword(*property)))
            .collect(),
        PersistentApply::Conditional { grants, .. }
        | PersistentApply::SourceDpThresholdGrant { grants }
        | PersistentApply::SourceDvCountThresholdGrant { grants } => grants
            .iter()
            .flat_map(|modifier| modifier_information(*modifier))
            .collect(),
    }
}

fn persistent_output_is_finite(apply: &PersistentApply) -> bool {
    matches!(
        apply,
        PersistentApply::Conditional { .. }
            | PersistentApply::Counted { .. }
            | PersistentApply::RecipientCountedDp { .. }
            | PersistentApply::RecipientCountedSecurityAttack { .. }
            | PersistentApply::RecipientKeywordConditional { .. }
            | PersistentApply::DigivolutionColors
            | PersistentApply::RecipientConditional { .. }
            | PersistentApply::KeywordGate { .. }
            | PersistentApply::DpThresholdKeyword { .. }
            | PersistentApply::SourceDpThresholdGrant { .. }
            | PersistentApply::SourceDvCountThresholdGrant { .. }
    )
}

fn persistent_is_counted(apply: &PersistentApply) -> bool {
    matches!(
        apply,
        PersistentApply::Counted { .. }
            | PersistentApply::RecipientCountedDp { .. }
            | PersistentApply::RecipientCountedSecurityAttack { .. }
    )
}

fn counted_delta(amount: i32, count: usize) -> Result<i32, ()> {
    i32::try_from(i128::from(amount) * count as i128).map_err(|_| ())
}

/// One remembered fold: the question, and the answer shared with everyone who asks it again.
#[derive(Clone, PartialEq, Eq)]
struct MemoEntry {
    iid: Iid,
    depth: ReadDepth,
    printed_dp: Option<i32>,
    mods: Rc<Vec<Modifier>>,
    protection_cycle: Option<Rc<ProtectionCycle>>,
}

impl FoldMemo {
    fn entry(&self, game: &Game, registry: &Registry, iid: Iid, mods: Vec<Modifier>) -> MemoEntry {
        MemoEntry {
            iid,
            depth: ReadDepth::FULL,
            printed_dp: FieldCard::at(game, registry, iid).and_then(|card| card.printed_dp().raw()),
            mods: Rc::new(mods),
            protection_cycle: self
                .protection_cycles
                .borrow()
                .iter()
                .find(|(recipient, _)| *recipient == iid)
                .map(|(_, cycle)| Rc::clone(cycle)),
        }
    }

    /// Nested live reads use the previous state; a newly discovered dependency starts static.
    /// Explicit reads retain the lower-depth memo, releasing table borrows before any fold.
    fn fold(
        &self,
        game: &Game,
        registry: &Registry,
        iid: Iid,
        budget: ReadBudget<'_>,
    ) -> Rc<Vec<Modifier>> {
        let depth = budget.depth;
        if let Some(previous) = &self.previous {
            self.read(budget, iid, budget.information);
            if let Ok(table) = self.entries.try_borrow()
                && let Some(hit) = table.iter().find(|e| e.iid == iid)
            {
                return Rc::clone(&hit.mods);
            }
            let mods = previous.iter().find(|e| e.iid == iid).map_or_else(
                || Rc::new(initial_modifiers(game, registry, iid, budget)),
                |entry| Rc::clone(&entry.mods),
            );
            if !budget.probe_reads.is_some_and(|reads| reads.stopped.get())
                && let Ok(mut table) = self.entries.try_borrow_mut()
            {
                table.push(MemoEntry {
                    iid,
                    depth,
                    printed_dp: FieldCard::at(game, registry, iid)
                        .and_then(|card| card.printed_dp().raw()),
                    mods: Rc::clone(&mods),
                    protection_cycle: previous
                        .iter()
                        .find(|entry| entry.iid == iid)
                        .and_then(|entry| entry.protection_cycle.clone()),
                });
            }
            return mods;
        }
        if let Ok(table) = self.entries.try_borrow()
            && let Some(hit) = table.iter().find(|e| e.iid == iid && e.depth == depth)
        {
            return Rc::clone(&hit.mods);
        }
        let mods = Rc::new(collect_modifiers_fold(
            game,
            registry,
            iid,
            ReadBudget {
                memo: Some(self),
                ..budget
            },
            None,
        ));
        if !budget.probe_reads.is_some_and(|reads| reads.stopped.get())
            && let Ok(mut table) = self.entries.try_borrow_mut()
        {
            table.push(MemoEntry {
                iid,
                depth,
                printed_dp: FieldCard::at(game, registry, iid)
                    .and_then(|card| card.printed_dp().raw()),
                mods: Rc::clone(&mods),
                protection_cycle: None,
            });
        }
        mods
    }

    fn read(&self, budget: ReadBudget<'_>, iid: Iid, information: ReadInformation) {
        if let Some(source) = budget.evaluating
            && let Ok(mut producers) = self.producers.try_borrow_mut()
            && let Some(producer) = producers.get_mut(source)
            && !producer.reads.contains(&(iid, information))
        {
            producer.reads.push((iid, information));
        }
    }

    fn producer(
        &self,
        recipient: Iid,
        writes: Vec<ReadInformation>,
        finite_output: bool,
    ) -> Option<usize> {
        let mut producers = self.producers.try_borrow_mut().ok()?;
        if let Some(index) = producers
            .iter()
            .position(|producer| producer.recipient == recipient && producer.writes == writes)
        {
            producers.get_mut(index)?.finite_output &= finite_output;
            return Some(index);
        }
        let index = producers.len();
        producers.push(FoldProducer {
            recipient,
            writes,
            reads: Vec::new(),
            gates: Vec::new(),
            finite_output,
            invalid_writes: Vec::new(),
        });
        Some(index)
    }

    fn required_reads(
        &self,
        iid: Iid,
        information: ReadInformation,
        proven_dp: &[Iid],
    ) -> Vec<(Iid, ReadInformation)> {
        let mut required = vec![(iid, information)];
        let Ok(producers) = self.producers.try_borrow() else {
            return required;
        };
        let mut cursor = 0;
        while let Some((iid, information)) = required.get(cursor).copied() {
            cursor += 1;
            for producer in producers.iter().filter(|producer| {
                producer.recipient == iid
                    && producer
                        .writes
                        .iter()
                        .any(|written| information_overlaps(*written, information))
            }) {
                for read in producer.dependencies_for(information, proven_dp) {
                    if !required.contains(&read) {
                        required.push(read);
                    }
                }
            }
        }
        required
    }

    fn has_invalid_output(
        &self,
        required: &[(Iid, ReadInformation)],
        entries: &[MemoEntry],
    ) -> bool {
        self.producers.try_borrow().map_or(true, |producers| {
            producers.iter().any(|producer| {
                required.iter().any(|(iid, information)| {
                    if producer.recipient != *iid {
                        return false;
                    }
                    producer.invalid_writes.iter().any(|invalid| {
                        let irrelevant_magnitude = *invalid == ReadInformation::Dp
                            && *information == ReadInformation::Dp
                            && !producer.writes.contains(&ReadInformation::All)
                            && !producer.writes.contains(&ReadInformation::CardType)
                            && projected_entry(
                                entries.iter().find(|entry| entry.iid == *iid),
                                *information,
                            ) == ProjectedRead::Dp(None);
                        information_overlaps(*invalid, *information) && !irrelevant_magnitude
                    })
                })
            })
        })
    }

    fn has_feedback(
        &self,
        required: &[(Iid, ReadInformation)],
        changing: &[(Iid, ReadInformation)],
        proven_dp: &[Iid],
    ) -> bool {
        let Ok(producers) = self.producers.try_borrow() else {
            return true;
        };
        for start in changing {
            let mut pending = vec![*start];
            let mut visited = Vec::new();
            while let Some((iid, information)) = pending.pop() {
                if visited.contains(&(iid, information)) {
                    continue;
                }
                visited.push((iid, information));
                for producer in producers.iter().filter(|producer| {
                    producer.recipient == iid
                        && producer
                            .writes
                            .iter()
                            .any(|written| information_overlaps(*written, information))
                }) {
                    for dependency in producer.dependencies_for(information, proven_dp) {
                        if dependency == *start {
                            return true;
                        }
                        if required.contains(&dependency) {
                            pending.push(dependency);
                        }
                    }
                }
            }
        }
        false
    }

    /// Fixed payloads can only form finitely many ordered subsets on an unchanged board.
    fn finite_outputs(&self, required: &[(Iid, ReadInformation)]) -> bool {
        let Ok(producers) = self.producers.try_borrow() else {
            return false;
        };
        producers
            .iter()
            .filter(|producer| {
                required.iter().any(|(iid, information)| {
                    producer.recipient == *iid
                        && producer
                            .writes
                            .iter()
                            .any(|written| information_overlaps(*written, *information))
                })
            })
            .all(|producer| producer.finite_output)
    }
}

/// The depth, root-local fold memo and observer of one derived board read.
/// `nested()` preserves its observation session; attaching an observer starts a fresh memo.
/// All fields are private: a card cannot raise the depth or detach the observer.
#[derive(Clone, Copy)]
pub struct ReadBudget<'m> {
    depth: ReadDepth,
    convergent: bool,
    source_history: bool,
    evaluating: Option<usize>,
    information: ReadInformation,
    /// `None` = this read starts a fold tree of its own, so [`ReadBudget::modifiers`] gives it a
    /// fresh table to share downwards. A handle built off a raw `&Game` is always in that case.
    memo: Option<&'m FoldMemo>,
    cache: Option<&'m ReadCache<'m>>,
    probe_reads: Option<&'m ProbeReads>,
    read_fault: Option<&'m Cell<Option<EngineFault>>>,
}

impl ReadBudget<'_> {
    /// The budget every board read outside a fold starts from.
    pub(crate) const FULL: ReadBudget<'static> = ReadBudget {
        depth: ReadDepth::FULL,
        convergent: true,
        source_history: false,
        evaluating: None,
        information: ReadInformation::All,
        memo: None,
        cache: None,
        probe_reads: None,
        read_fault: None,
    };

    /// A fresh fold tree at an explicit level — the `_at` entry points' budget.
    pub(crate) fn at(depth: ReadDepth) -> ReadBudget<'static> {
        ReadBudget {
            depth,
            convergent: false,
            ..Self::FULL
        }
    }

    fn for_information(self, information: ReadInformation) -> Self {
        Self {
            information,
            ..self
        }
    }

    #[cfg(test)]
    fn observe(self, iid: Iid, information: ReadInformation) {
        if let Some(memo) = self.memo {
            memo.read(self, iid, information);
        }
    }

    fn producing(self, recipient: Iid, writes: Vec<ReadInformation>, finite_output: bool) -> Self {
        let evaluating = self
            .memo
            .filter(|memo| memo.previous.is_some())
            .and_then(|memo| memo.producer(recipient, writes, finite_output));
        Self { evaluating, ..self }
    }

    fn gate(self, iid: Iid, read: ProtectionRead) {
        if let Some(memo) = self.memo
            && let Some(index) = self.evaluating
            && let Ok(mut producers) = memo.producers.try_borrow_mut()
            && let Some(producer) = producers.get_mut(index)
        {
            let read = (iid, ReadInformation::ProtectionRead(read));
            if !producer.gates.contains(&read) {
                producer.gates.push(read);
            }
        }
    }

    /// The budget a read made FROM this level gets: one level down, same shared memo.
    #[must_use]
    fn nested(self) -> Self {
        ReadBudget {
            depth: self.depth.nested(),
            convergent: self.convergent && self.memo.is_none(),
            source_history: false,
            ..self
        }
    }

    fn is_static(self) -> bool {
        self.depth.is_static()
    }

    /// `iid`'s modifiers at this budget's level — through the shared memo when there is one, and
    /// otherwise through a table this read creates and hands down its own recursion.
    fn modifiers(self, game: &Game, registry: &Registry, iid: Iid) -> Rc<Vec<Modifier>> {
        match self.memo {
            Some(memo) => memo.fold(game, registry, iid, self),
            None if self.convergent => Rc::new(collect_modifiers_at(game, registry, iid, self)),
            None => FoldMemo::default().fold(game, registry, iid, self),
        }
    }

    fn dp_from_modifiers(self, iid: Iid, printed: Option<i32>, mods: &[Modifier]) -> Option<i32> {
        match dp_from(printed, mods) {
            Ok(value) => value,
            Err(()) => {
                // Nested reads retain Unknown in the dependency graph until it settles.
                if self.memo.is_none_or(|memo| memo.previous.is_none())
                    && let Some(fault) = self.read_fault
                {
                    fault.set(
                        fault
                            .get()
                            .or(Some(EngineFault::PersistentReadDidNotSettle { iid })),
                    );
                }
                None
            }
        }
    }
}

// Visibility is always relative to the player answering the current question.
pub(in crate::internals) fn probe_card_unknown(
    zone: ZoneId,
    owner: Pid,
    face_up: bool,
    chooser: Pid,
) -> bool {
    match zone {
        ZoneId::Deck(_) | ZoneId::EggDeck(_) => true,
        ZoneId::Security(_) => !face_up,
        ZoneId::Hand(_) => owner != chooser,
        // §4-7-9/10: a face-down slot of the stack is known to its owner alone.
        ZoneId::Under(_, UnderPile::Stack) => !face_up && (owner != chooser),
        _ => false,
    }
}

/// Whether slot `ix` of the field instance `iid`'s stack lies face down (`None`: no such slot).
pub(in crate::internals) fn stack_slot_face_down(g: &Game, iid: Iid, ix: usize) -> Option<bool> {
    g.players
        .iter()
        .flat_map(|pl| pl.battle.iter().chain(pl.breeding.iter()))
        .find(|inst| inst.iid == iid)
        .and_then(|inst| inst.stack.get(ix))
        .map(|c| c.face_down)
}

pub(in crate::internals) struct ProbeReads {
    chooser: Pid,
    answer_index: usize,
    armed: bool,

    pub(in crate::internals) cursor: std::cell::Cell<usize>,
    pub(in crate::internals) stopped: std::cell::Cell<bool>,
    // Remember the cursor at the first blocked attempt, before a callback can consume
    // an answer using an opaque result. Its eventual cursor cannot classify that stop.
    pub(in crate::internals) before_answer: std::cell::Cell<bool>,
}

impl ProbeReads {
    pub(in crate::internals) fn new(
        chooser: Pid,
        answer_index: usize,
        cursor: usize,
        armed: bool,
    ) -> Self {
        Self {
            chooser,
            answer_index,
            armed,

            cursor: std::cell::Cell::new(cursor),
            stopped: std::cell::Cell::new(false),
            before_answer: std::cell::Cell::new(false),
        }
    }

    pub(in crate::internals) fn stop_unknown(&self) {
        if !self.stopped.replace(true) {
            self.before_answer
                .set(self.cursor.get() <= self.answer_index);
        }
    }

    pub(in crate::internals) fn is_speculative(&self) -> bool {
        self.armed || self.cursor.get() > self.answer_index
    }

    pub(in crate::internals) fn blocks_known_identity(
        &self,
        known: crate::decision::information::KnownIdentity,
        viewer: Pid,
    ) -> bool {
        if self.is_speculative() && (!known.visible_to(viewer) || !known.visible_to(self.chooser)) {
            self.stop_unknown();
        }
        self.stopped.get()
    }

    pub(in crate::internals) fn blocks(&self, zone: ZoneId, owner: Pid, face_up: bool) -> bool {
        if self.is_speculative() && probe_card_unknown(zone, owner, face_up, self.chooser) {
            self.stop_unknown();
        }
        self.stopped.get()
    }
}

/// The ONE board handle an effect reads through — an event effect's `Ctx::game` and a persistent
/// closure's `PersistentCtx::game` are this same type, differing only in the budget they carry.
/// It is a `&Game` with the right to start a FRESH, unbudgeted read stripped off it, and a
/// [`ReadBudget`] welded on in its place.
///
/// Every read that restarts the fold (`collect_modifiers`, `effective_dp`, `has_keyword`,
/// `effective_colors`, `restriction_active`, `effective_play_cost`, … and the whole `_at` family)
/// takes a **concrete `&Game`**. A `Board` never yields one to a card file: its `game` field is
/// private to this module, it does not `Deref`, [`Board::raw`] is engine-only, and the one trait
/// it implements ([`BoardRead`]) is sealed on a method only this module can name. So "you may
/// restart the fold iff you hold a `&Game`" is a compile-time fact — and a card file, handed a
/// `Board` and never a `&Game`, structurally cannot. The budgeted reads are the inherent methods
/// below; they take NO depth argument, because the depth is the handle's, so there is no number
/// for a card to substitute.
///
/// It has NO public field. Its predecessor projected `game.players` /
/// `game.current_attack` out as `pub` fields so ~170 card reads could keep their spelling — and
/// that projection was a second door: a `&Player` reaches `Instance::buffs` and `Buff::kind`, so a
/// closure could read a `BuffKind::OverrideCardInfo` name (or any future immunity-relevant
/// instance field) straight off the buff list, past the §15-15-5 read-time gate that
/// `name_override_at` and the other budgeted reads apply. Both doors — the field and the
/// `BoardRead::players()` method that returned the same slice — are gone; what an effect can read
/// of the board is now exactly the [`BoardRead`] named queries plus the budgeted inherent methods
/// below, none of which hand out a `Player`, an `Instance` or a `Buff`.
///
/// This REPLACED a source-text guard test (`cards::guard::
/// a_persistent_closure_reads_the_board_through_its_context`, deleted in review triage) that
/// scanned card files for the forbidden call. Four ways past it were demonstrated — naming the
/// `_at` form with an explicit `ReadDepth::FULL`, spelling the free function through a different
/// path, building a fresh full-budget `PersistentCtx` in the closure, and three `pub(crate)`
/// FULL-depth reads the denylist had simply missed — and all four now fail to compile for the
/// same reason: none of them can produce the `&Game` they need. To re-verify, edit any card
/// closure to try one and check that `cargo check -p engine-core` reports E0308 "expected
/// `&Game`, found `Board`".
///
/// The transitive half is enforced by the same rule with no extra machinery: a helper a card can
/// call must take [`BoardRead`] or a `Board`, and neither body can reach a fold-restarting read
/// either. That the shared static helpers really are fold-free is therefore a fact the compiler
/// checks, not a claim in a comment.
#[derive(Clone, Copy)]
pub struct Board<'a> {
    /// PRIVATE ON PURPOSE — see the type doc. Handing this out re-opens the recursion, and
    /// projecting any of its `Player`/`Instance` data out re-opens the buff walk.
    game: &'a Game,
    /// What a derived read made through this handle may spend, and the fold memo it shares.
    /// Private: a closure that could raise it back to [`ReadDepth::FULL`] would be back where
    /// Started.
    budget: ReadBudget<'a>,
    /// §3-1-2 whose seat this handle reads for — the controller of the effect holding it. Carried
    /// on the type so a per-zone read can be answered from the viewer's side rather than from a
    /// seat the caller passes in.
    viewer: Pid,
}

/// Card queries retain the runtime board's complete read budget.
#[derive(Clone, Copy)]
pub struct CardBoard<'a> {
    board: Board<'a>,
}

impl<'a> CardBoard<'a> {
    pub(in crate::internals) fn from_runtime(board: Board<'a>) -> Self {
        Self { board }
    }
    pub(in crate::internals) fn runtime(self) -> Board<'a> {
        self.board
    }
    pub(in crate::internals) fn with_probe_reads(self, reads: Option<&'a ProbeReads>) -> Self {
        Self::from_runtime(self.board.with_probe_reads(reads))
    }
    pub(in crate::internals) fn with_read_fault(
        self,
        fault: Option<&'a Cell<Option<EngineFault>>>,
    ) -> Self {
        Self::from_runtime(self.board.with_read_fault(fault))
    }
    fn resolve(self, reference: &crate::InstanceRef) -> Option<Iid> {
        self.board
            .resolve_reference::<crate::CardIdentities>(reference)
    }
    pub(in crate::internals) fn expose(self, iid: Iid) -> crate::InstanceRef {
        crate::InstanceRef::new(&self.board.game.reference_domain, iid)
    }
    #[cfg(test)]
    pub fn test_full(game: &'a Game, viewer: Pid) -> Self {
        Self::from_runtime(Board::full(game, viewer))
    }

    #[cfg(test)]
    pub fn test_reference(self, iid: Iid) -> crate::InstanceRef {
        self.expose(iid)
    }
    pub fn memory(self) -> i32 {
        self.board.memory()
    }
    pub fn turn(self) -> Pid {
        self.board.turn()
    }
    pub fn phase(self) -> Phase {
        self.board.phase()
    }
    pub fn turn_count(self) -> u32 {
        self.board.turn_count()
    }
    pub fn battle(self, player: Pid) -> impl Iterator<Item = CardInstanceRead<'a>> + 'a {
        self.board.battle(player).map(InstanceRead::projected)
    }
    pub fn breeding(self, player: Pid) -> impl Iterator<Item = CardInstanceRead<'a>> + 'a {
        self.board.breeding(player).map(InstanceRead::projected)
    }
    pub fn instance(self, reference: &crate::InstanceRef) -> Option<CardInstanceRead<'a>> {
        self.board
            .instance(self.resolve(reference)?)
            .map(InstanceRead::projected)
    }
    pub fn hand_len(self, player: Pid) -> usize {
        self.board.hand_len(player)
    }
    pub fn own_hand(self) -> CardNumbers<'a> {
        self.board.own_hand()
    }
    #[cfg(test)]
    pub fn own_security_matching(
        self,
        registry: impl RegistryRead<'a>,
        filter: CardFilter,
    ) -> impl Iterator<Item = usize> + 'a {
        self.board.own_security_matching(registry, filter)
    }
    pub fn trash_len(self, player: Pid) -> usize {
        self.board.trash_len(player)
    }
    pub fn trash(self, player: Pid) -> CardNumbers<'a> {
        self.board.trash(player)
    }
    pub fn security_len(self, player: Pid) -> usize {
        self.board.security_len(player)
    }
    /// Cards held by another processing remain counted but cannot pay a security cost.
    pub fn security_available_len(self, player: Pid) -> usize {
        self.board.security_available_len(player)
    }
    pub fn security_face_up(self, player: Pid) -> impl Iterator<Item = (usize, &'a CardId)> + 'a {
        self.board.security_face_up(player)
    }
    pub fn top_face_down_security(self, player: Pid) -> Option<usize> {
        self.board.top_face_down_security(player)
    }
    pub fn deck_len(self, player: Pid) -> usize {
        self.board.deck_len(player)
    }
    pub fn egg_deck_len(self, player: Pid) -> usize {
        self.board.egg_deck_len(player)
    }
    pub fn current_attack(self) -> Option<crate::AttackStateData<crate::CardIdentities>> {
        self.board.current_attack().cloned().map(|attack| {
            match attack.map_references(&mut crate::internals::reference::ExposeReferences::new(
                self.board.game,
            )) {
                Ok(attack) => attack,
                Err(never) => match never {},
            }
        })
    }
    pub fn live_top(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> Option<FieldCard<'a>> {
        self.board.live_top(registry, self.resolve(reference)?)
    }
    pub fn live_field_top(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> Option<FieldCard<'a>> {
        self.board
            .live_field_top(registry, self.resolve(reference)?)
    }
    pub fn is_battle_option(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.is_battle_option(registry, iid))
    }
    pub fn can_move_to_breeding(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.can_move_to_breeding(registry, iid))
    }
    pub fn dp(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> crate::CardNumber<i32> {
        self.resolve(reference).map_or_else(
            || crate::CardNumber::from_option(None),
            |iid| self.board.dp(registry, iid),
        )
    }
    pub fn has_keyword(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
        keyword: Property,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.has_keyword(registry, iid, keyword))
    }
    pub fn effective_colors(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> Vec<Color> {
        self.resolve(reference)
            .map_or_else(Vec::new, |iid| self.board.effective_colors(registry, iid))
    }
    pub fn has_security_attack(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.has_security_attack(registry, iid))
    }
    pub fn restricted(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
        restriction: Restriction,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.restricted(registry, iid, restriction))
    }
    pub fn shares_name(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
        other: &crate::InstanceRef,
    ) -> bool {
        self.resolve(reference)
            .zip(self.resolve(other))
            .is_some_and(|(reference, other)| self.board.shares_name(registry, reference, other))
    }
    pub fn name_identities(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> Vec<crate::NameIdentity<'a>> {
        self.resolve(reference)
            .map_or_else(Vec::new, |iid| self.board.name_identities(registry, iid))
    }
    pub fn effective_play_cost(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> crate::CardNumber<i32> {
        self.resolve(reference)
            .map_or(crate::CardNumber::ABSENT, |iid| {
                self.board.effective_play_cost(registry, iid)
            })
    }
    pub fn play_cost(
        self,
        question: crate::PlayCostQuestion,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> crate::CardNumber<i32> {
        self.resolve(reference)
            .map_or(crate::CardNumber::ABSENT, |iid| {
                self.board.play_cost(question, registry, iid)
            })
    }
    pub fn has_dp(self, registry: impl RegistryRead<'a>, reference: &crate::InstanceRef) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.has_dp(registry, iid))
    }
    /// Ask which timing the battle actor holds, independently of whether it can activate now.
    pub fn has_effect_timing(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
        timing: When,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.has_effect_timing(registry, iid, timing))
    }

    pub fn has_on_deletion(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.has_on_deletion(registry, iid))
    }
    pub fn is_field_digimon(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.is_field_digimon(registry, iid))
    }
    pub fn shares_name_with_card(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
        card: LiveCard<'_>,
    ) -> bool {
        self.resolve(reference)
            .is_some_and(|iid| self.board.shares_name_with_card(registry, iid, card))
    }
    pub fn candidate_name_contains_source_name(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
        candidate: &impl crate::CardFacts,
    ) -> bool {
        self.resolve(reference).is_some_and(|iid| {
            self.board
                .candidate_name_contains_source_name(registry, iid, candidate)
        })
    }
    pub fn legal(
        self,
        registry: impl RegistryRead<'a>,
        filter: &crate::InstanceFilter,
        chooser: Pid,
    ) -> Vec<crate::InstanceRef> {
        let Some(filter) = self
            .board
            .resolve_card_references(filter.clone().map_references(
                &mut crate::internals::reference::LowerReferences::new(self.board.game),
            ))
        else {
            return Vec::new();
        };
        self.board
            .legal(registry, &filter, chooser)
            .into_iter()
            .map(|iid| self.expose(iid))
            .collect()
    }

    pub fn matching(
        self,
        registry: impl RegistryRead<'a>,
        filter: crate::InstanceFilter,
        controller: Pid,
    ) -> Vec<crate::InstanceRef> {
        let Some(filter) = self.board.resolve_card_references(filter.map_references(
            &mut crate::internals::reference::LowerReferences::new(self.board.game),
        )) else {
            return Vec::new();
        };
        self.board
            .matching(registry, &filter, controller)
            .into_iter()
            .map(|iid| self.expose(iid))
            .collect()
    }

    pub(crate) fn digivolution_trash_positions(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
        by_effect: bool,
    ) -> DigivolutionTrashPositions {
        self.resolve(reference)
            .map_or_else(DigivolutionTrashPositions::default, |iid| {
                self.board
                    .digivolution_trash_positions(registry, iid, by_effect)
            })
    }

    pub(in crate::internals) fn effective_names(
        self,
        registry: impl RegistryRead<'a>,
        reference: &crate::InstanceRef,
    ) -> Vec<&'a str> {
        self.resolve(reference)
            .map_or_else(Vec::new, |iid| self.board.effective_names(registry, iid))
    }
}

/// A positional window still counts protected cards; a chosen cost uses only `open`.
#[derive(Default)]
pub(crate) struct DigivolutionTrashPositions {
    pub(crate) guarded_at_all: bool,
    pub(crate) digivolution_cards: usize,
    pub(crate) open: Vec<usize>,
}

pub(in crate::internals) fn query_board_cached<T>(
    game: &Game,
    viewer: Pid,
    registry: &Registry,
    query: impl FnOnce(Board<'_>) -> T,
) -> Result<T, EngineFault> {
    let cache = ReadCache::new(game, registry);
    query_board(game, viewer, |board| query(board.with_read_cache(&cache)))
}

/// Read a board without publishing a placeholder when a necessary dependency cannot settle.
pub fn query_board<T>(
    game: &Game,
    viewer: Pid,
    query: impl FnOnce(Board<'_>) -> T,
) -> Result<T, EngineFault> {
    let fault = Cell::new(None);
    let value = query(Board::full(game, viewer).with_read_fault(Some(&fault)));
    match fault.get() {
        Some(fault) => Err(fault),
        None => Ok(value),
    }
}

impl<'a> Board<'a> {
    pub fn instance_by_reference(self, reference: &crate::InstanceRef) -> Option<InstanceRead<'a>> {
        let iid = self.resolve_reference::<crate::CardIdentities>(reference)?;
        self.instance(iid)
    }

    pub(in crate::internals) fn resolve_reference<I: crate::internals::reference::ReadIdentity>(
        self,
        reference: &I::Instance,
    ) -> Option<Iid> {
        self.resolve_card_references(
            I::resolve(&self.game.reference_domain, reference)
                .ok_or(crate::internals::reference::ForeignReference),
        )
    }

    pub(in crate::internals) fn resolve_card_references<T>(
        self,
        result: Result<T, crate::internals::reference::ForeignReference>,
    ) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(_) => {
                self.reject_foreign_reference();
                None
            }
        }
    }

    pub(in crate::internals) fn reject_foreign_reference(self) {
        if let Some(fault) = self.read_fault() {
            fault.set(fault.get().or(Some(EngineFault::InvalidCardIdentity)));
        }
    }

    pub fn option_use_cost(
        self,
        registry: impl RegistryRead<'a>,
        owner: Pid,
        zone: CardZone,
        card: &impl CardFacts,
    ) -> crate::CardNumber<i32> {
        card.answer_option_cost(crate::OptionCostQuery::new(
            self,
            registry.read_registry().raw(),
            owner,
            zone,
        ))
    }

    pub(in crate::internals) fn trash_indices_of(
        self,
        player: Pid,
        identities: &[CardRefId],
    ) -> Vec<usize> {
        self.game.players.get(player).map_or_else(Vec::new, |p| {
            p.trash
                .iter()
                .enumerate()
                .filter(|(_, card)| identities.contains(&card.identity))
                .map(|(index, _)| index)
                .collect()
        })
    }

    /// Wrap a board at full budget — an event effect's handle, and the entry point of any read
    /// that is not already inside a fold. Takes a `&Game`, which is exactly the credential this
    /// type exists to consume: whoever can call this could already have read unbudgeted, so
    /// nothing is granted that was not already held.
    pub(crate) fn full(game: &'a Game, viewer: Pid) -> Self {
        Board::at(game, ReadBudget::FULL, viewer)
    }

    /// The same wrap at an explicit budget — the in-fold constructor.
    pub(in crate::internals) fn at(game: &'a Game, budget: ReadBudget<'a>, viewer: Pid) -> Self {
        Board {
            game,
            budget,
            viewer,
        }
    }

    /// A new observation session must not reuse a previous session's fold answers.
    pub(in crate::internals) fn with_probe_reads(mut self, reads: Option<&'a ProbeReads>) -> Self {
        self.budget.probe_reads = reads;
        self.budget.memo = None;
        self.budget.cache = None;
        self
    }

    pub(in crate::internals) fn with_read_fault(
        mut self,
        fault: Option<&'a Cell<Option<EngineFault>>>,
    ) -> Self {
        self.budget.read_fault = fault;
        self.budget.memo = None;
        self.budget.cache = None;
        self
    }

    pub(in crate::internals) fn with_read_cache(mut self, cache: &'a ReadCache<'a>) -> Self {
        self.budget.cache = Some(cache);
        self
    }

    pub(in crate::internals) fn read_cache(self) -> Option<&'a ReadCache<'a>> {
        self.budget.cache
    }

    pub(in crate::internals) fn read_fault(self) -> Option<&'a Cell<Option<EngineFault>>> {
        self.budget.read_fault
    }

    pub(in crate::internals) fn dp_from_modifiers(
        self,
        iid: Iid,
        printed: Option<i32>,
        mods: &[Modifier],
    ) -> Option<i32> {
        self.budget.dp_from_modifiers(iid, printed, mods)
    }

    pub(in crate::internals) fn reject_persistent_output(self, iid: Iid) {
        self.reject_information(iid, vec![ReadInformation::All]);
    }

    fn reject_information(self, iid: Iid, invalid: Vec<ReadInformation>) {
        if let Some(memo) = self.budget.memo
            && let Some(index) = self.budget.evaluating
            && let Ok(mut producers) = memo.producers.try_borrow_mut()
            && let Some(producer) = producers.get_mut(index)
        {
            let invalid = if invalid.contains(&ReadInformation::All) {
                producer.writes.clone()
            } else {
                invalid
            };
            for information in invalid {
                if !producer.invalid_writes.contains(&information) {
                    producer.invalid_writes.push(information);
                }
            }
        } else if let Some(fault) = self.read_fault() {
            fault.set(
                fault
                    .get()
                    .or(Some(EngineFault::PersistentReadDidNotSettle { iid })),
            );
        }
    }

    pub(in crate::internals) fn probe_reads(self) -> Option<&'a ProbeReads> {
        self.budget.probe_reads
    }

    pub(in crate::internals) fn for_viewer(mut self, viewer: Pid) -> Self {
        self.viewer = viewer;
        self
    }

    /// §3-1-2 the seat this handle reads for.
    pub(in crate::internals) fn viewer(self) -> Pid {
        self.viewer
    }

    /// §4-6 the hand of the seat this handle reads for. It takes NO player argument on purpose:
    /// §3-1-2-2-1 makes every other hand a non-public area, and a method that cannot name a seat
    /// cannot name the wrong one. Another seat's hand answers its SIZE only
    /// ([`BoardRead::hand_len`]).
    pub(crate) fn own_hand(self) -> CardNumbers<'a> {
        let cards = self
            .game
            .players
            .get(self.viewer)
            .map_or(&[][..], |pl| pl.hand.as_slice());
        if !cards.is_empty()
            && self
                .probe_reads()
                .is_some_and(|r| r.blocks(ZoneId::Hand(self.viewer), self.viewer, false))
        {
            return CardNumbers::new(&[]);
        }
        CardNumbers::new(cards)
    }

    /// Which SLOTS of the reader's OWN security stack hold a card matching `filter` — the read a
    /// card whose own text sends an effect looking ("Search your security stack …") makes. §1-3-1:
    /// "Any card text that conflicts with the Official Rules will be prioritized over the rules",
    /// which is what lets it read past §3-1-2-2-1 at all — and that authorisation is printed on the
    /// card doing the looking, so like [`Self::own_hand`] this takes NO seat: a method that cannot
    /// name a seat cannot name the opponent's stack.
    ///
    /// POSITIONS ONLY — a matching face-down card is still never named. Same discipline as
    /// `printed_number_is_any`: a comparator, not an accessor. To let the player CHOOSE among the
    /// matches, hand the same `filter` to [`crate::Ctx::pick_zone_cards_prompt`], which builds the
    /// option list engine-side.
    #[cfg(test)]
    pub(crate) fn own_security_matching(
        self,
        registry: impl RegistryRead<'a>,
        filter: CardFilter,
    ) -> impl Iterator<Item = usize> + 'a {
        let registry = registry.read_registry().raw();

        self.game
            .players
            .get(self.viewer)
            .map_or(&[][..], |pl| pl.security.as_slice())
            .iter()
            .enumerate()
            .take_while(move |(_, s)| {
                if self
                    .probe_reads()
                    .is_some_and(|r| r.blocks(ZoneId::Security(self.viewer), self.viewer, s.faceup))
                {
                    return false;
                }
                let _ = s;
                true
            })
            .filter(move |(_, s)| filter.matches(registry.read_registry().get(&s.card)))
            .map(|(i, _)| i)
    }

    /// The board behind the handle — ENGINE ONLY (`pub(in crate::internals)`), which is the whole
    /// gate: `crate::cards` cannot name it, so no card file can unwrap a handle back into the
    /// `&Game` every fold-restarting read demands.
    pub(in crate::internals) fn raw(self) -> &'a Game {
        self.game
    }

    /// §16 "does this instance have keyword X" at this handle's budget — see [`has_keyword_at`].
    pub(crate) fn has_keyword(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        kw: Property,
    ) -> bool {
        let registry = registry.read_registry().raw();

        has_keyword_at(self.game, registry, iid, kw, self.budget)
    }

    /// §16-4 "does this instance have ＜Security Attack＞ at all" at this handle's budget.
    pub(crate) fn has_security_attack(self, registry: impl RegistryRead<'a>, iid: Iid) -> bool {
        let registry = registry.read_registry().raw();

        has_security_attack_at(self.game, registry, iid, self.budget)
    }

    /// §2-5 effective DP at this handle's budget — see [`effective_dp_at`].
    pub(crate) fn dp(self, registry: impl RegistryRead<'a>, iid: Iid) -> crate::CardNumber<i32> {
        let registry = registry.read_registry().raw();

        crate::CardNumber::from_option(dp_at(self.game, registry, iid, self.budget))
    }

    pub(in crate::internals) fn effective_dp(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
    ) -> i32 {
        let registry = registry.read_registry().raw();

        effective_dp_at(self.game, registry, iid, self.budget)
    }

    /// §2-2 effective colours at this handle's budget — see [`effective_colors_at`].
    pub(crate) fn effective_colors(self, registry: impl RegistryRead<'a>, iid: Iid) -> Vec<Color> {
        let registry = registry.read_registry().raw();

        effective_colors_at(self.game, registry, iid, self.budget)
    }

    /// §15-1-3 "is this instance barred from `r`" at this handle's budget — see
    /// [`restriction_active_at`].
    pub(crate) fn restricted(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        r: Restriction,
    ) -> bool {
        let registry = registry.read_registry().raw();

        restriction_active_at(self.game, registry, iid, r, self.budget)
    }

    /// The [`Filter`] board query at this handle's budget, with the colour criterion read from
    /// PRINTED colours — the in-fold form of [`Filter::legal`], behind [`PersistentCtx::matching`].
    pub(crate) fn matching(
        self,
        registry: impl RegistryRead<'a>,
        filter: &Filter,
        chooser: Pid,
    ) -> Vec<Iid> {
        let registry = registry.read_registry().raw();

        filter.legal_printed_color_at(self.game, registry, chooser, self.budget)
    }

    /// §2-3 / A7 "this instance's effective name IS `name`" at this handle's budget —
    /// see [`name_matches_is_at`].
    pub(in crate::internals) fn name_is(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        name: &str,
    ) -> bool {
        let registry = registry.read_registry().raw();

        name_matches_is_at(self.game, registry, iid, name, self.budget)
    }

    /// §2-3 / A7 "this instance's effective name CONTAINS `needle`" at this handle's
    /// budget — see [`name_matches_contains_at`].
    #[cfg(test)]
    pub(in crate::internals) fn name_contains(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        needle: &str,
    ) -> bool {
        let registry = registry.read_registry().raw();

        name_matches_contains_at(self.game, registry, iid, needle, self.budget)
    }

    /// (the Q3231/Q3237 family): do these two Digimon share a name — the in-fold "the
    /// same name as this Digimon" question. Two entry points, one implementation
    /// ([`answered_names_in`] + [`answers_to_in_family`]): THIS one for field-vs-field (BT2-059,
    /// and the persistent scan's `recipient_shares_source_name`), and
    /// [`shares_name_with_loose`] for field-vs-a-card-that-has-left (EX1-046, which reads a
    /// deleted Digimon's frozen top). Nested so chained same-name auras converge like every other
    /// derived read.
    ///
    /// Both sides are read the same way ([`answered_names_in`]): a gained name is one of the
    /// Digimon's names for any reference ABOUT that Digimon (Q2901/Q2902, evidence A−), so it
    /// counts whichever side it sits on. And names are compared as IDENTITIES — 完全同一名称
    /// makes the two 「ハックモン」 different names, and this question has no third party to ask
    /// about family.
    pub(crate) fn shares_name(
        self,
        registry: impl RegistryRead<'a>,
        reference: Iid,
        other: Iid,
    ) -> bool {
        let registry = registry.read_registry().raw();

        let b = self.budget.nested();
        answered_names_in(self.game, registry, reference, b)
            .into_iter()
            .any(|(n, family)| answers_to_in_family(self.game, registry, other, n, family, b))
    }

    /// [`shares_name_with_loose`] through this handle — the entry a card file uses when the other
    /// side has already left the board (the frozen top of a deleted Digimon).
    pub(crate) fn shares_name_with_card(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        def: LiveCard<'_>,
    ) -> bool {
        let registry = registry.read_registry().raw();

        shares_name_with_loose(
            self.game,
            registry,
            iid,
            def.definition(),
            self.budget.nested(),
        )
    }

    pub(crate) fn has_effect_timing(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        timing: When,
    ) -> bool {
        has_effect_timing_at(
            self.game,
            registry.read_registry().raw(),
            iid,
            timing,
            self.budget,
        )
    }

    /// Q3208: linked, inherited, acquired and granted boxes belong to the battle actor too.
    pub(crate) fn has_on_deletion(self, registry: impl RegistryRead<'a>, iid: Iid) -> bool {
        self.has_effect_timing(registry, iid, When::OnDeletion)
    }

    pub(crate) fn added_timings(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
    ) -> Vec<(When, When)> {
        self.budget
            .for_information(ReadInformation::AddedTiming)
            .modifiers(self.game, registry.read_registry().raw(), iid)
            .iter()
            .filter_map(|modifier| match modifier {
                Modifier::AddTiming { from, added } => Some((*from, *added)),
                _ => None,
            })
            .collect()
    }

    /// §15-8-2 every active persistent modifier landing on `iid` at this handle's budget — see
    /// [`collect_modifiers_at`].
    pub(crate) fn modifiers(self, registry: impl RegistryRead<'a>, iid: Iid) -> Vec<Modifier> {
        let registry = registry.read_registry().raw();

        collect_modifiers_at(
            self.game,
            registry,
            iid,
            self.budget.for_information(ReadInformation::All),
        )
    }

    /// Q1920: effect-trashable real source positions, at this board's modifier budget.
    pub(crate) fn digivolution_trash_positions(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        by_effect: bool,
    ) -> DigivolutionTrashPositions {
        let registry = registry.read_registry().raw();

        let Some(inst) =
            find_instance(self, iid).and_then(|(p, ix)| self.game.players.get(p)?.battle.get(ix))
        else {
            return DigivolutionTrashPositions::default();
        };
        let guards: Vec<_> = if by_effect && self.is_field_digimon(registry, iid) {
            self.modifiers(registry, iid)
                .into_iter()
                .filter_map(|m| match m {
                    Modifier::UnderCardTrashGuard(g) => Some(g),
                    _ => None,
                })
                .collect()
        } else {
            Vec::new()
        };
        let total = inst.under_len();
        DigivolutionTrashPositions {
            guarded_at_all: !guards.is_empty(),
            digivolution_cards: total,
            open: inst
                .stack
                .iter()
                .take(total)
                .enumerate()
                .filter_map(|(pos, slot)| {
                    let guarded = slot
                        .face_up()
                        .and_then(|c| registry.get(c))
                        .is_some_and(|d| guards.iter().any(|g| g.protects(d)));
                    (!guarded).then_some(pos)
                })
                .collect(),
        }
    }

    /// §7-2 effective play cost at this handle's budget — see [`effective_play_cost_at`].
    pub(crate) fn effective_play_cost(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
    ) -> crate::CardNumber<i32> {
        let registry = registry.read_registry().raw();

        crate::CardNumber::from_option(effective_play_cost_at(
            self.game,
            registry,
            iid,
            self.budget,
        ))
    }

    /// One [`PlayCostQuestion`] about `iid` at this handle's budget.
    pub(crate) fn play_cost(
        self,
        q: PlayCostQuestion,
        registry: impl RegistryRead<'a>,
        iid: Iid,
    ) -> crate::CardNumber<i32> {
        let registry = registry.read_registry().raw();

        crate::CardNumber::from_option(q.read_at(self.game, registry, iid, self.budget))
    }

    /// §2-5 does this instance have DP at all at this handle's budget — see [`has_dp`].
    pub(crate) fn has_dp(self, registry: impl RegistryRead<'a>, iid: Iid) -> bool {
        let registry = registry.read_registry().raw();

        dp_at(self.game, registry, iid, self.budget).is_some()
    }

    /// §2-3 / A7 every name this instance currently answers to, at this handle's budget — see
    /// [`effective_names_in`].
    pub(crate) fn name_identities(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
    ) -> Vec<crate::NameIdentity<'a>> {
        let registry = registry.read_registry().raw();

        let family = self
            .live_top(registry, iid)
            .is_some_and(|card| crate::in_collision_family(&card));
        self.effective_names(registry, iid)
            .into_iter()
            .map(|name| crate::card_def::name_identity(crate::base_name(name), family))
            .collect()
    }

    pub(crate) fn candidate_name_contains_source_name(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        candidate: &impl crate::CardFacts,
    ) -> bool {
        let registry = registry.read_registry().raw();

        self.effective_names(registry, iid)
            .into_iter()
            .any(|name| candidate.name_contains(name))
    }

    pub(in crate::internals) fn effective_names(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
    ) -> Vec<&'a str> {
        let registry = registry.read_registry().raw();

        effective_names_in(self.game, registry, iid, self.budget)
    }

    /// Whether this Digimon can move intact to its owner's empty breeding area.
    pub fn can_move_to_breeding(self, registry: impl RegistryRead<'a>, iid: Iid) -> bool {
        crate::sim::Reader::on(self, registry.read_registry().raw())
            .battle_can_move_to_breeding(iid, self.viewer)
    }

    /// §4-3: the current type at this handle's budget, including treated Tamers (Q2228/Q2229).
    pub(crate) fn is_field_digimon(self, registry: impl RegistryRead<'a>, iid: Iid) -> bool {
        let registry = registry.read_registry().raw();

        crate::sim::reader_is_field_digimon_at(self.game, registry, iid, self.budget)
    }

    /// §15-15-5 would an effect with this provenance be dormant on `iid` at this handle's budget
    /// — see [`live_effect_is_dormant_at`].
    pub(crate) fn effect_is_dormant(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        prov: EffectProvenance,
    ) -> bool {
        let registry = registry.read_registry().raw();

        live_effect_is_dormant_at(self.game, registry, iid, prov, self.budget)
    }

    /// The [`Filter`] board query at this handle's budget, colour criterion read from EFFECTIVE
    /// colours — the event-side form (see [`Self::matching`] for the printed-colour one a
    /// persistent must use).
    pub(crate) fn legal(
        self,
        registry: impl RegistryRead<'a>,
        filter: &Filter,
        chooser: Pid,
    ) -> Vec<Iid> {
        let registry = registry.read_registry().raw();

        filter.legal_effective_color_at(self.game, registry, chooser, self.budget)
    }

    /// Does the player hold an unspent Digisorption opponent-selection permission?
    pub(crate) fn digisorption_opponent_available(
        self,
        registry: impl RegistryRead<'a>,
        player: Pid,
    ) -> bool {
        let registry = registry.read_registry().raw();

        crate::sim::Reader::at_budget(self, registry).digisorption_opponent_available(player)
    }

    /// §15-14-1 / Q6029: uses of this box on the current top card's rules identity.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn top_use_count(self, registry: impl RegistryRead<'a>, iid: Iid, idx: usize) -> u8 {
        let registry = registry.read_registry().raw();

        let Some(top) = self.live_top(registry, iid) else {
            return 0;
        };
        let origin = find_field_instance(self.game, iid).and_then(|(p, zone, index)| {
            let inst = match zone {
                FieldZone::Battle => self.game.players[p].battle.get(index),
                FieldZone::Breeding => self.game.players[p].breeding.get(index),
            }?;
            inst.stack
                .last()
                .map(|c| EffectOrigin::Card(c.card.identity))
        });
        use_count_grouped(self.game, origin, top.number(), idx, Some(&top))
    }

    /// The card `def` judged AS IF it were the top of instance `iid`, at this handle's budget —
    /// see [`LiveCard::as_if_top_at`].
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::internals) fn as_if_top(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
        def: &'a CardDef,
    ) -> LiveCard<'a> {
        let registry = registry.read_registry().raw();

        LiveCard::as_if_top_at(self.game, registry, iid, def, self.budget)
    }

    /// The top card of BATTLE-area instance `iid` as its live [`LiveCard`] view — the
    /// board handle's ONE way to hand out a field card. The caller can only ASK questions of it
    /// (current-state, or explicitly `printed_`-prefixed), never read printed fields off a def it
    /// should not hold — which is what let EX2-009 answer "is my Tamer red" from the card face
    /// while an effect had recoloured it.
    ///
    /// Built at this handle's budget ([`board_seal::Sealed::read_depth`]), so an in-fold caller's
    /// current-state questions converge exactly like [`Board`]'s other budgeted reads.
    /// `None` off the battle area (breeding included) or for an empty/unknown stack, mirroring
    /// [`BoardRead::instance`] — the historical `top_card_def` scope. (Until U3 a
    /// "face-down instance" still answered here, a hole for a state no card could produce; the
    /// flag is gone, so every field instance is a face-up card with card information.)
    pub fn live_top(self, registry: impl RegistryRead<'a>, iid: Iid) -> Option<FieldCard<'a>> {
        let registry = registry.read_registry().raw();

        find_instance(self, iid)?;
        FieldCard::at_budget(
            self.read_board(board_seal::READ_KEY).raw(),
            registry,
            iid,
            self.read_board(board_seal::READ_KEY).budget,
        )
    }

    /// §4-28-1: only an explicitly effect-placed, face-up Option in battle is eligible.
    pub fn is_battle_option(self, registry: impl RegistryRead<'a>, iid: Iid) -> bool {
        let board = self.read_board(board_seal::READ_KEY);
        let Some((p, index)) = find_instance(board, iid) else {
            return false;
        };
        board.raw().players[p].battle[index]
            .stack
            .last()
            .is_some_and(|top| !top.face_down && top.card.effect_placed)
            && board
                .live_top(registry, iid)
                .is_some_and(|top| top.is_option())
    }

    /// [`Self::live_top`] widened to the WHOLE field — battle OR breeding. A breeding
    /// top includes only modifiers applicable in that area. For the scans that deliberately walk
    /// battle ∪ breeding (the King Drasil / Mother Eater host families); battle-only readers stay
    /// on [`Self::live_top`] so neither read quietly widens the other's instance set.
    pub fn live_field_top(
        self,
        registry: impl RegistryRead<'a>,
        iid: Iid,
    ) -> Option<FieldCard<'a>> {
        let registry = registry.read_registry().raw();

        FieldCard::at_budget(
            self.read_board(board_seal::READ_KEY).raw(),
            registry,
            iid,
            self.read_board(board_seal::READ_KEY).budget,
        )
    }
}

/// Only the engine may implement a board read carrier.
mod board_seal {
    pub trait Sealed: Copy {}
    pub trait Scoped {}
    pub struct ReadKey(());
    pub(super) const READ_KEY: ReadKey = ReadKey(());
    impl Sealed for &super::Game {}
    impl Sealed for super::Board<'_> {}
    impl Sealed for super::CardBoard<'_> {}
    impl Scoped for super::Board<'_> {}
    impl Scoped for super::CardBoard<'_> {}
}

/// A field instance as [`BoardRead`] shows it — its id, PRINTED stack, the §4-13
/// suspended flag, the §4-7-9 face-down flag, and the COUNT of its face-down digivolution cards.
/// That is every `Instance` field the shared static helpers and the card closures read; the rest
/// — `buffs` above all — is deliberately unreachable. The inner reference is private and there is
/// no accessor for it, so this is a projection, not a handle: a closure holding one cannot get the
/// `Instance` back any more than a [`Board`] gives up its `&Game`.
///
/// Why a view and not per-field `*_at(iid)` queries: the dominant card read is "any of my battle
/// instances whose top card …", a scan over one player's whole battle area. Answering it with
/// iid-keyed queries would either allocate an iid list per closure evaluation or re-locate every
/// instance by id inside the scan (a quadratic walk inside the modifier fold the SearchBot runs
/// millions of times). Iterating views keeps that read at the same cost it had off the raw slice.
#[derive(Clone, Copy)]
pub struct InstanceReadData<'a, I: crate::IdentityFamily> {
    identities: std::marker::PhantomData<I>,
    inst: &'a Instance,
    domain: &'a std::sync::Arc<crate::internals::reference::ReferenceDomain>,
    held_stack: usize,
    held_links: usize,
}

pub type InstanceRead<'a> = InstanceReadData<'a, crate::RuntimeIdentities>;
pub type CardInstanceRead<'a> = InstanceReadData<'a, crate::CardIdentities>;

#[allow(private_bounds)]
impl<'a, I: crate::internals::reference::ReadIdentity> InstanceReadData<'a, I> {
    fn of(inst: &'a Instance, game: &'a Game) -> Self {
        Self {
            identities: std::marker::PhantomData,
            inst,
            domain: &game.reference_domain,
            held_stack: game.declared_count(ZoneId::Under(inst.iid, UnderPile::Stack)),
            held_links: game.declared_count(ZoneId::Under(inst.iid, UnderPile::Links)),
        }
    }

    /// The instance id.
    pub fn iid(self) -> I::Instance {
        I::expose(self.domain, self.inst.iid)
    }

    fn projected<J: crate::internals::reference::ReadIdentity>(self) -> InstanceReadData<'a, J> {
        InstanceReadData {
            identities: std::marker::PhantomData,
            inst: self.inst,
            domain: self.domain,
            held_stack: self.held_stack,
            held_links: self.held_links,
        }
    }

    pub fn reference(self) -> crate::InstanceRef {
        crate::InstanceRef::new(self.domain, self.inst.iid)
    }

    /// The whole pile, bottom to top — `last()` is the active top card; a face-down slot is in
    /// it with its face (§4-7-9 hides what the card is, not that it is there).
    ///
    /// Sealed to the engine. Handing a card file the raw slice hands it the TOP card's
    /// id, and from an id a card file can reach the printed `CardDef` of a Digimon whose name /
    /// colour / DP the board may have changed under it — the exact read closed at
    /// `top_card_def`. The card-file window is [`Self::stack_len`] / [`Self::digivolution_len`] /
    /// [`Self::under_cards`] below; the top is reached only through `BoardRead::live_top`.
    #[cfg(test)]
    pub(in crate::internals) fn stack(self) -> &'a [StackCard] {
        &self.inst.stack
    }

    /// §4-13: is it suspended.
    pub fn suspended(self) -> bool {
        self.inst.suspended
    }

    /// §7-1-2-1 summoning sickness: did this card ENTER PLAY this turn (so it may not attack
    /// without ＜Rush＞). A fact about the instance, not about the card — which is why it is on
    /// the window rather than behind the wall. The six cards that pre-screen "could this attack
    /// right now" read it here instead of indexing `players[p].battle[ix]` for it.
    pub fn played_this_turn(self) -> bool {
        self.inst.played_this_turn
    }

    /// §6-3 the `turn_count` this instance entered play on — the "since the turn it was played"
    /// comparisons read it against [`BoardRead::turn_count`]. A fact about the instance, like
    /// [`Self::played_this_turn`], not about the card.
    pub fn entered_turn(self) -> u32 {
        self.inst.entered_turn
    }

    /// §15-2: did it enter play BY AN EFFECT (rather than by being played for its cost).
    pub fn entered_by_effect(self) -> bool {
        self.inst.entered_by_effect
    }

    /// §8 was the CURRENT top digivolved into by an effect (rather than by a player action).
    pub fn digivolved_by_effect(self) -> bool {
        self.inst.digivolved_by_effect
    }

    /// §4-3-2 how many of the cards under the top are face down. Their count and positions are
    /// public; what they are is not (§4-7-9). Under a Tamer these are the stored cards.
    pub fn face_down_under_count(self) -> usize {
        self.face_down_under_slots().count()
    }

    /// Face-down positions are public; their card identities remain hidden.
    pub fn face_down_under_slots(self) -> impl Iterator<Item = usize> + 'a {
        self.inst
            .stack
            .iter()
            .take(self.inst.under_len())
            .enumerate()
            .filter_map(|(index, slot)| slot.face_down.then_some(index))
    }

    // ---- : the card-file window on a field instance. ---------------------------------
    // Three questions, and nothing else: HOW MANY cards are stacked, what the TOP is RIGHT NOW
    // (a `LiveCard`, never a printed def), and what the DIGIVOLUTION cards are (printed — no
    // effect reaches a buried card, so its print IS its identity; `name_in_under_cards` already
    // says so in prose. Here the compiler says it).

    /// §4-3-2 how many cards are stacked: the active top plus every card under it, face-down
    /// ones included.
    pub fn stack_len(self) -> usize {
        self.inst.stack.len() + self.held_stack
    }

    /// §4-3-2 how many digivolution cards sit below the top, face-down ones included (§4-7-9
    /// hides what they are, not that they are there). The replacement for the hand-rolled
    /// `stack.len().saturating_sub(1)` — which had to be written correctly at every site, and
    /// which reads as an arithmetic accident rather than as the rule it is.
    pub fn digivolution_len(self) -> usize {
        self.stack_len().saturating_sub(1)
    }

    // The ACTIVE TOP is deliberately NOT on this view: already owns that door
    // (`BoardRead::live_top` / `cards::common::top_card_def`), and it hands back a `LiveCard`.
    // A second spelling here would need this view to carry the board and its read budget, and
    // two ways to ask for the top is exactly how one of them ends up being the printed one.

    /// The card at slot `i` under the top (bottom first) — its PRINTED definition; `None` for a
    /// face-down slot (§4-7-9). Indexed over the digivolution cards ALONE:
    /// `under(digivolution_len())` is `None`, so the active top is not reachable through this
    /// door no matter what index is passed.
    pub fn under(self, registry: impl RegistryRead<'a>, i: usize) -> Option<LiveCard<'static>> {
        let registry = registry.read_registry();

        if i >= self.inst.under_len() {
            return None;
        }
        self.inst
            .stack
            .get(i)
            .and_then(StackCard::face_up)
            .and_then(|c| registry.get(c))
    }

    /// Every FACE-UP digivolution card, bottom-first, with its index — the `for (i, c) in
    /// inst.stack.iter().enumerate()` shape, minus the `if i + 1 < len` top guard every site had
    /// to remember to write.
    pub fn under_cards(
        self,
        registry: impl RegistryRead<'a>,
    ) -> impl Iterator<Item = (usize, LiveCard<'static>)> + 'a {
        self.under_cards_with_ids(registry)
            .map(|(position, _, card)| (position, card))
    }

    /// Face-up sources with their original positions and display IDs; never the active top.
    pub fn under_cards_with_ids(
        self,
        registry: impl RegistryRead<'a>,
    ) -> impl Iterator<Item = (usize, &'a CardId, LiveCard<'static>)> + 'a {
        let registry = registry.read_registry();
        self.inst
            .stack
            .iter()
            .take(self.inst.under_len())
            .enumerate()
            .filter_map(move |(position, slot)| {
                let id = slot.face_up()?;
                Some((position, id, registry.get(id)?))
            })
    }

    /// §4-3-2 how many LINK cards are attached.
    pub fn link_len(self) -> usize {
        self.inst.links.len() + self.held_links
    }

    /// Every LINK card, in board order, with its LINK SLOT index — its printed definition. A link
    /// card is not a digivolution card and is not the top; nothing on the board rewrites it, so
    /// its print is its identity.
    ///
    /// The index is yielded for the same reason [`Self::under_cards`] yields one, and it is taken
    /// BEFORE the registry filter for the same reason: every caller feeds it back to an op that
    /// addresses a SLOT (`Op::TrashLinkAt { index }`, `Op::PlayLinkCardAsDigimon { link_index }`).
    /// A caller that re-derived the position with `.enumerate()` over the FILTERED stream would
    /// name the wrong link card the moment one slot's id is not in the registry — silently, and
    /// without a panic to show for it.
    pub fn link_cards(
        self,
        registry: impl RegistryRead<'a>,
    ) -> impl Iterator<Item = (usize, LiveCard<'static>)> + 'a {
        let registry = registry.read_registry();

        self.inst
            .links
            .iter()
            .enumerate()
            .filter_map(move |(i, c)| registry.get(c).map(|d| (i, d)))
    }

    /// The LINK cards' numbers, in board order — for the picks that label a link card and the ops
    /// that move one. Same reasoning as [`Self::under_cards`]: a link card is not the top.
    pub fn link_ids(self) -> CardNumbers<'a> {
        CardNumbers::new(&self.inst.links)
    }

    // There is deliberately NO per-name read over the face-down digivolution pile. Rounds 1–4 of
    // Carried one (`facedown_digivolution_matching(fn)` → `facedown_digivolution_named_
    // count(&str)`) for EX9-005/055's "[Negamon] in your Digimon's digivolution cards"; the
    // zone ruling in `docs/rulings/zones-and-visibility.md` states that a face-down card has no
    // card information to match a name against (§4-7-9/10), so the question itself is
    // unanswerable and the method was deleted. The face-down slots answer their count
    // ([`Self::face_down_under_count`]) and nothing else — which is all the printed corpus
    // ever asks of them ("for each of its face-down digivolution cards").
}

/// Derived card facts keep the caller's existing read session.
pub(in crate::internals) fn read_scoped_board<'a>(board: impl ScopedBoardRead<'a>) -> Board<'a> {
    board.read_board(board_seal::READ_KEY)
}

pub trait ScopedBoardRead<'a>: BoardRead<'a> + board_seal::Scoped {
    fn option_use_cost(
        self,
        registry: impl RegistryRead<'a>,
        owner: Pid,
        zone: CardZone,
        card: &impl CardFacts,
    ) -> crate::CardNumber<i32> {
        self.read_board(board_seal::READ_KEY)
            .option_use_cost(registry, owner, zone, card)
    }

    fn is_battle_option(
        self,
        registry: impl RegistryRead<'a>,
        reference: impl std::borrow::Borrow<<Self::Identities as crate::IdentityFamily>::Instance>,
    ) -> bool {
        let board = self.read_board(board_seal::READ_KEY);
        board
            .resolve_reference::<Self::Identities>(reference.borrow())
            .is_some_and(|iid| board.is_battle_option(registry, iid))
    }

    fn live_top(
        self,
        registry: impl RegistryRead<'a>,
        reference: impl std::borrow::Borrow<<Self::Identities as crate::IdentityFamily>::Instance>,
    ) -> Option<FieldCard<'a>> {
        let board = self.read_board(board_seal::READ_KEY);
        let iid = board.resolve_reference::<Self::Identities>(reference.borrow())?;
        board.live_top(registry, iid)
    }

    fn live_field_top(
        self,
        registry: impl RegistryRead<'a>,
        reference: impl std::borrow::Borrow<<Self::Identities as crate::IdentityFamily>::Instance>,
    ) -> Option<FieldCard<'a>> {
        let board = self.read_board(board_seal::READ_KEY);
        let iid = board.resolve_reference::<Self::Identities>(reference.borrow())?;
        board.live_field_top(registry, iid)
    }
}

impl<'a> ScopedBoardRead<'a> for Board<'a> {}
impl<'a> ScopedBoardRead<'a> for CardBoard<'a> {}

/// Static board facts preserve the identity family of their read carrier.
/// The private key prevents callers from obtaining the runtime board.
#[allow(private_bounds)]
pub trait BoardRead<'a>: board_seal::Sealed {
    type Identities: crate::internals::reference::ReadIdentity;
    #[doc(hidden)]
    fn read_board(self, _: board_seal::ReadKey) -> Board<'a>;

    /// §4-1 the shared memory marker, p0-signed.
    fn memory(self) -> i32 {
        self.read_board(board_seal::READ_KEY).raw().memory
    }

    /// §4-3 `player`'s battle-area instances, in board order. Empty for an out-of-range player
    /// (no-panic).
    fn battle(
        self,
        player: Pid,
    ) -> impl Iterator<Item = InstanceReadData<'a, Self::Identities>> + 'a {
        let game = self.read_board(board_seal::READ_KEY).raw();
        game.players
            .get(player)
            .map_or(&[][..], |pl| pl.battle.as_slice())
            .iter()
            .map(move |inst| InstanceReadData::<Self::Identities>::of(inst, game))
    }

    /// §4-4 `player`'s breeding-area instances (at most one). Empty for an out-of-range player.
    fn breeding(
        self,
        player: Pid,
    ) -> impl Iterator<Item = InstanceReadData<'a, Self::Identities>> + 'a {
        let game = self.read_board(board_seal::READ_KEY).raw();
        game.players
            .get(player)
            .map_or(&[][..], |pl| pl.breeding.as_slice())
            .iter()
            .map(move |inst| InstanceReadData::<Self::Identities>::of(inst, game))
    }

    /// The BATTLE-area instance with id `iid`, either side — the view form of [`find_instance`].
    /// `None` when it is not in a battle area (breeding included: effects lie dormant there,
    /// §3-4-7, so no closure read is keyed on it).
    fn instance(
        self,
        iid: impl std::borrow::Borrow<<Self::Identities as crate::IdentityFamily>::Instance>,
    ) -> Option<InstanceReadData<'a, Self::Identities>> {
        // The ONE battle-area lookup is [`find_instance`]; this is its view form, re-indexed with
        // a single `get` (this read sits behind `top_card_def` / `is_suspended` /
        // `digivolution_card_count`, hot inside the modifier fold — measured, no adaptors).
        let (p, ix) = find_instance(self, iid.borrow())?;
        self.read_board(board_seal::READ_KEY)
            .raw()
            .players
            .get(p)?
            .battle
            .get(ix)
            .map(move |inst| {
                InstanceReadData::<Self::Identities>::of(
                    inst,
                    self.read_board(board_seal::READ_KEY).raw(),
                )
            })
    }

    /// §4-6 how many cards are in `player`'s hand — public information (§3-1-2-2). 0 for an
    /// out-of-range player.
    ///
    /// The COUNT is all any seat gets about a hand that is not its own: §3-1-2-2-1 makes a hand a
    /// non-public area, so there is no `hand(player)` beside this. The reader's OWN hand is
    /// [`Board::own_hand`], which takes no seat to name. What the opponent picked out of their own
    /// hand arrives with the pick ([`crate::Ctx::picked_cards_for_prompt`]) — the effect reads the
    /// chooser's answer, not the zone.
    fn hand_len(self, player: Pid) -> usize {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .hand_count(player)
    }

    /// §4-7 `player`'s trash. Empty for an out-of-range player.
    fn trash_len(self, player: Pid) -> usize {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .players
            .get(player)
            .map_or(0, |side| side.trash.len())
            + self
                .read_board(board_seal::READ_KEY)
                .raw()
                .declared_count(ZoneId::Trash(player))
    }

    /// The referenceable trash cards; declarations contribute only to `trash_len`.
    fn trash(self, player: Pid) -> CardNumbers<'a> {
        CardNumbers::new(
            self.read_board(board_seal::READ_KEY)
                .raw()
                .players
                .get(player)
                .map_or(&[][..], |pl| pl.trash.as_slice()),
        )
    }

    /// §4-5 how many cards are in `player`'s security stack — public information (§3-1-2-2).
    /// 0 for an out-of-range player.
    ///
    /// The COUNT is what the stack answers about the cards lying FACE DOWN in it: §3-1-2-2-1 makes
    /// a security stack a non-public area, so there is no `security()` beside this. The three
    /// other reads expose face-up cards and the position of the topmost face-down slot.
    /// Inspecting a face-down card requires an explicit operation.
    fn security_len(self, player: Pid) -> usize {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .security_count(player)
    }

    fn security_available_len(self, player: Pid) -> usize {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .players
            .get(player)
            .map_or(0, |side| side.security.len())
    }

    /// §3-7 the FACE-UP cards in `player`'s security stack, bottom-first, each with its SLOT index
    /// — "a face-up card placed here becomes public info", so these are the cards in the stack
    /// either player may read by name (§15-14-5 also makes their `{Security}` effects live).
    /// Empty for an out-of-range player.
    ///
    /// Face-down cards are SKIPPED, so the indices are not contiguous. They are real slot
    /// positions, which is what the ops that address a security slot take
    /// (`Op::MoveToHand { zone: Security, indices }`, `Op::PlayCardFromZone { zone: Security }`) —
    /// re-deriving a position by counting the yielded items would name the wrong card.
    fn security_face_up(self, player: Pid) -> impl Iterator<Item = (usize, &'a CardId)> + 'a {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .players
            .get(player)
            .map_or(&[][..], |pl| pl.security.as_slice())
            .iter()
            .enumerate()
            .filter(|(_, s)| s.faceup)
            .map(|(i, s)| (i, s.card.number()))
    }

    /// §4-5 the slot of the TOPMOST FACE-DOWN card in `player`'s security stack — a POSITION, which
    /// is all a face-down card gives up (§3-1-2-2-1). `None` when the stack is empty or every card
    /// in it lies face up, and for an out-of-range player.
    fn top_face_down_security(self, player: Pid) -> Option<usize> {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .players
            .get(player)?
            .security
            .iter()
            .rposition(|s| !s.faceup)
    }

    /// §4-2 how many cards are in `player`'s deck — public information (§3-1-2-2). 0 for an
    /// out-of-range player.
    ///
    /// The COUNT is all there is: §3-1-2-2-1 says NEITHER player may look at the contents or the
    /// order of a non-public area, and §3-2-2 makes a deck one — including its owner's own. So
    /// there is no `deck()` beside this; looking at a deck is an op (a reveal, a draw), never a
    /// read. An effect that wants to act on what it is about to draw runs in two steps and reads
    /// the hand afterwards.
    fn deck_len(self, player: Pid) -> usize {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .deck_count(player)
    }

    /// The count is public. Contents require an inspection or reveal (§3-1-3-2, §3-3-2).
    fn egg_deck_len(self, player: Pid) -> usize {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .players
            .get(player)
            .map_or(0, |side| side.egg_deck.len())
    }

    /// §6-2 whose turn it is.
    fn turn(self) -> Pid {
        self.read_board(board_seal::READ_KEY).raw().turn
    }

    /// §6 the current phase.
    fn phase(self) -> Phase {
        self.read_board(board_seal::READ_KEY).raw().phase
    }

    /// §6-3-1-1 turns elapsed since the game began.
    fn turn_count(self) -> u32 {
        self.read_board(board_seal::READ_KEY).raw().turn_count
    }

    /// §11 has any Digimon attacked this turn.
    fn digimon_attacked_this_turn(self) -> bool {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .digimon_attacked_this_turn
    }

    /// §15-8 the player whose security additions are being ignored this turn, if any.
    fn no_effect_security_adds_for(self) -> Option<Pid> {
        self.read_board(board_seal::READ_KEY)
            .raw()
            .no_effect_security_adds_for
    }

    /// §11 the in-flight attack, for the ＜Collision＞-style grants that key on being the
    /// attacker. [`AttackState`] is iids, an [`AttackTarget`], frozen face `CardId`s and flags —
    /// no `Instance` or `Buff` is reachable through it.
    fn current_attack(self) -> Option<<Self::Identities as crate::IdentityFamily>::AttackRead<'a>> {
        let game = self.read_board(board_seal::READ_KEY).raw();
        game.current_attack.as_ref().map(|attack| {
            <Self::Identities as crate::internals::reference::ReadIdentity>::attack(game, attack)
        })
    }
}

impl<'a> BoardRead<'a> for CardBoard<'a> {
    type Identities = crate::CardIdentities;
    fn read_board(self, _: board_seal::ReadKey) -> Board<'a> {
        self.board
    }
}

impl<'a> BoardRead<'a> for &'a Game {
    type Identities = crate::RuntimeIdentities;
    fn read_board(self, _: board_seal::ReadKey) -> Board<'a> {
        Board::full(self, 0)
    }
}
impl<'a> BoardRead<'a> for Board<'a> {
    type Identities = crate::RuntimeIdentities;
    fn read_board(self, _: board_seal::ReadKey) -> Board<'a> {
        self
    }
}

/// §15-8-2: every active persistent modifier landing on `iid` — scanning every battle
/// instance as a source per its `scope`/`turn`, from top (§Top) + digivolution cards
/// (§Inherited, §4-3-3) and every FACE-UP security card (§15-14-5, `ActiveAt::Security`),
/// plus `iid`'s own instance-local buffs (§15-12). The ONE copy.
#[cfg(test)]
pub(crate) fn collect_modifiers(game: &Game, registry: &Registry, iid: Iid) -> Vec<Modifier> {
    collect_modifiers_at(game, registry, iid, ReadBudget::FULL)
}

/// A keyword copy remains distinct even when another source grants the same keyword.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum KeywordCopy {
    Printed {
        card: CardRefId,
        index: usize,
    },
    Acquired {
        origin: EffectOrigin,
        index: usize,
    },
    InheritedDecode {
        card: CardRefId,
        index: usize,
    },
    Persistent {
        origin: EffectOrigin,
        index: usize,
        grant: usize,
    },
    Buff {
        host: Iid,
        id: u64,
        #[serde(default)]
        index: usize,
    },
    Aura {
        id: u64,
    },
}

#[derive(Clone)]
pub(crate) struct KeywordAbility {
    pub(crate) copy: KeywordCopy,
    pub(crate) property: Property,
    pub(crate) source: CardId,
    pub(crate) origin: Option<EffectOrigin>,
    pub(crate) active_at: ActiveAt,
    pub(crate) granter: Option<Pid>,
}

#[derive(Default)]
struct ModifierTrace {
    keywords: Vec<(usize, KeywordAbility)>,
    reductions: Vec<(usize, DpReduction)>,
    buffs: Vec<(usize, usize)>,
}

/// The same settled fold, with exact surviving per-buff contribution positions for display.
pub(in crate::internals) fn modifiers_with_buff_origins(
    board: Board<'_>,
    registry: &Registry,
    iid: Iid,
) -> (Vec<Modifier>, Vec<(usize, usize)>) {
    let mut trace = ModifierTrace::default();
    let mods = collect_modifiers_traced(
        board.raw(),
        registry,
        iid,
        board.budget.for_information(ReadInformation::All),
        Some(&mut trace),
    );
    (mods, trace.buffs)
}

pub(crate) fn keyword_abilities(
    board: Board<'_>,
    registry: &Registry,
    iid: Iid,
) -> Vec<KeywordAbility> {
    let Some(inst) = field_instance(board.raw(), iid) else {
        return Vec::new();
    };
    let mut abilities = Vec::new();
    if !digivolve_source_in_breeding(board.raw(), iid) {
        if let Some(card) = inst.stack.last().and_then(StackCard::face_up_copy)
            && let Some(def) = registry.get(card)
        {
            for (index, &property) in def.properties.iter().enumerate() {
                abilities.push(KeywordAbility {
                    copy: KeywordCopy::Printed {
                        card: card.identity,
                        index,
                    },
                    property,
                    source: card.number().clone(),
                    origin: Some(EffectOrigin::Card(card.identity)),
                    active_at: ActiveAt::Top,
                    granter: None,
                });
            }
        }
        for (source, set) in acquired_effect_sets(
            &inst.stack,
            registry,
            board.raw().turn,
            find_instance(board.raw(), iid).map_or(board.raw().turn, |(owner, _)| owner),
        ) {
            for (index, property) in set.properties() {
                let origin = source.origin(iid);
                abilities.push(KeywordAbility {
                    copy: KeywordCopy::Acquired {
                        origin: origin.clone(),
                        index,
                    },
                    property,
                    source: source.donor.number().clone(),
                    origin: Some(origin),
                    active_at: ActiveAt::Top,
                    granter: None,
                });
            }
        }
        for card in inst
            .stack
            .iter()
            .take(inst.stack.len().saturating_sub(1))
            .filter_map(StackCard::face_up_copy)
        {
            if let Some(def) = registry.get(card) {
                for (index, &spec) in def.inherited_decode.iter().enumerate() {
                    abilities.push(KeywordAbility {
                        copy: KeywordCopy::InheritedDecode {
                            card: card.identity,
                            index,
                        },
                        property: Property::Decode { spec },
                        source: card.number().clone(),
                        origin: Some(EffectOrigin::Card(card.identity)),
                        active_at: ActiveAt::Inherited,
                        granter: None,
                    });
                }
            }
        }
    }
    let mut trace = ModifierTrace::default();
    collect_modifiers_traced(board.raw(), registry, iid, board.budget, Some(&mut trace));
    abilities.extend(trace.keywords.into_iter().map(|(_, ability)| ability));
    abilities
}

/// The single `Persistent` gate/apply step of [`collect_modifiers_at`], parameterised by
/// the recipient. Extracted so battle-instance sources and M8 face-up SECURITY sources run
/// the exact same `scope`/`turn`/N1 machinery — no second stacking path.
#[derive(Clone, Copy)]
struct PersistentScan<'a> {
    game: &'a Game,
    /// The instance the modifiers land on.
    recipient: Iid,
    recipient_owner: Pid,
    recipient_zone: FieldZone,
    /// The recipient as a `Scope` predicate is asked about — the same top card, as a
    /// [`LiveCard`] built at `depth.nested()`, so a predicate's name/colour question is answered
    /// off the board (§15-12-2 / Q2080) while every static question still reads the print. Built
    /// ONCE per fold rather than per predicate: `field_top_card` walks the battle areas, and the
    /// scan asks this of every persistent of every source.
    target: Option<FieldCard<'a>>,
    /// H: the recipient `&Instance` itself (for `Scope::YourInstanceMatching`, which
    /// filters on instance state like the digivolution-card count). Read-only static fields
    /// only — never `effective_dp` / `has_keyword` (a `Scope` predicate has no game handle and so
    /// no budget to spend, like `target_def`).
    recipient_inst: &'a Instance,
    /// This pass's remaining budget, and the fold memo it shares. Every derived read
    /// this scan makes — the `Scope::YourColor` recipient colours, a `KeywordGate`'s `reads`, a
    /// `DpThresholdKeyword`'s and `SourceDpThresholdGrant`'s DP comparison, the source's own §4-3
    /// card-type classification, and the [`PersistentCtx`] handed to a `KeywordReader` /
    /// `KeywordCounter` closure — spends `budget.nested()`, so every one of them sees a COMPLETE
    /// lower level (immunity gate included) instead of a hand-picked subset.
    budget: ReadBudget<'a>,
}

impl<'a> PersistentScan<'a> {
    /// The context a SOURCE card's persistents run with: this scan's board handed down one level,
    /// so every derived read the closure makes spends `depth.nested()`. The ONE place a fold-side
    /// [`PersistentCtx`] is built, which is what keeps "a closure can only ever read the level
    /// below its own" a property of the code rather than of five call sites agreeing.
    fn source_ctx(
        &self,
        registry: &'a Registry,
        self_iid: Iid,
        controller: Pid,
    ) -> PersistentCtx<'a> {
        PersistentCtx::on_board(
            Board::at(self.game, self.budget.nested(), controller),
            registry,
            self_iid,
            controller,
        )
    }

    /// REFACTOR-12: the single recipient-eligibility test shared by every predicate-bearing
    /// `Scope` variant (`YourMatching` / `YourOtherMatching` / `YourInstanceMatching` /
    /// `OpponentInstanceMatching`). `side` is the already-computed `friendly`/`!friendly`
    /// (with any `!is_self` exclusion folded in by the caller); `pred` reads the recipient as a
    /// [`LiveCard`] and as an [`InstanceRead`] (the window, never the raw `&Instance` —
    /// that was the last door handing a card file the top card's printed id). A recipient with no
    /// readable top (`target == None`) is never eligible. Centralised so the variants can't
    /// diverge in how the predicate is matched against the recipient.
    fn matches_recipient(
        &self,
        side: bool,
        pred: impl Fn(&FieldCard<'_>, CardInstanceRead<'_>) -> bool,
    ) -> bool {
        side && self
            .target
            .is_some_and(|d| pred(&d, CardInstanceRead::of(self.recipient_inst, self.game)))
    }

    /// (Q3237): does the recipient share a name with the SOURCE INSTANCE?
    ///
    /// The same question [`Board::shares_name`] answers, asked through the same implementation so
    /// the two cannot drift: names compared as identities (完全同一名称) and a gained name
    /// read on both sides. Spends `budget.nested()`, so this converges like every other derived
    /// read the scan makes. A source with no readable name (an `Iid::MAX` face-up security source,
    /// whose sentinel iid is on no instance) grants to nobody.
    fn recipient_shares_source_name(&self, pctx: &PersistentCtx) -> bool {
        let b = self.budget.nested();
        answered_names_in(self.game, pctx.registry.raw(), pctx.runtime_iid(), b)
            .into_iter()
            .any(|(n, family)| {
                answers_to_in_family(self.game, pctx.registry.raw(), self.recipient, n, family, b)
            })
    }

    fn scope_can_match(&self, scope: Scope, pctx: &PersistentCtx<'a>) -> bool {
        let is_self = pctx.runtime_iid() == self.recipient;
        let friendly = pctx.controller == self.recipient_owner;
        match scope {
            Scope::This => is_self,
            Scope::YourOther | Scope::YourOtherSameName | Scope::YourOtherMatching(_) => {
                friendly && !is_self
            }
            Scope::OpponentInstanceMatching(_) => !friendly,
            _ => friendly,
        }
    }

    fn scope_matches(&self, scope: Scope, pctx: &PersistentCtx<'a>) -> bool {
        self.scope_can_match(scope, pctx)
            && match scope {
                Scope::This | Scope::YourOther | Scope::YourAll => true,
                Scope::YourColor(c) => self.target.is_some_and(|t| t.has_color(c)),
                Scope::YourOtherSameName => self.recipient_shares_source_name(pctx),
                Scope::YourMatching(f) | Scope::YourOtherMatching(f) => {
                    self.matches_recipient(true, |d, _| f(d))
                }
                Scope::YourInstanceMatching(pred) | Scope::OpponentInstanceMatching(pred) => {
                    self.matches_recipient(true, pred)
                }
            }
    }

    fn receives_from(&self, loc: ActiveAt, scope: Scope, pctx: &PersistentCtx<'a>) -> bool {
        self.recipient_zone != FieldZone::Breeding
            || (pctx.runtime_iid() == self.recipient
                && matches!(loc, ActiveAt::Breeding | ActiveAt::BreedingTop)
                && matches!(scope, Scope::This))
    }

    fn fixed_condition(&self, apply: &PersistentApply, ctx: &PersistentCtx) -> bool {
        let registry = ctx.registry.raw();
        let nested = self.budget.nested();
        match apply {
            PersistentApply::Conditional { condition, .. } => condition(ctx),
            PersistentApply::RecipientConditional { condition, .. } => {
                condition(&ctx.for_instance(self.recipient))
            }
            PersistentApply::RecipientKeywordConditional { condition, .. } => {
                condition(&ctx.for_instance(self.recipient))
            }
            PersistentApply::DigivolutionColors => true,
            PersistentApply::KeywordGate { reads, .. } => {
                has_keyword_at(self.game, registry, self.recipient, *reads, nested)
            }
            PersistentApply::DpThresholdKeyword { min_dp, .. } => {
                Board::at(self.game, nested, ctx.controller)
                    .dp(registry, self.recipient)
                    .at_least(*min_dp)
            }
            PersistentApply::SourceDpThresholdGrant { .. } => {
                let board = Board::at(self.game, nested, ctx.controller);
                board
                    .dp(registry, self.recipient)
                    .at_most(board.dp(registry, ctx.runtime_iid()))
            }
            PersistentApply::SourceDvCountThresholdGrant { .. } => {
                crate::cards::common::digivolution_card_count(self.game, self.recipient)
                    <= crate::cards::common::digivolution_card_count(self.game, ctx.runtime_iid())
            }
            #[cfg(test)]
            PersistentApply::DpAndKeyword(_)
            | PersistentApply::KeywordReader(_)
            | PersistentApply::KeywordCounter(_) => false,
            PersistentApply::Counted { .. }
            | PersistentApply::RecipientCountedDp { .. }
            | PersistentApply::RecipientCountedSecurityAttack { .. } => false,
        }
    }

    fn append_fixed_grants(apply: &PersistentApply, ctx: &PersistentCtx, out: &mut Vec<Modifier>) {
        match apply {
            PersistentApply::RecipientConditional { grants, .. } => {
                out.extend(grants.iter().map(|modifier| modifier.widen()));
            }
            PersistentApply::Conditional { grants, .. }
            | PersistentApply::SourceDpThresholdGrant { grants }
            | PersistentApply::SourceDvCountThresholdGrant { grants } => {
                out.extend(grants.iter().copied());
            }
            PersistentApply::KeywordGate { grants, .. }
            | PersistentApply::RecipientKeywordConditional { grants, .. }
            | PersistentApply::DpThresholdKeyword { grants, .. } => {
                out.extend(grants.iter().map(|property| Modifier::Keyword(*property)));
            }
            PersistentApply::DigivolutionColors => {
                if let Some(instance) = ctx.game.runtime().instance(ctx.runtime_iid()) {
                    let mut colors = Vec::new();
                    for (_, card) in instance.under_cards(ctx.registry) {
                        for &color in card.printed_colors() {
                            if !colors.contains(&color) {
                                colors.push(color);
                                out.push(Modifier::AddColor(color));
                            }
                        }
                    }
                }
            }
            #[cfg(test)]
            PersistentApply::DpAndKeyword(_)
            | PersistentApply::KeywordReader(_)
            | PersistentApply::KeywordCounter(_) => {}
            PersistentApply::Counted { .. }
            | PersistentApply::RecipientCountedDp { .. }
            | PersistentApply::RecipientCountedSecurityAttack { .. } => {}
        }
    }

    fn counted_value(&self, apply: &PersistentApply, ctx: &PersistentCtx) -> Option<usize> {
        match apply {
            PersistentApply::Counted { count, .. } => count(ctx)?.checked_value(ctx),
            PersistentApply::RecipientCountedDp { count, .. }
            | PersistentApply::RecipientCountedSecurityAttack { count, .. } => {
                let recipient = ctx.for_instance(self.recipient);
                count(&recipient)?.checked_value(&recipient)
            }
            _ => None,
        }
    }

    fn append_counted_grants(
        apply: &PersistentApply,
        count: usize,
        out: &mut Vec<Modifier>,
    ) -> Result<(), Vec<ReadInformation>> {
        // Later grants can sustain a historical support condition despite another invalid grant.
        let mut invalid = Vec::new();
        match apply {
            PersistentApply::Counted { grants, .. } => {
                for grant in *grants {
                    let modifier = match grant {
                        CountedModifier::Dp(amount) => {
                            counted_delta(*amount, count).map(|delta| Some(Modifier::Dp(delta)))
                        }
                        CountedModifier::SecurityAttack(amount) => counted_delta(*amount, count)
                            .map(|delta| Some(Modifier::Keyword(Property::SecurityAttack(delta)))),
                        CountedModifier::SecurityAttackPer { amount, per } => {
                            match count.checked_div(*per) {
                                Some(0) => Ok(None),
                                Some(groups) => counted_delta(*amount, groups).map(|delta| {
                                    Some(Modifier::Keyword(Property::SecurityAttack(delta)))
                                }),
                                None => Err(()),
                            }
                        }
                        CountedModifier::Keyword { minimum, property } => {
                            Ok((count >= *minimum).then_some(Modifier::Keyword(*property)))
                        }
                    };
                    match modifier {
                        Ok(Some(modifier)) => out.push(modifier),
                        Ok(None) => {}
                        Err(()) => {
                            let information = match grant {
                                CountedModifier::Dp(_) => ReadInformation::Dp,
                                _ => ReadInformation::SecurityAttack,
                            };
                            if !invalid.contains(&information) {
                                invalid.push(information);
                            }
                        }
                    }
                }
            }
            PersistentApply::RecipientCountedDp { amount, .. } => {
                match counted_delta(*amount, count) {
                    Ok(delta) => out.push(Modifier::Dp(delta)),
                    Err(()) => invalid.push(ReadInformation::Dp),
                }
            }
            PersistentApply::RecipientCountedSecurityAttack { amount, .. } => {
                match counted_delta(*amount, count) {
                    Ok(delta) => out.push(Modifier::Keyword(Property::SecurityAttack(delta))),
                    Err(()) => invalid.push(ReadInformation::SecurityAttack),
                }
            }
            _ => {}
        }
        if invalid.is_empty() {
            Ok(())
        } else {
            Err(invalid)
        }
    }

    /// Apply every matching `Persistent` of `def` — a source card sitting at `loc`, whose
    /// owner/instance is described by `pctx` — onto the recipient, appending to `out`.
    ///
    /// A gateable entry records `(from, to, EffectProvenance)` into `gate`,
    /// so [`drop_dormant_modifiers`] can silence it on a recipient the effect may not affect —
    /// the SAME record shape the timed auras use (`aura_gate`), so the two producers are judged
    /// by one question. The question cannot be asked HERE: its yardstick is the recipient's own
    /// immunity set, which is exactly the fold this scan is in the middle of building (the
    /// immunity may be several sources away, or come from a buff) — asking now would mean
    /// re-entering `collect_modifiers`. Recording the range and deciding at the end is what makes
    /// the yardstick COMPLETE and the answer independent of scan order.
    #[allow(clippy::too_many_arguments)]
    fn apply(
        &self,
        set: EffectSet,
        loc: ActiveAt,
        pctx: &PersistentCtx<'a>,
        out: &mut Vec<Modifier>,
        gate: &mut Vec<(usize, usize, EffectProvenance)>,
        origin: EffectOrigin,
        mut trace: Option<&mut ModifierTrace>,
    ) {
        // A non-instance source (face-up security) carries the `Iid::MAX` sentinel, which
        // never equals a real recipient — so `Scope::This` correctly never lands from it.
        let def = set.definition;
        let is_self = pctx.runtime_iid() == self.recipient;
        for (index, per) in set.persistent() {
            // A breeding source does not make its ordinary board-wide recipients breeding cards.
            if per.active_at != loc
                || !turn_scope_active(self.game.turn, pctx.controller, per.turn)
                || !self.scope_can_match(per.scope, pctx)
                || !self.receives_from(loc, per.scope, pctx)
                || (self.budget.source_history && !persistent_output_is_finite(&per.apply))
            {
                continue;
            }
            // Derived scope and condition may change on the next round; static eligibility cannot.
            let budget = self.budget.producing(
                self.recipient,
                persistent_information(&per.apply),
                persistent_output_is_finite(&per.apply),
            );
            let scan = Self {
                budget,
                target: FieldCard::at_budget(
                    self.game,
                    pctx.registry.raw(),
                    self.recipient,
                    budget.nested(),
                ),
                ..*self
            };
            let scoped = scan.source_ctx(pctx.registry.raw(), pctx.runtime_iid(), pctx.controller);
            let pctx = &scoped;
            let source = super::persistent_order::PersistentSource {
                origin: origin.clone(),
                host: pctx.runtime_iid(),
                index,
            };
            let scope_ok = if scan.budget.source_history && persistent_is_counted(&per.apply) {
                scan.game
                    .persistent_order
                    .count(source.clone(), scan.recipient)
                    .is_some()
            } else if scan.budget.source_history {
                scan.game
                    .persistent_order
                    .condition_active(source.clone(), scan.recipient)
            } else {
                scan.scope_matches(per.scope, pctx)
            };
            if scope_ok {
                let entry_from = out.len();
                match &per.apply {
                    PersistentApply::Counted { .. }
                    | PersistentApply::RecipientCountedDp { .. }
                    | PersistentApply::RecipientCountedSecurityAttack { .. } => {
                        let count = if scan.budget.source_history {
                            scan.game.persistent_order.count(source, scan.recipient)
                        } else {
                            scan.counted_value(&per.apply, pctx)
                        };
                        if let Some(count) = count {
                            let output = Self::append_counted_grants(&per.apply, count, out);
                            // A seed is provisional; the live producer validates required output.
                            if !scan.budget.source_history
                                && let Err(invalid) = output
                            {
                                pctx.game
                                    .runtime()
                                    .reject_information(pctx.runtime_iid(), invalid);
                            }
                        }
                    }
                    #[cfg(test)]
                    PersistentApply::DpAndKeyword(f) => out.extend(f(pctx)),
                    #[cfg(test)]
                    PersistentApply::KeywordReader(f) => {
                        out.extend(
                            f(&pctx.for_instance(scan.recipient))
                                .into_iter()
                                .map(NonKeywordModifier::widen),
                        );
                    }
                    #[cfg(test)]
                    PersistentApply::KeywordCounter(f) => {
                        out.extend(f(&pctx.for_instance(scan.recipient)));
                    }
                    PersistentApply::Conditional { .. }
                    | PersistentApply::RecipientKeywordConditional { .. }
                    | PersistentApply::DigivolutionColors
                    | PersistentApply::RecipientConditional { .. }
                    | PersistentApply::KeywordGate { .. }
                    | PersistentApply::DpThresholdKeyword { .. }
                    | PersistentApply::SourceDpThresholdGrant { .. }
                    | PersistentApply::SourceDvCountThresholdGrant { .. } => {
                        if scan.budget.source_history || scan.fixed_condition(&per.apply, pctx) {
                            Self::append_fixed_grants(&per.apply, pctx, out);
                        }
                    }
                }
                if out[entry_from..]
                    .iter()
                    .any(|m| m.card_info_rank(0).is_some())
                    && self.game.persistent_order.uncertain(
                        origin.clone(),
                        pctx.runtime_iid(),
                        index,
                    )
                    && let Some(reads) = scan.budget.probe_reads
                {
                    reads.stop_unknown();
                }
                if let Some(trace) = trace.as_deref_mut() {
                    for (grant, modifier) in out[entry_from..].iter().enumerate() {
                        if let Modifier::Dp(delta) = modifier
                            && *delta < 0
                        {
                            trace.reductions.push((
                                entry_from + grant,
                                DpReduction {
                                    source: def.number.to_owned(),
                                    source_owner: pctx.controller,
                                    delta: *delta,
                                    count: 1,
                                    persistent_index: Some(index),
                                    inherited: loc == ActiveAt::Inherited,
                                    link: loc == ActiveAt::Link,
                                    ..DpReduction::default()
                                },
                            ));
                        }
                        if let Modifier::Keyword(property) = modifier {
                            trace.keywords.push((
                                entry_from + grant,
                                KeywordAbility {
                                    copy: KeywordCopy::Persistent {
                                        origin: origin.clone(),
                                        index,
                                        grant,
                                    },
                                    property: *property,
                                    source: def.number.to_string(),
                                    origin: Some(origin.clone()),
                                    active_at: if is_self { loc } else { ActiveAt::Granted },
                                    granter: (!is_self).then_some(pctx.controller),
                                },
                            ));
                        }
                    }
                }
                #[cfg(test)]
                if out.len() > entry_from {
                    crate::trace::record_mod(def.number, index);
                }
                // (§15-12-1-3 / §15-12-2-3): everything the slice above holds was just
                // collected from a PERSISTENT effect, whichever `PersistentApply` shape produced
                // it. Stamping HERE — the one door a persistent contribution has into the fold —
                // is what makes "persistent card info always overwrites" independent of scan order
                // AND keeps the class out of the card author's hands. `stamp_persistent` is a no-op
                // on every non-card-info modifier.
                for m in &mut out[entry_from..] {
                    m.stamp_persistent_at(scan.game.persistent_order.started(
                        origin.clone(),
                        pctx.runtime_iid(),
                        index,
                    ));
                }
                // Q4011 includes other friendly sources; own inherited effects keep the host identity.
                if out.len() > entry_from {
                    let writes = out
                        .get(entry_from..)
                        .unwrap_or(&[])
                        .iter()
                        .flat_map(|modifier| modifier_information(*modifier))
                        .collect();
                    let gate_budget = scan.budget.producing(self.recipient, writes, true);
                    let provenance = EffectProvenance {
                        source_iid: Some(pctx.runtime_iid()),
                        granter: pctx.controller,
                        source_types: source_types_now(
                            EffectTypeSet::classify(
                                if matches!(origin, EffectOrigin::Absorbed { .. }) {
                                    FieldCard::at_budget(
                                        scan.game,
                                        pctx.registry.raw(),
                                        pctx.runtime_iid(),
                                        gate_budget.nested(),
                                    )
                                    .map_or(def.card_type, |card| card.printed_card_type())
                                } else {
                                    def.card_type
                                },
                                SourceStanding::of_active_at(loc),
                            ),
                            FieldCard::at_budget(
                                scan.game,
                                pctx.registry.raw(),
                                pctx.runtime_iid(),
                                gate_budget.nested(),
                            ),
                        ),
                    };
                    gate.push((entry_from, out.len(), provenance));
                }
            }
        }
    }
}

/// (review triage): how many times the [`collect_modifiers_at`] body ran. The instrument
/// behind `a_recipients_questions_cost_one_fold_per_level_not_one_each`.
///
/// The per-fold memo ([`LiveAt::with_mods`]) is invisible to every gate in `scripts/check.sh`:
/// disabling it with a compiling mutation leaves all 15,539 tests passing and moves only the clock
/// (measured 1.9s → 70s). Nothing reads the clock, so the memo had no tripwire — and a timing
/// assertion would be the wrong one to add, since it fails on a busy machine and passes on a fast
/// one regardless of the shape. A COUNT of fold entries is the same fact without the flake: it is
/// a property of the board, identical on every run of every machine.
///
/// `#[cfg(test)]` and thread-local, the same shape [`crate::trace`] uses for its own recording —
/// libtest names a thread per test, so two tests measuring at once never share a count, and the
/// production engine keeps its no-ambient-state discipline.
#[cfg(test)]
pub(crate) mod fold_count {
    use std::cell::Cell;

    thread_local! {
        static ENTRIES: Cell<u64> = const { Cell::new(0) };
    }

    /// Run `f` with a zeroed counter; returns its value and the number of fold entries it cost.
    /// A closure rather than a reset/read pair so a caller cannot read someone else's count.
    pub(crate) fn measure<R>(f: impl FnOnce() -> R) -> (R, u64) {
        ENTRIES.with(|c| c.set(0));
        let out = f();
        (out, ENTRIES.with(Cell::get))
    }

    /// One entry into the fold body.
    pub(crate) fn bump() {
        ENTRIES.with(|c| c.set(c.get().saturating_add(1)));
    }
}

/// `S_depth` of the fixed-point iteration [`ReadDepth`] describes — the ONE scan behind
/// every board read, at every level.
///
/// `ReadDepth::STATIC` is the base case and the reason the recursion terminates: the persistent
/// scan is skipped in its entirety, so no `Scope` test, no apply closure and no aura gate runs and
/// nothing can ask a further question. Every level above it re-runs the whole scan with its derived
/// reads spending `depth.nested()`.
///
/// §15-15-5 note: the dormancy gate at the end runs at EVERY level, so its yardstick is the
/// immunity visible to that level. That is now a genuine subset only at the floor, where nothing
/// is granted at all — above it, an immunity conferred by a conditional grant is seen exactly like
/// one conferred by a printed persistent.
pub(crate) fn collect_modifiers_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<Modifier> {
    collect_modifiers_traced(game, registry, iid, budget, None)
}

fn initial_modifiers(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<Modifier> {
    collect_modifiers_at(
        game,
        registry,
        iid,
        ReadBudget {
            source_history: true,
            cache: budget.cache,
            probe_reads: budget.probe_reads,
            read_fault: budget.read_fault,
            ..ReadBudget::at(ReadDepth::STATIC)
        },
    )
}

fn settled_modifiers(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Result<Vec<MemoEntry>, EngineFault> {
    let local_cache = ReadCache::new(game, registry);
    let budget = ReadBudget {
        cache: budget.cache.or(Some(&local_cache)),
        ..budget
    };
    let mut previous = vec![MemoEntry {
        iid,
        depth: ReadDepth::FULL,
        printed_dp: FieldCard::at(game, registry, iid).and_then(|card| card.printed_dp().raw()),
        mods: Rc::new(initial_modifiers(game, registry, iid, budget)),
        protection_cycle: None,
    }];
    if budget.probe_reads.is_some_and(|reads| reads.stopped.get()) {
        return Ok(previous);
    }
    let mut anchor = None;
    let mut anchor_root = ProjectedRead::Inputs;
    let mut root_constant = true;
    let mut anchor_unknown = false;
    let mut distance = 0usize;
    let mut power = 1usize;
    let mut feedback_steps = 0usize;
    loop {
        let memo = FoldMemo {
            previous: Some(previous.clone()),
            ..FoldMemo::default()
        };
        let here = ReadBudget {
            memo: Some(&memo),
            convergent: false,
            evaluating: None,
            ..budget
        };
        let mut next = vec![memo.entry(
            game,
            registry,
            iid,
            collect_modifiers_fold(game, registry, iid, here, None),
        )];
        let mut cursor = 0;
        // Discover only dependencies actually read from the root; unrelated cycles stay outside.
        loop {
            let entry = memo.entries.borrow().get(cursor).cloned();
            let Some(entry) = entry else { break };
            cursor += 1;
            if !next.iter().any(|known| known.iid == entry.iid) {
                next.push(memo.entry(
                    game,
                    registry,
                    entry.iid,
                    collect_modifiers_fold(
                        game,
                        registry,
                        entry.iid,
                        ReadBudget {
                            evaluating: None,
                            ..here
                        },
                        None,
                    ),
                ));
            }
        }
        // A blocked private preview cannot supply a gameplay answer or a reusable memo.
        if budget.probe_reads.is_some_and(|reads| reads.stopped.get()) {
            return Ok(next);
        }
        let unprojected = if next.iter().any(|entry| entry.protection_cycle.is_some()) {
            memo.required_reads(iid, budget.information, &[])
        } else {
            Vec::new()
        };
        let proven_dp: Vec<_> = next
            .iter()
            .filter(|entry| {
                entry.protection_cycle.is_some()
                    && unprojected.contains(&(entry.iid, ReadInformation::Dp))
                    && matches!(
                        projected_entry(Some(entry), ReadInformation::Dp),
                        ProjectedRead::Dp(_)
                    )
            })
            .map(|entry| entry.iid)
            .collect();
        let required = memo.required_reads(iid, budget.information, &proven_dp);
        let projected = projected_entries(&next, &required);
        // An invalid contribution can be transient while its necessary inputs settle.
        let unknown = memo.has_invalid_output(&required, &next)
            || projected
                .iter()
                .any(|(_, _, value)| *value == ProjectedRead::Unknown);
        if projected == projected_entries(&previous, &required) {
            return if unknown {
                Err(EngineFault::PersistentReadDidNotSettle { iid })
            } else {
                Ok(next)
            };
        }
        let root = projected_entry(
            next.iter().find(|entry| entry.iid == iid),
            budget.information,
        );
        root_constant &= root == anchor_root;
        anchor_unknown |= unknown;
        if anchor.as_ref() == Some(&projected) {
            // Other information can oscillate without changing the answer being requested.
            return if root_constant && !anchor_unknown {
                Ok(next)
            } else {
                Err(EngineFault::PersistentReadDidNotSettle { iid })
            };
        }
        if distance == power || anchor.is_none() {
            anchor = Some(projected);
            anchor_root = root;
            root_constant = true;
            anchor_unknown = unknown;
            distance = 0;
            power = power.saturating_mul(2);
        }
        distance = distance.saturating_add(1);
        let changing: Vec<_> = required
            .iter()
            .copied()
            .filter(|(iid, information)| {
                let before = previous.iter().find(|entry| entry.iid == *iid);
                let after = next.iter().find(|entry| entry.iid == *iid);
                projected_entry(before, *information) != projected_entry(after, *information)
            })
            .collect();
        if memo.has_feedback(&required, &changing, &proven_dp) && !memo.finite_outputs(&required) {
            feedback_steps = feedback_steps.saturating_add(1);
            // shortcut: open numeric callbacks stop after 1024 feedback rounds; longer ones need a finite-output contract.
            if feedback_steps >= 1024 {
                return Err(EngineFault::PersistentReadDidNotSettle { iid });
            }
        }
        previous = next;
    }
}

fn collect_modifiers_traced(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
    trace: Option<&mut ModifierTrace>,
) -> Vec<Modifier> {
    if budget.memo.is_none() && budget.convergent {
        let settled = match budget
            .cache
            .filter(|_| trace.is_none() && budget.probe_reads.is_none() && !budget.source_history)
            .map_or_else(
                || settled_modifiers(game, registry, iid, budget),
                |cache| cache.settled(game, registry, iid, budget),
            ) {
            Ok(settled) => settled,
            Err(fault) => {
                if let Some(channel) = budget.read_fault {
                    channel.set(channel.get().or(Some(fault)));
                }
                return Vec::new();
            }
        };
        {
            if trace.is_none() || budget.probe_reads.is_some_and(|reads| reads.stopped.get()) {
                return settled
                    .first()
                    .map_or_else(Vec::new, |entry| (*entry.mods).clone());
            }
            let memo = FoldMemo {
                previous: Some(settled),
                ..FoldMemo::default()
            };
            return collect_modifiers_fold(
                game,
                registry,
                iid,
                ReadBudget {
                    memo: Some(&memo),
                    convergent: false,
                    ..budget
                },
                trace,
            );
        }
    }
    match budget.memo {
        Some(memo) if trace.is_none() => (*memo.fold(game, registry, iid, budget)).clone(),
        Some(_) => collect_modifiers_fold(game, registry, iid, budget, trace),
        None => {
            let memo = FoldMemo::default();
            collect_modifiers_fold(
                game,
                registry,
                iid,
                ReadBudget {
                    memo: Some(&memo),
                    convergent: false,
                    ..budget
                },
                trace,
            )
        }
    }
}

/// The body of [`collect_modifiers_at`], entered once per `(iid, depth)` per read.
fn collect_modifiers_fold(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
    mut trace: Option<&mut ModifierTrace>,
) -> Vec<Modifier> {
    // (review triage): one entry into the fold body — see [`fold_count`] for why the memo
    // below needs a counter rather than a stopwatch watching it.
    #[cfg(test)]
    fold_count::bump();
    let Some((p, zone, _)) = find_field_instance(game, iid) else {
        return Vec::new();
    };
    let Some(recipient_inst) = field_instance(game, iid) else {
        return Vec::new();
    };
    // The recipient (`iid`)'s top-card colours — used by the colour-filtered `Scope::YourColor`.
    let depth = budget.depth;
    let scan = PersistentScan {
        game,
        recipient: iid,
        recipient_owner: p,
        recipient_zone: zone,
        // `nested` — the same budget `recipient_shares_source_name` spends, so a
        // predicate that asks a name or colour question converges exactly like it does instead of
        // restarting the fold at full depth.
        target: FieldCard::at_budget(game, registry, iid, budget.nested()),
        recipient_inst,
        budget,
    };
    let mut out = Vec::new();
    // Defer source filtering until every protection contribution is known.
    let mut persistent_gate: Vec<(usize, usize, EffectProvenance)> = Vec::new();
    // `ReadDepth::STATIC` is the base case of the iteration — no persistent contributes,
    // so the whole source sweep is skipped and with it every closure that could ask a further
    // question. That is what makes the recursion terminate; it also makes the innermost level of a
    // deep read nearly free.
    if !depth.is_static() || budget.source_history {
        scan_persistent_sources(
            &scan,
            registry,
            &mut out,
            &mut persistent_gate,
            trace.as_deref_mut(),
        );
    }
    collect_static_and_timed(&scan, registry, &mut out, &persistent_gate, trace);
    out
}

/// The §15-8-2 source sweep of [`collect_modifiers_at`]: every battle instance (top +
/// digivolution cards + absorbed under-card top boxes + link cards), every breeding-area card and
/// every face-up security card, judged against the recipient by the one [`PersistentScan`].
///
/// Split out because it is the half a `ReadDepth::STATIC` level skips wholesale — the base case of
/// the fixed point reads as one `if` at the call site rather than a flag threaded through five
/// nested loops.
fn scan_persistent_sources(
    scan: &PersistentScan,
    registry: &Registry,
    out: &mut Vec<Modifier>,
    persistent_gate: &mut Vec<(usize, usize, EffectProvenance)>,
    mut trace: Option<&mut ModifierTrace>,
) {
    let visit = |def, loc, iid, owner, origin| {
        let pctx = scan.source_ctx(registry, iid, owner);
        scan.apply(
            def,
            loc,
            &pctx,
            out,
            persistent_gate,
            origin,
            trace.as_deref_mut(),
        );
    };
    if let Some(cache) = scan
        .budget
        .cache
        .filter(|_| scan.budget.probe_reads.is_none())
    {
        cache.visit_sources(scan.game, registry, visit);
    } else {
        for_each_persistent_source(scan.game, registry, visit);
    }
}

pub(super) fn for_each_persistent_source(
    game: &Game,
    registry: &Registry,
    mut visit: impl FnMut(EffectSet, ActiveAt, Iid, Pid, EffectOrigin),
) {
    for (sp, player) in game.players.iter().enumerate() {
        for src in &player.battle {
            for_each_stack_effect_set(
                &src.stack,
                registry,
                game.turn,
                sp,
                src.iid,
                |set, loc, origin| {
                    visit(set, loc, src.iid, sp, origin);
                },
            );
            // L1-3 §4-3-5: a Digimon gains its link cards' `[Link Effect]`s — each link card
            // is a live `ActiveAt::Link` source whose `self_iid` is the HOST, so a
            // `Scope::This` keyword/DP persistent lands on the linked Digimon through the
            // one shared scan, at this level's budget. Free when `links` is empty (the
            // common case).
            for card in &src.links {
                if let Some(def) = registry.get(card) {
                    visit(
                        EffectSet {
                            definition: def,
                            subset: EffectSubset::Upper,
                        },
                        ActiveAt::Link,
                        src.iid,
                        sp,
                        EffectOrigin::Card(card.identity),
                    );
                }
            }
        }
        // (d) A BREEDING-area card's `{Breeding}` persistents are live while it sits in the
        // breeding area (§ "{Breeding}" effects) and may grant modifiers onto a BATTLE recipient —
        // BT22-007's `{Breeding}[All Turns]` treats your battle-area [Mother Eater]s as 16000 DP
        // (via `Modifier::TreatedAsDigimon`, which `effective_dp_from` reads as the base of a
        // DP-less card). Position follows §4-3-3 through `ActiveAt::live_in_breeding_at`, the same
        // test every other breeding scan applies. The `active_at` equality gate in
        // `PersistentScan::apply` keeps every battle/Top/Link/Security persistent out of this
        // scan.
        for src in &player.breeding {
            let top = src.stack.len().saturating_sub(1);
            for (i, card) in src.stack.iter().enumerate() {
                if let Some(def) = card.face_up().and_then(|c| registry.get(c)) {
                    for at in [ActiveAt::Breeding, ActiveAt::BreedingTop] {
                        if at.live_in_breeding_at(i == top) {
                            visit(
                                EffectSet {
                                    definition: def,
                                    subset: EffectSubset::Upper,
                                },
                                at,
                                src.iid,
                                sp,
                                EffectOrigin::Card(card.card.identity),
                            );
                        }
                    }
                }
            }
        }
        // M8 §15-14-5: a FACE-UP security card's `ActiveAt::Security` persistents are live
        // (e.g. ST20-15 "{Security} [All Turns] All of your level 3 or higher Digimon get
        // +2000 DP"). Hot-path cost with no face-up cards: one boolean scan of ≤~5 flags.
        // The source has no field instance, so `self_iid` is the `Iid::MAX` sentinel (same
        // convention as `PlayCostMod` — a `find_instance` on it harmlessly yields `None`).
        if player.security.iter().any(|s| s.faceup) {
            for sec in player.security.iter().filter(|s| s.faceup) {
                if let Some(def) = registry.get(&sec.card) {
                    visit(
                        EffectSet {
                            definition: def,
                            subset: EffectSubset::Upper,
                        },
                        ActiveAt::Security,
                        Iid::MAX,
                        sp,
                        EffectOrigin::Card(sec.card.identity),
                    );
                }
            }
        }
    }
}

/// Source conditions own their start time; recipient scope and immunity do not restart it.
pub(super) fn persistent_source_observations<'a>(
    board: Board<'a>,
    registry: &Registry,
    reads: Option<&ProbeReads>,
) -> super::persistent_order::PersistentObservations {
    let game = board.raw();
    let mut observed = super::persistent_order::PersistentObservations::default();
    for_each_persistent_source(game, registry, |def, loc, host, owner, origin| {
        for (index, per) in def.persistent() {
            if per.active_at != loc || !turn_scope_active(game.turn, owner, per.turn) {
                continue;
            }
            let observation =
                reads.map(|r| ProbeReads::new(r.chooser, r.answer_index, r.cursor.get(), r.armed));
            let ctx = PersistentCtx::on_board(
                Board::at(game, ReadBudget::FULL, owner)
                    .with_probe_reads(observation.as_ref())
                    .with_read_fault(board.read_fault()),
                registry,
                host,
                owner,
            );
            let source = super::persistent_order::PersistentSource {
                origin: origin.clone(),
                host,
                index,
            };
            let source_condition = match &per.apply {
                PersistentApply::Conditional { condition, .. } => Some(condition(&ctx)),
                _ => None,
            };
            if persistent_output_is_finite(&per.apply) {
                for (recipient_owner, side) in game.players.iter().enumerate() {
                    for (recipient_zone, instances) in [
                        (FieldZone::Battle, &side.battle),
                        (FieldZone::Breeding, &side.breeding),
                    ] {
                        for recipient_inst in instances {
                            let scan = PersistentScan {
                                game,
                                recipient: recipient_inst.iid,
                                recipient_owner,
                                recipient_zone,
                                target: FieldCard::at_budget(
                                    game,
                                    registry,
                                    recipient_inst.iid,
                                    ctx.game.runtime().budget,
                                ),
                                recipient_inst,
                                budget: ctx.game.runtime().budget,
                            };
                            let eligible = scan.receives_from(loc, per.scope, &ctx)
                                && scan.scope_matches(per.scope, &ctx);
                            let count = (eligible && persistent_is_counted(&per.apply))
                                .then(|| scan.counted_value(&per.apply, &ctx))
                                .flatten();
                            let applies = eligible
                                && !persistent_is_counted(&per.apply)
                                && source_condition
                                    .unwrap_or_else(|| scan.fixed_condition(&per.apply, &ctx));
                            let known = !observation.as_ref().is_some_and(|r| r.stopped.get());
                            let recipient = super::persistent_order::PersistentRecipient {
                                source: source.clone(),
                                recipient: recipient_inst.iid,
                            };
                            if persistent_is_counted(&per.apply) {
                                observed.counts.push((recipient, known.then_some(count)));
                            } else {
                                observed
                                    .conditions
                                    .push((recipient, known.then_some(applies)));
                            }
                        }
                    }
                }
            }
            let contributes = match &per.apply {
                #[cfg(test)]
                PersistentApply::DpAndKeyword(f) => {
                    f(&ctx).iter().any(|m| m.card_info_rank(0).is_some())
                }
                PersistentApply::Conditional { grants, .. } => {
                    source_condition == Some(true)
                        && grants.iter().any(|m| m.card_info_rank(0).is_some())
                }
                PersistentApply::SourceDpThresholdGrant { grants }
                | PersistentApply::SourceDvCountThresholdGrant { grants } => {
                    grants.iter().any(|m| m.card_info_rank(0).is_some())
                }
                #[cfg(test)]
                PersistentApply::KeywordReader(_) | PersistentApply::KeywordCounter(_) => false,
                PersistentApply::Counted { .. }
                | PersistentApply::RecipientCountedDp { .. }
                | PersistentApply::RecipientCountedSecurityAttack { .. }
                | PersistentApply::RecipientKeywordConditional { .. }
                | PersistentApply::DigivolutionColors
                | PersistentApply::RecipientConditional { .. }
                | PersistentApply::KeywordGate { .. }
                | PersistentApply::DpThresholdKeyword { .. } => false,
            };
            let known = !observation.as_ref().is_some_and(|r| r.stopped.get());
            observed
                .sources
                .push((source, known.then_some(contributes)));
        }
    });
    observed
}

/// The half of [`collect_modifiers_at`] that a `ReadDepth::STATIC` level still runs: the
/// recipient's own link DP and instance buffs (raw board data, no effect evaluation), the timed
/// auras, and the §15-15-5 dormancy gate over everything collected so far.
///
/// Gated aura keyword and play-cost reads spend the same nested budget as other conditional
/// grants; neither starts a fresh FULL fold inside this scan.
fn collect_static_and_timed(
    scan: &PersistentScan,
    registry: &Registry,
    out: &mut Vec<Modifier>,
    persistent_gate: &[(usize, usize, EffectProvenance)],
    mut trace: Option<&mut ModifierTrace>,
) {
    let game = scan.game;
    let iid = scan.recipient;
    let p = scan.recipient_owner;
    let recipient_inst = scan.recipient_inst;
    // The recipient AS A CARD. Inside this fold only its `printed_*` questions may be asked: the
    // live ones would re-enter the very scan that is still building this instance's modifiers
    // (budget is what makes the DERIVED reads terminate, not the raw ones).
    let target = scan.target;
    // L1-2 §2-3-11-4 / §4-3-4: a linked Digimon gains its link cards' printed `[Link DP]`.
    // Folded here (the recipient's own links) so the one `effective_dp` is the single
    // source for link DP; cheap gate — `links` is empty on almost every instance.
    for card in &recipient_inst.links {
        if let Some(d) = registry.get(card)
            && d.link_dp != 0
        {
            out.push(Modifier::Dp(d.link_dp));
        }
    }
    // Link DP is a rule; ordinary granted effects are inactive in breeding.
    if scan.recipient_zone == FieldZone::Breeding {
        drop_dormant_modifiers(
            scan.budget,
            game,
            registry,
            iid,
            p,
            &[],
            target,
            out,
            out.len(),
            &[],
            persistent_gate,
            trace,
        );
        return;
    }
    // Replay contribution ranges only when a live immunity needs to filter them.
    let buff_block_start = out.len();
    let mut has_gateable_buff = false;
    for (slot, b) in recipient_inst.buffs.iter().enumerate() {
        if !b.active_on_turn(game.turn, p) {
            continue;
        }
        let from = out.len();
        push_buff_modifiers(&b.kind, slot, out);
        if let Some(trace) = trace.as_deref_mut() {
            trace
                .buffs
                .extend((from..out.len()).map(|index| (index, slot)));
            for (index, m) in out.iter().enumerate().skip(from) {
                if let Modifier::Keyword(property) = m {
                    trace.keywords.push((
                        index,
                        KeywordAbility {
                            copy: KeywordCopy::Buff {
                                host: iid,
                                id: b.keyword_id,
                                index: index - from,
                            },
                            property: *property,
                            source: recipient_inst.top().cloned().unwrap_or_default(),
                            origin: None,
                            active_at: ActiveAt::Granted,
                            granter: b.effect_provenance().map(|p| p.granter),
                        },
                    ));
                }
            }
        }
        if out.len() > from {
            has_gateable_buff = true;
        }
    }
    // Q1255/Q5293: timed auras also affect later arrivals. Track each payload
    // range for immunity filtering, including its protection payload.
    let mut aura_gate: Vec<(usize, usize, Option<EffectProvenance>)> = Vec::new();
    if !game.timed_auras.is_empty() {
        for aura in &game.timed_auras {
            if aura.controller >= 2 {
                continue; // corrupt/foreign save: never a subtraction underflow below
            }
            let lands_on = match aura.side {
                AuraSide::Own => aura.controller,
                AuraSide::Opponent => 1 - aura.controller,
            };
            if lands_on != p {
                continue;
            }
            let mut writes = Vec::new();
            if aura.dp != 0 {
                writes.push(ReadInformation::Dp);
            }
            if aura.play_cost != 0 {
                writes.push(ReadInformation::PlayCost);
            }
            if let Some(keyword) = aura.keyword.and_then(|keyword| keyword.to_property()) {
                writes.extend(modifier_information(Modifier::Keyword(keyword)));
            }
            if aura.restriction.is_some() || aura.attack_unsuspended_scope.is_some() {
                writes.push(ReadInformation::Other);
            }
            if let Some(immunity) = aura.immunity {
                writes.extend(modifier_information(Modifier::Immune(immunity)));
            }
            let budget = scan.budget.producing(iid, writes, true);
            let target = FieldCard::at_budget(game, registry, iid, budget.nested());
            // All payloads share the same budgeted recipient conditions.
            if !timed_aura_recipient_ok(Board::at(game, budget, p), registry, aura, iid) {
                continue;
            }
            let gate_from = out.len();
            if aura.dp < 0
                && let (Some(trace), Some(source)) = (trace.as_deref_mut(), &aura.dp_source)
            {
                let mut reduction = source.clone();
                reduction.delta = aura.dp;
                trace.reductions.push((out.len(), reduction));
            }
            if aura.dp != 0 {
                out.push(Modifier::Dp(aura.dp));
            }
            if aura.play_cost != 0 {
                out.push(Modifier::PlayCost(aura.play_cost));
            }
            if let Some(kw) = aura.keyword
                && let Some(p) = kw.to_property()
            {
                if let Some(trace) = trace.as_deref_mut() {
                    trace.keywords.push((
                        out.len(),
                        KeywordAbility {
                            copy: KeywordCopy::Aura { id: aura.id },
                            property: p,
                            source: recipient_inst.top().cloned().unwrap_or_default(),
                            origin: None,
                            active_at: ActiveAt::Granted,
                            granter: aura.provenance.map(|p| p.granter),
                        },
                    ));
                }
                out.push(Modifier::Keyword(p));
            }
            // M12 (BT10-016): an aura carrying a scope surfaces the SAME
            // `Modifier::AttackUnsuspended` the per-instance buff / board-static grant does, so
            // `may_attack_unsuspended` reads it via the one fold (incl. later-entering Digimon).
            if let Some(scope) = aura.attack_unsuspended_scope {
                out.push(Modifier::AttackUnsuspended(scope));
            }
            // (BT25-028): a restriction payload surfaces the SAME `Modifier::Restrict`
            // a per-instance `BuffKind::Restrict` does, so `restriction_active` — the ONE choke
            // every suspend/attack/blocker/cost gate reads — picks the aura up automatically.
            // Digimon-scoped, and a face-down recipient has no card info to match (§4-7-9) —
            // mirroring `suspend_locked_by_highest_cost`'s lockable-Digimon gate. BT25-028 says
            // "Digimon", not "Digimon card", so ADR-0010's answer here is the CURRENT-state
            // question (§4-3-1, Q2228/Q2229): a Tamer the board treats as a Digimon is barred too.
            //
            // At the floor the printed half is the whole answer, exactly as the gated aura above
            // takes it: `target` is built at this level's `nested()`, which at `STATIC` is `STATIC`
            // itself — so asking a derived question there would re-enter the fold that is
            // computing it. That is the same base case that makes the whole iteration terminate.
            if let Some(r) = aura.restriction {
                let recipient_is_digimon = target.is_some_and(|t| {
                    if scan.budget.is_static() {
                        t.is_digimon_at_base()
                    } else {
                        t.is_digimon()
                    }
                });
                if recipient_is_digimon {
                    out.push(Modifier::Restrict(r));
                }
            }
            if let Some(i) = aura.immunity {
                out.push(Modifier::Immune(i));
            }
            if out.len() > gate_from {
                aura_gate.push((gate_from, out.len(), aura.provenance));
            }
        }
    }
    if has_gateable_buff || !aura_gate.is_empty() || !persistent_gate.is_empty() {
        drop_dormant_modifiers(
            scan.budget,
            game,
            registry,
            iid,
            p,
            &recipient_inst.buffs,
            target,
            out,
            buff_block_start,
            &aura_gate,
            persistent_gate,
            trace,
        );
    }
}

/// The ONE buff→[`Modifier`] fold (§15-12). A free function because the §15-15-5 gate has to
/// replay it to learn which slice of `out` each buff contributed — a second, hand-written
/// "how many modifiers does this kind produce" would be a copy that drifts the first time a
/// variant changes shape. `slot` is this buff's own index in the RECIPIENT's `Instance::buffs` —
/// needed only by [`BuffKind::OverrideCardInfo`]'s name half, which carries it as the
/// [`NameSlot`] handle [`crate::name_override_at`] resolves back against that same list.
pub(in crate::internals) fn push_buff_modifiers(
    kind: &BuffKind,
    slot: usize,
    out: &mut Vec<Modifier>,
) {
    match kind {
        BuffKind::Dp(delta) => out.push(Modifier::Dp(*delta)),
        BuffKind::Keyword(kw) => {
            if let Some(p) = kw.to_property() {
                out.push(Modifier::Keyword(p));
            }
        }
        BuffKind::Restrict(r) => out.push(Modifier::Restrict(*r)),
        // F / G6: gate the unsuspend loop directly, contribute no continuous modifier.
        BuffKind::SkipUnsuspend | BuffKind::SkipUnsuspendIfDpAtMost(_) => {}
        BuffKind::AllianceExtra(count) => {
            out.extend((0..*count).map(|_| Modifier::Keyword(Property::Alliance)));
        }
        // N3: a positive "may attack unsuspended Digimon" permission. Surfaced as
        // `Modifier::AttackUnsuspended` so `Sim::may_attack_unsuspended` reads it through the
        // single `collect_modifiers` fold — unifying the ST12-08 one-shot buff with the
        // BT2-051 board-static `Persistent` grant.
        BuffKind::AttackUnsuspended => {
            out.push(Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any))
        }
        BuffKind::AttackUnsuspendedLevelAtMost(level) => out.push(Modifier::AttackUnsuspended(
            AttackUnsuspendedScope::LevelAtMost(*level),
        )),
        BuffKind::AttackUnsuspendedNoDigivolutionCards => out.push(Modifier::AttackUnsuspended(
            AttackUnsuspendedScope::NoDigivolutionCards,
        )),
        // ST13-14: a timed immunity grant contributes a `Modifier::Immune`, so the existing
        // immunity scans (`protected_from_deletion` / `immune_to_return`) pick it up unchanged.
        BuffKind::Immune(im) | BuffKind::ImmuneDuring { immunity: im, .. } => {
            out.push(Modifier::Immune(*im));
        }
        // A base-DP override surfaces as `Modifier::BaseDp`, consumed by `base_dp_from`
        // as the base. `Modifier::base_dp` stamps it `InfoOrigin::Timed` (only `PersistentScan::apply`
        // promotes), so under the §15-12-2-3 ranking it loses to any persistent `BaseDp`
        // and beats an earlier timed one.
        BuffKind::SetBaseDp(v) => out.push(Modifier::base_dp(*v)),
        // NEW-1: a timed "suppress checked Option [Security]" grant surfaces as the
        // same `Modifier` the printed icon does — the `suppresses_checked_option_security`
        // reader reads `collect_modifiers`, so no new branch.
        BuffKind::SuppressCheckedOptionSecurity => {
            out.push(Modifier::SuppressCheckedOptionSecurity)
        }
        // M1: a timed colour grant surfaces as the same `Modifier::AddColor` the
        // printed `Persistent` grant does — the single-source `effective_colors` folds it with
        // no new branch.
        BuffKind::AddColor(c) => out.push(Modifier::AddColor(*c)),
        // M9b / C1: a per-instance DigiXros-wildcard permission — surfaced as the same
        // `Modifier::XrosWildcard` marker the (no-op continuous) read needs, so the DigiXros site
        // reads it through the single `collect_modifiers` fold instead of a buff side-channel. It
        // contributes nothing continuous (read only at the §7-2 material-fit site).
        BuffKind::XrosWildcard => out.push(Modifier::XrosWildcard),
        // M1 (BT11-043) / : a card-info override surfaces its DP half as
        // `Modifier::BaseDp` (REUSE — same Q2083 precedence as `SetBaseDp`), its colour half as the
        // REPLACE-marker `Modifier::OverrideColors`, and its NAME half as the `Copy` handle
        // `Modifier::NameOverride(NameSlot)` — `slot` is THIS buff's own index in the recipient's
        // `buffs`, which is exactly what `name_override_at` resolves against. All three land in the
        // SAME contiguous `out` range (this one `match` arm), so §15-15-5 gates and restores them as
        // one unit.
        BuffKind::OverrideCardInfo {
            name,
            colors,
            base_dp,
        } => {
            if let Some(v) = base_dp {
                out.push(Modifier::base_dp(*v));
            }
            if !colors.is_empty() {
                out.push(Modifier::OverrideColors(CardInfo::new(
                    ColorSet::from_colors(colors),
                )));
            }
            if name.is_some() {
                out.push(Modifier::NameOverride(CardInfo::new(NameSlot::new(slot))));
            }
        }
        // N4 (BT12-092): a timed "this Tamer is also a `dp`-DP Digimon" grant surfaces
        // as the marker `Modifier::TreatedAsDigimon`, consumed by the single-source
        // `is_field_digimon` / `effective_dp_from` reads (so attack/§17 see one fact).
        BuffKind::TreatTamerAsDigimon { dp } => out.push(Modifier::treated_as_digimon(*dp)),
        // N2 (BT16-060): a timed play-cost grant surfaces as the same
        // `Modifier::PlayCost` the printed `Persistent` grant does — so `effective_play_cost`
        // (Q2647 floor at 0) and the `Filter::max_play_cost` reader fold it with no new branch.
        BuffKind::PlayCost(delta) => out.push(Modifier::PlayCost(*delta)),
    }
}

/// Whether this source is barred, shared by execution, previews and read-time dormancy.
pub(crate) fn immunity_bars_source(
    mods: &[Modifier],
    iid: Iid,
    owner: Pid,
    source: EffectProvenance,
) -> bool {
    mods.iter().any(|modifier| match modifier {
        Modifier::Immune(Immunity::OpponentDigimonEffects) => {
            granted_by_opponent(owner, source.granter) && source.source_types.digimon
        }
        Modifier::Immune(Immunity::OpponentOptionEffects) => {
            granted_by_opponent(owner, source.granter) && source.source_types.option
        }
        Modifier::Immune(Immunity::OpponentAllEffects) => {
            granted_by_opponent(owner, source.granter)
        }
        Modifier::Immune(Immunity::OtherEffectsOfType(category)) => {
            source.source_iid != Some(iid)
                && match category {
                    CardType::Digimon => source.source_types.digimon,
                    CardType::Tamer => source.source_types.tamer,
                    CardType::Option => source.source_types.option,
                    CardType::DigiEgg => false,
                }
        }
        _ => false,
    })
}

/// Whether the current immunity bars this reduction. Unscoped immunity includes own effects.
pub(crate) fn immunity_bars_dp_reduction(mods: &[Modifier], by_opponent: bool) -> bool {
    mods.contains(&Modifier::Immune(Immunity::DpReduction))
        || (by_opponent && mods.contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)))
}

/// Is `granter` the opponent of `owner`? The one spelling of the side test the DP gate and
/// [`effect_is_dormant`] share — the "your opponent's …" half that a card's printed wording asks
/// for; `checked_sub` keeps a corrupt save from underflowing.
fn granted_by_opponent(owner: Pid, granter: Pid) -> bool {
    1usize.checked_sub(owner).is_some_and(|opp| granter == opp)
}

/// N8 ＜Progress＞ (BT21-025/029): "while attacking, your opponent's effects don't
/// affect this Digimon" — the one §15-1-3 immunity carried by a KEYWORD rather than a
/// `Modifier::Immune`, and therefore the one the §15-15-5 gate has to fold in by hand. The apply
/// sites used to enforce it themselves; now that they land their buff instead, dropping this
/// clause would silently delete the immunity.
///
/// Read from the printed icon plus the grants ALREADY in `mods` rather than by calling
/// [`has_keyword`], which would re-enter the scan this runs inside. It is therefore exact for
/// whatever the level it runs in collected — at `ReadDepth::STATIC` that is the printed icon and
/// buffs only, above it every grant family. A granted ＜Progress＞ is read from the supplied effective protection set.
fn progress_attack_immunity(
    game: &Game,
    iid: Iid,
    top: Option<FieldCard<'_>>,
    mods: &[Modifier],
) -> bool {
    game.current_attack
        .as_ref()
        .is_some_and(|a| a.attacker == iid)
        // The PRINTED icon, asked by name — `has_keyword` is the live question and would re-enter
        // the fold this runs inside; the granted half is the `mods` scan beside it.
        && (top.is_some_and(|d| d.printed_properties().contains(&Property::Progress))
            || mods.contains(&Modifier::Keyword(Property::Progress)))
}

/// §15-15-5: is the effect described by `prov` currently unable to affect `owner`'s instance,
/// whose live modifiers are `mods`? The ONE dormancy question — asked by the modifier gate below
/// and by the death-cause display ([`dp_reducers`]), so a reduction can never be blamed
/// for a death it was too dormant to cause.
pub(crate) fn effect_is_dormant(
    mods: &[Modifier],
    iid: Iid,
    owner: Pid,
    progress_immune: bool,
    prov: EffectProvenance,
) -> bool {
    (granted_by_opponent(owner, prov.granter) && progress_immune)
        || immunity_bars_source(mods, iid, owner, prov)
}

/// [`effect_is_dormant`] asked about a LIVE board instance instead of a caller-supplied fold: is
/// the effect described by `prov` currently unable to affect `iid`? The board-reading form of the
/// ONE §15-15-5 question, so a site outside the modifier gate never has to re-spell the criterion
/// (shipped with two hand-copied spellings of the DP half and a review caught the drift).
///
/// Asking here rather than when the effect landed handles immunity acquired afterwards (Q6275).
///
/// The form for a caller OUTSIDE any fold: it starts a full one. In-fold callers must spend their
/// own budget through [`live_effect_is_dormant_at`], which is what [`Board::effect_is_dormant`]
/// does — a `&Game` here would restart at [`ReadDepth::FULL`] at every level and never terminate.
///
/// The gate inside [`collect_modifiers_at`] does NOT go through either form: it judges a
/// contribution against the modifiers it has just folded, via [`effect_is_dormant`].
pub(crate) fn live_effect_is_dormant<'g>(
    game: impl BoardRead<'g>,
    registry: &'g Registry,
    iid: Iid,
    prov: EffectProvenance,
) -> bool {
    live_effect_is_dormant_at(
        game.read_board(board_seal::READ_KEY).raw(),
        registry,
        iid,
        prov,
        game.read_board(board_seal::READ_KEY).budget,
    )
}

/// [`live_effect_is_dormant`] at an explicit budget — the in-fold form.
///
/// An `iid` that is not on the battle area is affected by nothing, so nothing is dormant on it;
/// that guard is also what makes the top read below battle-scoped, as [`FieldCard::in_battle`] is.
pub(crate) fn live_effect_is_dormant_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    prov: EffectProvenance,
    budget: ReadBudget<'_>,
) -> bool {
    let Some((owner, _, _)) = find_field_instance(game, iid) else {
        return false;
    };
    let budget = budget.for_information(ReadInformation::ProtectionRead(ProtectionRead::source(
        game, registry, iid, owner, prov,
    )));
    let mods = collect_modifiers_at(game, registry, iid, budget);
    let progress_immune = progress_attack_immunity(
        game,
        iid,
        FieldCard::at_budget(game, registry, iid, budget),
        &mods,
    );
    effect_is_dormant(&mods, iid, owner, progress_immune, prov)
}

/// §15-15-5: delayed unsuspend markers check source immunity when they execute.
/// A marker without effect provenance has no source to bar.
pub(crate) fn one_shot_marker_is_dormant<'g>(
    game: impl BoardRead<'g>,
    registry: &'g Registry,
    iid: Iid,
    prov: Option<EffectProvenance>,
) -> bool {
    prov.is_some_and(|prov| live_effect_is_dormant(game, registry, iid, prov))
}

/// Whether ANY immunity is live on this fold — the cheap gate in front of the whole §15-15-5
/// machinery. Nothing can be dormant without one, and the overwhelming majority of boards have
/// none, so this answer is what keeps the hot read allocation-free.
fn any_immunity_live(mods: &[Modifier], progress_immune: bool) -> bool {
    progress_immune || mods.iter().any(|m| matches!(m, Modifier::Immune(_)))
}

/// Suppress currently barred contributions without changing their sources or expiration.
/// Resolve protection grants first; mixed effects lose only their barred parts.
#[allow(clippy::too_many_arguments)]
fn drop_dormant_modifiers(
    budget: ReadBudget<'_>,
    game: &Game,
    registry: &Registry,
    iid: Iid,
    owner: Pid,
    buffs: &[Buff],
    target: Option<FieldCard<'_>>,
    out: &mut Vec<Modifier>,
    buff_block_start: usize,
    aura_gate: &[(usize, usize, Option<EffectProvenance>)],
    persistent_gate: &[(usize, usize, EffectProvenance)],
    trace: Option<&mut ModifierTrace>,
) {
    let progress_immune = progress_attack_immunity(game, iid, target, out);
    let immunity_live = any_immunity_live(out, progress_immune);
    let live = budget.memo.is_some_and(|memo| memo.previous.is_some());
    if !immunity_live && !live {
        return;
    }
    let mut replay = Vec::new();
    let mut ranges: Vec<(usize, usize, Option<EffectProvenance>)> = Vec::new();
    for (slot, b) in buffs.iter().enumerate() {
        if !b.active_on_turn(game.turn, owner) {
            continue;
        }
        let from = replay.len();
        push_buff_modifiers(&b.kind, slot, &mut replay);
        if replay.len() > from {
            ranges.push((
                buff_block_start + from,
                buff_block_start + replay.len(),
                b.effect_provenance(),
            ));
        }
    }
    ranges.extend(aura_gate.iter().copied());
    ranges.extend(
        persistent_gate
            .iter()
            .map(|(from, to, prov)| (*from, *to, Some(*prov))),
    );
    for (from, to, provenance) in &ranges {
        let modifiers = out.get(*from..*to).unwrap_or(&[]);
        if let Some(provenance) = provenance {
            let writes = out
                .get(*from..*to)
                .unwrap_or(&[])
                .iter()
                .flat_map(|modifier| modifier_information(*modifier))
                .collect();
            budget.producing(iid, writes, true).gate(
                iid,
                ProtectionRead::source(game, registry, iid, owner, *provenance),
            );
        }
        if modifiers
            .iter()
            .any(|modifier| matches!(modifier, Modifier::Dp(amount) if *amount < 0))
        {
            budget.producing(iid, vec![ReadInformation::Dp], true).gate(
                iid,
                ProtectionRead::reduction(game, registry, iid, owner, *provenance),
            );
        }
    }
    if !immunity_live {
        return;
    }
    let provenance = |index: usize| {
        ranges
            .iter()
            .find_map(|(from, to, prov)| (index >= *from && index < *to).then_some(*prov).flatten())
    };
    // Protection is granted state too (Q6274–6276). Resolve its dependencies before gating
    // ordinary modifiers, using the same finite derived-read depth as other board reads.
    let protections: Vec<(Modifier, Option<EffectProvenance>)> = out
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            matches!(
                m,
                Modifier::Immune(_) | Modifier::Keyword(Property::Progress)
            )
        })
        .map(|(index, modifier)| (*modifier, provenance(index)))
        .collect();
    let mut active: Vec<Modifier> = protections.iter().map(|(modifier, _)| *modifier).collect();
    let mut protection = ProtectionCycle {
        candidates: protections,
        anchor: active.clone(),
        iid,
        owner,
        attacking: game
            .current_attack
            .as_ref()
            .is_some_and(|attack| attack.attacker == iid),
        printed_progress: target
            .is_some_and(|card| card.printed_properties().contains(&Property::Progress)),
        raw_modifiers: Vec::new(),
        ranges,
    };
    let mut anchor = active.clone();
    let mut distance = 0usize;
    let mut power = 1usize;
    let mut step = 0usize;
    loop {
        let next = protection.next(&active);
        if next == active {
            break;
        }
        distance = distance.saturating_add(1);
        if live && next == anchor {
            if let Some(memo) = budget.memo {
                protection.anchor = next.clone();
                protection.raw_modifiers = out.clone();
                memo.protection_cycles
                    .borrow_mut()
                    .push((iid, Rc::new(protection.clone())));
            }
            active = next;
            break;
        }
        step = step.saturating_add(1);
        if !live && step > usize::from(budget.depth.0) {
            active = next;
            break;
        }
        if distance == power {
            anchor = next.clone();
            distance = 0;
            power = power.saturating_mul(2);
        }
        active = next;
    }
    protection.drop_dormant(&active, out, trace);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RangeBar {
    /// §15-15-5 "isn't affected by …": the effect does not affect this instance at all, so every
    /// modifier the range contributed goes.
    Whole,
    /// The DP-reduction family ("can't reduce this Digimon's DP"): only the REDUCTION is
    /// prohibited.
    /// The rest of the range — a keyword, a colour, a restriction, a POSITIVE DP change from the
    /// same source — still applies.
    NegativeDpOnly,
}

/// Whether an instance currently satisfies a timed aura's recipient conditions.
/// Continuous payloads, granted triggers (including pending ownership checks), and spirit
/// evolution restrictions share this judgement. Later entrants qualify immediately (Q1907),
/// and recipients that lose the conditions cease to qualify (Q6295).
/// Derived criteria spend one read level. Keyword-dependent auras contribute nothing at the
/// static layer, so conditional keyword grants cannot bootstrap themselves through a cycle.
pub(crate) fn timed_aura_recipient_ok<'a>(
    game: impl BoardRead<'a, Identities = crate::RuntimeIdentities> + Copy,
    registry: &'a Registry,
    aura: &TimedAura,
    iid: Iid,
) -> bool {
    timed_aura_recipient_as_ok(game, registry, aura, iid, None)
}

pub(crate) fn timed_aura_recipient_as_ok<'a>(
    game: impl BoardRead<'a, Identities = crate::RuntimeIdentities> + Copy,
    registry: &'a Registry,
    aura: &TimedAura,
    iid: Iid,
    source_as: Option<&crate::SourceAs>,
) -> bool {
    let board = game.read_board(board_seal::READ_KEY);
    if let Some(required) = aura.requires_keyword
        && (board.budget.is_static()
            || !required.to_property().is_some_and(|keyword| {
                has_keyword_at(board.raw(), registry, iid, keyword, board.budget.nested())
            }))
    {
        return false;
    }
    if let Some(suspended) = aura.suspended
        && game
            .instance(iid)
            .is_none_or(|i| i.suspended() != suspended)
    {
        return false;
    }
    if aura.digimon_only || aura.play_cost != 0 {
        let budget = game.read_board(board_seal::READ_KEY).budget;
        let is_digimon = source_as
            .map(|s| s.card_type == CardType::Digimon)
            .unwrap_or_else(|| {
                FieldCard::at_budget(
                    game.read_board(board_seal::READ_KEY).raw(),
                    registry,
                    iid,
                    budget.nested(),
                )
                .is_some_and(|card| {
                    if budget.is_static() {
                        card.is_digimon_at_base()
                    } else {
                        card.is_digimon()
                    }
                })
            });
        if !is_digimon {
            return false;
        }
    }
    if let Some(max) = aura.max_play_cost {
        let budget = game.read_board(board_seal::READ_KEY).budget;
        if budget.is_static()
            || !effective_play_cost_at(
                game.read_board(board_seal::READ_KEY).raw(),
                registry,
                iid,
                budget.nested(),
            )
            .is_some_and(|cost| cost <= max)
        {
            return false;
        }
    }
    if let Some(max_dvc) = aura.max_digivolution_cards {
        let dvc = crate::cards::common::digivolution_card_count(game, iid);
        if dvc > max_dvc {
            return false;
        }
    }
    if aura.min_level.is_none()
        && aura.max_level.is_none()
        && aura.required_trait.is_none()
        && aura.recipient.is_none()
    {
        return true; // hot path: no printed-def criteria, no top-card lookup
    }
    let budget = game.read_board(board_seal::READ_KEY).budget;
    let Some(top) = FieldCard::at_budget(
        game.read_board(board_seal::READ_KEY).raw(),
        registry,
        iid,
        budget.nested(),
    ) else {
        return false;
    };
    if let Some(recipient) = &aura.recipient {
        let matches = match recipient {
            AuraRecipient::AnyKeyword(keywords) => {
                !budget.is_static()
                    && keywords.iter().any(|kw| {
                        kw.to_property().is_some_and(|kw| {
                            has_keyword_at(
                                game.read_board(board_seal::READ_KEY).raw(),
                                registry,
                                iid,
                                kw,
                                budget.nested(),
                            )
                        })
                    })
            }
            AuraRecipient::ColorOrTrait { color, trait_name } => {
                if budget.is_static() {
                    top.printed_colors().contains(color) || top.has_base_trait(trait_name)
                } else {
                    top.has_color(*color) || top.has_trait(trait_name)
                }
            }
            AuraRecipient::AnyTrait(traits) => traits.iter().any(|t| {
                if budget.is_static() {
                    top.has_base_trait(t)
                } else {
                    top.has_trait(t)
                }
            }),
            AuraRecipient::DigiBurst => crate::has_digiburst(&top),
        };
        if !matches {
            return false;
        }
    }
    if let Some(min) = aura.min_level
        && !source_as
            .map(|s| s.level >= min)
            .unwrap_or_else(|| top.is_level_at_least(min))
    {
        return false;
    }
    if let Some(max) = aura.max_level
        && !source_as
            .map(|s| s.level <= max)
            .unwrap_or_else(|| top.is_level_at_most(max))
    {
        return false;
    }
    if let Some(t) = &aura.required_trait {
        let matches = if budget.is_static() {
            top.has_base_trait(t.as_str())
        } else {
            top.has_trait(t.as_str())
        };
        if !matches {
            return false;
        }
    }
    true
}

/// N2 (BT16-060 Tankdramon, Q2647/Q2648): a BOARD Digimon's EFFECTIVE play cost — the
/// printed top-card `play_cost` PLUS the sum of all active [`Modifier::PlayCost`] deltas, floored
/// at 0 (Q2647: "the play cost can't be negative"). The SINGLE source every BOARD-instance
/// play-cost read routes through. Q2648: only battle-area Digimon have an instance, so this is for
/// ON-FIELD reads only — an off-field card (hand/trash/deck) keeps its printed cost via
/// `CardFilter`, and the §7-1-3 cost PAID when playing a card from hand is a separate path
/// (`play_cost_mods` / `Replace::ReducePlayCost`, never `Modifier::PlayCost`). Mirrors
/// [`effective_dp`] — including its EXISTENCE half.
///
/// `None` = this card has NO play cost at all (ruling 56 / Q843: "Digi-Egg cards don't have play
/// costs, so they can't be played" by an effect that names "play cost 4 or less" — absence is
/// OUTSIDE the play-cost order, not the value 0). A cost-less top card therefore stays `None` no
/// matter what `Modifier::PlayCost` deltas sit on the instance: a delta moves a cost, it does not
/// create one. An unknown / non-field iid reads `None` for the same reason (nothing to price).
#[cfg(test)]
pub(crate) fn effective_play_cost(
    game: &Game,
    registry: &Registry,
    iid: Iid,
) -> crate::CardNumber<i32> {
    crate::CardNumber::from_option(effective_play_cost_at(
        game,
        registry,
        iid,
        ReadBudget::FULL,
    ))
}

/// ADR-0012 / ruling ㊹: **"play cost" is not one question — it is three OPERATIONS**, and the
/// official answers split by operation, not by card. Naming the operation is therefore mandatory
/// at every comparison site; this enum is the only place the three yardsticks are written down,
/// and its `match` is exhaustive so a fourth operation cannot be added without deciding.
///
/// | Operation | Official answer | Yardstick |
/// |---|---|---|
/// | [`Self::Threshold`] "1 Digimon with play cost N or less" | EX10-028 **Q5100** (A) — a −2 debuff really lowered it to 4, and "play cost 4 or less" hit it | the CURRENT value |
/// | [`Self::TotalBudget`] "…whose play costs ADD UP TO N or less" | BT8-105 **Q1785** (A+, EN and JA) — "only the play cost **printed on the card** is counted for this card's effect", asked of a question that names cost-reducing EFFECTS | each member's PRINTED value |
/// | [`Self::Extreme`] "the Digimon with the highest / lowest play cost" | no direct ruling; derived B+/A− (㊻), nearest neighbour Q5248: "highest" is re-judged continuously | the CURRENT value |
///
/// Do NOT collapse `Threshold` and `Extreme` into "the same read": they answer to different
/// evidence (a direct precedent vs a derivation), so the day one of them is re-ruled the other
/// must not move with it.
///
/// The separate axis this enum does NOT touch: how much memory is PAID when a card is played
/// (`play_cost_mods` / `Replace::ReducePlayCost`, Q752's 「支払う登場コスト」). Q1785 is explicit
/// that what was actually paid never counts, and the two must not flow into each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayCostQuestion {
    /// A threshold on ONE card ("play cost N or less / N or higher").
    Threshold,
    /// A budget spent across SEVERAL members ("…whose play costs add up to N or less").
    TotalBudget,
    /// An argmax/argmin over a set ("the highest / lowest play cost").
    Extreme,
}

impl PlayCostQuestion {
    /// `iid`'s play cost FOR THIS OPERATION, or `None` when it HAS no play cost. The one door —
    /// every play-cost comparison in the engine goes through it, so "which yardstick did this site
    /// use" is answered by the operation it named and by nothing else.
    ///
    /// The `Option` is the second half of the contract, and it is the same answer for all three
    /// operations because it is a fact about the CARD, not about the question (ruling 56 / Q843:
    /// "Digi-Egg cards don't have play costs" — so they satisfy no play-cost comparison at all).
    /// What each site does with `None` is the site's own decision, but no site may read it as 0:
    /// a comparison rejects the candidate, and the sum axes drop it from the pool before the pick.
    pub(crate) fn read_at(
        self,
        game: &Game,
        registry: &Registry,
        iid: Iid,
        budget: ReadBudget<'_>,
    ) -> Option<i32> {
        match self {
            // Q5100 / Q5248: the information the card has NOW.
            Self::Threshold | Self::Extreme => effective_play_cost_at(game, registry, iid, budget),
            // Q1785: the print, whatever the board has done to it. No fold at all — which is also
            // why this arm ignores the budget.
            Self::TotalBudget => {
                FieldCard::in_battle(game, registry, iid).and_then(|c| c.printed_play_cost().raw())
            }
        }
    }
}

/// [`effective_play_cost`] at a given level of the iteration — the ONE implementation.
pub(crate) fn effective_play_cost_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Option<i32> {
    let budget = budget.for_information(ReadInformation::PlayCost);
    // The base this fold starts from is the PRINTED cost — said by the question it asks, not by a
    // comment. `LiveCard::play_cost` is the live answer and is implemented ON TOP of this.
    let printed =
        FieldCard::in_battle(game, registry, iid).and_then(|c| c.printed_play_cost().raw());
    effective_play_cost_from(printed, &budget.modifiers(game, registry, iid))
}

/// The play-cost fold of [`effective_play_cost`], split out (mirroring
/// [`effective_dp_from`]) so a caller that ALREADY collected the modifiers — [`LiveCard`]'s
/// memoed view — derives the cost without a second board scan. Still the one implementation.
pub(crate) fn effective_play_cost_from(printed: Option<i32>, mods: &[Modifier]) -> Option<i32> {
    // Ruling 56 / Q843: no printed play cost ⇒ no play cost, full stop. The `?` is the whole
    // existence rule — a `Modifier::PlayCost` delta shifts a cost that exists, it never mints one
    // (Q6025: a Digimon with no play cost can't become "the highest play cost Digimon").
    let printed = printed?;
    let delta: i32 = mods
        .iter()
        .filter_map(|m| match m {
            Modifier::PlayCost(d) => Some(*d),
            _ => None,
        })
        .sum();
    Some((printed + delta).max(0))
}

/// N5 (BT23-024 Poseidomon): whether `iid` is currently barred from suspending by the
/// LIVE [`Game::opp_cant_suspend_except_highest`] board lock — `iid` belongs to the locked player,
/// the bar hasn't expired, `iid` is a field Digimon, and `iid` is NOT (one of) the locked player's
/// highest-play-cost Digimon. Q5250/Q5251: the exemption is judged NOW, at every read — no per-iid
/// snapshot. Q6025: a Digimon with no printed play cost can never be the highest; when NO Digimon
/// has a printed play cost there is no highest, so every one is locked. Q5249: all Digimon tied at
/// the highest are exempt. The value compared is [`effective_play_cost`] (the single source), so a
/// board `Modifier::PlayCost` debuff moves the exemption; eligibility for "highest" still requires
/// a PRINTED play cost on the top card (a cost-less token never becomes exempt via a +cost buff).
#[cfg(test)]
pub(crate) fn suspend_locked_by_highest_cost(game: &Game, registry: &Registry, iid: Iid) -> bool {
    suspend_locked_by_highest_cost_at(game, registry, iid, ReadBudget::FULL)
}

/// [`suspend_locked_by_highest_cost`] at a given level of the iteration — the ONE
/// implementation. Split out so [`restriction_active_at`] judges both halves of "can't suspend"
/// against the same board.
fn suspend_locked_by_highest_cost_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> bool {
    let Some((locked, until)) = game.opp_cant_suspend_except_highest else {
        return false;
    };
    if game.turn_count > until {
        return false;
    }
    let Some((owner, ix)) = find_instance(game, iid) else {
        return false;
    };
    if owner != locked {
        return false;
    }
    // "none of your opponent's DIGIMON" — a Tamer isn't named by the text.
    let is_lockable_digimon = |inst: &Instance| -> bool {
        FieldCard::at_budget(game, registry, inst.iid, budget).is_some_and(|c| c.is_digimon())
    };
    if !is_lockable_digimon(&game.players[owner].battle[ix]) {
        return false;
    }
    // ADR-0012 operation 3 (`Extreme`): every candidate priced through ONE accessor, and the
    // exemption test below uses the same one — the same-yardstick invariant. Q6025's existence
    // half now lives INSIDE that accessor (`None` = has no play cost), so `filter_map` drops the
    // cost-less Digimon from the comparison instead of pricing them at 0.
    let highest = game.players[locked]
        .battle
        .iter()
        .filter(|i| is_lockable_digimon(i))
        .filter_map(|i| PlayCostQuestion::Extreme.read_at(game, registry, i.iid, budget))
        .max();
    let Some(highest) = highest else {
        return true; // Q6025: no Digimon has a play cost → no highest exists → all locked
    };
    // Exempt iff `iid` itself HAS a play cost and it ties the current highest (a cost-less Digimon
    // reads `None`, which never equals `Some(highest)` — Q6025 again).
    PlayCostQuestion::Extreme.read_at(game, registry, iid, budget) != Some(highest)
}

/// §11-1-2 / §12-1 / §15-1-3: whether `iid` currently can't take action `r` — an active
/// [`Modifier::Restrict`] from the single `collect_modifiers` fold, OR (for
/// [`Restriction::Suspend`] only) the N5 live board lock ([`suspend_locked_by_highest_cost`]).
/// The ONE copy behind `Reader::restricted` and `Ctx::restricted`, so every enforcement point
/// (the §11-2-5 attack declaration, the §12-1-4 blocker filter, suspend-as-cost candidate
/// filters, per-card cost gates, and the `Sim::suspend` hard backstop) sees the same answer.
#[cfg(test)]
pub(crate) fn restriction_active(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    r: Restriction,
) -> bool {
    restriction_active_at(game, registry, iid, r, ReadBudget::FULL)
}

/// [`restriction_active`] at a given level of the iteration — the ONE implementation,
/// reached from inside a fold through [`PersistentCtx::restricted`]. A persistent that grants
/// something "while this Digimon isn't restricted from X" needs this: the free form restarts at
/// [`ReadDepth::FULL`] and would re-enter the fold it is called from.
///
/// The §7-1-3 highest-play-cost half reads [`effective_play_cost_at`] at the SAME level, so both
/// halves of the answer are judged by one board rather than one live and one printed.
pub(crate) fn restriction_active_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    r: Restriction,
    budget: ReadBudget<'_>,
) -> bool {
    let budget = budget.for_information(ReadInformation::Other);
    if r == Restriction::Suspend && suspend_locked_by_highest_cost_at(game, registry, iid, budget) {
        return true;
    }
    if r == Restriction::Unsuspend
        && unsuspend_phase_restricted_on(Board::at(game, budget, game.turn), registry, iid)
    {
        return true;
    }
    if timed_field_restrictions_on(Board::at(game, budget, game.turn), registry, iid).contains(&r) {
        return true;
    }
    budget
        .modifiers(game, registry, iid)
        .contains(&Modifier::Restrict(r))
}

/// §6-2-1-1, Q5075: start effects and unsuspend reactors remain inside the phase.
fn unsuspend_phase_restricted_on(board: Board<'_>, registry: &Registry, iid: Iid) -> bool {
    let game = board.read_board(board_seal::READ_KEY).raw();
    if game.phase != Phase::Unsuspend {
        return false;
    }
    let Some((owner, FieldZone::Battle, index)) = find_field_instance(game, iid) else {
        return false;
    };
    if owner != game.turn {
        return false;
    }
    let Some(inst) = game.players.get(owner).and_then(|p| p.battle.get(index)) else {
        return false;
    };
    if inst.buffs.iter().any(|buff| {
        buff.unsuspend_marker_due(game.turn_count)
            && match buff.kind {
                BuffKind::SkipUnsuspend => true,
                BuffKind::SkipUnsuspendIfDpAtMost(cap) => board.dp(registry, iid).at_most(cap),
                _ => false,
            }
            && !one_shot_marker_is_dormant(board, registry, iid, buff.effect_provenance())
    }) {
        return true;
    }
    game.next_unsuspend_phase_locks.iter().any(|lock| {
        lock.player == owner
            && lock.due(game.turn_count)
            && (!lock.digimon_only
                || board
                    .live_top(registry, iid)
                    .is_some_and(|c| c.is_digimon()))
            && lock
                .max_dp
                .is_none_or(|cap| board.dp(registry, iid).at_most(cap))
            && !one_shot_marker_is_dormant(board, registry, iid, lock.provenance)
    })
}

/// The sourceless field restrictions covering `iid` right now: the ones whose side lands on its
/// owner's field, while it is a live Digimon or Tamer there and the source is not dormant. The
/// one implementation behind both the rule check and the player's view (a chip on the card).
pub(crate) fn timed_field_restrictions_on(
    board: Board<'_>,
    registry: &Registry,
    iid: Iid,
) -> Vec<Restriction> {
    active_timed_field_restrictions_on(board, registry, iid)
        .into_iter()
        .map(|lock| lock.restriction)
        .collect()
}

pub(in crate::internals) fn active_timed_field_restrictions_on<'g>(
    board: Board<'g>,
    registry: &'g Registry,
    iid: Iid,
) -> Vec<&'g TimedFieldRestriction> {
    let game = board.read_board(board_seal::READ_KEY).raw();
    let Some((owner, suspended)) = (0..2).find_map(|owner| {
        game.battle(owner)
            .find(|inst| inst.iid() == iid)
            .map(|inst| (owner, inst.suspended()))
    }) else {
        return Vec::new();
    };
    let Some(field_card) = board.live_top(registry, iid) else {
        return Vec::new();
    };
    if !field_card.is_digimon() && !field_card.is_tamer() {
        return Vec::new();
    }
    game.timed_field_restrictions
        .iter()
        .filter(|lock| {
            if lock.controller >= 2 {
                return false; // a corrupt or foreign save: never a subtraction underflow below
            }
            let lands_on = match lock.side {
                AuraSide::Own => lock.controller,
                AuraSide::Opponent => 1 - lock.controller,
            };
            let accepts = match lock.recipient {
                FieldRecipient::All => true,
                FieldRecipient::Tamer => field_card.is_tamer(),
                FieldRecipient::Suspended => suspended,
            };
            lands_on == owner
                && accepts
                && !one_shot_marker_is_dormant(board, registry, iid, lock.provenance)
        })
        .collect()
}

/// The ONE read of the N4 [`Modifier::TreatedAsDigimon`] marker out of a collected
/// modifier slice — shared by `Reader::is_field_digimon_at` and [`LiveCard`]'s card-type answers,
/// so "is this instance also a Digimon" (§4-3, BT12-092) cannot fork into two judgements.
pub(crate) fn treated_as_digimon(mods: &[Modifier]) -> bool {
    mods.iter()
        .any(|m| matches!(m, Modifier::TreatedAsDigimon(_)))
}

/// §15-2-1-1 + §4-3: the effect types a persistent source counts as RIGHT NOW.
///
/// `printed` is what the source CARD's own category says ([`EffectTypeSet::classify`]) — the
/// fallback input, and the whole answer for a source with no live instance (a face-up security
/// card, whose sentinel iid is on no instance). `live` is that instance as the board has it, and
/// supplies the one thing the print cannot: Q2228/Q2229 — a Tamer an effect treats as a Digimon
/// **is** a Digimon while remaining a Tamer, so its persistent lands as a Digimon effect too and a
/// "not affected by your opponent's Digimon effects" recipient is judged against that.
///
/// Additive, never a replacement (ADR-0011): the printed half is kept whatever the board says.
fn source_types_now(printed: EffectTypeSet, live: Option<FieldCard<'_>>) -> EffectTypeSet {
    match live {
        Some(c) if c.is_digimon() => printed.with(EffectType::Digimon),
        _ => printed,
    }
}

/// §2-5: a Digimon's effective DP for battle/filters — printed DP of the top card plus
/// all active DP modifiers, floored at 0 (§2-5 / §17-1-3-1). A card with no printed DP
/// reads as 0 and accumulates nothing (§2-5-3). The ONE copy.
#[cfg(test)]
pub(crate) fn effective_dp(game: &Game, registry: &Registry, iid: Iid) -> i32 {
    effective_dp_at(game, registry, iid, ReadBudget::FULL)
}

/// [`effective_dp`] at a given level of the iteration — the ONE implementation, so a
/// threshold grant reading its recipient's DP and a battle resolution reading the same Digimon's
/// DP differ only in how far down they may look, never in what they compute.
pub(crate) fn effective_dp_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> i32 {
    // A DP-less card reads 0 HERE because a display/battle number has to be a number; the caller
    // that must not confuse "no DP" with "0 DP" asks [`dp_at`] instead (ruling 57 invariant A).
    dp_at(game, registry, iid, budget).unwrap_or(0)
}

/// §2-5 DP **with its existence preserved** — `None` = this instance has no DP at all right now
/// (§2-5-3), `Some(n)` = it has DP and that DP is `n`. The depth-aware twin of [`has_dp`] fused
/// with [`effective_dp_at`]'s value, so a site that must distinguish the two (a `DP N or less`
/// filter, a highest/lowest-DP extreme, a DP budget) reads ONE answer instead of pairing an
/// existence probe with a separate value read that could disagree.
///
/// Ruling 57 invariant A (§2-5-3 + **Q6480**: a DP-less Digimon carrying Link DP is still not
/// treated as having DP; **Q6267**: a DP actually reduced to 0 is a DIFFERENT state, one that
/// §17-1-3-1 deletes): `NoDP != DP(0)`, so a DP-less Digimon satisfies no DP comparison.
pub(crate) fn dp_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Option<i32> {
    let budget = budget.for_information(ReadInformation::Dp);
    // The top card's PRINTED DP, or `None` for a DP-less top. N4 (BT12-092): a `None`
    // printed DP is NOT short-circuited here — `base_dp_from` lets a `TreatTamerAsDigimon` grant
    // supply the base for a treated Tamer. An unknown iid has no top → `None`.
    find_field_instance(game, iid)?;
    // The PRINTED DP is the base this fold adds deltas to — `LiveCard::dp` is the live answer and
    // is implemented on top of exactly this.
    let printed =
        FieldCard::at_budget(game, registry, iid, budget).and_then(|c| c.printed_dp().raw());
    let mods = budget.modifiers(game, registry, iid);
    budget.dp_from_modifiers(iid, printed, &mods)
}

fn dp_from(printed: Option<i32>, mods: &[Modifier]) -> Result<Option<i32>, ()> {
    if base_dp_from(printed, mods).is_none() {
        return Ok(None);
    }
    effective_dp_from(printed, mods).map(Some)
}

/// Whether `iid` has a DP **at all** — the existence half of [`base_dp_from`], and the one answer
/// every caller that splits on it must read. A card with no DP is not merely a card sitting at 0:
/// §2-5-3 says its DP can't be changed, §17-1-3-2 trashes it as a stray rather than §17-1-3-1
/// deleting it, and an effect that "changes 1 Digimon's original DP" can't target it (Q2964).
///
/// The printed DP is not the question. §15-12-1: DP granted to a DP-less card IS its original DP,
/// so a BT22-007 [Mother Eater] treated as 16000, or a BT12-092 Tamer treated as a 3000-DP Digimon,
/// HAS DP under every rule above. Reading `CardDef::dp` instead is how the two §17 paths came to
/// disagree — and how three ops and one card each ended up with their own answer.
///
/// Lives beside the board it reads so `Sim`, `player_view` and card files share one implementation.
///
/// Full-budget convenience for unobserved test fixtures.
#[cfg(test)]
pub(crate) fn has_dp(game: &Game, registry: &Registry, iid: Iid) -> bool {
    // The existence half of [`dp_at`] — one implementation, so "has DP" and "its DP is N" can never
    // answer from two different folds.
    dp_at(game, registry, iid, ReadBudget::FULL).is_some()
}

/// A top card's ORIGINAL DP under `mods` — `None` when the card has no DP at all.
///
/// The one answer to "what is this card's base DP", so that everything which has to reason about
/// it agrees: [`effective_dp_from`] adds deltas on top, and `Op::SetBaseDp` compares an override
/// against it to decide whether the override is a REDUCTION (and so blocked by a "can't have its
/// DP reduced" immunity, §15-1-3). Asking half of this question is how the two §17 field-clean
/// paths came to disagree.
///
/// §2-5-3: no printed DP normally reads as 0 and accumulates nothing — EXCEPT N4 (
/// BT12-092 Marcus): a Tamer "also treated as a `dp`-DP Digimon for the turn" has no printed DP,
/// so its `Modifier::TreatedAsDigimon(dp)` supplies the base (deltas stack on top, and a reduction
/// to 0 lets §17-1-3-1 delete it, Q2230). Absent that grant a DP-less top has no DP at all (a
/// Digi-Egg, a real Tamer), and no `Modifier::BaseDp` can conjure one — the marker is consulted
/// ONLY when there is no printed DP.
///
/// A `Modifier::BaseDp` then overrides whichever base applies ("change the original DP
/// to N").
///
/// (§15-12-1-3 / §15-12-2-3): each competition is decided by [`winning_card_info`], not by
/// "the last one in the list" — a PERSISTENT contribution outranks a timed one whichever the fold
/// collected first (BT25-104's persistent "treated as 12000 DP" over BT12-092's timed 3000,
/// Q6506), and only within one class does recency still decide (Q6503/Q2963).
///
/// The two competitions are NOT compared against each other, and that is a ruling rather than an
/// omission. §15-12-1-3 scopes its exception to "other ADDED info" and §15-12-2-3 to "other
/// CHANGES"; Q4865 confirms the two stay in their own lanes on the same card:
///
/// > Q: This card [BT22-007, whose `{Breeding}[All Turns]` PERSISTENT treats them as 16000] is in
/// > the breeding area, and my [Mother Eater] in the battle area is treated as having 16000 DP. If
/// > my [Mother Eater] in the battle area is treated as having an original DP of 3000 by an effect,
/// > what happens to its DP?
/// > A: That [Mother Eater]'s DP becomes 3000.
///
/// So a TIMED "change the original DP" still overrides a PERSISTENT treat-as: the add supplies the
/// base, the change replaces it. Ranking across the two would read 16000 there and be wrong.
pub(crate) fn base_dp_from(printed: Option<i32>, mods: &[Modifier]) -> Option<i32> {
    // §15-12-1 (add): what a DP-less card's original DP was ADDED as. Also the "has DP at all"
    // answer (§2-5-3) — an override cannot conjure one.
    let base = printed.or_else(|| {
        winning_card_info(mods, |m| match m {
            Modifier::TreatedAsDigimon(dp) => Some(*dp),
            _ => None,
        })
    })?;
    // §15-12-2 (change): "change the original DP to N" replaces whichever base applies (Q4865).
    Some(
        winning_card_info(mods, |m| match m {
            Modifier::BaseDp(v) => Some(*v),
            _ => None,
        })
        .unwrap_or(base),
    )
}

/// The DP fold of [`effective_dp`], split out so a caller that ALREADY collected the
/// modifiers (e.g. `player_view`, which needs the full list anyway) derives the DP from
/// them without a second board scan. Still the one implementation: `effective_dp` is
/// `effective_dp_from(printed, collect_modifiers(..))`.
pub(crate) fn effective_dp_from(printed: Option<i32>, mods: &[Modifier]) -> Result<i32, ()> {
    let Some(base) = base_dp_from(printed, mods) else {
        return Ok(0);
    };
    let bonus: i128 = mods
        .iter()
        .filter_map(|m| match m {
            Modifier::Dp(d) => Some(i128::from(*d)),
            _ => None,
        })
        .sum();
    let dp = (i128::from(base) + bonus).max(0);
    // NEW-6 (EX11-070): a `Modifier::MinDp` floor clamps the final effective DP up to at
    // least the floor (§2-5, Q5941 "can't have less than 1000 DP"); the highest floor wins.
    let dp = match mods
        .iter()
        .filter_map(|m| match m {
            Modifier::MinDp(f) => Some(*f),
            _ => None,
        })
        .max()
    {
        Some(floor) => dp.max(i128::from(floor)),
        None => dp,
    };
    i32::try_from(dp).map_err(|_| ())
}

/// NEW-5: a FIELD Digimon's EFFECTIVE colours (§2-2) — its printed top-card
/// `def.colors` (or, if a `Modifier::OverrideColors` is active, that override's colours instead —
/// Q2080/) ∪ every active `Modifier::AddColor` ("[Your Turn] also treated as [colour]",
/// BT3-014/040, : survives an override too, Q2082/Q3030). The ONE single source every
/// "effective colour" read routes through (the field colour filter, the §4-22 colour requirement,
/// the §8-1-2-1 digivolve source-colour line, and the `Scope::YourColor` grant recipient match).
/// The `[Your Turn]` turn gate is honoured for free because the added colour rides a `Persistent`
/// whose `TurnScope` already gates it inside `collect_modifiers`. Empty for an unknown/non-field
/// iid. (Off-field zone reads keep the printed `def.colors` — a card in hand/trash/deck has no
/// instance/persistent.)
#[cfg(test)]
pub(crate) fn effective_colors(game: &Game, registry: &Registry, iid: Iid) -> Vec<Color> {
    effective_colors_at(game, registry, iid, ReadBudget::FULL)
}

/// [`effective_colors`] at a given level of the iteration — the ONE implementation, so a
/// `Scope::YourColor` grant asking "is this recipient blue?" and a §4-22 colour requirement asking
/// the same question of the same Digimon can only differ in how far down they may look.
pub(crate) fn effective_colors_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<Color> {
    let budget = budget.for_information(ReadInformation::Colors);
    let mods = budget.modifiers(game, registry, iid);
    effective_colors_with(game, registry, iid, &mods)
}

/// The fold of [`effective_colors`], split out so a caller that ALREADY collected the modifiers
/// derives the colours without a second board scan (still the one implementation).
///
/// The printed top is resolved field-wide (battle OR breeding), not battle-only. A
/// breeding-area Digimon has colours — §3-4-7 only keeps EFFECTS off it, and `collect_modifiers_at`
/// already answers it with no modifiers — so it folds to exactly its print here, the same answer
/// [`LiveCard`]'s `Standing::Loose` gives it. Before this, a breeding iid read as having NO colour,
/// which would have turned the `[Special Digivolution Condition]` "2-color w/green" line (a
/// condition the breeding area honours) into a rejection for every breeding source.
pub(crate) fn effective_colors_with(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    mods: &[Modifier],
) -> Vec<Color> {
    // The PRINTED colours are what an override replaces and a grant adds to — the base of the fold
    // `LiveCard::has_color` is built on, so it asks for them by name.
    let Some(printed) = FieldCard::at(game, registry, iid).map(|c| c.printed_colors()) else {
        return Vec::new();
    };
    // M1 (BT11-043 KingSukamon): a card-info colour OVERRIDE (`Modifier::OverrideColors`)
    // REPLACES the PRINTED colours (Q2080: "original colour is white") — : the winning
    // override is the §15-12-2-3 one (`winning_card_info`: a persistent override outranks a timed
    // one whichever came first; within one class the later still wins), mirroring `base_dp_from`. (Q2082/Q3030,
    // two independent official confirmations on two different cards): an EFFECT-granted `AddColor`
    // is a separate layer on top of the "original colour" the override replaces, not part of it, so
    // it survives — only the (Rule) layer (§2-3-4, which has no colour-granting form in this engine)
    // would be replaced alongside the printed colour, mirroring how the NAME override sweeps
    // `also_named`/`also_having` (Q2081) but not an effect-granted name (Q2082/Q2903, see
    // `name_matches_is_at`). `mods` already reflects the fold and the §15-15-5
    // dormancy gate — a dormant `AddColor` (or a dormant override) simply isn't in this slice, so
    // no extra gating is needed here.
    if let Some(set) = winning_card_info(mods, |m| match m {
        Modifier::OverrideColors(set) => Some(*set),
        _ => None,
    }) {
        let mut colors = set.to_colors();
        for m in mods {
            if let Modifier::AddColor(c) = m
                && !colors.contains(c)
            {
                colors.push(*c);
            }
        }
        return colors;
    }
    let mut colors: Vec<Color> = printed.to_vec();
    for m in mods {
        if let Modifier::AddColor(c) = m
            && !colors.contains(c)
        {
            colors.push(*c);
        }
    }
    colors
}

/// NEW-5: the ADDED colours of a field instance — its `effective_colors` MINUS its
/// printed `def.colors`, i.e. only the "[Your Turn] also treated as [colour]" grants. Threaded as
/// `extra_colors` into `digivolve_line_ok` by the board-aware digivolve-cost callers (so a yellow
/// line accepts a treated-as-yellow source) without re-plumbing game+iid through every caller.
/// Empty for an unknown/non-field iid or a card with no added colour (the common case).
///
/// Budgeted, because its one call site is the `Standing::AsIfTop` colour read, which a persistent
/// closure reaches through [`Board::as_if_top`]: an unbudgeted fold there restarts at
/// [`ReadDepth::FULL`] at every level and never terminates.
pub(crate) fn added_colors_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<Color> {
    let budget = budget.for_information(ReadInformation::Colors);
    collect_modifiers_at(game, registry, iid, budget)
        .iter()
        .filter_map(|m| match m {
            Modifier::AddColor(c) => Some(*c),
            _ => None,
        })
        .collect()
}

/// M1 (BT11-043 KingSukamon) / (§15-15-5): the OVERRIDE name of the field
/// instance `iid` at a given level of the iteration — the ONE implementation, so a name
/// read and a keyword/DP read at the same level see the same gate.
///
/// Resolves through [`collect_modifiers_at`] to the WINNING surviving [`Modifier::NameOverride`] (a
/// `Copy` handle — ranks it by §15-12-2-3 through [`winning_card_info`], mirroring the
/// `BaseDp`/`OverrideColors` precedence: a persistent rename outranks a timed one either way
/// round, and two of one class still resolve by recency), then
/// looks that handle's slot up in the RECIPIENT's OWN `buffs` — the only list the fold that
/// produced the handle ever walked. Folding active modifiers lets a name override go dormant
/// alongside DP and colour modifiers. A buff applied by
/// an effect the recipient currently isn't affected by (§15-15-5) never surfaces its
/// `Modifier::NameOverride` here, so this returns `None` and the caller falls back to the printed
/// name — exactly like a dormant `Modifier::BaseDp`/`OverrideColors` already did.
///
/// `None` for an unknown/non-field iid, an instance with no active (non-dormant) name override (the
/// common case), or — impossible today, but resolved without a panic regardless — a stale/foreign
/// slot. Survives digivolve / top-card trash because the buff is instance-keyed and aged, not
/// stack-keyed (Q2083).
pub(crate) fn name_override_at<'g>(
    game: &'g Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Option<&'g str> {
    let budget = budget.for_information(ReadInformation::Name);
    name_override_with(game, iid, &budget.modifiers(game, registry, iid))
}

/// The fold of [`name_override_at`], split out so a caller that ALREADY collected the modifiers
/// answers without a second board scan — the name-side mirror of [`effective_colors_with`], and
/// still the one implementation.
pub(crate) fn name_override_with<'g>(
    game: &'g Game,
    iid: Iid,
    mods: &[Modifier],
) -> Option<&'g str> {
    let inst = field_instance(game, iid)?;
    let slot = winning_card_info(mods, |m| match m {
        Modifier::NameOverride(slot) => Some(*slot),
        _ => None,
    })?;
    resolve_name_slot(inst, slot)
}

/// A [`NameSlot`] handle → the string it points at, in the RECIPIENT's own
/// buff list (the only list the fold that produced the handle ever walked).
///
/// The ONE resolution. [`name_override_at`] asks it for the §15-12-2-3 WINNER; `view::modifier_view`
/// asks it for EACH contribution, so the inspector's chip can name the rename instead of saying only
/// that one happened. `None` for a stale or foreign slot — never a panic, never a guessed name.
pub(crate) fn resolve_name_slot(inst: &Instance, slot: NameSlot) -> Option<&str> {
    match &inst.buffs.get(slot.index())?.kind {
        BuffKind::OverrideCardInfo {
            name: Some(name), ..
        } => Some(name.as_str()),
        _ => None,
    }
}

/// [`name_override_at`] at [`ReadDepth::FULL`] — the free-function form [`crate::Ctx::name_is`] /
/// [`crate::Ctx::name_contains`] use from an effect handler (never inside a fold), mirroring how
/// [`effective_dp`] wraps [`effective_dp_at`].
#[cfg(test)]
pub(crate) fn name_override<'g>(game: &'g Game, registry: &Registry, iid: Iid) -> Option<&'g str> {
    name_override_at(game, registry, iid, ReadBudget::FULL)
}

/// M1: whether the field instance `iid`'s EFFECTIVE name (the [`name_override_at`] at
/// this level if one survives the gate, else its top card's printed name + `also_named`) EQUALS
/// `name` (§2-3 / A7 alias) — the budgeted form of the instance-aware mirror of [`crate::name_is`]
/// (which reads a printed `&CardDef`). A Digimon changed into [Sukamon] (Q2080) matches "[Sukamon]"
/// while the printed top stays whatever it is, and a LIVE override REPLACES the printed name (the
/// printed name / (Rule) `also_named` no longer match — Q2081) EXCEPT the (BT17-102)
/// `gains_low_level_stack_names` grant, which (Q2082/Q2903) keeps live even under an
/// override: that grant is an EFFECT (`[All Turns]`), not a (Rule), and Q2082 confirms an
/// effect-granted layer survives a card-info override of the "original" name. `false` for a
/// non-field/unknown iid. The single instance-name `==` source.
pub(crate) fn name_matches_is_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    name: &str,
    budget: ReadBudget<'_>,
) -> bool {
    let budget = budget.for_information(ReadInformation::Name);
    let mods = budget.modifiers(game, registry, iid);
    name_matches_is_with(game, registry, iid, name, &mods)
}

/// The fold of [`name_matches_is_at`] against an ALREADY-collected modifier slice — see
/// [`effective_colors_with`] for why this split exists and [`LiveCard`] for who needs it.
pub(crate) fn name_matches_is_with(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    name: &str,
    mods: &[Modifier],
) -> bool {
    let over = name_override_with(game, iid, mods);
    let Some(inst) = field_instance(game, iid) else {
        return false;
    };
    let stack = &inst.stack;
    // The PRINTED half of this very question — asked by name, because this IS the implementation
    // `LiveCard::name_is` delegates to and it must not recurse into itself.
    let top = FieldCard::at_budget(game, registry, iid, ReadBudget::FULL);
    // (BT17-102): the top "gains all names of Lv≤3 cards in its digivolution
    // cards" — also match any under-card (`stack[..len-1]`) of printed level ≤ 3. Computed once,
    // read by BOTH arms below: this grant doesn't come from the override's own buff, so
    // whether or not the override is live/dormant doesn't change whether it applies.
    let gains_stack_names = !digivolve_source_in_breeding(game, iid)
        && top.is_some_and(|d| d.gains_low_level_stack_names())
        && low_level_stack_name_matches(stack, registry, |d| {
            crate::card_def::name_is(d.definition(), name)
        });
    match over {
        Some(over) => over == name || gains_stack_names,
        None => top.is_some_and(|d| d.printed_name_is(name)) || gains_stack_names,
    }
}

/// Every name `iid` answers to right now, each paired with the FAMILY its identity carries
/// (完全同一名称: whether the card that prints it has [Appmon]). Three sources, and the families
/// differ between them:
///
/// - a live §15-12-2 rename REPLACES the printed identity (Q2081) — the renamed card's own family;
/// - otherwise the top's printed name and its `also_named` aliases — the top's family;
/// - PLUS, when the top gains them (BT17-102), every Lv≤3 digivolution card's names — each
///   with THAT card's family, because a gained name is that card's name (Q2901–Q2903). The grant
///   survives a rename, so it is appended in both branches.
///
/// A host over two Lv≤3 cards that print the SAME name in different families therefore answers to
/// both identities, which is why this returns a list instead of one family.
fn answered_names_in<'g>(
    game: &'g Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<(&'g str, bool)> {
    let Some(inst) = field_instance(game, iid) else {
        return Vec::new();
    };
    let Some(top) = FieldCard::at_budget(game, registry, iid, budget) else {
        return Vec::new();
    };
    let top_family = crate::in_collision_family(&top);
    let mut out: Vec<(&str, bool)> = match name_override_at(game, registry, iid, budget) {
        Some(over) => vec![(over, top_family)],
        None => top
            .printed_names()
            .into_iter()
            .map(|n| (n, top_family))
            .collect(),
    };
    if !digivolve_source_in_breeding(game, iid) && top.gains_low_level_stack_names() {
        let stack = &inst.stack;
        let under = stack.len().saturating_sub(1);
        for def in stack[..under]
            .iter()
            .filter_map(StackCard::face_up)
            .filter_map(|c| registry.get(c))
            .filter(|d| d.level.raw().is_some_and(|lv| lv <= 3))
        {
            let family = crate::in_collision_family(def);
            for n in std::iter::once(def.name).chain(def.also_named.iter().copied()) {
                if !out.contains(&(n, family)) {
                    out.push((n, family));
                }
            }
        }
    }
    out
}

/// Does `iid` answer to `name` AS THAT IDENTITY — the same name in the same family? Family only
/// narrows one of the official collision names; every other name has one identity, so the family
/// of whoever carries it does not enter the question.
fn answers_to_in_family(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    name: &str,
    family: bool,
    budget: ReadBudget<'_>,
) -> bool {
    let collision = crate::OFFICIAL_COLLISION_NAMES.contains(&name);
    answered_names_in(game, registry, iid, budget)
        .into_iter()
        .any(|(n, f)| n == name && (!collision || f == family))
}

/// The LOOSE half of the same-name question: does the field Digimon `iid` share a name with `def`
/// — a card that is no longer on the board (a deleted Digimon's frozen top), whose print is its
/// whole identity because its instance and buffs are gone.
///
/// The same rule as [`Board::shares_name`], and deliberately the same code underneath: the loose
/// card contributes its printed name and its `also_named` aliases, each carrying ITS OWN family,
/// and the field side answers through [`answers_to_in_family`] (so a gained name counts there
/// too).
pub(crate) fn shares_name_with_loose(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    def: &CardDef,
    budget: ReadBudget<'_>,
) -> bool {
    let family = crate::in_collision_family(def);
    std::iter::once(def.name)
        .chain(def.also_named.iter().copied())
        .any(|n| answers_to_in_family(game, registry, iid, n, family, budget))
}

/// [`name_matches_is_at`] at full depth for unobserved test fixtures.
#[cfg(test)]
pub(crate) fn name_matches_is(game: &Game, registry: &Registry, iid: Iid, name: &str) -> bool {
    name_matches_is_at(game, registry, iid, name, ReadBudget::FULL)
}

/// [`name_matches_is`] for a card REFERRING to the name: 言語統一ルール（完全同一名称）lets a
/// reference reach only its own family's half of a collision name, so the referrer — the card
/// whose printed line carries the reference — decides. Identical to [`name_matches_is`] for every
/// other name.
pub(in crate::internals) fn name_matches_is_for<'g>(
    referrer: &CardDef,
    game: Board<'g>,
    registry: &'g Registry,
    iid: Iid,
    name: &str,
) -> bool {
    game.live_top(registry, iid)
        .is_some_and(|live| live.name_is(name))
        && (!crate::OFFICIAL_COLLISION_NAMES.contains(&name)
            || game.live_top(registry, iid).is_some_and(|live| {
                crate::in_collision_family(&live) == crate::in_collision_family(referrer)
            }))
}

/// (BT17-102): whether any digivolution under-card (`stack[..len-1]`) of printed level
/// ≤ 3 satisfies `pred` (the name test). Q2901-2903: the §4-23 name reference includes (Rule) names
/// (already folded into `name_is`/`name_contains` via `also_named`/`rule_traits`-style aliasing) and
/// covers every matching under-card. A level-less under-card has no level → not "level 3 or lower".
fn low_level_stack_name_matches(
    stack: &[StackCard],
    registry: &Registry,
    pred: impl Fn(LiveCard<'_>) -> bool,
) -> bool {
    let under = stack.len().saturating_sub(1); // exclude the top (it is the host itself)
    stack[..under]
        .iter()
        .filter_map(StackCard::face_up)
        .any(|c| {
            registry.get(c).is_some_and(|d| {
                d.level.raw().is_some_and(|lv| lv <= 3) && pred(LiveCard::loose(d))
            })
        })
}

#[cfg(test)]
/// M1: whether the field instance `iid`'s EFFECTIVE name CONTAINS `needle` (the budgeted
/// form of the instance-aware mirror of [`crate::name_contains`]). When a LIVE override is active it
/// REPLACES the printed name / (Rule) `also_named`/`also_having` (Q2080/Q2081), so the contains-test
/// runs against the override string EXCEPT the (BT17-102) `gains_low_level_stack_names` grant,
/// which (Q2082/Q2903) keeps live even under an override — the same effect-vs-(Rule) split
/// as [`name_matches_is_at`]. `false` for a non-field/unknown iid. The single instance-name contains
/// source.
pub(crate) fn name_matches_contains_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    needle: &str,
    budget: ReadBudget<'_>,
) -> bool {
    let budget = budget.for_information(ReadInformation::Name);
    let mods = budget.modifiers(game, registry, iid);
    name_matches_contains_with(game, registry, iid, needle, &mods)
}

/// The fold of [`name_matches_contains_at`] against an ALREADY-collected modifier slice.
pub(crate) fn name_matches_contains_with(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    needle: &str,
    mods: &[Modifier],
) -> bool {
    let over = name_override_with(game, iid, mods);
    let Some(inst) = field_instance(game, iid) else {
        return false;
    };
    let stack = &inst.stack;
    // The PRINTED half of this very question — see `name_matches_is_with`.
    let top = FieldCard::at_budget(game, registry, iid, ReadBudget::FULL);
    // Gained under-card names apply with or without a name override (BT17-102).
    let gains_stack_names = !digivolve_source_in_breeding(game, iid)
        && top.is_some_and(|d| d.gains_low_level_stack_names())
        && low_level_stack_name_matches(stack, registry, |d| {
            crate::card_def::name_contains(d.definition(), needle)
        });
    match over {
        // Q2080: a rewritten name IS the card's name, so the 言語統一ルール table applies to it too.
        Some(over) => crate::printed_name_contains(over, needle) || gains_stack_names,
        None => top.is_some_and(|d| d.printed_name_contains(needle)) || gains_stack_names,
    }
}

/// [`name_matches_contains_at`] at full depth for unobserved test fixtures.
#[cfg(test)]
pub(crate) fn name_matches_contains(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    needle: &str,
) -> bool {
    name_matches_contains_at(game, registry, iid, needle, ReadBudget::FULL)
}

/// [`effective_names_in`] sharing the caller's fold memo — the in-fold form. (The `_at` wrapper
/// above keeps the plain [`ReadDepth`] signature the card files' `crate::effective_names_in`
/// calls use; there is nothing to share from outside a fold.)
pub(crate) fn effective_names_in<'g>(
    game: &'g Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<&'g str> {
    if let Some(over) = name_override_at(game, registry, iid, budget) {
        return vec![over];
    }
    let Some(top) = FieldCard::in_battle(game, registry, iid) else {
        return Vec::new();
    };
    top.printed_names()
}

/// A card as the RULES read it right now — the third [`CardFacts`] carrier, beside the
/// printed [`CardDef`] and the reveal-scoped [`crate::RevealedCard`].
///
/// It exists because a requirement matcher ("Lv.4 w/[Sukamon] in name", "a black Lv.5 source", "a
/// [Link Condition] naming [Maquinamon]") asks TWO questions the board can change under it —
/// §2-3-1 NAME and §2-2 COLOUR — and every one of those matchers used to be handed a printed
/// `&CardDef`, which cannot know that a §15-12-2 effect renamed or recoloured the Digimon standing
/// in front of it (Q2080: "its original name is [Sukamon], its original color is white").
///
/// **What stops the printed read coming back.** A matcher written against `&impl CardFacts` has no
/// `&CardDef` in its body, so `crate::name_is(from, n)` / `from.colors.contains(&c)` do not
/// compile there — the only spellings available are [`CardFacts::name_is`] /
/// [`CardFacts::name_contains`] / [`CardFacts::has_color`], and which board those consult is the
/// CALLER's choice of carrier, made once where the card's identity is known. Same shape as
///  [`Board`]: the capability is withheld by the type, not by a comment.
///
/// **Budget.** The effective reads spend this view's [`ReadDepth`], so a `LiveCard` built inside
/// the persistent fold (at `depth.nested()`) converges exactly like [`effective_colors_at`] and
/// [`name_matches_is_at`] do. A view with no depth to spend is simply built at
/// [`ReadDepth::FULL`], which is what every off-fold caller (a `Sim` / `Ctx` holding a `&Game`)
/// already reads at. See [`LiveAt::with_mods`] for the per-fold memo and
/// for why the persistent scan's view needs one and a one-question off-fold view does not.
///
/// **Why `pub`.** This type appears in [`crate::Scope`]'s recipient
/// predicates, and `Scope` is part of the authoring surface — so the name has to be nameable
/// from outside `state`. Nothing else opens up: both fields are private and every constructor is
/// `pub(crate)`, so no caller outside this crate can build one, and NO caller anywhere can get the
/// `&Game` back out of one. It is a capability token, not a board handle.
#[derive(Clone, Copy)]
pub struct LiveCard<'a, const FIELD: bool = false> {
    def: &'a CardDef,
    standing: Standing<'a>,
}

/// Where a [`LiveCard`]'s `def` is standing — an enum rather than an `Option` beside a flag, so
/// "not on an instance, but hypothetically on one" is not a state anyone can build.
#[derive(Clone, Copy)]
enum Standing<'a> {
    /// A loose card has no field instance.
    Loose,
    /// The real top in battle or breeding, carrying its original read budget.
    Top(LiveAt<'a>),
    /// [`LiveCard::as_if_top`]: `def` is NOT the card on top of this instance, so the instance's
    /// identity is not borrowed — only its `AddColor` grants, which belong to the instance itself.
    AsIfTop(LiveAt<'a>),
}

/// The board coordinates a [`Standing`] carries.
#[derive(Clone, Copy)]
struct LiveAt<'a> {
    game: &'a Game,
    registry: &'a Registry,
    iid: Iid,
    budget: ReadBudget<'a>,
}

impl LiveAt<'_> {
    /// Run `f` against `iid`'s modifiers at this view's level, folding them at most ONCE per read.
    ///
    /// Every question this view can answer off the board — `name_is`, `name_contains`, `has_color`
    /// — is a question about the SAME instance at the SAME depth, and each used to restart
    /// `collect_modifiers_at` for itself. Inside the persistent fold that is not a constant factor:
    /// a scan asks its recipient `k` such questions per level, so the cost was `k^depth` folds
    /// where it should be `depth`. The [`FoldMemo`] the budget carries makes it one fold per level
    /// per instance — for the recipient AND for every source the scan classifies.
    fn with_mods<R>(&self, information: ReadInformation, f: impl FnOnce(&[Modifier]) -> R) -> R {
        f(&self
            .budget
            .for_information(information)
            .modifiers(self.game, self.registry, self.iid))
    }
}

/// A live top validated against a field instance. Only this view has field identity queries.
///
/// ```
/// use engine_core::{CardFacts, FieldCard};
/// fn identities(card: &FieldCard<'_>) -> (bool, bool) {
///     (card.is_digimon(), card.is_digimon_card())
/// }
/// ```
///
/// A printed definition, a loose view, and a revealed card cannot claim field membership.
/// ```compile_fail
/// use engine_core::{CardDef, CardFacts};
/// fn invalid(card: &CardDef) -> bool { card.is_digimon() }
/// ```
/// ```compile_fail
/// use engine_core::{LiveCard, CardFacts};
/// fn invalid(card: &LiveCard<'_>) -> bool { card.is_digimon() }
/// ```
/// ```compile_fail
/// use engine_core::{RevealedCard, CardFacts};
/// fn invalid(card: &RevealedCard) -> bool { card.is_digimon() }
/// ```
///
/// The corresponding printed queries remain valid on all three carriers.
/// ```
/// use engine_core::{CardDef, LiveCard, RevealedCard, CardFacts};
/// fn printed(a: &CardDef, b: &LiveCard<'_>, c: &RevealedCard) -> [bool; 3] {
///     [a.is_digimon_card(), b.is_digimon_card(), c.is_digimon_card()]
/// }
/// ```
pub type FieldCard<'a> = LiveCard<'a, true>;

impl<'a> FieldCard<'a> {
    /// The top card of a FIELD instance (battle or breeding), at full budget — `None` for an
    /// unknown iid or an empty stack. The §3-4-6 digivolve-family read.
    pub(crate) fn at(game: &'a Game, registry: &'a Registry, iid: Iid) -> Option<Self> {
        Self::at_budget(game, registry, iid, ReadBudget::FULL)
    }

    /// The top card of a BATTLE-area instance — `None` for a breeding instance too. For the
    /// callers whose own source scan is battle-only, so swapping the read in does not quietly
    /// widen which instances they accept.
    pub(crate) fn in_battle(game: &'a Game, registry: &'a Registry, iid: Iid) -> Option<Self> {
        find_instance(game, iid)?;
        Self::at(game, registry, iid)
    }

    /// Share the caller's budget and memo across all source predicates in a persistent scan.
    pub(crate) fn at_budget(
        game: &'a Game,
        registry: &'a Registry,
        iid: Iid,
        budget: ReadBudget<'a>,
    ) -> Option<Self> {
        let def = crate::sim::field_top_card(game, iid)?.into_printed(registry)?;
        Some(LiveCard {
            def,
            standing: Standing::Top(LiveAt {
                game,
                registry,
                iid,
                budget,
            }),
        })
    }

    /// §4-3-1 and §15-12-1: field Digi-Eggs and treated cards are Digimon too.
    pub fn is_digimon(&self) -> bool {
        self.is_digimon_at_base()
            || match self.standing {
                Standing::Top(at) => at.with_mods(ReadInformation::CardType, treated_as_digimon),
                Standing::Loose | Standing::AsIfTop(_) => false,
            }
    }

    /// The base of a nested identity fold cannot consult its own aura again.
    fn is_digimon_at_base(&self) -> bool {
        self.is_digimon_card() || self.is_digi_egg_card()
    }

    /// Q2228: being treated as a Digimon does not remove the Tamer identity.
    pub fn is_tamer(&self) -> bool {
        self.is_tamer_card()
    }

    pub fn is_option(&self) -> bool {
        self.is_option_card()
    }

    /// Forget field qualification when a rule accepts both field and loose cards.
    pub(crate) fn into_card(self) -> LiveCard<'a> {
        LiveCard {
            def: self.def,
            standing: self.standing,
        }
    }
}

impl<const FIELD: bool> LiveCard<'_, FIELD> {
    fn gained_upper_sets(&self) -> Vec<EffectSet> {
        let Standing::Top(at) = self.standing else {
            return Vec::new();
        };
        let Some((owner, index)) = find_instance(at.game, at.iid) else {
            return Vec::new();
        };
        acquired_effect_sets(
            &at.game.players[owner].battle[index].stack,
            at.registry,
            at.game.turn,
            owner,
        )
        .map(|(_, set)| set)
        .collect()
    }

    fn gained_upper_flag(&self, pred: impl Fn(&CardDef) -> bool) -> bool {
        self.gained_upper_sets()
            .into_iter()
            .any(|set| set.subset == EffectSubset::Upper && pred(set.definition))
    }

    fn upper_flag(&self, declaration: fn(&CardDef) -> Option<TurnScope>) -> bool {
        let active = |turn| match self.standing {
            Standing::Loose => true,
            Standing::Top(at) | Standing::AsIfTop(at) => find_instance(at.game, at.iid)
                .is_some_and(|(owner, _)| turn_scope_active(at.game.turn, owner, turn)),
        };
        declaration(self.def).is_some_and(active)
            || self.gained_upper_sets().into_iter().any(|set| {
                declaration(set.definition)
                    .is_some_and(|turn| set.subset.includes(turn, None) && active(turn))
            })
    }
}

impl<'a> LiveCard<'a> {
    pub fn has_app_fusion(&self) -> bool {
        !self.def.app_fusion.is_empty()
    }

    pub(in crate::internals) fn definition(&self) -> &'a CardDef {
        self.def
    }

    pub fn name_identity(&self) -> NameIdentity<'static> {
        self.def.name_identity()
    }

    /// Recover field qualification only from an actual top, never a loose or hypothetical card.
    pub(in crate::internals) fn field(&self) -> Option<FieldCard<'a>> {
        match self.standing {
            Standing::Top(_) => Some(FieldCard {
                def: self.def,
                standing: self.standing,
            }),
            Standing::Loose | Standing::AsIfTop(_) => None,
        }
    }

    /// A card with no instance behind it: in hand, in the deck, in the trash, face-down or face-up
    /// in security, a digivolution card under someone, a link card. §15-12 changes ride an
    /// `Instance` buff, so a loose card's printed name and colours ARE its current ones.
    #[cfg(not(test))]
    pub(in crate::internals) fn loose(def: &'a CardDef) -> Self {
        LiveCard {
            def,
            standing: Standing::Loose,
        }
    }

    /// Detached cards are available to crate fixtures, never production card authors.
    #[cfg(test)]
    pub(crate) fn loose(def: &'a CardDef) -> Self {
        LiveCard {
            def,
            standing: Standing::Loose,
        }
    }

    /// The card `def` judged AS IF it were the top of instance `iid` — for the one effect that
    /// changes an instance's top and must price the digivolution line against the card that WILL be
    /// there (EX5-064's ＜CS-cycle＞-then-digivolve, whose source top is `stack[len-2]` by the time
    /// the digivolve happens). Colour folds in the instance's `AddColor` grants, which belong to the
    /// INSTANCE and survive the cycle; NAME is `def`'s own print, because a hypothetical top has no
    /// instance rename to inherit and the executor re-validates the real line afterwards.
    ///
    /// The single caller is that card. Anything reading a top that is actually there wants
    /// [`FieldCard::at`] / [`FieldCard::in_battle`].
    #[cfg(test)]
    pub(crate) fn as_if_top(
        game: &'a Game,
        registry: &'a Registry,
        iid: Iid,
        def: &'a CardDef,
    ) -> Self {
        Self::as_if_top_at(game, registry, iid, def, ReadBudget::FULL)
    }

    /// [`LiveCard::as_if_top`] at an explicit budget — the form [`Board::as_if_top`] builds, so a
    /// closure judging a hypothetical top spends the fold's remaining budget instead of starting a
    /// fresh full one.
    pub(in crate::internals) fn as_if_top_at(
        game: &'a Game,
        registry: &'a Registry,
        iid: Iid,
        def: &'a CardDef,
        budget: ReadBudget<'a>,
    ) -> Self {
        LiveCard {
            def,
            standing: Standing::AsIfTop(LiveAt {
                game,
                registry,
                iid,
                budget,
            }),
        }
    }
}

impl<const FIELD: bool> LiveCard<'_, FIELD> {
    pub fn accepts_xros_material(&self, material: &LiveCard<'_>) -> bool {
        self.def
            .digixros
            .iter()
            .any(|req| req.materials.iter().any(|slot| slot.matches(material)))
    }

    pub fn accepts_spirit_source(&self, source: &impl CardFacts) -> bool {
        self.def
            .digivolve_onto_tamer
            .iter()
            .any(|line| line.accepts_identity(source))
    }

    /// The card's CURRENT level as a number, for the arithmetic reads (`is_level` /
    /// `is_level_at_most` / `is_level_at_least` all route through it).
    ///
    /// TODAY this is a pass-through of the printed level, DELIBERATELY: no shipped effect can
    /// change a field card's level, so the printed value IS the current one. The shell exists by
    /// the owner's 08-21 ruling ("雖然今天等級不能改，但未來能改的話呢？…直接把卡面值的訪問都收進"):
    /// every printed stat is asked through a question whose name tells the truth, so the day a
    /// level-changing effect ships, THIS body is the only place the fold plugs in — no site audit.
    /// Do not "simplify" it away; `card_def`'s `every_printed_field_answers_to_a_question` pins
    /// the field→question table this is a row of.
    ///
    /// Made that claim TRUE rather than aspirational: every engine read of a FIELD
    /// card's level now comes through here or through the `is_level*` questions built on it (the
    /// `Sim::top_def` era read `d.level` off a printed def in six places). What still reads
    /// `CardDef::level` directly is off-field by construction — a hand card's own requirement
    /// lines, a digivolution card (§4-7-7: printed is correct there), and `CardFilter`'s
    /// deck/hand/trash matcher.
    pub fn effective_level(&self) -> crate::CardNumber<u8> {
        self.def.level
    }

    /// §7-2-2 "w/different names": do these two cards have the SAME name right now?
    ///
    /// A COMPARISON, never a getter — the name string stays inside this module, which is what keeps
    /// [`CardFacts`]'s "no raw-name getter on purpose" rule intact (a getter would let a caller
    /// hand-roll a name match that skips [`CardFacts::name_is`] and its aliases).
    ///
    /// Compares the card's ONE current name — a §15-12-2 [`Modifier::NameOverride`] if one is live,
    /// otherwise the print. Deliberately NOT alias-aware: "different names" asks whether two cards
    /// ARE the same card by name, and `also_named` / `also_having` are extra names a card is ALSO
    /// treated as having (§2-3-4-3/4) — folding them in would call two differently-named materials
    /// the same because one of them answers to the other's name. That is the same comparison the
    /// printed read made stage C (Q8); what changed is only WHICH name each side
    /// contributes.
    pub(crate) fn same_name_as<const OTHER_FIELD: bool>(
        &self,
        other: &LiveCard<'_, OTHER_FIELD>,
    ) -> bool {
        // Identities, not strings: 言語統一ルール（完全同一名称）makes the [Appmon] 「ハックモン」
        // a different name from the other one, and the question does not consult whoever asked.
        crate::same_name_identity(
            (self.current_name(), crate::in_collision_family(self)),
            (other.current_name(), crate::in_collision_family(other)),
        )
    }

    /// The names this card answers to by PRINT — its printed name plus its §2-3-4-3 `also_named`
    /// aliases. `state`-private and returned as a LIST, never a single name: it exists for
    /// [`effective_names_in`]'s no-override branch, which is the projection [`CardFacts::name_is`]
    /// is built on. Nothing outside this module can get a printed name out of a carrier —
    /// `CardFacts` has no such getter on purpose (see [`Self::same_name_as`]).
    fn printed_names(&self) -> Vec<&'static str> {
        let mut names = Vec::with_capacity(1 + self.def.also_named.len());
        names.push(self.def.name);
        names.extend(self.def.also_named.iter().copied());
        names
    }

    /// The card's one current name — an override if live, else the print. Private: see
    /// [`Self::same_name_as`] for why this is never handed out.
    fn current_name(&self) -> &str {
        match self.standing {
            Standing::Top(at) => at
                .with_mods(ReadInformation::Name, |m| {
                    name_override_with(at.game, at.iid, m)
                })
                .unwrap_or(self.def.name),
            Standing::Loose | Standing::AsIfTop(_) => self.def.name,
        }
    }
}

impl<const FIELD: bool> crate::card_def::identity::CardIdentity for LiveCard<'_, FIELD> {
    fn number(&self) -> &'static str {
        self.def.number
    }
}

/// The live answers: what the board can change is read off the board (widened this from
/// name/colour to DP, play cost, card-type membership and keyword possession — each delegating to
/// the same single fold every other read of that stat uses), everything else is the print.
impl<const FIELD: bool> CardTraits for LiveCard<'_, FIELD> {
    fn trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (match self.standing {
            Standing::Top(at) => {
                at.with_mods(ReadInformation::Traits, |mods| traits_with(self.def, mods))
            }
            Standing::Loose | Standing::AsIfTop(_) => traits_with(self.def, &[]),
        }
        .into_iter())
        .map(crate::TraitIdentity::new)
    }
}

/// One set union for all contextual trait questions; order follows the card then active grants.
fn traits_with(def: &CardDef, modifiers: &[Modifier]) -> Vec<&'static str> {
    let mut traits = Vec::new();
    for name in crate::card_def::base_traits(def).chain(modifiers.iter().filter_map(|m| match m {
        Modifier::AddTrait(name) => Some(*name),
        _ => None,
    })) {
        if !traits.contains(&name) {
            traits.push(name);
        }
    }
    traits
}

impl<const FIELD: bool> CardFacts for LiveCard<'_, FIELD> {
    fn answer_name(&self, question: crate::NameQuestion<'_>) -> bool {
        question.answer(
            |name| match self.standing {
                Standing::Top(at) => at.with_mods(ReadInformation::Name, |m| {
                    name_matches_is_with(at.game, at.registry, at.iid, name, m)
                }),
                Standing::Loose | Standing::AsIfTop(_) => crate::card_def::name_is(self.def, name),
            },
            |needle| match self.standing {
                Standing::Top(at) => at.with_mods(ReadInformation::Name, |m| {
                    name_matches_contains_with(at.game, at.registry, at.iid, needle, m)
                }),
                Standing::Loose | Standing::AsIfTop(_) => {
                    crate::card_def::name_contains(self.def, needle)
                }
            },
        )
    }

    fn has_color(&self, c: Color) -> bool {
        match self.standing {
            Standing::Top(at) => at.with_mods(ReadInformation::Colors, |m| {
                effective_colors_with(at.game, at.registry, at.iid, m).contains(&c)
            }),
            Standing::AsIfTop(at) => {
                self.def.colors.contains(&c)
                    || added_colors_at(at.game, at.registry, at.iid, at.budget).contains(&c)
            }
            Standing::Loose => self.def.colors.contains(&c),
        }
    }
    /// §2-5 current DP — `None` = it has no DP AT ALL right now, the [`base_dp_from`] existence
    /// answer (§2-5-3: a DP-less card's DP can't change; a treated-as-Digimon Tamer HAS DP). The
    /// value is [`effective_dp_from`] over the same memoed slice — the one DP fold.
    fn dp(&self) -> crate::CardNumber<i32> {
        match self.standing {
            Standing::Top(at) => {
                crate::CardNumber::from_option(at.with_mods(ReadInformation::Dp, |m| {
                    at.budget.dp_from_modifiers(at.iid, self.def.dp.raw(), m)
                }))
            }
            Standing::Loose | Standing::AsIfTop(_) => self.def.dp,
        }
    }
    /// N2 current play cost — `None` = it has no play cost AT ALL right now, the
    /// [`effective_play_cost_from`] existence answer (ruling 56 / Q843: a card with no printed play
    /// cost is outside the play-cost order, not at 0; Q6025: it can never be "the highest play cost
    /// Digimon"). The value is the single [`effective_play_cost_from`] fold over the memoed slice —
    /// the one play-cost fold, exactly as [`Self::dp`] is the one DP fold.
    fn play_cost(&self) -> crate::CardNumber<i32> {
        match self.standing {
            Standing::Top(at) => {
                crate::CardNumber::from_option(at.with_mods(ReadInformation::PlayCost, |m| {
                    effective_play_cost_from(self.def.play_cost.raw(), m)
                }))
            }
            Standing::Loose | Standing::AsIfTop(_) => self.def.play_cost,
        }
    }
    /// §16 current keyword possession — printed icon OR granted, via [`has_keyword_at`] (the one
    /// implementation, ＜Collision＞ arm included) at this view's budget. Deliberately NOT a scan
    /// of the memoed slice: that would be a second, poorer copy of the keyword fold.
    fn has_keyword(&self, kw: Property) -> bool {
        match self.standing {
            Standing::Top(at) => has_keyword_at(at.game, at.registry, at.iid, kw, at.budget),
            Standing::Loose | Standing::AsIfTop(_) => self.def.properties.contains(&kw),
        }
    }
    // ---- Printed reads, named as such. ----
    fn printed_card_type(&self) -> CardType {
        self.def.card_type
    }
    fn printed_colors(&self) -> &'static [Color] {
        self.def.colors
    }
    fn printed_play_cost(&self) -> crate::CardNumber<i32> {
        self.def.play_cost
    }
    fn printed_use_cost(&self) -> crate::CardNumber<i32> {
        self.def.printed_use_cost()
    }
    fn answer_option_cost(&self, query: crate::OptionCostQuery<'_>) -> crate::CardNumber<i32> {
        query.answer(self.def)
    }
    fn dual(&self) -> Option<crate::OptionRead<'_>> {
        if FIELD {
            None
        } else {
            self.def.dual.as_ref().map(crate::OptionRead::new)
        }
    }
    fn printed_dp(&self) -> crate::CardNumber<i32> {
        self.def.dp
    }
    fn printed_level(&self) -> crate::CardNumber<u8> {
        self.def.level
    }
    // The level QUESTIONS route through the current-level hook, so a future level-changing
    // effect lands in [`LiveCard::effective_level`] once and every comparison follows.
    fn is_level(&self, lv: u8) -> bool {
        self.effective_level().equal_to(lv)
    }
    fn is_level_at_most(&self, n: u8) -> bool {
        self.effective_level().at_most(n)
    }
    fn is_level_at_least(&self, n: u8) -> bool {
        self.effective_level().at_least(n)
    }
    fn intrinsic_trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (crate::card_def::base_traits(self.def)).map(crate::TraitIdentity::new)
    }
    fn attribute(&self) -> Attribute {
        self.def.attribute
    }
    fn printed_trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (self.def.traits)
            .iter()
            .map(|trait_| crate::TraitIdentity::new(trait_.as_str()))
    }
    fn effects(&self) -> &'static [Effect] {
        self.def.effects
    }
    fn has_inherited_box(&self) -> bool {
        self.def.has_inherited_box()
    }
    fn answer_save_text(&self, _question: SaveTextQuestion) -> bool {
        self.def.prints_save
    }
    fn has_digiburst(&self) -> bool {
        crate::has_digiburst(self.def)
            || self.gained_upper_sets().into_iter().any(|set| {
                set.properties()
                    .any(|(_, p)| matches!(p, Property::DigiBurst(_)))
            })
    }
    fn has_digisorption(&self) -> bool {
        crate::has_digisorption(self.def)
            || self.gained_upper_sets().into_iter().any(|set| {
                set.properties()
                    .any(|(_, p)| matches!(p, Property::Digisorption(_)))
            })
    }
    fn has_digixros(&self) -> bool {
        self.def.has_digixros()
    }
    fn dna(&self) -> &'static [DnaReq] {
        self.def.dna
    }
    fn printed_properties(&self) -> &'static [Property] {
        self.def.properties
    }
    fn digixros(&self) -> &'static [XrosReq] {
        self.def.digixros
    }
    fn link(&self) -> Option<&LinkReq> {
        self.def.link.as_ref()
    }
    fn answer_xros_alias(&self, question: NameQuestion<'_>) -> bool {
        question.answer(
            |name| {
                self.def.xros_also_named.contains(&name)
                    || self.gained_upper_flag(|def| def.xros_also_named.contains(&name))
            },
            |text| {
                self.def
                    .xros_also_named
                    .iter()
                    .any(|name| name.contains(text))
                    || self.gained_upper_flag(|def| {
                        def.xros_also_named.iter().any(|name| name.contains(text))
                    })
            },
        )
    }
    fn rules(&self) -> &'static [RuleEffect] {
        self.def.rules
    }
    fn effect_acquisitions(&self) -> &'static [EffectAcquisition] {
        self.def.effect_acquisitions
    }
    fn digivolve_onto_tamer(&self) -> &'static [SpiritEvolution] {
        self.def.digivolve_onto_tamer
    }
    fn digivolve_grants(&self) -> &'static [DigivolveGrant] {
        self.def.digivolve_grants
    }
    fn digivolve_into(&self) -> Option<DigivolveIntoRestriction> {
        self.def.digivolve_into
    }
    fn granted_board_effects(&self) -> &'static [BoardEffectGrant] {
        self.def.granted_board_effects
    }
    fn main_in_breeding(&self) -> bool {
        self.def.main_in_breeding
    }
    fn gains_low_level_stack_names(&self) -> bool {
        self.upper_flag(|def| def.gains_low_level_stack_names)
    }
    fn cant_be_attacked_by_security_attacker(&self) -> bool {
        self.upper_flag(|def| def.cant_be_attacked_by_security_attacker)
    }
    fn answer_printed_name(&self, question: crate::NameQuestion<'_>) -> bool {
        question.answer(
            |name| crate::card_def::name_is(self.def, name),
            |needle| crate::card_def::name_contains(self.def, needle),
        )
    }

    fn answer_printed_number(&self, question: crate::NumberQuestion<'_>) -> bool {
        question.matches(self.def.number)
    }
    fn number_identity(&self) -> crate::CardNumberIdentity {
        self.def.number_identity()
    }
    fn dna_treat_as(&self) -> Vec<&'static DnaTreatAs> {
        self.def
            .dna_treat_as
            .iter()
            .chain(self.gained_upper_sets().into_iter().flat_map(|set| {
                set.definition
                    .dna_treat_as
                    .iter()
                    .filter(move |entry| set.subset.includes(entry.turn, None))
            }))
            .collect()
    }
    fn is_token(&self) -> bool {
        self.def.token
    }
}

/// Shared timing aliases spend the same printed allowance on this exact owner.
pub(crate) fn use_count_grouped(
    game: &Game,
    origin: Option<EffectOrigin>,
    source: &str,
    idx: usize,
    def: Option<&impl CardFacts>,
) -> u8 {
    let Some(origin) = origin else {
        return 0;
    };
    let count = |index| {
        *game
            .used_counts
            .get(&(origin, source.to_owned(), index))
            .unwrap_or(&0)
    };
    let Some(effects) = def.map(CardFacts::effects) else {
        return count(idx);
    };
    let Some(effect) = effects.get(idx) else {
        return count(idx);
    };
    effects
        .iter()
        .enumerate()
        .filter(|(index, other)| *index == idx || effect.shares_box_with(other))
        .fold(0u8, |total, (index, _)| {
            total.saturating_add(count.clone()(index))
        })
}

/// A field effect's current source position, never a permanent card identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::internals) enum EffectCopy {
    Stack(usize),
    Absorbed {
        absorber: usize,
        donor: usize,
        grant: AbsorptionSlot,
        via: Vec<AcquisitionStep>,
    },
    Link(usize),
    Installed(usize),
}

impl EffectCopy {
    pub(in crate::internals) fn zone_slot(self, iid: Iid) -> Option<(ZoneId, usize)> {
        match self {
            Self::Stack(ix) | Self::Absorbed { donor: ix, .. } => {
                Some((ZoneId::Under(iid, UnderPile::Stack), ix))
            }
            Self::Link(ix) => Some((ZoneId::Under(iid, UnderPile::Links), ix)),
            Self::Installed(_) => None,
        }
    }

    pub(in crate::internals) fn from_zone(zone: ZoneId, ix: usize) -> Option<Self> {
        match zone {
            ZoneId::Under(_, UnderPile::Stack) => Some(Self::Stack(ix)),
            ZoneId::Under(_, UnderPile::Links) => Some(Self::Link(ix)),
            _ => None,
        }
    }
}

/// Resolve a current selection to the stable allowance owner before execution starts.
pub(in crate::internals) fn effect_copy_origin(
    game: &Game,
    iid: Iid,
    copy: EffectCopy,
) -> Option<EffectOrigin> {
    let (p, zone, index) = find_field_instance(game, iid)?;
    let player = game.players.get(p)?;
    let inst = match zone {
        FieldZone::Battle => player.battle.get(index),
        FieldZone::Breeding => player.breeding.get(index),
    }?;
    match copy {
        EffectCopy::Stack(index) => inst
            .stack
            .get(index)
            .map(|c| EffectOrigin::Card(c.card.identity)),
        EffectCopy::Absorbed {
            absorber,
            donor,
            grant,
            via,
        } => Some(EffectOrigin::Absorbed {
            host: iid,
            absorber: inst.stack.get(absorber)?.card.identity,
            donor: inst.stack.get(donor)?.card.identity,
            grant,
            via,
        }),
        EffectCopy::Link(index) => inst
            .links
            .get(index)
            .map(|c| EffectOrigin::Card(c.identity)),
        EffectCopy::Installed(index) => inst.installed.get(index).map(|g| EffectOrigin::Granted {
            host: iid,
            id: g.id,
        }),
    }
}

pub(in crate::internals) fn effect_source_copies(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    source: &str,
    idx: usize,
    eff: &Effect,
) -> Vec<EffectCopy> {
    let Some((p, zone, index)) = find_field_instance(game, iid) else {
        return Vec::new();
    };
    let Some(player) = game.players.get(p) else {
        return Vec::new();
    };
    let inst = match zone {
        FieldZone::Battle => player.battle.get(index),
        FieldZone::Breeding => player.breeding.get(index),
    };
    let Some(inst) = inst else {
        return Vec::new();
    };
    let top = inst.stack.len().saturating_sub(1);
    let mut copies = Vec::new();
    for (i, card) in inst.stack.iter().enumerate() {
        let active = if i == top {
            ActiveAt::Top
        } else {
            ActiveAt::Inherited
        };
        let live = match zone {
            FieldZone::Battle => eff.active_at == active,
            FieldZone::Breeding => eff.active_at.live_in_breeding_at(i == top),
        };
        if card.face_up().is_some_and(|c| c == source) && live {
            copies.push(EffectCopy::Stack(i));
        }
    }
    if zone == FieldZone::Battle {
        for (source_copy, effect_idx, _) in acquired_effects(&inst.stack, registry, game.turn, p) {
            let card = source_copy.donor;
            let absorber = source_copy.absorber;
            if card == source
                && effect_idx == idx
                && let Some(i) = inst
                    .stack
                    .iter()
                    .position(|c| c.card.identity == card.identity)
            {
                let Some(via) = inst
                    .stack
                    .iter()
                    .position(|c| c.card.identity == absorber.identity)
                else {
                    continue;
                };
                let copy = EffectCopy::Absorbed {
                    absorber: via,
                    donor: i,
                    grant: source_copy.grant,
                    via: source_copy.lineage(),
                };
                if !copies.contains(&copy) {
                    copies.push(copy);
                }
            }
        }
    }
    for (i, card) in inst.links.iter().enumerate() {
        if card == source && eff.active_at == ActiveAt::Link {
            copies.push(EffectCopy::Link(i));
        }
    }
    for (i, ins) in inst.installed.iter().enumerate() {
        if ins.source == source && ins.effect_idx == idx {
            copies.push(EffectCopy::Installed(i));
        }
    }
    copies
}

/// Legality and execution share one cap judgment for one actual effect owner.
pub(crate) fn effect_at_cap(
    game: &Game,
    registry: &Registry,
    source: &str,
    idx: usize,
    eff: &Effect,
    origin: Option<EffectOrigin>,
) -> bool {
    let def = registry.get(source);
    let cap = (eff).uses_per_turn;
    cap != 0 && (origin.is_none() || use_count_grouped(game, origin, source, idx, def) >= cap)
}

/// Whether `iid` currently HAS keyword ability `kw` — the printed icon on its **TOP** card
/// OR a keyword granted by an active persistent/buff (incl. an inherited-box `Persistent`
/// from a digivolution card). The ONE copy.
///
/// §4-3-3: a Digimon gains only the **inherited effects** of its digivolution cards — a
/// printed keyword ICON is a TOP-box ability, so a *buried* card's `properties` do NOT grant
/// the keyword (only its `Persistent{ActiveAt::Inherited}` boxes do, via `collect_modifiers`
/// below). This is the "can it block / does ＜Jamming＞ apply" question. The separate §4-23
/// "a card WITH ＜X＞ in its text" whole-stack REFERENCE (for targeting a Digimon that has the
/// icon anywhere in its stack) requires a separate text query.
#[cfg(test)]
pub(crate) fn has_keyword(game: &Game, registry: &Registry, iid: Iid, kw: Property) -> bool {
    has_keyword_at(game, registry, iid, kw, ReadBudget::FULL)
}

/// [`has_keyword`] at a given level of the iteration — the ONE implementation. A
/// `KeywordGate`'s `reads`, a gated aura's `requires_keyword` and the battle code's "can it block?"
/// now ask the same question of the same board; only the budget differs.
pub(crate) fn has_keyword_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    kw: Property,
    budget: ReadBudget<'_>,
) -> bool {
    let budget = budget.for_information(ReadInformation::keyword(kw));
    if digivolve_source_in_breeding(game, iid) {
        return budget
            .modifiers(game, registry, iid)
            .contains(&Modifier::Keyword(kw));
    }
    if let Property::SecurityAttack(wanted) = kw {
        return effective_security_attack_values_at(game, registry, iid, budget)
            .into_iter()
            .any(|actual| actual == i64::from(wanted));
    }
    let here = find_instance(game, iid);
    // The PRINTED icon is never granted by anyone, so no immunity can touch it — and it is the
    // cheapest answer, so it goes first.
    {
        // The PRINTED icon — this IS `has_keyword`'s printed half, so it asks for the print by
        // name rather than through the live question it implements.
        if FieldCard::in_battle(game, registry, iid)
            .is_some_and(|c| c.printed_properties().contains(&kw))
        {
            return true;
        }
    }
    if let Some((owner, index)) = here
        && acquired_effect_sets(
            &game.players[owner].battle[index].stack,
            registry,
            game.turn,
            owner,
        )
        .any(|(_, set)| set.properties().any(|(_, property)| property == kw))
    {
        return true;
    }
    if kw == Property::Blitz
        && !budget.is_static()
        && crate::sim::Reader::at_budget(Board::at(game, budget.nested(), game.turn), registry)
            .holds_blitz(iid)
    {
        return true;
    }
    // The granted-keyword check is the COMPLETE fold at this level — every conditional
    // grant family included, each of which spends the budget one level further down. A "while ≥N
    // DP, gain ＜X＞" threshold therefore sees a "+M DP while it has ＜Y＞" reader's DP, which is
    // the interaction the four skip flags used to cut.
    //
    // The §15-15-5 gate has already run inside this fold, so it doubles as the immunity yardstick
    // the ＜Collision＞ arm below needs.
    let granted = budget.modifiers(game, registry, iid);
    if granted.contains(&Modifier::Keyword(kw)) {
        return true;
    }
    // §16-30 ＜Collision＞ half (a): while a ＜Collision＞ Digimon is attacking, ALL of the
    // defending player's Digimon gain ＜Blocker＞. Engine-level, not per-card — every Collision
    // card shares it (the per-card aura copies on the BT16 cycle only ever covered themselves and
    // every later printing silently missed the grant). Gated on `kw == Blocker`, so the attacker's
    // own ＜Collision＞ lookup can never re-enter this arm (it asks for a different keyword).
    //
    // §15-15-5: "gain ＜Blocker＞" is the half that affects a DIGIMON (§16-30's own
    // sentence splits it from "forced to block", which affects the opponent PLAYER), so a
    // defender that "isn't affected by your opponent's effects" is not considered to HAVE the
    // granted ＜Blocker＞ (§15-15-5 fourth sentence) and drops out of the block candidates. Half
    // (b) is untouched: `Sim::run_attack` still forces the block over whoever remains — including
    // an immune Digimon whose ＜Blocker＞ is PRINTED or granted by its OWN side, both of which
    // returned above without reaching here. `progress_immune` is `false` by construction: the
    // ＜Progress＞ immunity keys on the recipient BEING the attacker, and `atk.attacker != iid`.
    if kw == Property::Blocker {
        let budget = budget.producing(iid, vec![ReadInformation::Keyword(Property::Blocker)], true);
        if let Some(atk) = &game.current_attack
            && let (Some((ap, _)), Some((dp, _))) = (find_instance(game, atk.attacker), here)
                && atk.attacker != iid
                    && dp != ap
                    // Spends a level even though the argument keyword differs (＜Collision＞, not
                    // ＜Blocker＞), so termination rests on the budget rather than on that
                    // reasoning holding for every future arm added here.
                    && has_keyword_at(
                        game,
                        registry,
                        atk.attacker,
                        Property::Collision,
                        budget.nested(),
                    )
        {
            let prov = EffectProvenance {
                source_iid: Some(atk.attacker),
                granter: ap,
                // The attacker IS on the field, so §4-2-1 applies to its category
                // (ADR-0014), and Q2228/Q2229's live half is asked here too — a Tamer the
                // board currently treats as a Digimon grants this ＜Blocker＞ as a Digimon
                // as well, which is what an "isn't affected by your opponent's Digimon
                // effects" defender is judged against.
                source_types: FieldCard::at_budget(game, registry, atk.attacker, budget.nested())
                    .map_or(EffectTypeSet::EMPTY, |c| {
                        source_types_now(
                            EffectTypeSet::classify(c.printed_card_type(), SourceStanding::OnField),
                            Some(c),
                        )
                    }),
            };
            let protection = budget
                .for_information(ReadInformation::ProtectionRead(ProtectionRead::source(
                    game, registry, iid, dp, prov,
                )))
                .modifiers(game, registry, iid);
            if !effect_is_dormant(&protection, iid, dp, false, prov) {
                return true;
            }
        }
    }
    false
}

/// M11 (BT10-042 Venusmon): whether `iid` currently HAS ＜Security Attack＞ at all —
/// the §16-4 keyword present REGARDLESS of its `+N`/`-N` sign (Q1966: a Digimon with both
/// ＜Sec A. +1＞ and ＜Sec A. -1＞ is STILL "a Digimon with ＜Security Attack＞", the values do not
/// cancel the presence). The PRESENCE sibling of [`has_keyword`] (which keys on an EXACT
/// `Property::SecurityAttack(n)` value): this scans the printed TOP-box icon AND every granted
/// `Modifier::Keyword(Property::SecurityAttack(_))` for ANY value. Q1968: a CONDITIONAL
/// ＜Sec A.＞ ("while ≥N digivolution cards, gain ＜Sec A. +1＞") counts ONLY while its condition
/// holds — handled for free by reading the LIVE granted modifiers (a `KeywordGate` /
/// `DpThresholdKeyword` only surfaces while active). A caller inside a persistent `apply` reaches
/// it through [`PersistentCtx::has_security_attack`], which supplies that fold's nested budget.
#[cfg(test)]
pub(crate) fn has_security_attack(game: &Game, registry: &Registry, iid: Iid) -> bool {
    has_security_attack_at(game, registry, iid, ReadBudget::FULL)
}

/// [`has_security_attack`] at a given level of the iteration.
pub(crate) fn has_security_attack_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> bool {
    !effective_security_attack_values_at(game, registry, iid, budget).is_empty()
}

/// Live, per-instance ＜Security Attack＞ values for the TOP printed icon and active grants.
/// EX6-031's typed marker changes each negative instance independently; it never sums signs or
/// asks the recipient's Security Attack from inside the modifier fold.
#[cfg(test)]
pub(crate) fn effective_security_attack_instances_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<i32> {
    effective_security_attack_values_at(game, registry, iid, budget)
        .into_iter()
        .map(|value| i32::try_from(value).expect("fixture keyword value fits i32"))
        .collect()
}

fn effective_security_attack_values_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: ReadBudget<'_>,
) -> Vec<i64> {
    let budget = budget.for_information(ReadInformation::SecurityAttack);
    let modifiers = budget.modifiers(game, registry, iid);
    let flip_negative = modifiers
        .iter()
        .any(|m| matches!(m, Modifier::FlipNegativeSecurityAttack));
    let mut values = FieldCard::in_battle(game, registry, iid)
        .into_iter()
        .flat_map(|c| c.printed_properties().iter())
        .filter_map(|p| match p {
            Property::SecurityAttack(value) => Some(i64::from(*value)),
            _ => None,
        })
        .collect::<Vec<_>>();
    if let Some((owner, index)) = find_instance(game, iid) {
        values.extend(
            acquired_effect_sets(
                &game.players[owner].battle[index].stack,
                registry,
                game.turn,
                owner,
            )
            .flat_map(|(_, set)| set.properties())
            .filter_map(|(_, property)| match property {
                Property::SecurityAttack(value) => Some(i64::from(value)),
                _ => None,
            }),
        );
    }
    values.extend(modifiers.iter().filter_map(|m| match m {
        Modifier::Keyword(Property::SecurityAttack(value)) => Some(i64::from(*value)),
        _ => None,
    }));
    if flip_negative {
        for value in &mut values {
            if *value < 0 {
                *value = -*value;
            }
        }
    }
    values
}

/// §16-4's check count uses the same live instance iterator as exact keyword and presence reads.
pub(crate) fn security_attack_check_count(board: Board<'_>, registry: &Registry, iid: Iid) -> u32 {
    let total: i128 = effective_security_attack_values_at(board.raw(), registry, iid, board.budget)
        .into_iter()
        .map(i128::from)
        .sum();
    match u32::try_from((1 + total).max(0)) {
        Ok(count) => count,
        Err(_) => {
            board.reject_persistent_output(iid);
            0
        }
    }
}

impl<I: crate::IdentityFamily> DigivolveSourceTreatmentData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DigivolveSourceTreatmentData<J>, M::Error> {
        let Self {
            iid,
            card_type,
            level,
            colors,
        } = self;
        Ok(DigivolveSourceTreatmentData::<J> {
            iid: mapper.instance(iid)?,
            card_type,
            level,
            colors,
        })
    }
}

impl<I: crate::IdentityFamily> ReturnedCardData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<ReturnedCardData<J>, M::Error> {
        let Self {
            iid,
            owner,
            card,
            facts,
        } = self;
        Ok(ReturnedCardData::<J> {
            iid: mapper.instance(iid)?,
            owner,
            card,
            facts: (facts)
                .map(|value| value.map_references(mapper))
                .transpose()?,
        })
    }
}

impl<I: crate::IdentityFamily> DepartureData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DepartureData<J>, M::Error> {
        let Self {
            iid,
            by_player,
            battle,
            kind,
            facts,
        } = self;
        Ok(DepartureData::<J> {
            iid: mapper.instance(iid)?,
            by_player,
            battle,
            kind,
            facts: (facts)
                .map(|value| value.map_references(mapper))
                .transpose()?,
        })
    }
}

impl<I: crate::IdentityFamily> LinkedCardData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<LinkedCardData<J>, M::Error> {
        let Self { host, owner, card } = self;
        Ok(LinkedCardData::<J> {
            host: mapper.instance(host)?,
            owner,
            card,
        })
    }
}

impl<I: crate::IdentityFamily> TrashedOptionData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<TrashedOptionData<J>, M::Error> {
        let Self {
            iid,
            owner,
            card,
            arrival,
        } = self;
        Ok(TrashedOptionData::<J> {
            iid: mapper.instance(iid)?,
            owner,
            card,
            arrival: (arrival).map(|value| mapper.card(value)).transpose()?,
        })
    }
}

impl<I: crate::IdentityFamily> DeletionData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DeletionData<J>, M::Error> {
        let Self {
            battle_opponent,
            by,
            facts,
            iid,
            top,
            owner,
            cause,
            had_digivolution,
            digivolution_cards,
        } = self;
        Ok(DeletionData::<J> {
            battle_opponent: battle_opponent
                .map(|value| value.map_references(mapper))
                .transpose()?,
            by: (by).map(|value| value.map_references(mapper)).transpose()?,
            facts: (facts)
                .map(|value| value.map_references(mapper))
                .transpose()?,
            iid: mapper.instance(iid)?,
            top,
            owner,
            cause,
            had_digivolution,
            digivolution_cards,
        })
    }
}

impl<I: crate::IdentityFamily> SuspensionData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<SuspensionData<J>, M::Error> {
        let Self {
            iid,
            owner,
            by_effect,
            facts,
        } = self;
        Ok(SuspensionData::<J> {
            iid: mapper.instance(iid)?,
            owner,
            by_effect,
            facts: (facts).map_references(mapper)?,
        })
    }
}

impl<I: crate::IdentityFamily> CardAtEventData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<CardAtEventData<J>, M::Error> {
        let Self {
            owner,
            suspended,
            level,
            dp,
            play_cost,
            text_families,
            colors,
            is_digimon,
            is_tamer,
            printed_card_type,
            has_blocker,
            trashed_under_cards,
            names,
            name_fragments,
            traits,
        } = self;
        Ok(CardAtEventData::<J> {
            owner,
            suspended,
            level,
            dp,
            play_cost,
            text_families,
            colors,
            is_digimon,
            is_tamer,
            printed_card_type,
            has_blocker,
            trashed_under_cards: (trashed_under_cards)
                .into_iter()
                .map(|value| mapper.card(value))
                .collect::<Result<Vec<_>, M::Error>>()?,
            names,
            name_fragments,
            traits,
        })
    }
}

impl<I: crate::IdentityFamily> EventEffectData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<EventEffectData<J>, M::Error> {
        let Self {
            display_origin: _,
            source_iid,
            source_types,
            effect_ref,
            source,
            actor,
            actor_facts,
            controller,
            granter,
        } = self;
        Ok(EventEffectData::<J> {
            // Display history is not input to card programs or processing certificates.
            display_origin: None,
            source_iid: (source_iid)
                .map(|value| mapper.instance(value))
                .transpose()?,
            source_types,
            effect_ref,
            source,
            actor: (actor).map(|value| mapper.instance(value)).transpose()?,
            actor_facts: (actor_facts)
                .map(|value| value.map_references(mapper))
                .transpose()?,
            controller,
            granter,
        })
    }
}

impl<I: crate::IdentityFamily> UnderPlacementOriginData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<UnderPlacementOriginData<J>, M::Error> {
        let Self { effect, field_tops } = self;
        Ok(UnderPlacementOriginData::<J> {
            effect: (effect)
                .map(|value| value.map_references(mapper))
                .transpose()?,
            field_tops: (field_tops)
                .into_iter()
                .map(|value| value.map_references(mapper))
                .collect::<Result<Vec<_>, M::Error>>()?,
        })
    }
}

impl<I: crate::IdentityFamily> LiveEvent<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<LiveEvent<J>, M::Error> {
        self.map_contents(
            mapper,
            |play, mapper| play.map_references(mapper),
            |placement, mapper| placement.map_references(mapper),
            |deck, mapper| deck.map_references(mapper),
        )
    }
}

impl<P, M, D, I: crate::IdentityFamily> EventData<P, M, D, I> {
    pub(in crate::internals) fn map_contents<
        J: crate::IdentityFamily,
        X: crate::internals::reference::ReferenceMapper<I, J>,
        POut,
        MOut,
        DOut,
    >(
        self,
        mapper: &mut X,
        mut map_play: impl FnMut(P, &mut X) -> Result<POut, X::Error>,
        mut map_placement: impl FnMut(M, &mut X) -> Result<MOut, X::Error>,
        mut map_deck: impl FnMut(D, &mut X) -> Result<DOut, X::Error>,
    ) -> Result<EventData<POut, MOut, DOut, J>, X::Error> {
        Ok(match self {
            Self::CardsPlaced { members } => EventData::CardsPlaced {
                members: (members)
                    .into_iter()
                    .map(|value| map_placement(value, mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::WouldSuspendForDigisorption { player, iid } => {
                EventData::WouldSuspendForDigisorption {
                    player,
                    iid: mapper.instance(iid)?,
                }
            }
            Self::PhaseStarted(field0) => EventData::PhaseStarted(field0),
            Self::OpponentMainPhaseStarted => EventData::OpponentMainPhaseStarted,
            Self::OpponentTurnStarted => EventData::OpponentTurnStarted,
            Self::Played { play } => EventData::Played {
                play: Box::new(map_play(*play, mapper)?),
            },
            Self::InvokedOnPlay { iid } => EventData::InvokedOnPlay {
                iid: mapper.instance(iid)?,
            },
            Self::InvokedSecurity { iid } => EventData::InvokedSecurity {
                iid: mapper.instance(iid)?,
            },
            Self::MainActivated { iid } => EventData::MainActivated {
                iid: (iid).map(|value| mapper.instance(value)).transpose()?,
            },
            Self::Digivolved {
                source_was_digimon,
                iid,
                dna,
                from_trash,
                by_effect,
                levels,
            } => EventData::Digivolved {
                source_was_digimon,
                iid: mapper.instance(iid)?,
                dna,
                from_trash,
                by_effect,
                levels,
            },
            Self::Attacking { facts, iid, target } => EventData::Attacking {
                facts: (facts)
                    .map(|value| value.map_references(mapper))
                    .transpose()?,
                iid: mapper.instance(iid)?,
                target: (target).map_references(mapper)?,
            },
            Self::Blocked { iid } => EventData::Blocked {
                iid: mapper.instance(iid)?,
            },
            Self::DeletedAnother {
                iid,
                deleted,
                cause,
            } => EventData::DeletedAnother {
                iid: mapper.instance(iid)?,
                deleted: (deleted)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, X::Error>>()?,
                cause,
            },
            Self::WonBattle { winner, loser_top } => EventData::WonBattle {
                winner: mapper.instance(winner)?,
                loser_top,
            },
            Self::BattleWinDetermined { winner, loser } => EventData::BattleWinDetermined {
                winner: mapper.instance(winner)?,
                loser: (loser).map(|value| mapper.instance(value)).transpose()?,
            },
            Self::Suspended { members } => EventData::Suspended {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::Unsuspended { members } => EventData::Unsuspended {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::Blocking { blocker, owner } => EventData::Blocking {
                blocker: mapper.instance(blocker)?,
                owner,
            },
            Self::AllianceSuspended { owner } => EventData::AllianceSuspended { owner },
            Self::WouldBeDeleted { iid, cause } => EventData::WouldBeDeleted {
                iid: mapper.instance(iid)?,
                cause,
            },
            Self::LeftBattle { members } => EventData::LeftBattle {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::WouldLeave {
                iid,
                by_player,
                battle,
                kind,
            } => EventData::WouldLeave {
                iid: mapper.instance(iid)?,
                by_player,
                battle,
                kind,
            },
            Self::WouldBePlayed { members } => EventData::WouldBePlayed { members },
            Self::WouldBeUsed { player, card } => EventData::WouldBeUsed { player, card },
            Self::WouldLink { members } => EventData::WouldLink {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::Deleted { members } => EventData::Deleted {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::TurnEnded => EventData::TurnEnded,
            Self::OpponentTurnEnded => EventData::OpponentTurnEnded,
            Self::CardsPlayed { members } => EventData::CardsPlayed {
                members: (members)
                    .into_iter()
                    .map(|value| map_play(value, mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::OptionPlacedInBattle { iid, owner } => EventData::OptionPlacedInBattle {
                iid: mapper.instance(iid)?,
                owner,
            },
            Self::OptionTrashedFromBattle { members } => EventData::OptionTrashedFromBattle {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::DigiBurstActivated { owner } => EventData::DigiBurstActivated { owner },
            Self::TrashedAsDigiBurstCost { owner, card } => {
                EventData::TrashedAsDigiBurstCost { owner, card }
            }
            Self::UnderPlaced {
                host,
                by,
                origin,
                tamer,
                placed,
                face_down,
                self_cycle,
            } => EventData::UnderPlaced {
                host: mapper.instance(host)?,
                by,
                origin: (origin).map_references(mapper)?,
                tamer,
                placed,
                face_down,
                self_cycle,
            },
            Self::SecurityRemoved { players, cause } => {
                EventData::SecurityRemoved { players, cause }
            }
            Self::CardAddedToSecurity { members } => EventData::CardAddedToSecurity { members },
            Self::SecurityFlippedFaceUp { player } => EventData::SecurityFlippedFaceUp { player },
            Self::DeckTrashed { by, player } => EventData::DeckTrashed {
                by: (by).map(|value| value.map_references(mapper)).transpose()?,
                player,
            },
            Self::TargetSwitched { attacker } => EventData::TargetSwitched {
                attacker: mapper.instance(attacker)?,
            },
            Self::HandTrashedByEffect { player, cards } => {
                EventData::HandTrashedByEffect { player, cards }
            }
            Self::CardAddedToHand { player, count } => EventData::CardAddedToHand { player, count },
            Self::CardReturnedToHand { members } => EventData::CardReturnedToHand {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::OptionUsed {
                player,
                card,
                facts,
            } => EventData::OptionUsed {
                player,
                card,
                facts,
            },
            Self::MovedToBattle { iid, owner } => EventData::MovedToBattle {
                iid: mapper.instance(iid)?,
                owner,
            },
            Self::Hatched { player } => EventData::Hatched { player },
            Self::Linked { members } => EventData::Linked {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::LinkCardsTrashed { host, owner } => EventData::LinkCardsTrashed {
                host: mapper.instance(host)?,
                owner,
            },
            Self::AttackEnded { attacker } => EventData::AttackEnded {
                attacker: mapper.instance(attacker)?,
            },
            Self::UnderTamerTrashed { tamer, player } => EventData::UnderTamerTrashed {
                tamer: mapper.instance(tamer)?,
                player,
            },
            Self::PlacedUnderTamer {
                tamer,
                player,
                cards,
                face_down,
            } => EventData::PlacedUnderTamer {
                tamer: mapper.instance(tamer)?,
                player,
                cards,
                face_down,
            },
            Self::WouldDigivolve {
                iid,
                into,
                origin,
                digimon_sources,
                source_treatments,
                sources,
                dna,
            } => EventData::WouldDigivolve {
                iid: mapper.instance(iid)?,
                into,
                origin,
                digimon_sources: (digimon_sources)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, X::Error>>()?,
                source_treatments: (source_treatments)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
                sources: (sources)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, X::Error>>()?,
                dna,
            },
            Self::WouldLeaveBoard { members } => EventData::WouldLeaveBoard {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::DigivolutionCardTrashed { hosts } => EventData::DigivolutionCardTrashed {
                hosts: (hosts)
                    .into_iter()
                    .map(|value| {
                        Ok({
                            let (part0, part1) = value;
                            (mapper.instance(part0)?, (part1).map_references(mapper)?)
                        })
                    })
                    .collect::<Result<Vec<_>, X::Error>>()?,
            },
            Self::TopCardTrashed { owner, card } => EventData::TopCardTrashed { owner, card },
            Self::ThisDigivolutionCardTrashed {
                by,
                owner,
                card,
                source_host,
            } => EventData::ThisDigivolutionCardTrashed {
                by: (by).map(|value| value.map_references(mapper)).transpose()?,
                owner,
                card,
                source_host: (source_host).map_references(mapper)?,
            },
            Self::WouldBeDeletedSelf {
                iid,
                owner,
                cause,
                by_player,
            } => EventData::WouldBeDeletedSelf {
                iid: mapper.instance(iid)?,
                owner,
                cause,
                by_player,
            },
            Self::WouldTrashDeck { batch, by } => EventData::WouldTrashDeck {
                batch: map_deck(batch, mapper)?,
                by: (by).map(|value| value.map_references(mapper)).transpose()?,
            },
            Self::WouldTrashDigivolution { targets, shape } => EventData::WouldTrashDigivolution {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, X::Error>>()?,
                shape,
            },
            Self::DigivolutionCardReturnedToDeckBottom { host, owner, card } => {
                EventData::DigivolutionCardReturnedToDeckBottom {
                    host: mapper.instance(host)?,
                    owner,
                    card,
                }
            }
            Self::OpponentDigivolvedOrStackAddedTo { digimon, owner } => {
                EventData::OpponentDigivolvedOrStackAddedTo {
                    digimon: mapper.instance(digimon)?,
                    owner,
                }
            }
            Self::SecurityChecked {
                attacker,
                owner,
                face_up,
            } => EventData::SecurityChecked {
                attacker: mapper.instance(attacker)?,
                owner,
                face_up,
            },
            Self::OwnSecurityCardChecked { owner, card } => {
                EventData::OwnSecurityCardChecked { owner, card }
            }
        })
    }
}

#[cfg(test)]
mod field_card_activity_tests {
    //! Synthetic finite dependencies; no claim of a legal production-card deck.
    use super::*;
    use std::cell::Cell;

    static SEED: CardDef = CardDef {
        number: "T545-SEED",
        name: "Seed",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        properties: &[Property::Reboot],
        ..CardDef::EMPTY
    };
    static LINK: CardDef = CardDef {
        number: "T545-LINK",
        name: "Link",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                if ctx.has_keyword(
                    &ctx.game.test_reference(ctx.runtime_iid().saturating_sub(1)),
                    Property::Reboot,
                ) {
                    vec![Modifier::Keyword(Property::Reboot), Modifier::Dp(-1000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    fn chain(length: Iid) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        for iid in 1..=length {
            let card = if iid == 1 { "T545-SEED" } else { "T545-LINK" };
            game.players[0]
                .battle
                .push(Instance::new(iid, vec![card.into()]));
        }
        game.ensure_next_iid(length + 1);
        game
    }

    #[test]
    fn synthetic_forty_instance_finite_chain_settles_without_changing_history() {
        let registry = Registry::new(vec![&SEED, &LINK]);
        let mut game = chain(40);
        game.ensure_card_ids();
        let before = serde_json::to_value(&game).unwrap();
        for _ in 0..3 {
            assert!(crate::Board::full(&game, 0).has_keyword(&registry, 40, Property::Reboot));
            assert_eq!(
                crate::Board::full(&game, 0).dp(&registry, 40).raw(),
                Some(4000)
            );
            let card = FieldCard::at(&game, &registry, 40).unwrap();
            assert_eq!(card.dp().raw(), Some(4000));
            assert!(card.has_keyword(Property::Reboot));
            let abilities = keyword_abilities(crate::Board::full(&game, 0), &registry, 40);
            assert_eq!(abilities.len(), 1);
            assert_eq!(abilities[0].property, Property::Reboot);
            assert_eq!(abilities[0].source, "T545-LINK");
            let origin = EffectOrigin::Card(game.players[0].battle[39].stack[0].card.identity);
            assert_eq!(abilities[0].origin, Some(origin.clone()));
            assert_eq!(abilities[0].active_at, ActiveAt::Top);
            assert_eq!(abilities[0].granter, None);
            assert_eq!(
                abilities[0].copy,
                KeywordCopy::Persistent {
                    origin,
                    index: 0,
                    grant: 0
                }
            );
            let reductions = live_dp_reductions(crate::Board::full(&game, 0), &registry, 40);
            assert_eq!(reductions.len(), 1);
            assert_eq!(reductions[0].delta, -1000);
            assert_eq!(reductions[0].source, "T545-LINK");
            legal_actions(&game, &registry).expect("board query settles");
            assert_eq!(serde_json::to_value(&game).unwrap(), before);
        }
        let restored: Game = serde_json::from_value(before).unwrap();
        assert!(crate::Board::full(&restored, 0).has_keyword(&registry, 40, Property::Reboot));
    }

    #[test]
    fn synthetic_long_chain_drives_a_formal_sum_pick_through_restore_and_replay() {
        let mut definitions = crate::cards::all_cards();
        definitions.extend([&SEED, &LINK]);
        let registry = Registry::new(definitions);
        let mut game = chain(40);
        game.players.swap(0, 1);
        game.players[0].battle = vec![Instance::new(80, vec!["ST1-03".into()])];
        game.players[0].hand = vec!["ST7-12".into()];
        game.memory = 10;
        game.turn_count = 3;
        game.ensure_next_iid(100);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            legal_actions(&game, &registry)
                .expect("board query settles")
                .contains(&action)
        );
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        let DecisionKind::ChooseDigimonSumCapped {
            options,
            values,
            dp_cap: 8000,
            ..
        } = &engine.decision().unwrap().kind
        else {
            panic!("sum selection required")
        };
        for iid in [39, 40] {
            assert_eq!(
                values[options
                    .iter()
                    .position(|candidate| *candidate == iid)
                    .unwrap()],
                4000
            );
        }
        engine = Engine::restore(
            serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap(),
            &registry,
        );
        assert_eq!(engine.resume(Answer::Iids(vec![39, 40])), StepResult::Idle);
        assert_eq!(engine.committed().players[1].battle.len(), 38);
        assert!(
            engine.committed().players[1]
                .battle
                .iter()
                .all(|card| card.iid != 39 && card.iid != 40)
        );
    }

    static OSCILLATOR: CardDef = CardDef {
        number: "T545-OSC",
        name: "Oscillator",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        persistent: &[
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpThresholdKeyword {
                    min_dp: 4000,
                    grants: &[Property::Blocker],
                },
            },
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordReader(|ctx| {
                    if ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                        vec![NonKeywordModifier::Dp(-2000)]
                    } else {
                        vec![]
                    }
                }),
            },
        ],
        ..CardDef::EMPTY
    };

    #[test]
    fn persistent_dependency_public_query_returns_fault_without_hiding_other_information() {
        let registry = Registry::new(vec![&OSCILLATOR]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(80, vec![OSCILLATOR.number.into()])];
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(
            query_board(&game, 0, |board| board.effective_colors(&registry, 80)),
            Ok(vec![Color::Red])
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_trait_filter_preserves_the_query_fault() {
        static PLANT: crate::TraitRef = crate::TraitRef::test_exact("植物型");
        static CARD: CardDef = CardDef {
            number: "T545-TRAIT-FILTER",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 4000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordReader(|ctx| {
                        if ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Rush)
                            && ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker)
                        {
                            vec![NonKeywordModifier::Dp(-2000)]
                        } else {
                            vec![]
                        }
                    }),
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpAndKeyword(|ctx| {
                        if ctx.dp(ctx.self_iid.as_ref().unwrap()).at_least(4000) {
                            vec![Modifier::AddTrait("植物型")]
                        } else {
                            vec![]
                        }
                    }),
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(80, vec![CARD.number.into()])];
        let filter = crate::FilterData::your_digimon().with_trait(&PLANT);
        assert_eq!(
            query_board(&game, 0, |board| board.matching(&registry, &filter, 0)),
            Ok(vec![80])
        );
        game.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Keyword(Kw::Rush),
            crate::DurationData::Permanent,
        ));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.matching(&registry, &filter, 0)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_public_views_refuse_printed_fallback() {
        let registry = Registry::new(vec![&OSCILLATOR, &SEED, &LINK]);
        let mut game = chain(40);
        for viewer in [0, 1] {
            let view = crate::player_view(&game, viewer, &registry).unwrap();
            assert_eq!(
                view.players[0].battle.last().unwrap().effective_dp,
                Some(4000)
            );
        }
        game.players[1].battle = vec![Instance::new(80, vec![OSCILLATOR.number.into()])];
        let before = serde_json::to_value(&game).unwrap();
        for viewer in [0, 1] {
            assert!(matches!(
                crate::player_view(&game, viewer, &registry),
                Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
            ));
            assert!(matches!(
                crate::omniscient_view(&game, viewer, &registry),
                Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
            ));
        }
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_public_actions_and_prices_refuse_unsettled_conditions() {
        static USER: CardDef = CardDef {
            number: "T545-QUERY-USER",
            card_type: CardType::Tamer,
            play_cost: CardNumber::new(5),
            play_cost_mods: &[crate::PlayCostMod {
                reduction: |ctx| i32::from(ctx.dp(&ctx.game.test_reference(80)).at_least(4000)) * 2,
            }],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    active_at: EffectLocation::Top,
                    turn: TurnScope::Unmarked,
                    uses_per_turn: 0,
                    condition: Some(crate::EffectCondition::AtActivation(|ctx| {
                        ctx.dp(&ctx.game.test_reference(80)).at_least(4000)
                    })),
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OSCILLATOR, &USER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.players[0].hand = vec![USER.number.into()];
        game.players[0].battle = vec![Instance::new(2, vec![USER.number.into()])];
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            crate::legal_actions(&game, &registry)
                .unwrap()
                .contains(&action)
        );
        assert_eq!(
            crate::action_costs(&game, &registry, std::slice::from_ref(&action)).unwrap(),
            vec![Some(crate::ActionCost { min: 5, max: 5 })]
        );
        game.players[1].battle = vec![Instance::new(80, vec![OSCILLATOR.number.into()])];
        let before = serde_json::to_value(&game).unwrap();
        assert!(matches!(
            crate::legal_actions(&game, &registry),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        ));
        assert!(matches!(
            crate::action_costs(&game, &registry, &[action]),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        ));
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn synthetic_unrelated_cycle_does_not_hide_a_settled_finite_chain() {
        let registry = Registry::new(vec![&SEED, &LINK, &OSCILLATOR]);
        let mut game = chain(40);
        game.players[1].battle = vec![Instance::new(80, vec!["T545-OSC".into()])];
        assert!(settled_modifiers(&game, &registry, 80, ReadBudget::FULL).is_err());
        assert!(settled_modifiers(&game, &registry, 40, ReadBudget::FULL).is_ok());
        assert!(crate::Board::full(&game, 0).has_keyword(&registry, 40, Property::Reboot));
    }

    thread_local! {
        static GROW_READS: Cell<u32> = const { Cell::new(0) };
    }

    static GROWING_FEEDBACK: CardDef = CardDef {
        number: "T545-GROW",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                GROW_READS.with(|reads| {
                    reads.set(reads.get() + 1);
                    assert!(reads.get() <= 1024, "feedback resource guard did not stop");
                });
                vec![Modifier::Dp(
                    ctx.dp(ctx.self_iid.as_ref().unwrap()).raw().unwrap_or(0) + 1,
                )]
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn synthetic_growing_feedback_is_deferred_without_unbounded_evaluation() {
        let registry = Registry::new(vec![&GROWING_FEEDBACK]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec!["T545-GROW".into()])];
        GROW_READS.with(|reads| reads.set(0));
        let failure = Cell::new(None);
        let _ = crate::Board::full(&game, 0)
            .with_read_fault(Some(&failure))
            .dp(&registry, 1);
        assert_eq!(
            failure.get(),
            Some(EngineFault::PersistentReadDidNotSettle { iid: 1 })
        );
        assert_eq!(GROW_READS.with(Cell::get), 1024);
    }

    static EARLY_OVERRIDE: CardDef = CardDef {
        number: "T545-EARLY",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                if ctx.has_keyword(&ctx.game.test_reference(40), Property::Reboot) {
                    vec![Modifier::base_dp(3000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };
    static LATE_OVERRIDE: CardDef = CardDef {
        number: "T545-LATE",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOther,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::base_dp(7000)]),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn synthetic_finite_dependency_onset_preserves_later_override_and_restore() {
        let registry = Registry::new(vec![&SEED, &LINK, &EARLY_OVERRIDE, &LATE_OVERRIDE]);
        let mut game = chain(40);
        game.players[0]
            .battle
            .push(Instance::new(50, vec!["T545-EARLY".into()]));
        game.ensure_card_ids();
        game.persistent_order
            .observe(persistent_source_observations(
                crate::Board::full(&game, game.turn),
                &registry,
                None,
            ));
        assert_eq!(effective_dp(&game, &registry, 50), 3000);
        game.players[0]
            .battle
            .push(Instance::new(51, vec!["T545-LATE".into()]));
        game.ensure_card_ids();
        game.persistent_order
            .observe(persistent_source_observations(
                crate::Board::full(&game, game.turn),
                &registry,
                None,
            ));
        assert_eq!(effective_dp(&game, &registry, 50), 7000);
        game = serde_json::from_value(serde_json::to_value(game).unwrap()).unwrap();
        assert_eq!(effective_dp(&game, &registry, 50), 7000);
        game.players[0].battle.retain(|instance| instance.iid != 51);
        game.persistent_order
            .observe(persistent_source_observations(
                crate::Board::full(&game, game.turn),
                &registry,
                None,
            ));
        assert_eq!(effective_dp(&game, &registry, 50), 3000);
        game.players[0].battle.retain(|instance| instance.iid != 1);
        game.persistent_order
            .observe(persistent_source_observations(
                crate::Board::full(&game, game.turn),
                &registry,
                None,
            ));
        assert_eq!(effective_dp(&game, &registry, 50), 5000);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn persistent_dependency_late_progress_reactivates_the_required_dp() {
        static CARD: CardDef = CardDef {
            number: "T545-LATE-PROGRESS",
            name: "Late Progress",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            properties: &[Property::Rush],
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordGate {
                        reads: Property::Rush,
                        grants: &[Property::Jamming],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordGate {
                        reads: Property::Jamming,
                        grants: &[Property::Progress],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        let mut card = Instance::new(1, vec![CARD.number.into()]);
        card.buffs.push(Buff::from_effect(
            BuffKind::Dp(-2000),
            crate::DurationData::ThisTurn,
            Some(EffectProvenance {
                source_iid: Some(2),
                granter: 1,
                source_types: EffectTypeSet::classify(CardType::Digimon, SourceStanding::OnField),
            }),
        ));
        game.players[0].battle.push(card);
        game.current_attack = Some(dependency_test_attack(1));
        let before = serde_json::to_value(&game).unwrap();
        let failure = Cell::new(None);
        let board = crate::Board::full(&game, 0).with_read_fault(Some(&failure));
        assert_eq!(board.dp(&registry, 1).raw(), Some(6000));
        assert_eq!(
            FieldCard::at_budget(&game, &registry, 1, board.budget)
                .unwrap()
                .dp()
                .raw(),
            Some(6000)
        );
        assert!(failure.get().is_none());
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_unrelated_cycle_does_not_bound_a_finite_graph() {
        let memo = FoldMemo {
            previous: Some(Vec::new()),
            ..FoldMemo::default()
        };
        let dp = ReadBudget {
            memo: Some(&memo),
            ..ReadBudget::FULL
        }
        .producing(1, vec![ReadInformation::Dp], false);
        dp.observe(2, ReadInformation::Dp);
        let rush = dp.producing(1, vec![ReadInformation::Keyword(Property::Rush)], false);
        rush.observe(1, ReadInformation::Keyword(Property::Jamming));
        let jamming = dp.producing(1, vec![ReadInformation::Keyword(Property::Jamming)], false);
        jamming.observe(1, ReadInformation::Keyword(Property::Rush));
        let all = memo.required_reads(1, ReadInformation::All, &[]);
        assert!(memo.has_feedback(&all, &all, &[]));
        let required = memo.required_reads(1, ReadInformation::Dp, &[]);
        assert!(required == vec![(1, ReadInformation::Dp), (2, ReadInformation::Dp)]);
        assert!(
            !memo.has_feedback(&required, &required, &[]),
            "unrelated feedback must not bound the required DP graph"
        );
    }

    #[test]
    fn persistent_dependency_static_protection_does_not_bound_a_changing_chain() {
        let memo = FoldMemo {
            previous: Some(Vec::new()),
            ..FoldMemo::default()
        };
        let budget = ReadBudget {
            memo: Some(&memo),
            ..ReadBudget::FULL
        };
        for iid in 1..=2 {
            let producer = budget.producing(
                iid,
                vec![ReadInformation::Dp, ReadInformation::Protection],
                false,
            );
            producer.observe(iid + 1, ReadInformation::Dp);
            producer.observe(iid, ReadInformation::Protection);
        }
        let required = memo.required_reads(1, ReadInformation::Dp, &[]);
        assert!(memo.has_feedback(&required, &required, &[]));
        let changing = vec![
            (1, ReadInformation::Dp),
            (2, ReadInformation::Dp),
            (3, ReadInformation::Dp),
        ];
        assert!(
            !memo.has_feedback(&required, &changing, &[]),
            "constant protection does not make a changing DP chain cyclic"
        );
        budget
            .producing(
                1,
                vec![ReadInformation::Dp, ReadInformation::Protection],
                false,
            )
            .observe(1, ReadInformation::Dp);
        assert!(
            memo.has_feedback(&required, &changing, &[]),
            "changing DP feedback must retain its resource guard"
        );
    }

    #[test]
    fn persistent_dependency_a_cycle_can_change_its_information_in_turns() {
        let memo = FoldMemo {
            previous: Some(Vec::new()),
            ..FoldMemo::default()
        };
        let budget = ReadBudget {
            memo: Some(&memo),
            ..ReadBudget::FULL
        };
        for iid in 1..=3 {
            budget
                .producing(iid, vec![ReadInformation::Dp], false)
                .observe(if iid == 3 { 1 } else { iid + 1 }, ReadInformation::Dp);
        }
        let required = memo.required_reads(1, ReadInformation::Dp, &[]);
        let changing = vec![(1, ReadInformation::Dp), (3, ReadInformation::Dp)];
        assert!(
            memo.has_feedback(&required, &changing, &[]),
            "a changing member of a required cycle retains the guard even while another member is constant"
        );
    }

    #[test]
    fn persistent_dependency_feedback_that_changes_in_turns_still_stops() {
        thread_local! { static READS: Cell<usize> = const { Cell::new(0) }; }
        static CARD: CardDef = CardDef {
            number: "T545-WAVE",
            name: "Growing wave",
            card_type: CardType::Digimon,
            dp: CardNumber::new(0),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordReader(|ctx| {
                    READS.with(|reads| {
                        reads.set(reads.get() + 1);
                        assert!(
                            reads.get() < 6000,
                            "a growing feedback wave did not terminate"
                        );
                    });
                    let next = if ctx.runtime_iid() == 3 {
                        1
                    } else {
                        ctx.runtime_iid() + 1
                    };
                    let dp = ctx.dp(&ctx.game.test_reference(next)).raw().unwrap_or(0);
                    let value = if dp == 0 { 0 } else { dp + 1 };
                    vec![NonKeywordModifier::Dp(
                        value - i32::from(ctx.runtime_iid() == 1),
                    )]
                }),
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        for iid in 1..=3 {
            let mut card = Instance::new(iid, vec![CARD.number.into()]);
            if iid == 1 {
                card.buffs
                    .push(Buff::rule(BuffKind::Dp(1), crate::DurationData::Permanent));
            }
            game.players[0].battle.push(card);
        }
        let before = serde_json::to_value(&game).unwrap();
        READS.with(|reads| reads.set(0));
        let failure = Cell::new(None);
        let _ = crate::Board::full(&game, 0)
            .with_read_fault(Some(&failure))
            .dp(&registry, 1);
        assert_eq!(
            failure.get(),
            Some(EngineFault::PersistentReadDidNotSettle { iid: 1 })
        );
        assert!(READS.with(|reads| reads.get()) < 4000);
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_real_source_dp_excludes_tamers_without_dp() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(1, vec!["BT18-083".into()]),
            Instance::new(2, vec!["BT1-085".into()]),
            Instance::new(3, vec!["BT1-010".into()]),
        ];
        game.players[1].battle = vec![
            Instance::new(4, vec!["BT1-085".into()]),
            Instance::new(5, vec!["BT1-010".into()]),
        ];
        let game = crate::Engine::new(game, &registry).committed().clone();
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| {
                assert!(!board.dp(&registry, 2).exists());
                assert!(!board.dp(&registry, 4).exists());
                [1, 2, 3, 4, 5].map(|iid| board.has_keyword(&registry, iid, Property::Collision))
            }),
            Ok([true, false, true, false, true])
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_real_source_dp_preserves_digimon_scope() {
        static NUMERIC_TAMER: CardDef = CardDef {
            number: "T-NUMERIC-TAMER",
            card_type: CardType::Tamer,
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        };
        for source in [
            &crate::cards::card_bt18_083::CARD,
            &crate::cards::card_bt18_046::CARD,
        ] {
            let registry = Registry::new(vec![source, &NUMERIC_TAMER]);
            let mut game = Game::new();
            game.turn = 1;
            game.players[0].battle = vec![
                Instance::new(1, vec![source.number.into()]),
                Instance::new(2, vec![NUMERIC_TAMER.number.into()]),
            ];
            game.players[1].battle = vec![Instance::new(3, vec![NUMERIC_TAMER.number.into()])];
            let granted = if source.number == "BT18-083" {
                Modifier::Keyword(Property::Collision)
            } else {
                Modifier::Restrict(Restriction::AttackPlayers)
            };
            let values = |game: &Game| {
                query_board(game, 0, |board| {
                    [2, 3].map(|iid| board.modifiers(&registry, iid).contains(&granted))
                })
            };
            assert_eq!(values(&game), Ok([false, false]));
            for instance in game
                .players
                .iter_mut()
                .flat_map(|player| &mut player.battle)
            {
                if [2, 3].contains(&instance.iid) {
                    instance.buffs.push(Buff::rule(
                        BuffKind::TreatTamerAsDigimon { dp: 3000 },
                        crate::DurationData::Permanent,
                    ));
                }
            }
            assert_eq!(values(&game), Ok([source.number == "BT18-083", true]));
        }
    }

    #[test]
    fn persistent_dependency_dp_threshold_preserves_absent_numbers() {
        static GRANT: &[Persistent] = &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpThresholdKeyword {
                min_dp: 0,
                grants: &[Property::Blocker],
            },
        }];
        static ABSENT: CardDef = CardDef {
            number: "T-ABSENT-DP-THRESHOLD",
            card_type: CardType::Tamer,
            persistent: GRANT,
            ..CardDef::EMPTY
        };
        static ZERO: CardDef = CardDef {
            number: "T-ZERO-DP-THRESHOLD",
            card_type: CardType::Digimon,
            dp: CardNumber::new(0),
            persistent: GRANT,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&ABSENT, &ZERO]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(1, vec![ABSENT.number.into()]),
            Instance::new(2, vec![ZERO.number.into()]),
        ];
        assert_eq!(
            query_board(&game, 0, |board| {
                [1, 2].map(|iid| board.has_keyword(&registry, iid, Property::Blocker))
            }),
            Ok([false, true])
        );
    }

    #[test]
    fn persistent_dependency_source_dp_preserves_absent_source_and_recipient() {
        static GRANT: &[Persistent] = &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOther,
            turn: TurnScope::Always,
            apply: PersistentApply::SourceDpThresholdGrant {
                grants: &[Modifier::Keyword(Property::Jamming)],
            },
        }];
        static ABSENT: CardDef = CardDef {
            number: "T-ABSENT-DP-SOURCE",
            card_type: CardType::Tamer,
            persistent: GRANT,
            ..CardDef::EMPTY
        };
        static ZERO: CardDef = CardDef {
            number: "T-ZERO-DP-SOURCE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(0),
            persistent: GRANT,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&ABSENT, &ZERO]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(1, vec![ABSENT.number.into()]),
            Instance::new(2, vec![ZERO.number.into()]),
        ];
        let values = |game: &Game| {
            query_board(game, 0, |board| {
                [1, 2].map(|iid| board.has_keyword(&registry, iid, Property::Jamming))
            })
        };
        assert_eq!(values(&game), Ok([false, false]));
        game.players[0].battle[0].stack = vec![ZERO.number.into()];
        assert_eq!(values(&game), Ok([true, true]));
    }

    #[test]
    fn persistent_dependency_builtin_keyword_gate_keeps_verified_support() {
        static CARD: CardDef = CardDef {
            number: "T-BUILTIN-KEYWORD-SUPPORT",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordGate {
                        reads: Property::Blocker,
                        grants: &[Property::Jamming],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordGate {
                        reads: Property::Jamming,
                        grants: &[Property::Blocker],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        let values = |game: &Game| {
            query_board(game, 0, |board| {
                [Property::Blocker, Property::Jamming].map(|kw| board.has_keyword(&registry, 1, kw))
            })
        };
        assert_eq!(values(&game), Ok([false, false]));
        game.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Keyword(Kw::Blocker),
            crate::DurationData::Permanent,
        ));
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        assert_eq!(values(&game), Ok([true, true]));
        game.players[0].battle[0].buffs.clear();
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(values(&game), Ok([true, true]));
        assert_eq!(
            values(&serde_json::from_value(before.clone()).unwrap()),
            Ok([true, true])
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    fn external_dp_support(delta: i32) -> Buff {
        Buff::from_effect(
            BuffKind::Dp(delta),
            crate::DurationData::Permanent,
            Some(EffectProvenance {
                source_iid: Some(99),
                granter: 1,
                source_types: EffectTypeSet::classify(CardType::Digimon, SourceStanding::OnField),
            }),
        )
    }

    #[test]
    fn persistent_dependency_builtin_dp_threshold_keeps_verified_support() {
        static CARD: CardDef = CardDef {
            number: "T-BUILTIN-DP-SUPPORT",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 6000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| {
                            ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker)
                        },
                        grants: &[Modifier::Dp(1000)],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| {
                            ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker)
                        },
                        grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        let mut card = Instance::new(1, vec![CARD.number.into()]);
        card.buffs.push(external_dp_support(1000));
        game.players[0].battle.push(card);
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        let values = |game: &Game| {
            query_board(game, 0, |board| {
                (
                    board.dp(&registry, 1),
                    board.has_keyword(&registry, 1, Property::Blocker),
                )
            })
        };
        assert_eq!(values(&game), Ok((CardNumber::new(6000), true)));
        game.players[0].battle[0].buffs.clear();
        assert_eq!(values(&game), Ok((CardNumber::new(6000), true)));
    }

    #[test]
    fn persistent_dependency_fixed_keyword_card_keeps_verified_support() {
        static TOP: CardDef = CardDef {
            number: "T-KEYWORD-SUPPORT-TOP",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 6000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| {
                            ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker)
                        },
                        grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let all = crate::card_registry();
        let egg = all.get("ST5-01").unwrap();
        let registry = Registry::new(vec![&TOP, egg]);
        let mut game = Game::new();
        let mut card = Instance::new(1, vec![egg.number.into(), TOP.number.into()]);
        card.buffs.push(external_dp_support(1000));
        game.players[0].battle.push(card);
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        let values = |game: &Game| {
            query_board(game, 0, |board| {
                (
                    board.dp(&registry, 1),
                    board.has_keyword(&registry, 1, Property::Blocker),
                )
            })
        };
        assert_eq!(values(&game), Ok((CardNumber::new(6000), true)));
        game.players[0].battle[0].buffs.clear();
        assert_eq!(values(&game), Ok((CardNumber::new(6000), true)));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            values(&serde_json::from_value(before.clone()).unwrap()),
            Ok((CardNumber::new(6000), true))
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.turn = 1;
        assert_eq!(values(&game), Ok((CardNumber::new(5000), false)));
    }

    #[test]
    fn persistent_dependency_builtin_source_dp_keeps_verified_support() {
        static GRANTS: &[Persistent] = &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOther,
            turn: TurnScope::Always,
            apply: PersistentApply::SourceDpThresholdGrant {
                grants: &[
                    Modifier::base_dp(7000),
                    Modifier::Immune(Immunity::OpponentDigimonEffects),
                ],
            },
        }];
        static FIRST: CardDef = CardDef {
            number: "T-BUILTIN-SOURCE-FIRST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: GRANTS,
            ..CardDef::EMPTY
        };
        static SECOND: CardDef = CardDef {
            number: "T-BUILTIN-SOURCE-SECOND",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            persistent: GRANTS,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&FIRST, &SECOND]);
        let mut game = Game::new();
        let mut first = Instance::new(1, vec![FIRST.number.into()]);
        first.buffs.push(external_dp_support(2000));
        game.players[0].battle = vec![first, Instance::new(2, vec![SECOND.number.into()])];
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        let values =
            |game: &Game| query_board(game, 0, |board| [1, 2].map(|iid| board.dp(&registry, iid)));
        assert_eq!(
            values(&game),
            Ok([CardNumber::new(7000), CardNumber::new(7000)])
        );
        game.players[0].battle[0].buffs.clear();
        assert_eq!(
            values(&game),
            Ok([CardNumber::new(7000), CardNumber::new(7000)])
        );
    }

    #[test]
    fn persistent_dependency_builtin_source_dv_rechecks_verified_scope() {
        static SOURCE: CardDef = CardDef {
            number: "T-BUILTIN-DV-SOURCE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(8000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourInstanceMatching(|card, _| card.has_keyword(Property::Blocker)),
                turn: TurnScope::Always,
                apply: PersistentApply::SourceDvCountThresholdGrant {
                    grants: &[Modifier::Keyword(Property::Blocker)],
                },
            }],
            ..CardDef::EMPTY
        };
        static RECIPIENT: CardDef = CardDef {
            number: "T-BUILTIN-DV-RECIPIENT",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &RECIPIENT]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(80, vec![SOURCE.number.into()]),
            Instance::new(1, vec![RECIPIENT.number.into()]),
        ];
        let values = |game: &Game| {
            query_board(game, 0, |board| {
                board.has_keyword(&registry, 1, Property::Blocker)
            })
        };
        assert_eq!(values(&game), Ok(false));
        game.players[0].battle[1].buffs.push(Buff::rule(
            BuffKind::Keyword(Kw::Blocker),
            crate::DurationData::Permanent,
        ));
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        game.players[0].battle[1].buffs.clear();
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(values(&game), Ok(true));
        assert_eq!(
            values(&serde_json::from_value(before.clone()).unwrap()),
            Ok(true)
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0].battle[1]
            .stack
            .insert(0, RECIPIENT.number.into());
        let game = crate::Engine::new(game, &registry).committed().clone();
        assert_eq!(values(&game), Ok(false));
        assert!(!game.persistent_order.condition_active(
            super::super::persistent_order::PersistentSource {
                origin: EffectOrigin::Card(game.players[0].battle[0].stack[0].card.identity),
                host: 80,
                index: 0,
            },
            1,
        ));
    }

    #[test]
    fn persistent_dependency_fixed_and_open_writers_keep_the_numeric_guard() {
        thread_local! { static READS: Cell<usize> = const { Cell::new(0) }; }
        static CARD: CardDef = CardDef {
            number: "T-MIXED-OUTPUTS",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |_| false,
                        grants: &[
                            Modifier::Dp(1),
                            Modifier::Immune(Immunity::OpponentAllEffects),
                            Modifier::Restrict(Restriction::AttackPlayers),
                        ],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordReader(|ctx| {
                        READS.with(|reads| {
                            reads.set(reads.get() + 1);
                            assert!(reads.get() <= 1024, "an open writer lost its guard");
                        });
                        vec![NonKeywordModifier::Dp(
                            ctx.dp(ctx.self_iid.as_ref().unwrap()).raw().unwrap_or(0) - 4999,
                        )]
                    }),
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        let before = serde_json::to_value(&game).unwrap();
        READS.with(|reads| reads.set(0));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 1 })
        );
        assert_eq!(READS.with(Cell::get), 1024);
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_condition_history_preserves_only_eligible_recipients() {
        static SOURCE: CardDef = CardDef {
            number: "T-CONDITIONAL-SCOPE",
            card_type: CardType::Tamer,
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourColor(Color::Blue),
                turn: TurnScope::YourTurn,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::AddColor(Color::Blue), Modifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        static RECIPIENT: CardDef = CardDef {
            number: "T-CONDITIONAL-RECIPIENT",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &RECIPIENT]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![RECIPIENT.number.into()]),
            Instance::new(3, vec![RECIPIENT.number.into()]),
        ];
        game.players[1]
            .battle
            .push(Instance::new(4, vec![RECIPIENT.number.into()]));
        for (owner, index) in [(0, 1), (1, 0)] {
            game.players[owner].battle[index].buffs.push(Buff::rule(
                BuffKind::AddColor(Color::Blue),
                crate::DurationData::Permanent,
            ));
        }
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        game.players[0].battle[1].buffs.clear();
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for board_game in [&game, &restored] {
            assert_eq!(
                query_board(board_game, 0, |board| {
                    [2, 3, 4].map(|iid| board.dp(&registry, iid))
                }),
                Ok([
                    CardNumber::new(6000),
                    CardNumber::new(5000),
                    CardNumber::new(5000)
                ])
            );
        }
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        let mut removed = game.clone();
        removed.players[0].battle.remove(0);
        assert_eq!(
            query_board(&removed, 0, |board| board.dp(&registry, 2)),
            Ok(CardNumber::new(5000))
        );
        game.turn = 1;
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 2)),
            Ok(CardNumber::new(5000))
        );
        let observations = query_board(&game, 0, |board| {
            persistent_source_observations(board, &registry, None)
        })
        .unwrap();
        game.persistent_order.observe(observations);
        game.turn = 0;
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 2)),
            Ok(CardNumber::new(5000))
        );
    }

    #[test]
    fn persistent_dependency_fixed_grants_converge_after_two_thousand_rounds() {
        fn next(ctx: &PersistentCtx) -> i32 {
            ctx.dp(ctx.self_iid.as_ref().unwrap())
                .raw()
                .unwrap_or(0)
                .saturating_sub(if ctx.runtime_iid() == 3 { 2000 } else { 0 })
                .saturating_add(1)
                .min(2047)
        }
        macro_rules! bit {
            ($value:literal) => {
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| next(ctx) & $value != 0,
                        grants: &[Modifier::Dp($value)],
                    },
                }
            };
        }
        static CARD: CardDef = CardDef {
            number: "T-FINITE-COUNTER",
            name: "Finite counter",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            dp: CardNumber::new(0),
            persistent: &[
                bit!(1),
                bit!(2),
                bit!(4),
                bit!(8),
                bit!(16),
                bit!(32),
                bit!(64),
                bit!(128),
                bit!(256),
                bit!(512),
                bit!(1024),
            ],
            ..CardDef::EMPTY
        };
        let mut definitions = crate::cards::all_cards();
        definitions.push(&CARD);
        let registry = Registry::new(definitions);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Ok(CardNumber::new(2047))
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT12-044".into()]));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Ok(CardNumber::new(2047)),
            "a different self-only source cannot limit this finite dependency"
        );
        game.players[0].battle[0].stack.insert(0, "ST5-01".into());
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Ok(CardNumber::new(2047)),
            "a fixed inherited grant remains finite even while its condition is false"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0]
            .battle
            .push(Instance::new(4, vec!["EX5-033".into()]));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Ok(CardNumber::new(2047)),
            "a fixed board-wide keyword grant cannot bound this finite dependency"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0]
            .battle
            .push(Instance::new(3, vec!["BT7-085".into(), CARD.number.into()]));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 3)),
            Ok(CardNumber::new(4047)),
            "a fixed inherited source payload remains finite while contributing DP"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0]
            .battle
            .first_mut()
            .expect("counter root")
            .stack
            .insert(0, "BT4-032".into());
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Ok(CardNumber::new(2047)),
            "a fixed source conditional remains finite while its condition is false"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0]
            .battle
            .iter_mut()
            .find(|card| card.iid == 3)
            .expect("offset counter")
            .stack = vec!["BT4-032".into(), CARD.number.into()];
        game.players[0]
            .battle
            .push(Instance::new(5, vec!["BT1-085".into()]));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 3)),
            Ok(CardNumber::new(4047)),
            "a fixed source conditional remains finite while its condition is true"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0]
            .battle
            .iter_mut()
            .find(|card| card.iid == 3)
            .expect("offset counter")
            .stack
            .insert(0, "BT1-060".into());
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 3)),
            Ok(CardNumber::new(4047)),
            "a zero grouped security count still has a finite output domain"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0]
            .battle
            .iter_mut()
            .find(|card| card.iid == 3)
            .expect("offset counter")
            .stack
            .insert(0, "BT19-007".into());
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 3)),
            Ok(CardNumber::new(4047)),
            "a fixed deletion-cap contribution does not add an open DP producer"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        for under in ["ST20-04", "BT19-023"] {
            game.players[0]
                .battle
                .iter_mut()
                .find(|card| card.iid == 3)
                .expect("offset counter")
                .stack
                .insert(0, under.into());
            let before = serde_json::to_value(&game).unwrap();
            assert_eq!(
                query_board(&game, 0, |board| board.dp(&registry, 3)),
                Ok(CardNumber::new(4047)),
                "shared fixed inherited grants keep the dependency finite"
            );
            assert_eq!(serde_json::to_value(&game).unwrap(), before);
        }
    }

    #[test]
    fn persistent_dependency_counted_payloads_converge_after_two_thousand_rounds() {
        fn counted<'a>(ctx: &PersistentCtx<'a>) -> Option<CardCount<'a>> {
            let limit = ctx
                .dp(ctx.self_iid.as_ref().unwrap())
                .raw()
                .unwrap_or(0)
                .saturating_add(1) as usize;
            Some(ctx.count_under(ctx.self_iid.as_ref().unwrap(), |index, _| index < limit))
        }
        static FODDER: CardDef = CardDef {
            number: "T-COUNTED-FODDER",
            name: "Counted fodder",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            dp: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        static CARD: CardDef = CardDef {
            number: "T-COUNTED-COUNTER",
            name: "Counted counter",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            dp: CardNumber::new(0),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: counted,
                    grants: &[CountedModifier::Dp(1)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD, &FODDER]);
        let mut game = Game::new();
        let mut stack = vec![FODDER.number.into(); 2047];
        stack.push(CARD.number.into());
        game.players[0].battle.push(Instance::new(1, stack));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Ok(CardNumber::new(2047)),
            "an actual finite pile bounds the counted output domain"
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        let restored: Game = serde_json::from_value(before).unwrap();
        assert_eq!(
            query_board(&restored, 0, |board| board.dp(&registry, 1)),
            Ok(CardNumber::new(2047))
        );
    }

    #[test]
    fn persistent_dependency_counted_history_rechecks_piles_and_turns() {
        static FODDER: CardDef = CardDef {
            number: "T-COUNTED-HISTORY-FODDER",
            name: "Fodder",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        static CARD: CardDef = CardDef {
            number: "T-COUNTED-HISTORY",
            name: "Counted history",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::YourTurn,
                apply: PersistentApply::Counted {
                    count: |ctx| {
                        ctx.dp(ctx.self_iid.as_ref().unwrap())
                            .at_least(6000)
                            .then(|| ctx.digivolution_count(ctx.self_iid.as_ref().unwrap()))
                            .and_then(CardCount::nonzero)
                    },
                    grants: &[CountedModifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD, &FODDER]);
        let mut game = Game::new();
        game.players[0].battle.push(Instance::new(
            1,
            vec![FODDER.number.into(), CARD.number.into()],
        ));
        let value = |game: &Game| query_board(game, 0, |board| board.dp(&registry, 1));
        assert_eq!(value(&game), Ok(CardNumber::new(5000)));
        game.players[0].battle[0]
            .buffs
            .push(external_dp_support(1000));
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        assert_eq!(value(&game), Ok(CardNumber::new(7000)));
        game.players[0].battle[0].buffs.clear();
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(value(&game), Ok(CardNumber::new(6000)));
        assert_eq!(
            value(&serde_json::from_value(before.clone()).unwrap()),
            Ok(CardNumber::new(6000))
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        let mut removed = game.clone();
        removed.players[0].battle[0].stack.remove(0);
        assert_eq!(value(&removed), Ok(CardNumber::new(5000)));
        game.turn = 1;
        assert_eq!(value(&game), Ok(CardNumber::new(5000)));
        let observations = query_board(&game, 0, |board| {
            persistent_source_observations(board, &registry, None)
        })
        .unwrap();
        game.persistent_order.observe(observations);
        game.turn = 0;
        assert_eq!(value(&game), Ok(CardNumber::new(5000)));
    }

    #[test]
    fn persistent_dependency_counted_recipient_reads_each_pile() {
        static BASE: CardDef = CardDef {
            number: "T-COUNTED-RECIPIENT",
            name: "Recipient",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static SOURCE: CardDef = CardDef {
            number: "T-COUNTED-RECIPIENT-SOURCE",
            name: "Counted source",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::RecipientCountedDp {
                    count: |ctx| {
                        ctx.digivolution_count(ctx.self_iid.as_ref().unwrap())
                            .nonzero()
                    },
                    amount: 100,
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &SOURCE]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(1, vec![BASE.number.into(), BASE.number.into()]),
            Instance::new(
                2,
                vec![BASE.number.into(), BASE.number.into(), BASE.number.into()],
            ),
            Instance::new(3, vec![SOURCE.number.into()]),
        ];
        game.players[1].battle.push(Instance::new(
            4,
            vec![BASE.number.into(), BASE.number.into()],
        ));
        assert_eq!(
            query_board(&game, 0, |board| [1, 2, 3, 4]
                .map(|iid| board.dp(&registry, iid))),
            Ok([5100, 5200, 5000, 5000].map(CardNumber::new))
        );
    }

    #[test]
    fn persistent_dependency_counted_zero_and_group_boundaries_are_distinct() {
        static CARD: CardDef = CardDef {
            number: "T-COUNTED-GROUPS",
            name: "Counted groups",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| Some(ctx.digivolution_count(ctx.self_iid.as_ref().unwrap())),
                    grants: &[
                        CountedModifier::Dp(1000),
                        CountedModifier::SecurityAttackPer { amount: 1, per: 3 },
                        CountedModifier::Keyword {
                            minimum: 2,
                            property: Property::Blocker,
                        },
                    ],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for size in [0, 1, 2, 3, 9, 10] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![CARD.number.into(); size + 1]));
            let ctx = PersistentCtx::unbudgeted(&game, &registry, 1, 0);
            let count = ctx.digivolution_count(&ctx.game.test_reference(1));
            assert_eq!(
                [
                    count.value(),
                    count.pairs().value(),
                    count.triples().value(),
                    count.tens().value()
                ],
                [size, size / 2, size / 3, size / 10]
            );
            assert_eq!(count.nonzero().is_some(), size != 0);
            let mods = collect_modifiers(&game, &registry, 1);
            assert!(mods.contains(&Modifier::Dp((size as i32) * 1000)));
            assert_eq!(
                mods.contains(&Modifier::Keyword(Property::Blocker)),
                size >= 2
            );
            assert_eq!(
                mods.iter()
                    .any(|m| matches!(m, Modifier::Keyword(Property::SecurityAttack(_)))),
                size >= 3
            );
            if size >= 3 {
                assert!(mods.contains(&Modifier::Keyword(Property::SecurityAttack(
                    (size / 3) as i32
                ))));
            }
            assert_eq!(
                ctx.count_colors(&[Color::Red, Color::Red, Color::Blue])
                    .value(),
                2
            );
        }
        assert_eq!(counted_delta(0, usize::MAX), Ok(0));
        assert_eq!(counted_delta(1000, usize::MAX), Err(()));
        assert_eq!(counted_delta(-1000, usize::MAX), Err(()));
    }

    #[test]
    fn persistent_dependency_real_count_preserves_zero_public_modifier() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0].battle = vec![Instance::new(1, vec!["BT1-073".into(), "BT1-010".into()])];
        game.players[1].battle = vec![Instance::new(2, vec!["BT1-010".into()])];
        let printed = registry.get("BT1-010").unwrap().dp.raw().unwrap();
        for (suspended, delta) in [(false, 0), (true, 1000)] {
            game.players[1].battle[0].suspended = suspended;
            let before = serde_json::to_value(&game).unwrap();
            assert_eq!(
                query_board(&game, 0, |board| board.dp(&registry, 1)),
                Ok(CardNumber::new(printed + delta))
            );
            for viewer in [0, 1] {
                let view = crate::player_view(&game, viewer, &registry).unwrap();
                assert!(view.players[0].battle[0].modifiers.iter().any(
                    |modifier| matches!(modifier, crate::ModifierView::Dp(value) if *value == delta)
                ));
            }
            assert_eq!(serde_json::to_value(&game).unwrap(), before);
        }
        game.turn = 1;
        let view = crate::player_view(&game, 0, &registry).unwrap();
        assert!(view.players[0].battle[0].modifiers.is_empty());
    }

    #[test]
    fn persistent_dependency_counted_foreign_snapshot_is_rejected() {
        static FOREIGN: std::sync::LazyLock<Game> = std::sync::LazyLock::new(Game::new);
        static CARD: CardDef = CardDef {
            number: "T-COUNTED-FOREIGN",
            name: "Foreign count",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| {
                        Some(
                            PersistentCtx::unbudgeted(
                                &FOREIGN,
                                ctx.registry.raw(),
                                ctx.runtime_iid(),
                                ctx.controller,
                            )
                            .security_count(0),
                        )
                    },
                    grants: &[CountedModifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 1)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 1 })
        );
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        assert_eq!(
            query_board(&game, 0, |board| board.effective_colors(&registry, 1)),
            Ok(vec![Color::Yellow])
        );
    }

    #[test]
    fn persistent_dependency_invalid_count_history_only_faults_for_required_information() {
        static CARD: CardDef = CardDef {
            number: "T-COUNTED-INVALID-GRANT",
            name: "Invalid count grant",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| Some(ctx.security_count(ctx.controller)),
                    grants: &[CountedModifier::SecurityAttackPer { amount: 1, per: 0 }],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for count in [0, 1] {
            let mut game = Game::new();
            game.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[0].security = vec![SecCard::down(CARD.number.into()); count];
            let game = crate::Engine::new(game, &registry).committed().clone();
            assert_eq!(
                game.persistent_order.count(
                    super::super::persistent_order::PersistentSource {
                        origin: EffectOrigin::Card(
                            game.players[0].battle[0].stack[0].card.identity
                        ),
                        host: 1,
                        index: 0,
                    },
                    1,
                ),
                Some(count)
            );
            let before = serde_json::to_value(&game).unwrap();
            let restored: Game = serde_json::from_value(before.clone()).unwrap();
            for snapshot in [&game, &restored] {
                assert_eq!(
                    query_board(snapshot, 0, |board| board.effective_colors(&registry, 1)),
                    Ok(vec![Color::Red])
                );
                assert_eq!(
                    query_board(snapshot, 0, |board| board.dp(&registry, 1)),
                    Ok(CardNumber::new(5000))
                );
                assert_eq!(
                    query_board(snapshot, 0, |board| {
                        board.has_keyword(&registry, 1, Property::SecurityAttack(0))
                    }),
                    Err(EngineFault::PersistentReadDidNotSettle { iid: 1 })
                );
                assert!(crate::player_view(snapshot, 0, &registry).is_err());
                assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
            }
        }
    }

    #[test]
    fn persistent_dependency_invalid_history_grant_does_not_erase_later_support() {
        static CARD: CardDef = CardDef {
            number: "T-COUNTED-HISTORY-GRANTS",
            name: "Count history support",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| {
                        (ctx.game.security_len(ctx.controller) > 0
                            || ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker))
                        .then(|| ctx.security_count(ctx.controller))
                    },
                    grants: &[
                        CountedModifier::SecurityAttackPer { amount: 1, per: 0 },
                        CountedModifier::Keyword {
                            minimum: 0,
                            property: Property::Blocker,
                        },
                    ],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        game.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut game = crate::Engine::new(game, &registry).committed().clone();
        assert_eq!(
            game.persistent_order.count(
                super::super::persistent_order::PersistentSource {
                    origin: EffectOrigin::Card(game.players[0].battle[0].stack[0].card.identity),
                    host: 1,
                    index: 0,
                },
                1,
            ),
            Some(1)
        );
        game.players[0].security.clear();
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            assert_eq!(
                query_board(snapshot, 0, |board| {
                    board.has_keyword(&registry, 1, Property::SecurityAttack(0))
                }),
                Err(EngineFault::PersistentReadDidNotSettle { iid: 1 })
            );
            assert_eq!(
                query_board(snapshot, 0, |board| board.effective_colors(&registry, 1)),
                Ok(vec![Color::Red])
            );
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
    }

    #[test]
    fn persistent_dependency_unrelated_protection_cycle_preserves_self_dp() {
        static BASE: CardDef = CardDef {
            number: "T-PROTECTION-DP",
            name: "Protection read",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-PROTECTION-TAMER",
            name: "Protection source",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let cards = crate::card_registry();
        let registry = Registry::new(vec![&BASE, &TAMER, cards.get("ST1-03").unwrap()]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0].battle = vec![
            Instance::new(80, vec!["ST1-03".into(), BASE.number.into()]),
            Instance::new(81, vec![TAMER.number.into()]),
        ];
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Ok(CardNumber::new(6000))
        );
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Tamer)),
            crate::DurationData::ThisTurn,
            Some(EffectProvenance {
                granter: 0,
                source_iid: Some(81),
                source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
            }),
        ));
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            assert_eq!(
                query_board(snapshot, 0, |board| board.dp(&registry, 80)),
                Ok(CardNumber::new(6000))
            );
            assert!(crate::player_view(snapshot, 0, &registry).is_err());
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
        let self_source = EffectProvenance {
            granter: 0,
            source_iid: Some(80),
            source_types: EffectTypeSet::classify(CardType::Digimon, SourceStanding::OnField),
        };
        let tamer_source = EffectProvenance {
            granter: 0,
            source_iid: Some(81),
            source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
        };
        for viewer in [0, 1] {
            assert_eq!(
                query_board(&game, viewer, |board| board.effect_is_dormant(
                    &registry,
                    80,
                    self_source
                )),
                Ok(false)
            );
            assert_eq!(
                query_board(&game, viewer, |board| board.effect_is_dormant(
                    &registry,
                    80,
                    tamer_source
                )),
                Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
            );
        }
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::Dp(1000),
            crate::DurationData::ThisTurn,
            Some(tamer_source),
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
    }

    #[test]
    fn persistent_dependency_dp_projection_preserves_cancelled_cycle_contributions() {
        static BASE: CardDef = CardDef {
            number: "T-CANCELLED-CYCLE-DP",
            name: "Cancelled cycle DP",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-CANCELLED-CYCLE-TAMER",
            name: "Cancelled cycle source",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        static READER: CardDef = CardDef {
            number: "T-CANCELLED-CYCLE-READER",
            name: "Cancelled cycle reader",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |ctx| {
                        ctx.dp(&ctx.game.test_reference(80)).equal_to(6000)
                            && ctx.game.runtime().has_dp(ctx.registry, 80)
                            && ctx
                                .game
                                .live_top(ctx.registry, &ctx.game.test_reference(80))
                                .is_some_and(|card| card.dp().equal_to(6000))
                    },
                    grants: &[Modifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        let cards = crate::card_registry();
        let registry = Registry::new(vec![&BASE, &TAMER, &READER, cards.get("ST1-03").unwrap()]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0].battle = vec![
            Instance::new(80, vec!["ST1-03".into(), BASE.number.into()]),
            Instance::new(81, vec![TAMER.number.into()]),
            Instance::new(82, vec![READER.number.into()]),
        ];
        let source = Some(EffectProvenance {
            granter: 0,
            source_iid: Some(81),
            source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
        });
        for kind in [
            BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Tamer)),
            BuffKind::Dp(1000),
            BuffKind::Dp(-1000),
        ] {
            game.players[0].battle[0].buffs.push(Buff::from_effect(
                kind,
                crate::DurationData::ThisTurn,
                source,
            ));
        }
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                    Ok(CardNumber::new(6000))
                );
                assert!(crate::player_view(snapshot, viewer, &registry).is_err());
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 82)),
                    Ok(CardNumber::new(6000))
                );
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
        game.players[0].battle[0]
            .buffs
            .retain(|buff| !matches!(buff.kind, BuffKind::Dp(-1000)));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 82)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 82 })
        );
    }

    #[test]
    fn persistent_dependency_dp_projection_preserves_missing_dp_and_zero() {
        static NODP: CardDef = CardDef {
            number: "T-CYCLE-NODP",
            name: "Cycle without DP",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&NODP]);
        let source = Some(EffectProvenance {
            granter: 0,
            source_iid: Some(81),
            source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
        });
        let mut game = Game::new();
        let mut target = Instance::new(80, vec![NODP.number.into()]);
        for kind in [
            BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Tamer)),
            BuffKind::Dp(1000),
        ] {
            target.buffs.push(Buff::from_effect(
                kind,
                crate::DurationData::ThisTurn,
                source,
            ));
        }
        game.players[0].battle.push(target);
        for viewer in [0, 1] {
            assert_eq!(
                query_board(&game, viewer, |board| board.dp(&registry, 80)).map(|dp| dp.raw()),
                Ok(None)
            );
            assert_eq!(
                query_board(&game, viewer, |board| board.has_dp(&registry, 80)),
                Ok(false)
            );
        }
        game.players[0].battle[0]
            .buffs
            .retain(|buff| !matches!(buff.kind, BuffKind::Dp(_)));
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::TreatTamerAsDigimon { dp: 0 },
            crate::DurationData::ThisTurn,
            None,
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Ok(CardNumber::new(0))
        );
        game.players[0].battle[0].buffs.pop();
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::TreatTamerAsDigimon { dp: 0 },
            crate::DurationData::ThisTurn,
            source,
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(
            query_board(&game, 0, |board| board.has_dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
    }

    #[test]
    fn persistent_dependency_dp_projection_uses_ranked_base_and_floor() {
        let source = Some(EffectProvenance {
            granter: 0,
            source_iid: Some(81),
            source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
        });
        let immunity = Modifier::Immune(Immunity::OtherEffectsOfType(CardType::Tamer));
        let mut earlier = Modifier::base_dp(7000);
        earlier.stamp_persistent_at(1);
        let mut later = Modifier::base_dp(6000);
        later.stamp_persistent_at(2);
        let mut cycle = ProtectionCycle {
            candidates: vec![(immunity, source)],
            anchor: vec![immunity],
            iid: 80,
            owner: 0,
            attacking: false,
            printed_progress: false,
            raw_modifiers: vec![immunity, Modifier::base_dp(1000), earlier, later],
            ranges: vec![(0, 1, source), (1, 2, source)],
        };
        assert_eq!(cycle.dp(Some(5000)), Some(Ok(Some(6000))));
        cycle.raw_modifiers.pop();
        assert_eq!(cycle.dp(Some(5000)), Some(Ok(Some(7000))));
        cycle.raw_modifiers.pop();
        assert_eq!(cycle.dp(Some(5000)), None);
        cycle.raw_modifiers = vec![immunity, Modifier::Dp(-1000), Modifier::MinDp(6000)];
        assert_eq!(cycle.dp(Some(5000)), Some(Ok(Some(6000))));
        cycle.raw_modifiers[1] = Modifier::Dp(2000);
        assert_eq!(cycle.dp(Some(5000)), None);
    }

    #[test]
    fn persistent_dependency_dp_projection_rejects_unrepresentable_cycle_values() {
        static BASE: CardDef = CardDef {
            number: "T-OVERFLOW-CYCLE-DP",
            name: "Overflow cycle DP",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE]);
        let source = Some(EffectProvenance {
            granter: 0,
            source_iid: Some(81),
            source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
        });
        let mut game = Game::new();
        let mut target = Instance::new(80, vec![BASE.number.into()]);
        for kind in [
            BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Tamer)),
            BuffKind::Dp(i32::MAX),
        ] {
            target.buffs.push(Buff::from_effect(
                kind,
                crate::DurationData::ThisTurn,
                source,
            ));
        }
        game.players[0].battle.push(target);
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        for (deltas, expected) in [
            (
                vec![i32::MAX, i32::MAX],
                Err(EngineFault::PersistentReadDidNotSettle { iid: 80 }),
            ),
            (
                vec![i32::MIN, i32::MIN],
                Err(EngineFault::PersistentReadDidNotSettle { iid: 80 }),
            ),
            (
                vec![i32::MAX, i32::MAX, -i32::MAX, -i32::MAX],
                Ok(CardNumber::new(5000)),
            ),
        ] {
            game.players[0].battle[0]
                .buffs
                .retain(|buff| !matches!(buff.kind, BuffKind::Dp(_)));
            for delta in deltas {
                game.players[0].battle[0].buffs.push(Buff::from_effect(
                    BuffKind::Dp(delta),
                    crate::DurationData::ThisTurn,
                    source,
                ));
            }
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(&game, viewer, |board| board.dp(&registry, 80)),
                    expected
                );
            }
        }
    }

    #[test]
    fn persistent_dependency_dp_arithmetic_preserves_wide_cancellation_and_floor() {
        assert_eq!(
            effective_dp_from(
                Some(5000),
                &[Modifier::Dp(i32::MAX), Modifier::Dp(i32::MAX)]
            ),
            Err(())
        );
        assert_eq!(
            effective_dp_from(
                Some(5000),
                &[Modifier::Dp(i32::MIN), Modifier::Dp(i32::MIN)]
            ),
            Ok(0)
        );
        assert_eq!(
            effective_dp_from(
                Some(5000),
                &[
                    Modifier::Dp(i32::MAX),
                    Modifier::Dp(i32::MAX),
                    Modifier::Dp(-i32::MAX),
                    Modifier::Dp(-i32::MAX),
                ]
            ),
            Ok(5000)
        );
        assert_eq!(
            effective_dp_from(
                Some(5000),
                &[
                    Modifier::Dp(i32::MIN),
                    Modifier::Dp(i32::MIN),
                    Modifier::MinDp(6000),
                ]
            ),
            Ok(6000)
        );
        assert_eq!(
            dp_from(None, &[Modifier::Dp(i32::MAX), Modifier::Dp(i32::MAX)]),
            Ok(None)
        );
        assert_eq!(counted_delta(i32::MAX, 1), Ok(i32::MAX));
        assert_eq!(counted_delta(i32::MAX, 2), Err(()));
        assert_eq!(counted_delta(-i32::MAX, 2), Err(()));
    }

    #[test]
    fn persistent_dependency_counted_range_waits_for_finite_input() {
        static BASE: CardDef = CardDef {
            number: "T-COUNTED-FINITE-BASE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static BOOST: CardDef = CardDef {
            number: "T-COUNTED-FINITE-BOOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        static TARGET: CardDef =
            CardDef {
                number: "T-COUNTED-FINITE-TARGET",
                card_type: CardType::Digimon,
                colors: &[Color::Red],
                dp: CardNumber::new(5000),
                persistent: &[Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Counted {
                        count: |ctx| {
                            Some(ctx.count_matching(
                                crate::InstanceFilter::opponent_digimon().max_dp(5000),
                            ))
                        },
                        grants: &[
                            CountedModifier::Dp(1_073_741_824),
                            CountedModifier::SecurityAttack(1_073_741_824),
                            CountedModifier::Keyword {
                                minimum: 1,
                                property: Property::Reboot,
                            },
                        ],
                    },
                }],
                ..CardDef::EMPTY
            };
        let registry = Registry::new(vec![&BASE, &BOOST, &TARGET]);
        for boosted in [true, false] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(80, vec![TARGET.number.into()]));
            game.players[1].battle = vec![
                Instance::new(
                    81,
                    vec![if boosted { BOOST.number } else { BASE.number }.into()],
                ),
                Instance::new(82, vec![BASE.number.into()]),
            ];
            let before = serde_json::to_value(&game).unwrap();
            let restored: Game = serde_json::from_value(before.clone()).unwrap();
            for snapshot in [&game, &restored] {
                for viewer in [0, 1] {
                    let fault = EngineFault::PersistentReadDidNotSettle { iid: 80 };
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board.dp(&registry, 80))
                            .map(|value| value.raw()),
                        if boosted {
                            Ok(Some(1_073_746_824))
                        } else {
                            Err(fault)
                        }
                    );
                    assert_eq!(
                        query_board(snapshot, viewer, |board| security_attack_check_count(
                            board, &registry, 80
                        )),
                        if boosted {
                            Ok(1_073_741_825)
                        } else {
                            Err(fault)
                        }
                    );
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board.has_keyword(
                            &registry,
                            80,
                            Property::Reboot
                        )),
                        Ok(true)
                    );
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board
                            .effective_colors(&registry, 80)),
                        Ok(vec![Color::Red])
                    );
                    assert_eq!(
                        crate::player_view(snapshot, viewer, &registry).is_ok(),
                        boosted
                    );
                }
                assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
            }
        }
    }

    #[test]
    fn persistent_dependency_dp_counted_overflow_faults_only_needed_information() {
        static BASE: CardDef = CardDef {
            number: "T-COUNTED-OVERFLOW-BASE",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static SOURCE: CardDef = CardDef {
            number: "T-COUNTED-OVERFLOW-SOURCE",
            card_type: CardType::Tamer,
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| Some(ctx.security_count(ctx.controller)),
                    grants: &[CountedModifier::Dp(i32::MAX)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &SOURCE]);
        for count in [1, 2] {
            let mut game = Game::new();
            game.players[0].battle = vec![
                Instance::new(80, vec![BASE.number.into()]),
                Instance::new(81, vec![SOURCE.number.into()]),
            ];
            game.players[0].security = vec![SecCard::down(BASE.number.into()); count];
            let before = serde_json::to_value(&game).unwrap();
            let restored: Game = serde_json::from_value(before.clone()).unwrap();
            for snapshot in [&game, &restored] {
                for viewer in [0, 1] {
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                        Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
                    );
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board
                            .effective_colors(&registry, 80)),
                        Ok(vec![Color::Red])
                    );
                    assert!(crate::player_view(snapshot, viewer, &registry).is_err());
                    if count == 2 {
                        assert_eq!(
                            query_board(snapshot, viewer, |board| board.modifiers(&registry, 80)),
                            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
                        );
                    }
                }
                assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
            }
        }
    }

    #[test]
    fn persistent_dependency_counted_security_checks_preserve_wide_values() {
        static CARD: CardDef = CardDef {
            number: "T-WIDE-SECURITY-CHECKS",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for (deltas, expected) in [
            (vec![i32::MAX, i32::MAX], Ok(u32::MAX)),
            (
                vec![i32::MAX, i32::MAX, i32::MAX],
                Err(EngineFault::PersistentReadDidNotSettle { iid: 80 }),
            ),
            (vec![i32::MIN, i32::MIN], Ok(0)),
            (vec![i32::MAX, i32::MAX, -i32::MAX, -i32::MAX], Ok(1)),
        ] {
            let mut game = Game::new();
            let mut target = Instance::new(80, vec![CARD.number.into()]);
            for delta in deltas {
                target.buffs.push(Buff::rule(
                    BuffKind::Keyword(Kw::SecurityAttack(delta)),
                    crate::DurationData::ThisTurn,
                ));
            }
            game.players[0].battle.push(target);
            let before = serde_json::to_value(&game).unwrap();
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(&game, viewer, |board| security_attack_check_count(
                        board, &registry, 80
                    )),
                    expected
                );
            }
            assert_eq!(serde_json::to_value(&game).unwrap(), before);
        }
        static FLIP: CardDef = CardDef {
            number: "T-WIDE-SECURITY-FLIP",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::FlipNegativeSecurityAttack],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&FLIP]);
        let mut game = Game::new();
        let mut target = Instance::new(80, vec![FLIP.number.into()]);
        target.buffs.push(Buff::rule(
            BuffKind::Keyword(Kw::SecurityAttack(i32::MIN)),
            crate::DurationData::ThisTurn,
        ));
        game.players[0].battle.push(target);
        assert_eq!(
            query_board(&game, 0, |board| security_attack_check_count(
                board, &registry, 80
            )),
            Ok(2147483649)
        );
        assert_eq!(
            query_board(&game, 0, |board| board.has_keyword(
                &registry,
                80,
                Property::SecurityAttack(i32::MIN)
            )),
            Ok(false)
        );
    }

    #[test]
    fn persistent_dependency_no_dp_ignores_unrepresentable_delta_magnitude() {
        static TAMER: CardDef = CardDef {
            number: "T-NODP-COUNTED-MAGNITUDE",
            card_type: CardType::Tamer,
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| Some(ctx.security_count(ctx.controller)),
                    grants: &[CountedModifier::Dp(i32::MAX)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TAMER]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(80, vec![TAMER.number.into()]));
        game.players[0].security = vec![SecCard::down(TAMER.number.into()); 2];
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80))
                        .map(|dp| dp.raw()),
                    Ok(None)
                );
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.has_dp(&registry, 80)),
                    Ok(false)
                );
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.modifiers(&registry, 80)),
                    Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
                );
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
        game.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 0 },
            crate::DurationData::ThisTurn,
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        game.players[0].battle[0].buffs.clear();
        static CLOCK: CardDef = CardDef {
            number: "T-NODP-EXISTENCE-CLOCK",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::RecipientKeywordConditional {
                    condition: |ctx| {
                        !ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Reboot)
                    },
                    grants: &[Property::Reboot],
                },
            }],
            ..CardDef::EMPTY
        };
        static GRANT: CardDef = CardDef {
            number: "T-NODP-POSSIBLE-EXISTENCE",
            card_type: CardType::Digimon,
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |ctx| {
                        ctx.has_keyword(&ctx.game.test_reference(85), Property::Reboot)
                    },
                    grants: &[Modifier::treated_as_digimon(0)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TAMER, &CLOCK, &GRANT]);
        game.players[0].battle[0]
            .stack
            .insert(0, GRANT.number.into());
        game.players[0]
            .battle
            .push(Instance::new(85, vec![CLOCK.number.into()]));
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                    Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
                );
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
    }

    #[test]
    fn persistent_dependency_no_dp_preserves_mixed_keyword_sources() {
        static TAMER: CardDef = CardDef {
            number: "T-NODP-MIXED-MAGNITUDE",
            card_type: CardType::Tamer,
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| Some(ctx.security_count(ctx.controller)),
                    grants: &[
                        CountedModifier::Dp(i32::MAX),
                        CountedModifier::Keyword {
                            minimum: 1,
                            property: Property::Reboot,
                        },
                    ],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TAMER]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(80, vec![TAMER.number.into()]));
        game.players[0].security = vec![SecCard::down(TAMER.number.into()); 2];
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)).map(|dp| dp.raw()),
            Ok(None)
        );
        assert_eq!(
            query_board(&game, 0, |board| board.modifiers(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(
            query_board(&game, 0, |board| board.has_keyword(
                &registry,
                80,
                Property::Reboot
            )),
            Ok(true)
        );
        game.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(
            query_board(&game, 0, |board| board.has_keyword(
                &registry,
                80,
                Property::Reboot
            )),
            Ok(true)
        );
        static SECURITY_ERROR: CardDef = CardDef {
            number: "T-MIXED-SECURITY-MAGNITUDE-ERROR",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| Some(ctx.security_count(ctx.controller)),
                    grants: &[
                        CountedModifier::Dp(1000),
                        CountedModifier::SecurityAttackPer { amount: 1, per: 0 },
                        CountedModifier::Keyword {
                            minimum: 1,
                            property: Property::Reboot,
                        },
                    ],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SECURITY_ERROR]);
        game.players[0].battle = vec![Instance::new(80, vec![SECURITY_ERROR.number.into()])];
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Ok(CardNumber::new(7000))
        );
        assert_eq!(
            query_board(&game, 0, |board| board.has_keyword(
                &registry,
                80,
                Property::Reboot
            )),
            Ok(true)
        );
        assert_eq!(
            query_board(&game, 0, |board| board.has_keyword(
                &registry,
                80,
                Property::SecurityAttack(1)
            )),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
    }

    #[test]
    fn persistent_dependency_dp_overflow_waits_for_delayed_cancellation() {
        static TARGET: CardDef = CardDef {
            number: "T-DELAYED-DP-READER",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |ctx| ctx.dp(&ctx.game.test_reference(83)).equal_to(5000),
                    grants: &[Modifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        static SOURCE: CardDef = CardDef {
            number: "T-DELAYED-DP-SOURCE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |_| true,
                        grants: &[Modifier::Dp(i32::MAX)],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| {
                            ctx.has_keyword(&ctx.game.test_reference(84), Property::Reboot)
                        },
                        grants: &[Modifier::Dp(-i32::MAX)],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        static SEED: CardDef = CardDef {
            number: "T-DELAYED-DP-SEED",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Keyword(Property::Reboot)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TARGET, &SOURCE, &SEED]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(80, vec![TARGET.number.into()]),
            Instance::new(83, vec![SOURCE.number.into()]),
            Instance::new(84, vec![SEED.number.into()]),
        ];
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                    Ok(CardNumber::new(6000))
                );
                assert!(crate::player_view(snapshot, viewer, &registry).is_ok());
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
    }

    #[test]
    fn persistent_dependency_protection_projection_ignores_barred_reductions() {
        static BASE: CardDef = CardDef {
            number: "T-BARRED-REDUCTION",
            name: "Barred reduction",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE]);
        let mut game = Game::new();
        let mut target = Instance::new(80, vec![BASE.number.into()]);
        let tamer = Some(EffectProvenance {
            source_iid: Some(81),
            granter: 0,
            source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
        });
        let opponent = EffectProvenance {
            source_iid: Some(82),
            granter: 1,
            source_types: EffectTypeSet::classify(CardType::Digimon, SourceStanding::OnField),
        };
        for (kind, source) in [
            (
                BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Tamer)),
                tamer,
            ),
            (BuffKind::Immune(Immunity::DpReduction), tamer),
            (BuffKind::Immune(Immunity::OpponentAllEffects), None),
            (BuffKind::Dp(-1000), Some(opponent)),
        ] {
            target.buffs.push(Buff::from_effect(
                kind,
                crate::DurationData::ThisTurn,
                source,
            ));
        }
        game.players[0].battle.push(target);
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                    Ok(CardNumber::new(5000))
                );
                assert_eq!(
                    query_board(snapshot, viewer, |board| board
                        .effect_is_dormant(&registry, 80, opponent)),
                    Ok(true)
                );
                assert!(crate::player_view(snapshot, viewer, &registry).is_err());
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
        game.players[0].battle[0].buffs.retain(|buff| {
            !matches!(
                buff.kind,
                BuffKind::Immune(Immunity::OpponentAllEffects | Immunity::DpReduction)
            )
        });
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
            crate::DurationData::ThisTurn,
            tamer,
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        game.players[0].battle[0]
            .buffs
            .retain(|buff| !matches!(buff.kind, BuffKind::Dp(_)));
        let own_source = EffectProvenance {
            granter: 0,
            ..opponent
        };
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::Dp(-1000),
            crate::DurationData::ThisTurn,
            Some(own_source),
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Ok(CardNumber::new(4000))
        );
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::Dp(2000),
            crate::DurationData::ThisTurn,
            Some(own_source),
        ));
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Ok(CardNumber::new(6000))
        );
    }

    #[test]
    fn persistent_dependency_protection_projection_waits_for_outer_conditions() {
        static BASE: CardDef = CardDef {
            number: "T-TEMPORARY-PROTECTION",
            name: "Temporary protection",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static STABLE: CardDef = CardDef {
            number: "T-PROTECTION-SUPPORT",
            name: "Settling protection support",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-TEMPORARY-TAMER",
            name: "Temporary tamer",
            card_type: CardType::Tamer,
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::YourInstanceMatching(|card, _| {
                        card.printed_number_is_any(&[BASE.number])
                    }),
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |_| true,
                        grants: &[Modifier::Dp(1000)],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::YourInstanceMatching(|card, _| {
                        card.printed_number_is_any(&[BASE.number])
                    }),
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| ctx.dp(&ctx.game.test_reference(82)).at_most(5999),
                        grants: &[Modifier::Immune(Immunity::OtherEffectsOfType(
                            CardType::Tamer,
                        ))],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &STABLE, &TAMER]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(80, vec![BASE.number.into()]),
            Instance::new(81, vec![TAMER.number.into()]),
            Instance::new(82, vec![STABLE.number.into()]),
        ];
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                    Ok(CardNumber::new(6000))
                );
                assert!(crate::player_view(snapshot, viewer, &registry).is_ok());
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
    }

    #[test]
    fn persistent_dependency_protection_projection_keeps_mixed_keywords_readable() {
        static BASE: CardDef = CardDef {
            number: "T-MIXED-BASE",
            name: "Mixed base",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static MIXED: CardDef = CardDef {
            number: "T-MIXED-PERSISTENT",
            name: "Mixed persistent",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Dp(-1000), Modifier::Keyword(Property::Blocker)],
                },
            }],
            ..CardDef::EMPTY
        };
        static COUNTED: CardDef = CardDef {
            number: "T-MIXED-COUNTED",
            name: "Mixed counted",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| {
                        Some(ctx.count_under(ctx.self_iid.as_ref().unwrap(), |_, _| {
                            ctx.dp(&ctx.game.test_reference(82)).at_least(6000)
                        }))
                    },
                    grants: &[
                        CountedModifier::Dp(-1000),
                        CountedModifier::Keyword {
                            property: Property::Blocker,
                            minimum: 0,
                        },
                    ],
                },
            }],
            ..CardDef::EMPTY
        };
        static SUPPORT: CardDef = CardDef {
            number: "T-MIXED-SUPPORT",
            name: "Mixed support",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &MIXED, &COUNTED, &SUPPORT]);
        for owner in [0, 1] {
            for form in 0..4 {
                let mut game = Game::new();
                game.turn = owner;
                let card = match form {
                    0 => &MIXED,
                    3 => &COUNTED,
                    _ => &BASE,
                };
                let mut target = Instance::new(80, vec![BASE.number.into(), card.number.into()]);
                let tamer = Some(EffectProvenance {
                    source_iid: Some(81),
                    granter: owner,
                    source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
                });
                let own = Some(EffectProvenance {
                    source_iid: Some(80),
                    granter: owner,
                    source_types: EffectTypeSet::classify(
                        CardType::Digimon,
                        SourceStanding::OnField,
                    ),
                });
                for immunity in [
                    Immunity::OtherEffectsOfType(CardType::Tamer),
                    Immunity::DpReduction,
                ] {
                    target.buffs.push(Buff::from_effect(
                        BuffKind::Immune(immunity),
                        crate::DurationData::ThisTurn,
                        tamer,
                    ));
                }
                if form == 2 {
                    target.buffs.push(Buff::from_effect(
                        BuffKind::Dp(-1000),
                        crate::DurationData::ThisTurn,
                        own,
                    ));
                    target.buffs.push(Buff::from_effect(
                        BuffKind::Keyword(crate::Kw::Blocker),
                        crate::DurationData::ThisTurn,
                        own,
                    ));
                }
                game.players[owner].battle =
                    vec![target, Instance::new(82, vec![SUPPORT.number.into()])];
                if form == 1 {
                    game.timed_auras.push(TimedAura {
                        display_origin: None,
                        recipient: None,
                        suspended: None,
                        dp_source: None,
                        id: 0,
                        controller: owner,
                        dp: -1000,
                        play_cost: 0,
                        digimon_only: false,
                        keyword: Some(crate::Kw::Blocker),
                        requires_keyword: None,
                        attack_unsuspended_scope: None,
                        restriction: None,
                        immunity: None,
                        max_play_cost: None,
                        max_digivolution_cards: None,
                        min_level: None,
                        max_level: None,
                        required_trait: None,
                        effect: None,
                        side: AuraSide::Own,
                        provenance: own,
                        until: crate::DurationData::ThisTurn,
                    });
                }
                let before = serde_json::to_value(&game).unwrap();
                let restored: Game = serde_json::from_value(before.clone()).unwrap();
                for snapshot in [&game, &restored] {
                    for viewer in [0, 1] {
                        assert_eq!(
                            query_board(snapshot, viewer, |board| board.has_keyword(
                                &registry,
                                80,
                                Property::Blocker
                            )),
                            Ok(true),
                            "form {form}"
                        );
                        assert_eq!(
                            query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 }),
                            "form {form}"
                        );
                        assert!(crate::player_view(snapshot, viewer, &registry).is_err());
                    }
                    assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
                }
                game.players[owner].battle[0]
                    .buffs
                    .retain(|buff| buff.kind != BuffKind::Immune(Immunity::DpReduction));
                assert_eq!(
                    query_board(&game, owner, |board| board.dp(&registry, 80)),
                    Ok(CardNumber::new(4000)),
                    "form {form}"
                );
                assert_eq!(
                    query_board(&game, owner, |board| board.has_keyword(
                        &registry,
                        80,
                        Property::Blocker
                    )),
                    Ok(true)
                );
            }
        }
    }

    #[test]
    fn persistent_dependency_protection_projection_checks_each_cycle_phase() {
        let tamer_source = EffectProvenance {
            source_iid: Some(81),
            granter: 0,
            source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
        };
        let digimon_source = EffectProvenance {
            source_iid: Some(82),
            granter: 0,
            source_types: EffectTypeSet::classify(CardType::Digimon, SourceStanding::OnField),
        };
        let a = Modifier::Immune(Immunity::OtherEffectsOfType(CardType::Tamer));
        let b = Modifier::Immune(Immunity::OtherEffectsOfType(CardType::Digimon));
        // Two individually self-barred kinds alternate; this checks the cycle proof itself.
        let cycle = ProtectionCycle {
            candidates: vec![(a, Some(tamer_source)), (b, Some(digimon_source))],
            anchor: vec![a],
            iid: 80,
            owner: 0,
            attacking: false,
            printed_progress: false,
            raw_modifiers: Vec::new(),
            ranges: Vec::new(),
        };
        assert_eq!(cycle.next(&[a]), vec![b]);
        assert_eq!(cycle.next(&[b]), vec![a]);
        let read = ProtectionRead {
            iid: 80,
            owner: 0,
            source: Some(tamer_source),
            attacking: false,
            printed_progress: false,
            negative_dp: false,
        };
        assert_eq!(cycle.answer(read), None);
        let dual = EffectProvenance {
            source_types: tamer_source.source_types.with(EffectType::Digimon),
            ..tamer_source
        };
        assert_eq!(
            cycle.answer(ProtectionRead {
                source: Some(dual),
                ..read
            }),
            Some(true)
        );
        assert_eq!(
            cycle.answer(ProtectionRead {
                source: Some(EffectProvenance {
                    source_iid: Some(80),
                    ..dual
                }),
                ..read
            }),
            Some(false)
        );
    }

    #[test]
    fn persistent_dependency_protection_projection_retains_input_feedback() {
        let memo = FoldMemo {
            previous: Some(Vec::new()),
            ..FoldMemo::default()
        };
        let budget = ReadBudget {
            memo: Some(&memo),
            ..ReadBudget::FULL
        };
        let read = ProtectionRead {
            iid: 80,
            owner: 0,
            source: None,
            attacking: false,
            printed_progress: false,
            negative_dp: true,
        };
        let protection = Modifier::Immune(Immunity::DpReduction);
        budget
            .producing(80, vec![ReadInformation::Dp], false)
            .gate(80, read);
        budget
            .producing(80, modifier_information(protection), true)
            .gate(80, read);
        // The open producer participates through the same input-only edge as the closure.
        budget
            .producing(80, modifier_information(protection), true)
            .observe(80, ReadInformation::Dp);
        let required = memo.required_reads(80, ReadInformation::Dp, &[]);
        assert!(required.contains(&(80, ReadInformation::ProtectionInputs(read))));
        assert!(memo.has_feedback(
            &required,
            &[(80, ReadInformation::ProtectionInputs(read))],
            &[]
        ));
        assert!(!memo.finite_outputs(&required));
    }

    #[test]
    fn persistent_dependency_protection_projection_ignores_inactive_real_tamers() {
        static BASE: CardDef = CardDef {
            number: "T-INACTIVE-TAMER-TARGET",
            name: "Inactive tamer target",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let cards = crate::card_registry();
        let registry = Registry::new(vec![
            &BASE,
            cards.get("BT4-094").unwrap(),
            cards.get("BT1-085").unwrap(),
        ]);
        for card in ["BT4-094", "BT1-085"] {
            let mut game = Game::new();
            game.players[0].battle = vec![
                Instance::new(80, vec![BASE.number.into()]),
                Instance::new(81, vec![card.into()]),
            ];
            game.players[0].security = vec![SecCard::down(BASE.number.into()); 5];
            game.players[0].battle[0].buffs.push(Buff::from_effect(
                BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Tamer)),
                crate::DurationData::ThisTurn,
                Some(EffectProvenance {
                    granter: 0,
                    source_iid: Some(81),
                    source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
                }),
            ));
            let before = serde_json::to_value(&game).unwrap();
            let restored: Game = serde_json::from_value(before.clone()).unwrap();
            for snapshot in [&game, &restored] {
                for viewer in [0, 1] {
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                        Ok(CardNumber::new(5000)),
                        "{card}"
                    );
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board
                            .has_security_attack(&registry, 80)),
                        Ok(false),
                        "{card}"
                    );
                    assert!(crate::player_view(snapshot, viewer, &registry).is_err());
                }
                assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
            }
            if card == "BT4-094" {
                game.players[0].security.truncate(3);
                assert_eq!(
                    query_board(&game, 0, |board| board.dp(&registry, 80)),
                    Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
                );
            } else {
                game.players[0].battle[0]
                    .stack
                    .splice(0..0, vec![BASE.number.into(); 4]);
                assert_eq!(
                    query_board(&game, 0, |board| board.has_security_attack(&registry, 80)),
                    Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
                );
            }
        }
    }

    #[test]
    fn persistent_dependency_protection_projection_ignores_zero_negative_counts() {
        static CARD: CardDef = CardDef {
            number: "T-ZERO-NEGATIVE-COUNT",
            name: "Zero negative count",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::RecipientCountedDp {
                    count: |ctx| Some(ctx.digivolution_count(ctx.self_iid.as_ref().unwrap())),
                    amount: -1000,
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        let mut target = Instance::new(80, vec![CARD.number.into()]);
        for immunity in [
            Immunity::OtherEffectsOfType(CardType::Tamer),
            Immunity::DpReduction,
        ] {
            target.buffs.push(Buff::from_effect(
                BuffKind::Immune(immunity),
                crate::DurationData::ThisTurn,
                Some(EffectProvenance {
                    source_iid: Some(81),
                    granter: 0,
                    source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
                }),
            ));
        }
        game.players[0].battle.push(target);
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            assert_eq!(
                query_board(snapshot, 0, |board| board.dp(&registry, 80)),
                Ok(CardNumber::new(5000))
            );
            assert!(crate::player_view(snapshot, 0, &registry).is_err());
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
        game.players[0].battle[0]
            .stack
            .insert(0, CARD.number.into());
        assert_eq!(
            query_board(&game, 0, |board| board.dp(&registry, 80)),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
    }

    #[test]
    fn persistent_dependency_protection_projection_separates_zero_presence_from_dp() {
        static BASE: CardDef = CardDef {
            number: "T-ZERO-PRESENCE",
            name: "Zero presence",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-ZERO-TAMER",
            name: "Zero tamer",
            card_type: CardType::Tamer,
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::Counted {
                    count: |ctx| Some(ctx.security_count(ctx.controller)),
                    grants: &[CountedModifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &TAMER]);
        for from_tamer in [false, true] {
            let mut game = Game::new();
            let tamer = Some(EffectProvenance {
                source_iid: Some(81),
                granter: 0,
                source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OnField),
            });
            let mut target = Instance::new(80, vec![BASE.number.into()]);
            target.buffs.push(Buff::from_effect(
                BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Tamer)),
                crate::DurationData::ThisTurn,
                tamer,
            ));
            if !from_tamer {
                target.buffs.push(Buff::from_effect(
                    BuffKind::Dp(0),
                    crate::DurationData::ThisTurn,
                    tamer,
                ));
            }
            game.players[0].battle.push(target);
            if from_tamer {
                game.players[0]
                    .battle
                    .push(Instance::new(81, vec![TAMER.number.into()]));
            }
            let before = serde_json::to_value(&game).unwrap();
            let restored: Game = serde_json::from_value(before.clone()).unwrap();
            for snapshot in [&game, &restored] {
                for viewer in [0, 1] {
                    assert_eq!(
                        query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                        Ok(CardNumber::new(5000))
                    );
                    assert!(crate::player_view(snapshot, viewer, &registry).is_err());
                }
                assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
            }
        }
    }

    #[test]
    fn persistent_dependency_protection_projection_rejects_unknown_cycle_phases() {
        static BASE: CardDef = CardDef {
            number: "T-UNKNOWN-CYCLE-TARGET",
            name: "Unknown cycle target",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static CLOCK: CardDef = CardDef {
            number: "T-UNKNOWN-CYCLE-CLOCK",
            name: "Unknown cycle clock",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::RecipientKeywordConditional {
                    condition: |ctx| {
                        !ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Jamming)
                    },
                    grants: &[Property::Jamming],
                },
            }],
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-UNKNOWN-CYCLE-TAMER",
            name: "Unknown cycle tamer",
            card_type: CardType::Tamer,
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::OpponentInstanceMatching(|card, _| {
                        card.printed_number_is_any(&[BASE.number])
                    }),
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |_| true,
                        grants: &[Modifier::Dp(1000)],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::OpponentInstanceMatching(|card, _| {
                        card.printed_number_is_any(&[BASE.number])
                    }),
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| {
                            ctx.has_keyword(&ctx.game.test_reference(82), Property::Jamming)
                        },
                        grants: &[Modifier::Immune(Immunity::OpponentAllEffects)],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let cards = crate::card_registry();
        let registry = Registry::new(vec![&BASE, &CLOCK, &TAMER, cards.get("ST1-03").unwrap()]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0].battle = vec![
            Instance::new(80, vec!["ST1-03".into(), BASE.number.into()]),
            Instance::new(82, vec![CLOCK.number.into()]),
        ];
        game.players[1]
            .battle
            .push(Instance::new(81, vec![TAMER.number.into()]));
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                    Err(EngineFault::PersistentReadDidNotSettle { iid: 80 }),
                );
                assert_eq!(
                    query_board(snapshot, viewer, |board| board
                        .effective_colors(&registry, 80)),
                    Ok(vec![Color::Red]),
                );
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
        static SEED: CardDef = CardDef {
            number: "T-UNKNOWN-TRANSIENT-SEED",
            name: "Transient seed",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Keyword(Property::Reboot)],
                },
            }],
            ..CardDef::EMPTY
        };
        static SUPPORT: CardDef = CardDef {
            number: "T-UNKNOWN-TRANSIENT-SUPPORT",
            name: "Transient support",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |ctx| {
                        ctx.has_keyword(&ctx.game.test_reference(84), Property::Reboot)
                    },
                    grants: &[Modifier::Dp(1000)],
                },
            }],
            ..CardDef::EMPTY
        };
        static TRANSIENT: CardDef = CardDef {
            number: "T-UNKNOWN-TRANSIENT-TAMER",
            name: "Transient tamer",
            card_type: CardType::Tamer,
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::OpponentInstanceMatching(|card, _| {
                        card.printed_number_is_any(&[BASE.number])
                    }),
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |_| true,
                        grants: &[Modifier::Dp(1000)],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::OpponentInstanceMatching(|card, _| {
                        card.printed_number_is_any(&[BASE.number])
                    }),
                    turn: TurnScope::Always,
                    apply: PersistentApply::Conditional {
                        condition: |ctx| {
                            let jamming =
                                ctx.has_keyword(&ctx.game.test_reference(82), Property::Jamming);
                            let unsupported = ctx.dp(&ctx.game.test_reference(83)).at_most(5999);
                            jamming && unsupported
                        },
                        grants: &[Modifier::Immune(Immunity::OpponentAllEffects)],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![
            &BASE,
            &CLOCK,
            &TRANSIENT,
            &SUPPORT,
            &SEED,
            cards.get("ST1-03").unwrap(),
        ]);
        game = Game::new();
        game.players[0].battle = vec![
            Instance::new(80, vec!["ST1-03".into(), BASE.number.into()]),
            Instance::new(82, vec![CLOCK.number.into()]),
            Instance::new(83, vec![SUPPORT.number.into()]),
            Instance::new(84, vec![SEED.number.into()]),
        ];
        game.players[1]
            .battle
            .push(Instance::new(81, vec![TRANSIENT.number.into()]));
        let before = serde_json::to_value(&game).unwrap();
        let restored: Game = serde_json::from_value(before.clone()).unwrap();
        for snapshot in [&game, &restored] {
            for viewer in [0, 1] {
                assert_eq!(
                    query_board(snapshot, viewer, |board| board.dp(&registry, 80)),
                    Ok(CardNumber::new(7000))
                );
            }
            assert_eq!(serde_json::to_value(snapshot).unwrap(), before);
        }
    }

    #[test]
    fn persistent_dependency_fifty_round_converging_feedback_settles() {
        static CARD: CardDef = CardDef {
            number: "T545-CONVERGE",
            name: "Converging feedback",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordReader(|ctx| {
                    let dp = ctx.dp(ctx.self_iid.as_ref().unwrap()).raw().unwrap_or(0);
                    vec![NonKeywordModifier::Dp(
                        dp.saturating_sub(5000).saturating_add(100).min(5000),
                    )]
                }),
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        let before = serde_json::to_value(&game).unwrap();
        let failure = Cell::new(None);
        let board = crate::Board::full(&game, 0).with_read_fault(Some(&failure));
        for _ in 0..3 {
            assert_eq!(board.dp(&registry, 1).raw(), Some(10000));
        }
        assert!(failure.get().is_none());
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
    }

    #[test]
    fn persistent_dependency_unrelated_information_on_same_instance_stays_readable() {
        static CARD: CardDef = CardDef {
            number: "T545-PARTIAL",
            name: "Readable name",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 4000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordReader(|ctx| {
                        if ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                            vec![NonKeywordModifier::Dp(-2000)]
                        } else {
                            vec![]
                        }
                    }),
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        let failure = Cell::new(None);
        let board = crate::Board::full(&game, 0).with_read_fault(Some(&failure));
        assert!(board.name_is(&registry, 1, "Readable name"));
        assert_eq!(board.effective_colors(&registry, 1), vec![Color::Red]);
        assert!(!board.has_keyword(&registry, 1, Property::Rush));
        assert!(failure.get().is_none());
        let _ = board.dp(&registry, 1);
        assert_eq!(
            failure.get(),
            Some(EngineFault::PersistentReadDidNotSettle { iid: 1 })
        );
    }

    #[test]
    fn persistent_dependency_unstable_action_discards_draw_and_question() {
        static OSC: CardDef = CardDef {
            number: "T545-FAULT-OSC",
            name: "Oscillator",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 4000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordReader(|ctx| {
                        if ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                            vec![NonKeywordModifier::Dp(-2000)]
                        } else {
                            vec![]
                        }
                    }),
                },
            ],
            ..CardDef::EMPTY
        };
        static USER: CardDef = CardDef {
            number: "T545-FAULT-USER",
            name: "Querying effect",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    active_at: EffectLocation::Top,
                    turn: TurnScope::Unmarked,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Draw { player: 0, n: 1 }],
                            |ctx, _| {
                                let _ = ctx.dp(&ctx.game.test_reference(1));
                                ctx.pick_yesno_prompt(&crate::decision::prompt::catalog::engine_sim_shared::PROBE_EFFECT)?;
                                Ok(crate::OutcomeData::Nothing)
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OSC, &USER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.players[0].battle = vec![
            Instance::new(1, vec![OSC.number.into()]),
            Instance::new(2, vec![USER.number.into()]),
        ];
        game.players[0].deck = vec![USER.number.into(); 3];
        let mut engine = Engine::new(game, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        let result = engine.act(Action::ActivateMain { iid: 2 });
        assert!(matches!(result, StepResult::Failed(_)), "{result:?}");
        assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
        assert_eq!(serde_json::to_value(engine.game()).unwrap(), before);
        assert!(engine.decision().is_none());
        assert!(engine.events().is_empty());
        assert!(engine.committed().winner().is_none());
        let restored = Engine::restore(engine.snapshot(), &registry);
        assert_eq!(serde_json::to_value(restored.committed()).unwrap(), before);
        assert!(restored.decision().is_none());
    }

    fn dependency_test_attack(attacker: Iid) -> crate::AttackState {
        crate::AttackStateData {
            attack_id: 1,
            attacker,
            target: crate::AttackTargetData::Player,
            attacker_card: None,
            target_card: None,
            declared_target: Some(crate::AttackTargetData::Player),
            declared_target_card: None,
            ended: false,
            piercing_pending: false,
            by_execute: false,
        }
    }

    fn dependency_test_fold(
        game: &Game,
        registry: &Registry,
        iid: Iid,
        information: ReadInformation,
    ) -> (Vec<Modifier>, FoldMemo) {
        let memo = FoldMemo {
            previous: Some(vec![MemoEntry {
                iid,
                depth: ReadDepth::FULL,
                printed_dp: FieldCard::at(game, registry, iid)
                    .and_then(|card| card.printed_dp().raw()),
                mods: Rc::new(collect_modifiers_at(
                    game,
                    registry,
                    iid,
                    ReadBudget::at(ReadDepth::STATIC),
                )),
                protection_cycle: None,
            }]),
            ..FoldMemo::default()
        };
        let out = collect_modifiers_fold(
            game,
            registry,
            iid,
            ReadBudget {
                memo: Some(&memo),
                information,
                convergent: false,
                ..ReadBudget::FULL
            },
            None,
        );
        (out, memo)
    }

    #[test]
    fn persistent_dependency_dp_floor_records_feedback() {
        static SOURCE: CardDef = CardDef {
            number: "T545-FLOOR-S",
            name: "Floor source",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourOther,
                turn: TurnScope::Always,
                apply: PersistentApply::SourceDpThresholdGrant {
                    grants: &[Modifier::MinDp(6000)],
                },
            }],
            ..CardDef::EMPTY
        };
        static TARGET: CardDef = CardDef {
            number: "T545-FLOOR-R",
            name: "Floor target",
            card_type: CardType::Digimon,
            dp: CardNumber::new(4000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &TARGET]);
        let mut game = Game::new();
        game.players[0].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![TARGET.number.into()]),
        ];
        let (out, memo) = dependency_test_fold(&game, &registry, 2, ReadInformation::Dp);
        assert!(out.contains(&Modifier::MinDp(6000)));
        let required = memo.required_reads(2, ReadInformation::Dp, &[]);
        assert!(required.contains(&(1, ReadInformation::Dp)));
        assert!(
            memo.has_feedback(&required, &required, &[]),
            "a conditional DP floor reads the DP it changes"
        );
    }

    #[test]
    fn persistent_dependency_collision_records_protection() {
        static DEFENDER: CardDef = CardDef {
            number: "T545-COLL-D",
            name: "Collision defender",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordReader(|ctx| {
                    if ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                        vec![NonKeywordModifier::Immune(Immunity::OpponentAllEffects)]
                    } else {
                        vec![]
                    }
                }),
            }],
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T545-COLL-A",
            name: "Collision attacker",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            properties: &[Property::Collision],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&DEFENDER, &ATTACKER]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec![DEFENDER.number.into()])];
        game.players[1].battle = vec![Instance::new(2, vec![ATTACKER.number.into()])];
        game.current_attack = Some(dependency_test_attack(2));
        let (out, memo) = dependency_test_fold(
            &game,
            &registry,
            1,
            ReadInformation::Keyword(Property::Blocker),
        );
        assert!(out.contains(&Modifier::Immune(Immunity::OpponentAllEffects)));
        let required = memo.required_reads(1, ReadInformation::Keyword(Property::Blocker), &[]);
        assert!(
            required.iter().any(|(iid, information)| *iid == 1
                && matches!(information, ReadInformation::ProtectionRead(_))),
            "Collision's Blocker grant depends on recipient protection"
        );
        assert!(memo.has_feedback(&required, &required, &[]));
    }

    #[test]
    fn persistent_dependency_dormant_dp_records_protection() {
        static SOURCE: CardDef = CardDef {
            number: "T545-PROG-S",
            name: "Progress source",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourOther,
                turn: TurnScope::Always,
                apply: PersistentApply::SourceDpThresholdGrant {
                    grants: &[Modifier::Keyword(Property::Progress)],
                },
            }],
            ..CardDef::EMPTY
        };
        static TARGET: CardDef = CardDef {
            number: "T545-PROG-R",
            name: "Progress target",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &TARGET]);
        let mut game = Game::new();
        let mut target = Instance::new(2, vec![TARGET.number.into()]);
        target.buffs.push(Buff::from_effect(
            BuffKind::Dp(-2000),
            crate::DurationData::ThisTurn,
            Some(EffectProvenance {
                source_iid: Some(3),
                granter: 1,
                source_types: EffectTypeSet::classify(CardType::Digimon, SourceStanding::OnField),
            }),
        ));
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()]), target];
        game.current_attack = Some(dependency_test_attack(2));
        let (out, memo) = dependency_test_fold(&game, &registry, 2, ReadInformation::Dp);
        assert!(out.contains(&Modifier::Keyword(Property::Progress)));
        assert!(!out.contains(&Modifier::Dp(-2000)));
        let required = memo.required_reads(2, ReadInformation::Dp, &[]);
        assert!(
            required.iter().any(|(iid, information)| *iid == 2
                && matches!(information, ReadInformation::ProtectionRead(_))),
            "the dormant DP reduction depends on Progress protection"
        );
        assert!(required.contains(&(1, ReadInformation::Dp)));
        assert!(memo.has_feedback(&required, &required, &[]));
    }

    #[test]
    fn persistent_dependency_whole_modifiers_record_all_information() {
        static SOURCE: CardDef = CardDef {
            number: "T545-ALL",
            name: "Whole modifier reader",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordReader(|ctx| {
                    let delta = ctx
                        .game
                        .runtime()
                        .modifiers(ctx.registry, ctx.runtime_iid())
                        .iter()
                        .fold(0i32, |sum, modifier| match modifier {
                            Modifier::Dp(delta) => sum.saturating_add(*delta),
                            _ => sum,
                        });
                    vec![NonKeywordModifier::Dp(delta.saturating_add(1))]
                }),
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        let (out, memo) = dependency_test_fold(
            &game,
            &registry,
            1,
            ReadInformation::Keyword(Property::Blocker),
        );
        assert!(out.contains(&Modifier::Dp(1)));
        let required = memo.required_reads(1, ReadInformation::Dp, &[]);
        assert!(
            required.contains(&(1, ReadInformation::All)),
            "reading the whole modifier vector includes DP"
        );
        assert!(memo.has_feedback(&required, &required, &[]));
    }

    #[test]
    fn finite_keyword_dependencies_on_one_instance_settle_beyond_six_layers() {
        const fn gate(reads: Property, grants: &'static [Property]) -> Persistent {
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordGate { reads, grants },
            }
        }
        static CHAIN: CardDef = CardDef {
            number: "T545-OWN-CHAIN",
            name: "Finite keyword chain",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(5000),
            properties: &[Property::Blocker],
            persistent: &[
                gate(Property::Blocker, &[Property::Rush]),
                gate(Property::Rush, &[Property::Reboot]),
                gate(Property::Reboot, &[Property::Jamming]),
                gate(Property::Jamming, &[Property::Blitz]),
                gate(Property::Blitz, &[Property::Evade]),
                gate(Property::Evade, &[Property::Barrier]),
                gate(Property::Barrier, &[Property::ArmorPurge]),
                gate(Property::ArmorPurge, &[Property::Piercing]),
                gate(Property::Piercing, &[Property::Retaliation]),
                gate(Property::Retaliation, &[Property::Raid]),
                gate(Property::Raid, &[Property::Alliance]),
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CHAIN]);
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec![CHAIN.number.into()])];
        game.ensure_card_ids();
        let before = serde_json::to_value(&game).unwrap();
        for _ in 0..3 {
            assert!(crate::Board::full(&game, 0).has_keyword(&registry, 1, Property::Alliance));
            let card = FieldCard::at(&game, &registry, 1).unwrap();
            assert!(card.has_keyword(Property::Alliance));
            assert_eq!(card.dp().raw(), Some(5000));
            assert_eq!(
                keyword_abilities(crate::Board::full(&game, 0), &registry, 1).len(),
                12
            );
            assert_eq!(serde_json::to_value(&game).unwrap(), before);
        }
        let restored: Game = serde_json::from_value(before).unwrap();
        assert!(crate::Board::full(&restored, 0).has_keyword(&registry, 1, Property::Alliance));
    }

    static YELLOW_LV3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    /// A stack of three: face-down, face-UP, face-down.
    fn mixed_stack() -> Game {
        let mut g = Game::new();
        g.players[0].security = vec![
            SecCard::down("T-Y3".into()),
            SecCard::up("T-RT".into()),
            SecCard::down("T-Y3".into()),
        ];
        g
    }

    /// §3-1-2-2 the size is public; §3-7 only the FACE-UP cards are, and they carry their real
    /// SLOT index (2 face-down cards below/above do not renumber them).
    #[test]
    fn a_security_stack_answers_its_size_and_its_face_up_cards() {
        let g = mixed_stack();
        assert_eq!(g.security_len(0), 3);
        assert_eq!(g.security_len(1), 0);
        // An out-of-range player is a no-op, never an index panic.
        assert_eq!(g.security_len(2), 0);
        assert_eq!(g.security_len(usize::MAX), 0);
        let up: Vec<(usize, &CardId)> = g.security_face_up(0).collect();
        assert_eq!(up.len(), 1);
        assert_eq!(
            up[0].0, 1,
            "the slot index, not the position among face-up cards"
        );
        assert_eq!(up[0].1, "T-RT");
        assert_eq!(g.security_face_up(2).count(), 0);
    }

    /// The topmost FACE-DOWN slot — a position, and nothing about what is in it.
    #[test]
    fn the_top_face_down_slot_is_a_position() {
        let g = mixed_stack();
        assert_eq!(g.top_face_down_security(0), Some(2));
        let mut all_up = Game::new();
        all_up.players[0].security = vec![SecCard::up("T-RT".into())];
        assert_eq!(all_up.top_face_down_security(0), None);
        assert_eq!(Game::new().top_face_down_security(0), None);
        assert_eq!(mixed_stack().top_face_down_security(2), None);
    }

    /// §1-3-1: the authorised search answers WHICH SLOTS match — including face-down ones, whose
    /// identity still never leaves the stack — in stack order.
    #[test]
    fn a_security_match_answers_positions_including_face_down_ones() {
        let reg = Registry::new(vec![&YELLOW_LV3, &RED_TAMER]);
        let g = mixed_stack();
        let digimon: Vec<usize> = crate::Board::full(&g, 0)
            .own_security_matching(&reg, CardFilter::any().card_type(CardType::Digimon))
            .collect();
        assert_eq!(digimon, vec![0, 2], "both face-down Digimon, by slot");
        let tamer: Vec<usize> = crate::Board::full(&g, 0)
            .own_security_matching(&reg, CardFilter::any().card_type(CardType::Tamer))
            .collect();
        assert_eq!(tamer, vec![1]);
        let none: Vec<usize> = crate::Board::full(&g, 0)
            .own_security_matching(&reg, CardFilter::any().color(Color::Black))
            .collect();
        assert!(none.is_empty());
        // An out-of-range viewer is a no-op, never an index panic.
        assert_eq!(
            crate::Board::full(&g, 2)
                .own_security_matching(&reg, CardFilter::any())
                .count(),
            0
        );
    }

    /// The colour OR-set: "a red or yellow card" is one filter, not two.
    #[test]
    fn an_any_colors_filter_matches_either_colour() {
        let reg = Registry::new(vec![&YELLOW_LV3, &RED_TAMER]);
        let g = mixed_stack();
        let either: Vec<usize> = crate::Board::full(&g, 0)
            .own_security_matching(
                &reg,
                CardFilter::any().any_colors(&[Color::Red, Color::Yellow]),
            )
            .collect();
        assert_eq!(either, vec![0, 1, 2]);
        let neither: Vec<usize> = crate::Board::full(&g, 0)
            .own_security_matching(
                &reg,
                CardFilter::any().any_colors(&[Color::Blue, Color::Green]),
            )
            .collect();
        assert!(neither.is_empty());
        // ANDed with the single-colour criterion when both are set.
        let both: Vec<usize> = crate::Board::full(&g, 0)
            .own_security_matching(
                &reg,
                CardFilter::any()
                    .color(Color::Yellow)
                    .any_colors(&[Color::Red, Color::Yellow]),
            )
            .collect();
        assert_eq!(both, vec![0, 2]);
    }

    #[test]
    fn timed_aura_without_level_trait_fields_deserializes_unconstrained() {
        // `#[serde(default)]` keeps a legacy saved `TimedAura` loadable — a save
        // serialized before `min_level`/`max_level`/`required_trait` existed resumes with all
        // three as `None` (unconstrained, the pre-fix behaviour). Removing the defaults would
        // break this round-trip for every in-flight aura saved before this change shipped.
        let json = r#"{"id":1,"controller":0,"dp":500,"kw":"Rush","requires_keyword":"Jamming",
            "attack_unsuspended_scope":"Any","restriction":"Attack","immunity":"Deletion",
            "max_digivolution_cards":2,"side":"Opponent","effect":["BT9-102",1],"until":"ThisTurn"}"#;
        let aura: TimedAura = serde_json::from_str(json).expect("old-shape aura loads");
        assert!(
            aura.min_level.is_none(),
            "absent field must default to unconstrained"
        );
        assert!(
            aura.max_level.is_none(),
            "absent field must default to unconstrained"
        );
        assert!(
            aura.required_trait.is_none(),
            "absent field must default to unconstrained"
        );
        // The rest of the old shape must still round-trip untouched by the new fields' addition.
        assert_eq!(aura.controller, 0);
        assert_eq!(aura.dp, 500);
        assert_eq!(aura.play_cost, 0);
        assert!(!aura.digimon_only);
        assert_eq!(aura.keyword, Some(Kw::Rush));
        assert_eq!(aura.requires_keyword, Some(Kw::Jamming));
        assert_eq!(
            aura.max_digivolution_cards,
            Some(2),
            "the recipient gate survives the same round-trip"
        );
    }

    #[test]
    fn pending_effect_without_owned_scan_deserializes_exempt() {
        // `#[serde(default)]` keeps an old paused save loadable — a pending
        // serialized before the field exists resumes as `owned_scan = false` (exempt,
        // the pre-fix behaviour). Removing the default would break this round-trip.
        let json = r#"{"iid":1,"source":"X","effect_idx":0,"controller":0,
            "event":"TurnEnded","generation":0}"#;
        let pe = test_pending_from_save(serde_json::from_str(json).unwrap());
        assert!(!pe.owned_scan, "absent field must default to exempt");
    }

    #[test]
    fn play_receipt_round_trips_independent_cause_and_materials() {
        let invoked = crate::LiveEvent::InvokedOnPlay { iid: 7 };
        assert_eq!(invoked.digixros_material_count(), None);
        for by_effect in [false, true] {
            for material_count in [None, Some(2)] {
                let actual = crate::LiveEvent::Played {
                    play: Box::new(crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                        iid: 7,
                        player: 0,
                        card: "BT10-066".into(),
                        facts: None,
                        is_digimon: true,
                        is_tamer: false,
                        from_zone: Some(PlayedFrom::Trash),
                        by_effect,
                        by_decode: false,
                        material_count,
                    })),
                };
                let back = test_event_from_save(serde_json::to_value(&actual).unwrap());
                assert_eq!(back, actual);
                assert_eq!(back.digixros_material_count(), material_count);
                assert_eq!(back.matches(), invoked.matches());
                assert_eq!(back.subject(), invoked.subject());
                assert_ne!(back, invoked);
            }
        }
    }

    #[test]
    fn play_batch_round_trips_its_provenance() {
        let full = crate::LiveEvent::CardsPlayed {
            members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                iid: 7,
                player: 1,
                card: String::new(),
                from_zone: Some(PlayedFrom::Trash),

                facts: None,

                by_effect: true,
                by_decode: false,
                material_count: None,
                is_digimon: true,
                is_tamer: false,
            })],
        };
        let back = test_event_from_save(serde_json::to_value(&full).unwrap());
        assert_eq!(back, full);
    }

    use super::*;

    /// `link_cards` and `under_cards` both yield a SLOT index, and both take it BEFORE
    /// the registry filter. Every caller feeds that index to an op that addresses a slot
    /// (`Op::TrashLinkAt { index }`, `Op::PlayLinkCardAsDigimon { link_index }`,
    /// `Op::TrashDigivolutionAt { stack_indices, count: None }`), so renumbering the survivors of the filter
    /// would trash or play the WRONG card — silently, with no panic to show for it.
    #[test]
    fn a_slot_the_registry_cannot_read_does_not_renumber_the_later_slots() {
        static SLOT: CardDef = CardDef {
            number: "T-SLOT",
            name: "Slotmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&SLOT]);
        let inst = Instance::new(1, vec!["T-NOPE".into(), "T-SLOT".into(), "T-SLOT".into()])
            .with_links(vec!["T-NOPE".into(), "T-SLOT".into()]);
        let game = Game::new();
        let view = InstanceRead::of(&inst, &game);
        assert_eq!(
            view.link_cards(&reg)
                .map(|(i, d)| (i, d.definition().number))
                .collect::<Vec<_>>(),
            vec![(1, "T-SLOT")],
            "link slot 0 is unreadable and is skipped — slot 1 keeps the number 1, it does not \
             slide down into 0"
        );
        assert_eq!(
            view.under_cards(&reg)
                .map(|(i, d)| (i, d.definition().number))
                .collect::<Vec<_>>(),
            vec![(1, "T-SLOT")],
            "the same rule on the digivolution cards (stack index 2 is the active top)"
        );
    }

    #[test]
    fn source_display_ids_hide_face_down_cards_and_the_active_top() {
        static CARD: CardDef = CardDef {
            number: "SOURCE",
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut instance = Instance::new(
            1,
            vec![
                "SOURCE".into(),
                "UNKNOWN".into(),
                "SOURCE".into(),
                "SOURCE".into(),
            ],
        );
        instance.stack[0].face_down = true;
        let game = Game::new();
        let view = InstanceRead::of(&instance, &game);
        let sources: Vec<_> = view
            .under_cards_with_ids(&registry)
            .map(|(position, id, card)| {
                (
                    position,
                    id.as_str(),
                    card.printed_number_is_any(&["SOURCE"]),
                )
            })
            .collect();
        assert_eq!(sources, vec![(2, "SOURCE", true)]);
        assert!(view.under(&registry, 0).is_none());
        assert!(view.under(&registry, 3).is_none());
    }

    // The whole truth table of "what is this card's original DP", because two callers now split on
    // it and a card that answers differently on the two sides falls into both §17 field-clean paths
    // (or neither). The `None` row is the load-bearing one: §2-5-3 says no modifier can give DP to
    // a card that has none, so a `BaseDp` override on such a card must NOT conjure a base.
    #[test]
    fn base_dp_truth_table() {
        let td = Modifier::treated_as_digimon(16000);
        let bd = Modifier::base_dp(3000);
        for (printed, mods, want, why) in [
            (
                None,
                vec![],
                None,
                "no printed DP and no grant: no DP at all",
            ),
            (
                None,
                vec![bd],
                None,
                "§2-5-3: an override alone conjures nothing",
            ),
            (
                None,
                vec![td],
                Some(16000),
                "§15-12-1: the grant IS the original DP",
            ),
            (
                None,
                vec![td, bd],
                Some(3000),
                "an override beats the grant",
            ),
            (Some(4000), vec![], Some(4000), "the printed DP"),
            (
                Some(4000),
                vec![bd],
                Some(3000),
                "an override beats the printed DP",
            ),
            (
                Some(4000),
                vec![td],
                Some(4000),
                "the grant is consulted ONLY without printed DP",
            ),
        ] {
            assert_eq!(base_dp_from(printed, &mods), want, "{why}");
        }
        // Last-wins, on both kinds — `collect_modifiers` appends in application order.
        assert_eq!(
            base_dp_from(None, &[td, Modifier::treated_as_digimon(9000)]),
            Some(9000),
            "the most recent grant wins"
        );
        assert_eq!(
            base_dp_from(Some(4000), &[bd, Modifier::base_dp(1000)]),
            Some(1000),
            "the most recent override wins"
        );
    }

    #[test]
    fn turn_scope_truth_table() {
        // The extracted gate must match the old inline `match turn { … }` for every
        // (TurnScope, turn, source_player) combination it ever sees (turn/player ∈ {0,1}).
        for turn in 0..2usize {
            for player in 0..2usize {
                assert!(turn_scope_active(turn, player, TurnScope::Always));
                assert_eq!(
                    turn_scope_active(turn, player, TurnScope::YourTurn),
                    turn == player
                );
                assert_eq!(
                    turn_scope_active(turn, player, TurnScope::OpponentTurn),
                    turn != player
                );
            }
        }
    }

    #[test]
    fn effect_allowances_round_trip_by_copy_and_reject_duplicate_keys() {
        let mut g = Game::new();
        g.players[0].battle.push(Instance::new(1, vec!["A".into()]));
        g.players[0].battle.push(Instance::new(2, vec!["A".into()]));
        g.set_top_use_count(1, 0, 2);
        g.set_top_use_count(2, 0, 1);
        let mut wire = serde_json::to_value(&g).unwrap();
        let restored: Game = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(restored.used_counts, g.used_counts);
        let entries = wire["used_counts"].as_array_mut().unwrap();
        entries.push(entries[0].clone());
        assert!(serde_json::from_value::<Game>(wire).is_err());
    }

    // NEW-4 / NEW-8: the new `Game` flag + window fields round-trip, and a save WITHOUT
    // them (older save) still loads (the `#[serde(default)]` guard). Revert the `#[serde(default)]`
    // on either field and the "older save" load fails.
    #[test]
    fn new_223_game_fields_round_trip_and_old_saves_load() {
        let window = DigisorptionWindow {
            color: Some(Color::Green),
            from_level: None,
            to_level: None,
            reduce: 5,
            source: "BT3-103".into(),
            gate: PromptText::new("g", "g", "g", "g"),
            pick: PromptText::new("p", "p", "p", "p"),
            cost: DigisorptionCost::SuspendDigimon,
        };
        let mut g = Game::new();
        g.no_battle_deletion_this_turn = true;
        g.next_digisorption_window = Some(window.clone());
        let v = serde_json::to_value(&g).expect("serialize");
        let g2: Game = serde_json::from_value(v).expect("round-trip");
        assert!(g2.no_battle_deletion_this_turn);
        assert_eq!(g2.next_digisorption_window, Some(window));
        // An older save lacking both keys must still load (defaults).
        let mut old = serde_json::to_value(Game::new()).expect("serialize");
        let obj = old.as_object_mut().expect("object");
        obj.remove("no_battle_deletion_this_turn");
        obj.remove("next_digisorption_window");
        let g3: Game = serde_json::from_value(old).expect("old save loads");
        assert!(!g3.no_battle_deletion_this_turn);
        assert_eq!(g3.next_digisorption_window, None);
    }

    // §15-14-1 "counted per copy" reaches the LEGALITY projection too: `Reader::at_cap` and
    // `Sim::at_cap` are the same call, so a `[Main]` box the projection offers is one the engine
    // will run. Two copies of an inherited `[Main][Once Per Turn]` in one stack therefore keep
    // `ActivateMain` legal after the first use, and lose it after the second.
    // REVERT-PROOF: give the projection its own cap (the printed one, unscaled) and the action
    // disappears after one use while the engine would still have run it.
    #[test]
    fn a_second_copy_keeps_the_main_action_legal_for_the_projection_too() {
        static CYCLE: CardDef = CardDef {
            number: "T-CYCLE",
            name: "Cyclemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 1,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        static HOST: CardDef = CardDef {
            number: "T-CHOST",
            name: "Chostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CYCLE, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(Instance::new(
            1,
            vec!["T-CYCLE".into(), "T-CYCLE".into(), "T-CHOST".into()],
        ));
        let main_is_legal = |g: &Game| {
            crate::legal_actions(g, &reg)
                .expect("board query settles")
                .contains(&crate::Action::ActivateMain { iid: 1 })
        };
        assert!(main_is_legal(&g), "nothing used yet");
        g.ensure_card_ids();
        let first = g.players[0].battle[0].stack[0].card.identity;
        let second = g.players[0].battle[0].stack[1].card.identity;
        g.used_counts
            .insert((EffectOrigin::Card(first), "T-CYCLE".into(), 0), 1);
        assert!(main_is_legal(&g), "the second copy still has its own quota");
        g.used_counts
            .insert((EffectOrigin::Card(second), "T-CYCLE".into(), 0), 1);
        assert!(!main_is_legal(&g), "both copies spent");
    }

    #[test]
    fn twice_per_turn_caps_at_two() {
        static TWICE: CardDef = CardDef {
            number: "T-TWICE",
            name: "Twicemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 2,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let eff = &TWICE.effects[0];
        let cap = (eff).uses_per_turn;
        assert_eq!(cap, 2, "[Twice Per Turn] cap = 2");

        let mut g = Game::new();
        let origin = EffectOrigin::Card(CardRefId {
            cid: Cid(7),
            generation: 0,
        });
        let key = (origin.clone(), "T-TWICE".to_string(), 0usize);
        // 0 uses: below cap.
        assert!(use_count_grouped(&g, Some(origin.clone()), "T-TWICE", 0, Some(&TWICE)) < cap);
        // 1 use: still below.
        *g.used_counts.entry(key.clone()).or_insert(0) += 1;
        assert!(
            use_count_grouped(&g, Some(origin.clone()), "T-TWICE", 0, Some(&TWICE)) < cap,
            "1 < 2, may fire"
        );
        // 2 uses: AT cap — the third fire is blocked.
        *g.used_counts.entry(key.clone()).or_insert(0) += 1;
        assert!(
            use_count_grouped(&g, Some(origin.clone()), "T-TWICE", 0, Some(&TWICE)) >= cap,
            "2 >= 2, no third fire"
        );

        static ONCE: CardDef = CardDef {
            number: "T-ONCE",
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        assert_eq!(ONCE.effects[0].uses_per_turn, 1);
        // Zero is unlimited.
        static FREE: CardDef = CardDef {
            number: "T-FREE",
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        assert_eq!(FREE.effects[0].uses_per_turn, 0, "uncapped");
    }

    #[test]
    fn timing_aliases_share_a_box_but_identical_independent_boxes_keep_their_uses() {
        static SHARED: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 2,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        };
        static CARD: CardDef = CardDef {
            number: "T-TIMING-OWNERS",
            effects: &[
                SHARED.at(When::OnPlay),
                SHARED.at(When::WhenDigivolving),
                Effect::new(When::Main, SHARED),
                Effect::new(When::EndOfTurn, SHARED),
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        let origin = EffectOrigin::Card(CardRefId {
            cid: Cid(7),
            generation: 0,
        });
        let used = |game: &Game, idx| {
            use_count_grouped(game, Some(origin.clone()), CARD.number, idx, Some(&CARD))
        };
        game.used_counts
            .insert((origin.clone(), CARD.number.into(), 0), 1);
        assert_eq!(
            [
                used(&game, 0),
                used(&game, 1),
                used(&game, 2),
                used(&game, 3)
            ],
            [1, 1, 0, 0]
        );
        assert!(!effect_at_cap(
            &game,
            &registry,
            CARD.number,
            1,
            &CARD.effects[1],
            Some(origin.clone())
        ));
        game.used_counts
            .insert((origin.clone(), CARD.number.into(), 1), 1);
        assert!(effect_at_cap(
            &game,
            &registry,
            CARD.number,
            0,
            &CARD.effects[0],
            Some(origin.clone())
        ));
        assert!(effect_at_cap(
            &game,
            &registry,
            CARD.number,
            1,
            &CARD.effects[1],
            Some(origin.clone())
        ));
        game.used_counts
            .insert((origin.clone(), CARD.number.into(), 2), 1);
        assert_eq!(
            [
                used(&game, 0),
                used(&game, 1),
                used(&game, 2),
                used(&game, 3)
            ],
            [2, 2, 1, 0]
        );
        let restored: Game = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
        assert_eq!(
            [
                used(&restored, 0),
                used(&restored, 1),
                used(&restored, 2),
                used(&restored, 3)
            ],
            [2, 2, 1, 0]
        );
    }

    #[test]
    fn security_serialization_preserves_copy_and_face() {
        let mut game = Game::new();
        game.players[0].security = vec![SecCard::down("A".into()), SecCard::up("A".into())];
        game.ensure_card_ids();
        let wire = serde_json::to_value(&game).expect("serialize");
        assert_ne!(
            wire["players"][0]["security"][0]["card"]["identity"],
            wire["players"][0]["security"][1]["card"]["identity"]
        );
        let back: Game = serde_json::from_value(wire).expect("round trip");
        assert_eq!(back.players[0].security, game.players[0].security);
    }

    // M8 §15-14-5: a FACE-UP security card's `ActiveAt::Security` persistent is a live
    // zone source in `collect_modifiers` (one shared stacking path); a face-down copy is
    // not, and the grant is side-scoped (the opponent's Digimon is untouched).
    static ISLAND: CardDef = CardDef {
        number: "T-ISLAND",
        name: "Islandmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        persistent: &[Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(|d| d.is_level_at_least(3)),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(2000)]),
        }],
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    #[test]
    fn faceup_security_persistent_is_a_zone_source() {
        let reg = Registry::new(vec![&ISLAND, &LV3]);
        let mut g = Game::new();
        for (p, iid) in [(0usize, 1u32), (1usize, 2u32)] {
            g.players[p].battle.push(Instance {
                iid,
                stack: vec!["T-LV3".into()],
                links: Vec::new(),
                suspended: false,
                installed: Vec::new(),
                buffs: Vec::new(),
                played_this_turn: false,
                entered_turn: 0,
                entered_by_effect: false,
                digivolved_by_effect: false,
            });
        }
        // Face DOWN: not live (§15-14-5 requires face-up).
        g.players[0].security = vec![SecCard::down("T-ISLAND".into())];
        assert_eq!(effective_dp(&g, &reg, 1), 2000);
        // Face UP: +2000 to the owner's Lv3+ Digimon only.
        g.players[0].security = vec![SecCard::up("T-ISLAND".into())];
        assert_eq!(effective_dp(&g, &reg, 1), 4000, "own side buffed");
        assert_eq!(effective_dp(&g, &reg, 2), 2000, "opponent side untouched");
        // G3 §15-14-5: face-up works from ANY stack position — a BOTTOM face-up card
        // (under a face-down top, the ST21-15 landing) is just as live.
        g.players[0].security = vec![
            SecCard::up("T-ISLAND".into()),
            SecCard::down("T-LV3".into()),
        ];
        assert_eq!(effective_dp(&g, &reg, 1), 4000, "live from the bottom slot");
    }

    // ── N2 (BT16-060 Tankdramon, Q2647/Q2648): effective play cost + Modifier::PlayCost ──

    // A cost-5 Digimon carrying a turn-scoped `Scope::This` `Modifier::PlayCost(-1)` (the BT16-060
    // board debuff, driven directly via a `DpAndKeyword` persistent — the only producer, like `Dp`).
    static COST5_DEBUFFED: CardDef = CardDef {
        number: "T-C5",
        name: "Costfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::PlayCost(-1)]),
        }],
        ..CardDef::EMPTY
    };
    // A cost-2 Digimon carrying `Modifier::PlayCost(-9)` — the floor case (Q2647: can't go negative).
    static COST2_FLOORED: CardDef = CardDef {
        number: "T-C2",
        name: "Costtwomon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::PlayCost(-9)]),
        }],
        ..CardDef::EMPTY
    };

    fn bare_inst(iid: Iid, card: &str) -> Instance {
        Instance {
            iid,
            stack: vec![card.into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    // The single `effective_play_cost` reads printed cost + Σ `Modifier::PlayCost`, floored at 0;
    // and `Filter::max_play_cost` matches a FIELD instance on that EFFECTIVE cost (so a cost-5
    // Digimon debuffed to 4 now matches `max_play_cost(4)`, which it wouldn't at printed 5). Revert
    // the effective read (filter back to `def.play_cost` in `matches_static`, or
    // `effective_play_cost` to printed) and the `cost4_match`/floor assertions fail.
    #[test]
    fn effective_play_cost_debuff_and_floor() {
        let reg = Registry::new(vec![&COST5_DEBUFFED, &COST2_FLOORED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Opponent's Digimon (the BT16-060 target side), so chooser p0 sees them via opponent filter.
        g.players[1].battle.push(bare_inst(10, "T-C5")); // printed 5, debuffed to 4
        g.players[1].battle.push(bare_inst(11, "T-C2")); // printed 2, −9 → floored to 0

        assert_eq!(
            effective_play_cost(&g, &reg, 10),
            4,
            "cost 5 with Modifier::PlayCost(-1) reads 4"
        );
        assert_eq!(
            effective_play_cost(&g, &reg, 11),
            0,
            "cost 2 with Modifier::PlayCost(-9) floors at 0 (Q2647)"
        );

        // `Filter::max_play_cost(4)` from p0's view now MATCHES the cost-5→4 opponent (the printed-5
        // read would exclude it), and also the cost-0 one. With a cap of 3, the cost-4 one drops out.
        let cost4 = crate::FilterData::opponent_digimon()
            .max_play_cost(4)
            .legal(&g, &reg, 0);
        assert!(
            cost4.contains(&10),
            "debuffed cost-4 Digimon matches max_play_cost(4)"
        );
        assert!(
            cost4.contains(&11),
            "floored cost-0 Digimon matches max_play_cost(4)"
        );
        let cost3 = crate::FilterData::opponent_digimon()
            .max_play_cost(3)
            .legal(&g, &reg, 0);
        assert!(
            !cost3.contains(&10),
            "cost-4 (effective) excluded by max_play_cost(3)"
        );
        assert!(cost3.contains(&11), "cost-0 still matches max_play_cost(3)");
    }

    // N1 (BT21-095 / BT21-077): ＜Vortex＞ and ＜Collision＞ are now grantable keywords —
    // a timed `BuffKind::Keyword(Kw::Vortex|Kw::Collision)` (exactly what `Op::GrantKeyword` emits)
    // surfaces through `to_property` → `Modifier::Keyword(Property::*)` → `has_keyword`, the same
    // chain the other 12 keywords use. Drop either `Kw` arm (or its `to_property` mapping) and the
    // corresponding assertion fails (the grant produces no matching `Modifier::Keyword`).
    #[test]
    fn n1_vortex_collision_grantable() {
        static WG: CardDef = CardDef {
            number: "T-WG",
            name: "Windguardmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            traits: &[crate::TypeTrait::WG],
            ..CardDef::EMPTY
        };
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&WG, &PLAIN]);
        let mut g = Game::new();
        // A friendly [WG] Digimon granted ＜Vortex＞ (BT21-095 shape).
        let mut wg = bare_inst(10, "T-WG");
        wg.buffs.push(Buff::rule(
            BuffKind::Keyword(Kw::Vortex),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(wg);
        // An opponent Digimon granted ＜Collision＞ (BT21-077 shape).
        let mut opp = bare_inst(11, "T-PLAIN");
        opp.buffs.push(Buff::rule(
            BuffKind::Keyword(Kw::Collision),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[1].battle.push(opp);

        assert!(
            has_keyword(&g, &reg, 10, Property::Vortex),
            "granted Kw::Vortex reports ＜Vortex＞"
        );
        assert!(
            has_keyword(&g, &reg, 11, Property::Collision),
            "granted Kw::Collision reports ＜Collision＞"
        );
        // Sanity: the grant is keyword-specific (a Vortex grant is not a Collision grant).
        assert!(
            !has_keyword(&g, &reg, 10, Property::Collision),
            "Vortex grant does not confer ＜Collision＞"
        );
    }

    // ── L1-2 / L1-3: link DP + [Link Effect] through the single board reads ──

    // A link card: +2000 link DP, [Link Effect] ＜Blocker＞ (a `Scope::This` persistent at
    // `ActiveAt::Link` — lands on the HOST through the one shared scan).
    static LINKCARD: CardDef = CardDef {
        number: "T-LINKCARD",
        name: "Linkcardmon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        persistent: &[Persistent {
            active_at: ActiveAt::Link,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::Blocker)]),
        }],
        ..CardDef::EMPTY
    };

    fn linked_instance(iid: Iid, linked: bool) -> Instance {
        Instance {
            iid,
            stack: vec!["T-LV3".into()],
            links: if linked {
                vec!["T-LINKCARD".into()]
            } else {
                Vec::new()
            },
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    // §2-3-11-4 / §4-3-4/-5: a linked Digimon gains its link card's link DP and link
    // effects — folded into the ONE `effective_dp` / `has_keyword` (stacking with buffs);
    // an unlinked twin gains neither, and the grant disappears when the link goes away.
    #[test]
    fn link_dp_and_link_effect_fold_into_single_board_reads() {
        let reg = Registry::new(vec![&LINKCARD, &LV3]);
        let mut g = Game::new();
        g.players[0].battle.push(linked_instance(1, true));
        g.players[0].battle.push(linked_instance(2, false));
        assert_eq!(
            effective_dp(&g, &reg, 1),
            4000,
            "printed 2000 + link DP 2000"
        );
        assert!(has_keyword(&g, &reg, 1, Property::Blocker), "[Link Effect]");
        assert_eq!(effective_dp(&g, &reg, 2), 2000, "unlinked twin untouched");
        assert!(!has_keyword(&g, &reg, 2, Property::Blocker));
        // Stacks with an instance buff through the same fold.
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::ThisTurn,
        ));
        assert_eq!(effective_dp(&g, &reg, 1), 5000);
        // The grant is positional: removing the link card removes DP + keyword.
        g.players[0].battle[0].links.clear();
        assert_eq!(effective_dp(&g, &reg, 1), 3000, "buff stays, link DP gone");
        assert!(!has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // ── H: instance-aware board-grant scope ──

    // A source (a Tamer) granting ＜Security Attack +1＞ to all friendly RED Digimon with 4+
    // digivolution cards (stack.len() >= 5). The predicate reads the recipient's top def AND
    // its `&Instance` (the digivolution-card count) — only `Scope::YourInstanceMatching` can.
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "Tai",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourInstanceMatching(|d, inst| {
                d.has_color(Color::Red) && inst.digivolution_len() >= 4
            }),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Keyword(Property::SecurityAttack(1))]
            }),
        }],
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };

    #[test]
    fn your_instance_matching_filters_on_instance_state() {
        let reg = Registry::new(vec![&TAI, &RED, &BLUE]);
        let mut g = Game::new();
        // Tamer source.
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-TAI".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        // A red Digimon with 4 digivolution cards (stack len 5) — matches.
        g.players[0].battle.push(Instance {
            iid: 2,
            stack: vec![
                "T-RED".into(),
                "T-RED".into(),
                "T-RED".into(),
                "T-RED".into(),
                "T-RED".into(),
            ],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        // A red Digimon with only 1 digivolution card (stack len 2) — too few.
        g.players[0].battle.push(Instance {
            iid: 3,
            stack: vec!["T-RED".into(), "T-RED".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        // A blue Digimon with 4 digivolution cards — wrong colour.
        g.players[0].battle.push(Instance {
            iid: 4,
            stack: vec![
                "T-BLUE".into(),
                "T-BLUE".into(),
                "T-BLUE".into(),
                "T-BLUE".into(),
                "T-BLUE".into(),
            ],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        let kw = Property::SecurityAttack(1);
        assert!(has_keyword(&g, &reg, 2, kw), "red, 4 dv cards → granted");
        assert!(!has_keyword(&g, &reg, 3, kw), "red, only 1 dv card → not");
        assert!(!has_keyword(&g, &reg, 4, kw), "blue, 4 dv cards → not");
    }

    // N9a regression: a paused-save `Event::WouldLeave` predating the `battle` field must still
    // deserialize (resume as `battle = false`) — the V3 `by_effect` precedent. `Event` rides in
    // `PendingEffect.event` → `Game::pending`, so an old snapshot can carry one. Revert the
    // `#[serde(default)]` on `battle` and this fails with a missing-field error.
    #[test]
    fn old_would_leave_event_without_battle_still_deserializes() {
        let old = r#"{"WouldLeave":{"iid":4,"by_player":1}}"#;
        let ev = test_event_from_save(serde_json::from_str(old).unwrap());
        match ev {
            crate::LiveEvent::WouldLeave {
                iid,
                by_player,
                battle,
                // N9b: the `kind` field postdates this `battle`-era regression test; the old save
                // predates it too, so it just resumes as the `LeaveKind` serde default (its own
                // regression test covers that). Bind-and-ignore to keep this test scoped to `battle`.
                kind: _,
            } => {
                assert_eq!(iid, 4);
                assert_eq!(by_player, Some(1));
                assert!(!battle, "absent field resumes as false");
            }
            other => panic!("expected WouldLeave, got {other:?}"),
        }
    }

    // N4: `Event::WonBattle` gained `loser_top`. It can sit in `Game::pending`, so an
    // old snapshot (serialized before this field existed) must still load — revert the
    // `#[serde(default)]` and this fails with a missing-field error.
    #[test]
    fn old_won_battle_event_without_loser_top_still_deserializes() {
        let old = r#"{"WonBattle":{"winner":3}}"#;
        let ev = test_event_from_save(serde_json::from_str(old).unwrap());
        match ev {
            crate::LiveEvent::WonBattle { winner, loser_top } => {
                assert_eq!(winner, 3);
                assert_eq!(loser_top, "", "absent field resumes as the CardId default");
            }
            other => panic!("expected WonBattle, got {other:?}"),
        }
    }

    #[test]
    fn placed_under_tamer_event_round_trips_without_hidden_identities() {
        let event: crate::Event = crate::LiveEvent::PlacedUnderTamer {
            tamer: 7,
            player: 1,
            cards: vec!["BT10-093".into()],
            face_down: 2,
        };
        let json = serde_json::to_string(&event).unwrap();
        let restored = test_event_from_save(serde_json::from_str(&json).unwrap());
        assert_eq!(
            serde_json::to_value(restored).unwrap(),
            serde_json::to_value(event).unwrap()
        );
    }

    /// Round 3: `Event::BattleWinDetermined` traded its frozen `loser_top` printed id for
    /// `loser: Option<Iid>`. An old paused save carries the now-unknown field (serde ignores it)
    /// and no `loser`, which resumes as `None` — the same shape the §13-1-8-3 Security-Digimon win
    /// emits, and no production reader consults it.
    ///
    /// Pinned: `loser` stays an `Option` (absence → `None` by serde's missing-field rule, the
    /// `#[serde(default)]` being redundant) and the variant has no `deny_unknown_fields` (the
    /// stale `loser_top` key must be ignored, not rejected). Either promotion turns this red.
    #[test]
    fn old_battle_win_determined_event_with_loser_top_still_deserializes() {
        let old = r#"{"BattleWinDetermined":{"winner":4,"loser_top":"BT2-050"}}"#;
        let ev = test_event_from_save(serde_json::from_str(old).unwrap());
        match ev {
            crate::LiveEvent::BattleWinDetermined { winner, loser } => {
                assert_eq!(winner, 4);
                assert_eq!(loser, None, "the dropped printed id resumes as no iid");
            }
            other => panic!("expected BattleWinDetermined, got {other:?}"),
        }
    }

    #[test]
    fn security_addition_members_round_trip_without_hidden_identities() {
        let event = crate::LiveEvent::CardAddedToSecurity {
            members: vec![
                (0, SecurityAdd::FaceUp(vec!["BT1-009".into()])),
                (1, SecurityAdd::FaceDown { count: 3 }),
            ],
        };
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(
            test_event_from_save(serde_json::from_str(&json).unwrap()),
            event
        );
        assert_eq!(event.security_added_to(1).unwrap().count(), 3);
        assert!(
            event
                .security_added_to(1)
                .unwrap()
                .face_up_cards()
                .is_none()
        );
    }

    #[test]
    fn deletion_members_round_trip() {
        let event = crate::LiveEvent::Deleted {
            members: vec![crate::DeletionData {
                battle_opponent: None,
                iid: 5,
                top: "BT2-050".into(),
                owner: 0,
                cause: Cause::Battle,
                had_digivolution: true,
                digivolution_cards: vec!["BT1-001".into()],
                facts: None,
                by: None,
            }],
        };
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(
            test_event_from_save(serde_json::from_str(&json).unwrap()),
            event
        );
    }

    // N3: the ST12-08 one-shot `BuffKind::AttackUnsuspended` and a board-static
    // `Persistent` grant unify through `collect_modifiers` — the buff must SURFACE as
    // `Modifier::AttackUnsuspended` (read by `may_attack_unsuspended`), not be silently dropped.
    #[test]
    fn buff_attack_unsuspended_surfaces_as_modifier() {
        static D: CardDef = CardDef {
            number: "T-AU",
            name: "Aumon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&D]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-AU".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: vec![Buff::rule(
                BuffKind::AttackUnsuspended,
                crate::DurationData::ThisTurn,
            )],
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        assert!(
            collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "the one-shot buff must surface as a continuous modifier"
        );
    }

    // P1 (review): M7 turned the `AttackUnsuspended` UNIT variant into two unit variants.
    // The legacy wire form was the bare string `"AttackUnsuspended"`; a paused save with that
    // buff live (ST12-08/BT2-051/BT4-090/BT5-017/BT6-093 grant it, `Duration::ThisTurn`) sits in
    // `Game.players[].battle[].buffs` → it MUST still deserialize. Reshaping it into a payload
    // (`AttackUnsuspended(scope)`) would have broken this — hence two unit variants. Revert to one
    // payload variant and this fails with a serde error on the bare string.
    #[test]
    fn legacy_attack_unsuspended_buff_string_still_deserializes() {
        let bk: BuffKind =
            serde_json::from_str("\"AttackUnsuspended\"").expect("legacy unit wire form must load");
        assert_eq!(bk, BuffKind::AttackUnsuspended);
        // The new scoped variant round-trips and is distinct from the legacy one.
        let s = serde_json::to_string(&BuffKind::AttackUnsuspendedNoDigivolutionCards).unwrap();
        assert_eq!(
            serde_json::from_str::<BuffKind>(&s).unwrap(),
            BuffKind::AttackUnsuspendedNoDigivolutionCards
        );
    }

    // BUG 1 (P0): a `DpThresholdKeyword` persistent on X and a board-wide `KeywordReader` granting
    // to X form a cross-cycle — X's DP depends on X's keywords and X's keywords depend on X's DP.
    // `THRESH` (X's top) grants ＜Blocker＞ while X has ≥1000 effective DP; `READER` (a 2nd instance)
    // is a `Scope::YourAll` reader granting +2000 DP to every friendly Digimon that HAS ＜Blocker＞.
    // This must return a FINITE value, and 5000 is the only answer consistent with both sentences
    // being live at once (§15-8-2-4). It is also the test that rules out every fixed layering:
    // DP-then-keywords and keywords-then-DP each answer 3000. makes it come out by
    // iterating instead of ordering — the reader reads X's keywords one level down, where the
    // threshold has already fired against X's printed 3000.
    #[test]
    fn dp_threshold_keyword_with_keyword_reader_terminates() {
        // X's top card: printed 3000 DP; "[All Turns] while this has ≥1000 DP, it gains ＜Blocker＞".
        static THRESH: CardDef = CardDef {
            number: "T-THRESH",
            name: "Threshmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpThresholdKeyword {
                    min_dp: 1000,
                    grants: &[Property::Blocker],
                },
            }],
            ..CardDef::EMPTY
        };
        // A board-wide reader: "[All Turns] all your Digimon WITH ＜Blocker＞ get +2000 DP". The
        // closure reads the RECIPIENT's effective keywords (`has_keyword`) — the cross-cycle door.
        static READER: CardDef = CardDef {
            number: "T-READER",
            name: "Readermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordReader(|pctx| {
                    if pctx.has_keyword(pctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                        vec![NonKeywordModifier::Dp(2000)]
                    } else {
                        vec![]
                    }
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&THRESH, &READER]);
        let mut g = Game::new();
        let mk = |iid: Iid, card: &str| Instance {
            iid,
            stack: vec![StackCard::up(card.into())],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        };
        g.players[0].battle.push(mk(1, "T-THRESH")); // X
        g.players[0].battle.push(mk(2, "T-READER")); // Y (board-wide reader)
        // The bug version never reaches this line — it stack-overflows inside `effective_dp`.
        let dp_x = effective_dp(&g, &reg, 1);
        // X: printed 3000 ⇒ threshold met ⇒ gains ＜Blocker＞ ⇒ reader adds +2000 ⇒ 5000.
        assert_eq!(
            dp_x, 5000,
            "finite: 3000 printed + 2000 reader (has Blocker)"
        );
        assert!(
            has_keyword(&g, &reg, 1, Property::Blocker),
            "threshold grant surfaces"
        );
    }

    // ── : the bounded fixed point ─────────────────────────────────────────────────────
    //
    // Everything below covers behaviour the four skip flags used to cut and NO test observed —
    // the `Scope::YourColor` recipient match, a `KeywordGate`'s `reads`, and the two-sided
    // `SourceDpThresholdGrant` comparison — plus the two termination properties the budget is
    // there for.

    fn inst(iid: Iid, card: &str) -> Instance {
        Instance {
            iid,
            stack: vec![StackCard::up(card.into())],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    /// A one-persistent Digimon card, so a board can be spelled out in a few lines.
    const fn grantor(
        number: &'static str,
        colors: &'static [Color],
        dp: Option<i32>,
        properties: &'static [Property],
        persistent: &'static [Persistent],
    ) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors,
            level: CardNumber::new(4),
            dp: crate::CardNumber::from_option(dp),
            properties,
            persistent,
            ..CardDef::EMPTY
        }
    }

    // AREA 1 (`Scope::YourColor`, 8 grant sites, previously 0 tests on the difference): the
    // recipient's colours are now read one level down instead of from a printed-only base, so a
    // colour that was itself granted by a colour-scoped persistent qualifies the recipient for the
    // NEXT colour-scoped persistent. §15-11-2-3-3: a card starts being affected as soon as it
    // begins to qualify, and "is also treated as [colour]" is what makes it qualify.
    //
    // Board: R is printed blue. A1 paints your blue Digimon green; A2 paints your GREEN Digimon
    // yellow; B gives your YELLOW Digimon +3000 DP. Under the printed-only base, A2's scope saw
    // R as blue-only and the chain stopped after one link.
    #[test]
    fn your_color_scope_follows_a_two_step_colour_chain() {
        static R: CardDef = grantor("T-R", &[Color::Blue], Some(1000), &[], &[]);
        static A1: CardDef = grantor(
            "T-A1",
            &[Color::Black],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourColor(Color::Blue),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Green)]),
            }],
        );
        static A2: CardDef = grantor(
            "T-A2",
            &[Color::Black],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourColor(Color::Green),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Yellow)]),
            }],
        );
        static B: CardDef = grantor(
            "T-B",
            &[Color::Black],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourColor(Color::Yellow),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(3000)]),
            }],
        );
        let reg = Registry::new(vec![&R, &A1, &A2, &B]);
        let mut g = Game::new();
        for (iid, card) in [(1, "T-R"), (2, "T-A1"), (3, "T-A2"), (4, "T-B")] {
            g.players[0].battle.push(inst(iid, card));
        }
        let colors = effective_colors(&g, &reg, 1);
        assert!(colors.contains(&Color::Green), "A1 paints the blue R green");
        assert!(
            colors.contains(&Color::Yellow),
            "A2's scope must see the GRANTED green, not just R's printed blue"
        );
        assert_eq!(
            effective_dp(&g, &reg, 1),
            4000,
            "B reaches R only through the two-step colour chain"
        );
    }

    // AREA 2 (`KeywordGate::reads`, 6 cards, previously 0 tests on the difference): a gate's read
    // keyword may now come from ANY grant family. Two shapes in one board — gate→gate (the base
    // pass skipped every gate) and threshold→gate (it skipped every threshold too).
    //
    // §15-8-2-2/-4: each of these persistents is active the moment its own condition holds, and
    // they overlap; nothing in the rules says a granted keyword is invisible to the next grant.
    #[test]
    fn keyword_gate_reads_keywords_from_other_conditional_grants() {
        // X: printed ＜Reboot＞ and 5000 DP, nothing else.
        static X: CardDef = grantor("T-X", &[Color::Red], Some(5000), &[Property::Reboot], &[]);
        // G1: your Digimon with ＜Reboot＞ gain ＜Jamming＞ (reads a PRINTED icon — worked before).
        static G1: CardDef = grantor(
            "T-G1",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordGate {
                    reads: Property::Reboot,
                    grants: &[Property::Jamming],
                },
            }],
        );
        // G2: your Digimon with ＜Jamming＞ gain ＜Rush＞ (reads a GATE-granted keyword).
        static G2: CardDef = grantor(
            "T-G2",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordGate {
                    reads: Property::Jamming,
                    grants: &[Property::Rush],
                },
            }],
        );
        // T: while ≥4000 DP, gain ＜Retaliation＞. G3 reads THAT (threshold → gate).
        static T: CardDef = grantor(
            "T-T",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::DpThresholdKeyword {
                    min_dp: 4000,
                    grants: &[Property::Retaliation],
                },
            }],
        );
        static G3: CardDef = grantor(
            "T-G3",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordGate {
                    reads: Property::Retaliation,
                    grants: &[Property::Blocker],
                },
            }],
        );
        let reg = Registry::new(vec![&X, &G1, &G2, &T, &G3]);
        let mut g = Game::new();
        for (iid, card) in [
            (1, "T-X"),
            (2, "T-G1"),
            (3, "T-G2"),
            (4, "T-T"),
            (5, "T-G3"),
        ] {
            g.players[0].battle.push(inst(iid, card));
        }
        assert!(
            has_keyword(&g, &reg, 1, Property::Jamming),
            "gate over a printed icon"
        );
        assert!(
            has_keyword(&g, &reg, 1, Property::Rush),
            "gate over a GATE-granted keyword — the base pass withheld every gate"
        );
        assert!(
            has_keyword(&g, &reg, 1, Property::Blocker),
            "gate over a THRESHOLD-granted keyword — the base pass withheld every threshold"
        );
    }

    // AREA 3 (`SourceDpThresholdGrant`, 2 cards, previously 0 tests on the difference): BOTH sides
    // of "DP ≤ this Digimon's DP" are read one level down, so a conditionally granted +DP on the
    // SOURCE raises the bar it sets. §15-15-4 is about text-value arithmetic and does not apply:
    // this is the source's own DP, which §2-5 says is its effective DP.
    #[test]
    fn source_dp_threshold_grant_compares_reader_granted_dp() {
        // S: printed 5000 + printed ＜Blocker＞, self-reader "+3000 while it has ＜Blocker＞",
        // and the board-wide "DP ≤ mine ⇒ gain ＜Piercing＞".
        static S: CardDef = grantor(
            "T-S",
            &[Color::Red],
            Some(5000),
            &[Property::Blocker],
            &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordReader(|pctx| {
                        if pctx.has_keyword(pctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                            vec![NonKeywordModifier::Dp(3000)]
                        } else {
                            vec![]
                        }
                    }),
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::YourAll,
                    turn: TurnScope::Always,
                    apply: PersistentApply::SourceDpThresholdGrant {
                        grants: &[Modifier::Keyword(Property::Piercing)],
                    },
                },
            ],
        );
        static R: CardDef = grantor("T-R7", &[Color::Red], Some(7000), &[], &[]);
        let reg = Registry::new(vec![&S, &R]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T-S"));
        g.players[0].battle.push(inst(2, "T-R7"));
        assert_eq!(effective_dp(&g, &reg, 1), 8000, "5000 + the reader's 3000");
        assert!(
            has_keyword(&g, &reg, 2, Property::Piercing),
            "7000 ≤ the source's EFFECTIVE 8000 — the base DP pass saw only its printed 5000"
        );
    }

    // TERMINATION 1: a persistent closure that asks about the very instance it is landing on.
    // BT11-042 Angewomon ("while you have a purple Digimon in play") is exactly this shape — it
    // walks the controller's battle area, its own carrier included, asking `effective_colors`.
    // Routed through `PersistentCtx`, the question costs a level and bottoms out; asked through
    // the free function it restarts at `ReadDepth::FULL` and never bottoms out at all.
    #[test]
    fn self_referential_colour_read_terminates() {
        static SELFREAD: CardDef = grantor(
            "T-SELF",
            &[Color::Yellow],
            Some(2000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|pctx| {
                    if pctx
                        .effective_colors(pctx.self_iid.as_ref().unwrap())
                        .contains(&Color::Purple)
                    {
                        vec![Modifier::Dp(1000)]
                    } else {
                        vec![]
                    }
                }),
            }],
        );
        let reg = Registry::new(vec![&SELFREAD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T-SELF"));
        assert_eq!(effective_dp(&g, &reg, 1), 2000, "yellow: no bonus, finite");
    }

    /// Review triage — the measurement `ReadDepth::FULL` is chosen against, kept as a
    /// test so the next person to touch that number re-runs it instead of trusting a comment. The
    /// comment it replaces was wrong: it quoted 4 as the deepest convergence, which is actually the
    /// OSCILLATOR'S PERIOD (see `oscillating_board_terminates_and_lands_on_a_cycle_value`) — a
    /// board that never converges at all. Nothing we can build converges deeper than 3.
    ///
    /// `settles_at(iid)` is the smallest `d` with `S_d == S_{d+1}` over the WHOLE modifier vector
    /// (stricter than any derived quantity), or `None` if no level in range is a fixed point.
    ///
    /// Each conditional link consumes one level for both colours and keywords.
    /// This suite exercises chains up to three links. `FULL` is a finite read limit.
    #[test]
    fn read_depth_full_clears_the_deepest_chain_we_can_build() {
        fn settles_at(g: &Game, reg: &Registry, iid: Iid) -> Option<u8> {
            (0u8..=12).find(|&d| {
                collect_modifiers_at(g, reg, iid, ReadBudget::at(ReadDepth(d)))
                    == collect_modifiers_at(g, reg, iid, ReadBudget::at(ReadDepth(d + 1)))
            })
        }

        // Chain A — colours. R is printed blue; each link repaints it, and the NEXT link's
        // `Scope::YourColor` can only see that repaint one level up. Three links ⇒ settles at 3,
        // the deepest of anything here: one level per link is the growth law.
        static R: CardDef = grantor("T-DR", &[Color::Blue], Some(1000), &[], &[]);
        const fn repaint(number: &'static str, from: Color, to: Color) -> CardDef {
            grantor(
                number,
                &[Color::Black],
                Some(1000),
                &[],
                match (from, to) {
                    (Color::Blue, _) => &[Persistent {
                        active_at: ActiveAt::Top,
                        scope: Scope::YourColor(Color::Blue),
                        turn: TurnScope::Always,
                        apply: PersistentApply::DpAndKeyword(|_| {
                            vec![Modifier::AddColor(Color::Green)]
                        }),
                    }],
                    (Color::Green, _) => &[Persistent {
                        active_at: ActiveAt::Top,
                        scope: Scope::YourColor(Color::Green),
                        turn: TurnScope::Always,
                        apply: PersistentApply::DpAndKeyword(|_| {
                            vec![Modifier::AddColor(Color::Yellow)]
                        }),
                    }],
                    _ => &[Persistent {
                        active_at: ActiveAt::Top,
                        scope: Scope::YourColor(Color::Yellow),
                        turn: TurnScope::Always,
                        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(3000)]),
                    }],
                },
            )
        }
        static L1: CardDef = repaint("T-DL1", Color::Blue, Color::Green);
        static L2: CardDef = repaint("T-DL2", Color::Green, Color::Yellow);
        static L3: CardDef = repaint("T-DL3", Color::Yellow, Color::Red);
        let reg = Registry::new(vec![&R, &L1, &L2, &L3]);
        let mut g = Game::new();
        for (iid, card) in [(1, "T-DR"), (2, "T-DL1"), (3, "T-DL2"), (4, "T-DL3")] {
            g.players[0].battle.push(inst(iid, card));
        }
        assert_eq!(
            settles_at(&g, &reg, 1),
            Some(3),
            "three colour links ⇒ three levels"
        );

        // Chain B — keywords. A printed icon is visible at EVERY level (the printed check runs
        // before the fold), so a gate over it lands at level 1 and the chain is one level shorter
        // than the colour one for the same number of links.
        static KX: CardDef = grantor("T-DX", &[Color::Red], Some(5000), &[Property::Reboot], &[]);
        const fn gate(number: &'static str, ps: &'static [Persistent]) -> CardDef {
            grantor(number, &[Color::Red], Some(1000), &[], ps)
        }
        static KG1: CardDef = gate(
            "T-DG1",
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordGate {
                    reads: Property::Reboot,
                    grants: &[Property::Jamming],
                },
            }],
        );
        static KG2: CardDef = gate(
            "T-DG2",
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordGate {
                    reads: Property::Jamming,
                    grants: &[Property::Rush],
                },
            }],
        );
        static KG3: CardDef = gate(
            "T-DG3",
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordGate {
                    reads: Property::Rush,
                    grants: &[Property::Blocker],
                },
            }],
        );
        let kreg = Registry::new(vec![&KX, &KG1, &KG2, &KG3]);
        let mut kg = Game::new();
        for (iid, card) in [(1, "T-DX"), (2, "T-DG1"), (3, "T-DG2"), (4, "T-DG3")] {
            kg.players[0].battle.push(inst(iid, card));
        }
        assert_eq!(
            settles_at(&kg, &kreg, 1),
            Some(3),
            "three keyword links ⇒ three levels — the same law as the colour chain, even though \
             the printed icon at the head of it costs nothing"
        );
        assert!(
            has_keyword(&kg, &kreg, 1, Property::Blocker),
            "the whole chain is live at FULL"
        );

        // `FULL` sits above both with room to spare — that headroom is the whole point of the
        // number, and it is what this test pins.
        assert!(
            ReadDepth::FULL > ReadDepth(3),
            "FULL must clear the deepest measured convergence"
        );
    }

    // STAGE B (review triage): a name is read as a CONDITION ("while it has [X] in its
    // name, …"), not a value that can itself be granted (no `Scope`/`PersistentApply` variant
    // produces `Modifier::NameOverride` directly — it comes ONLY from the recipient's OWN
    // `BuffKind::OverrideCardInfo` buff, folded in `collect_static_and_timed` at EVERY depth
    // including `STATIC`). That is exactly why the PREVIOUS version of this test could not catch a
    // `.nested()` regression: it compared a `KeywordGate` chain's settle depth against an identical
    // chain whose deepest link ALSO checked `pctx.name_contains` against a card's OWN PRINTED name
    // — and a card with no persistent dependency of its own returns the IDENTICAL
    // `collect_modifiers_at` result at every depth, so a printed-name check answers the same
    // regardless of which budget it spends. Verified directly: mutating `Board::name_contains`
    // from `self.depth` to `self.depth.nested()` left that version's assertions — and all other
    // 15,206 tests — green.
    //
    // To make the OVERRIDE half depth-sensitive, the §15-15-5 DORMANCY of the override buff must
    // itself depend on the fold depth — which happens when the IMMUNITY silencing it is granted by
    // a PERSISTENT (skipped wholesale at `ReadDepth::STATIC`, live at every level above it). Board:
    // * X (iid 1) is hand-stamped with a `BuffKind::OverrideCardInfo` naming it "T-OVR", carrying
    //   `EffectProvenance { granter: <opponent>, .. }` — as if an opponent's KingSukamon-style
    //   effect had renamed it (BT11-043), built directly the way `Sim::op_override_card_info` would
    //   have landed it (the buff itself is never granted BY a `Persistent` — see the note above).
    // * IMMUNE (iid 2) is a friendly `Scope::YourAll` source unconditionally granting
    //   `Modifier::Immune(OpponentAllEffects)` — live at every depth `!= STATIC`, absent AT static.
    //   §15-1-3 then makes X's override DORMANT (opponent-granted, general immunity) whenever
    //   IMMUNE's grant is visible, and LIVE when it is not.
    // * READER (iid 3) is a `Scope::This` `KeywordCounter` closure — the ONE probe under test —
    //   asking `pctx.name_contains(1, "OVR")` and granting itself ＜Blocker＞ when true.
    //
    // `collect_modifiers_at(READER, D)` scans READER's own persistent with a `PersistentCtx` at
    // `D.nested()` (`PersistentScan::source_ctx`), so the closure's OWN budget is `D - 1`. A
    // CORRECT `name_contains` spends exactly that: `collect_modifiers_at(X, D - 1)`, which sees
    // IMMUNE (non-static) once `D - 1 >= 1`, i.e. `D >= 2` — so READER's grant is LIVE at `D == 1`
    // and GONE at every `D >= 2`. A `.nested()` regression would instead spend
    // `(D - 1).nested() == D - 2`, which only clears IMMUNE's `!= STATIC` floor at `D >= 3` — so at
    // `D == 2` the buggy code still finds the override live and WRONGLY keeps granting ＜Blocker＞,
    // one level later than correct. `D == 2` is the exact level this test pins.
    //
    // MUTATION PROOF (review triage): flipping `Board::name_contains`'s `self.depth` to
    // `self.depth.nested()` makes the `D == 2` assertion below fail on its own message — verified,
    // reverted by exact text-reverse-replacement, `git diff` clean.
    #[test]
    fn name_condition_costs_the_same_one_level_as_a_keyword_condition() {
        static X: CardDef = grantor("T-OVX", &[Color::Red], Some(1000), &[], &[]);
        static IMMUNE: CardDef = grantor(
            "T-IMM",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
                }),
            }],
        );
        static READER: CardDef = grantor(
            "T-RDR",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordCounter(|pctx| {
                    if pctx.name_contains(1, "OVR") {
                        vec![Modifier::Keyword(Property::Blocker)]
                    } else {
                        Vec::new()
                    }
                }),
            }],
        );
        let reg = Registry::new(vec![&X, &IMMUNE, &READER]);
        let mut g = Game::new();
        for (iid, card) in [(1, "T-OVX"), (2, "T-IMM"), (3, "T-RDR")] {
            g.players[0].battle.push(inst(iid, card));
        }
        // Hand-stamp X's override directly — mechanism grants `Modifier::NameOverride`
        // ONLY from a card's own buff, never through a `Persistent` (see the STAGE B note above),
        // so this is how a real `Op::OverrideCardInfo` apply site would have landed it (Q2080).
        g.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::OverrideCardInfo {
                name: Some("T-OVR".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::Permanent,
            Some(EffectProvenance {
                source_iid: None,
                granter: 1,
                source_types: EffectTypeSet::EMPTY,
            }),
        ));

        let reader_has_blocker = |d: u8| {
            collect_modifiers_at(&g, &reg, 3, ReadBudget::at(ReadDepth(d)))
                .contains(&Modifier::Keyword(Property::Blocker))
        };
        assert!(
            reader_has_blocker(1),
            "D=1: READER's own budget is D-1=0 (STATIC) — IMMUNE's persistent grant is skipped \
             there, X's override is still live, and \"T-OVR\" contains \"OVR\""
        );
        // THE DISCRIMINATING CASE — a `self.depth.nested()` regression flips exactly this one.
        assert!(
            !reader_has_blocker(2),
            "D=2: READER's own budget is D-1=1 (non-static) — IMMUNE's grant is now visible, X's \
             override goes DORMANT (§15-15-5, opponent-granted immunity), and the printed name \
             \"T-OVX\" does not contain \"OVR\". A `.nested()` regression would instead spend \
             D-2=0 (STATIC) here, still miss IMMUNE, and wrongly keep the override live"
        );
        assert!(
            !reader_has_blocker(3),
            "stays gone as the budget grows past the level the override went dormant"
        );
    }

    // Review triage: the missing twin of the test above — `Board::name_is` had NO
    // depth test at all, and no shipped card calls `pctx.name_is` from a persistent (all three
    // shipped in-persistent name readers — EX1-005's inherited DP, BT14-086's Mind Link host
    // predicate, BT17-069's rule-lock condition — use `name_contains`), so this half of the read
    // has never been exercised through a persistent-closure path. Identical board and
    // reasoning to the CONTAINS test above, with `name_is` asked for an EXACT match instead: X's
    // override is stamped "T-OVR-IS" and READER asks `pctx.name_is(1, "T-OVR-IS")`, which is true
    // only while the override is live and false once it falls back to the printed name "T-OVX".
    //
    // MUTATION PROOF (review triage): flipping `Board::name_is`'s `self.depth` to
    // `self.depth.nested()` makes the `D == 2` assertion below fail on its own message — verified,
    // reverted by exact text-reverse-replacement, `git diff` clean.
    #[test]
    fn name_is_condition_costs_the_same_one_level_as_a_keyword_condition() {
        static X: CardDef = grantor("T-OVX2", &[Color::Red], Some(1000), &[], &[]);
        static IMMUNE: CardDef = grantor(
            "T-IMM2",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
                }),
            }],
        );
        static READER: CardDef = grantor(
            "T-RDR2",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordCounter(|pctx| {
                    if pctx.name_is(1, "T-OVR-IS") {
                        vec![Modifier::Keyword(Property::Blocker)]
                    } else {
                        Vec::new()
                    }
                }),
            }],
        );
        let reg = Registry::new(vec![&X, &IMMUNE, &READER]);
        let mut g = Game::new();
        for (iid, card) in [(1, "T-OVX2"), (2, "T-IMM2"), (3, "T-RDR2")] {
            g.players[0].battle.push(inst(iid, card));
        }
        g.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::OverrideCardInfo {
                name: Some("T-OVR-IS".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::Permanent,
            Some(EffectProvenance {
                source_iid: None,
                granter: 1,
                source_types: EffectTypeSet::EMPTY,
            }),
        ));

        let reader_has_blocker = |d: u8| {
            collect_modifiers_at(&g, &reg, 3, ReadBudget::at(ReadDepth(d)))
                .contains(&Modifier::Keyword(Property::Blocker))
        };
        assert!(
            reader_has_blocker(1),
            "D=1: READER's own budget is D-1=0 (STATIC) — IMMUNE's grant is skipped there, X's \
             override is still live, and it equals \"T-OVR-IS\" exactly"
        );
        assert!(
            !reader_has_blocker(2),
            "D=2: READER's own budget is D-1=1 (non-static) — IMMUNE's grant is now visible, X's \
             override goes DORMANT, and the printed name \"T-OVX2\" != \"T-OVR-IS\". A \
             `.nested()` regression would instead spend D-2=0 (STATIC) here, still miss IMMUNE, \
             and wrongly keep the override live"
        );
        assert!(
            !reader_has_blocker(3),
            "stays gone as the budget grows past the level the override went dormant"
        );
    }

    // × : an `OverrideCardInfo` buff granted by the OPPONENT goes DORMANT under a
    // general immunity (§15-15-5) — Q2080's printed-colour REPLACEMENT then falls back to the
    // printed colour, exactly like any other dormant buff. The recipient's OWN `[All
    // Turns]` `AddColor` grant is a SEPARATE persistent (self-scoped, not opponent-granted, not
    // even a candidate for the same gate — `persistent_gate` only ever records OPPONENT-scoped
    // grants or a negative `Dp`), so it stays live throughout, independent of whether the override
    // buff beside it is live or dormant.
    //
    #[test]
    fn dormant_override_restores_printed_colour_without_disturbing_a_live_addcolor_grant() {
        static X: CardDef = grantor(
            "T-DORM-X",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Green)]),
            }],
        );
        static IMMUNE: CardDef = grantor(
            "T-DORM-IMM",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
                }),
            }],
        );

        let stamp_override = |g: &mut Game| {
            // Hand-stamp an OPPONENT-granted override, as `Op::OverrideCardInfo` would have
            // landed it.
            g.players[0].battle[0].buffs.push(Buff::from_effect(
                BuffKind::OverrideCardInfo {
                    name: None,
                    colors: vec![Color::White],
                    base_dp: None,
                },
                crate::DurationData::Permanent,
                Some(EffectProvenance {
                    source_iid: None,
                    granter: 1,
                    source_types: EffectTypeSet::EMPTY,
                }),
            ));
        };

        // LIVE: no IMMUNE on the board — the override applies, unioned with X's own gained green.
        {
            let reg = Registry::new(vec![&X]);
            let mut g = Game::new();
            g.players[0].battle.push(inst(1, "T-DORM-X"));
            stamp_override(&mut g);
            let colors = effective_colors(&g, &reg, 1);
            assert!(colors.contains(&Color::White), "the live override applies");
            assert!(!colors.contains(&Color::Red), "printed red was replaced");
            assert!(
                colors.contains(&Color::Green),
                "the [All Turns]-gained green survives the live override"
            );
        }

        // DORMANT: IMMUNE makes X generally immune to its opponent (the override's granter) —
        // §15-15-5 — so the whole `OverrideCardInfo` buff (colour+name+DP as one unit)
        // goes dormant and `mods` carries no `OverrideColors` at all.
        {
            let reg = Registry::new(vec![&X, &IMMUNE]);
            let mut g = Game::new();
            for (iid, card) in [(1, "T-DORM-X"), (2, "T-DORM-IMM")] {
                g.players[0].battle.push(inst(iid, card));
            }
            stamp_override(&mut g);
            let colors = effective_colors(&g, &reg, 1);
            assert!(
                colors.contains(&Color::Red),
                "the override is dormant (opponent-granted, general immunity) — printed red \
                 falls back"
            );
            assert!(
                !colors.contains(&Color::White),
                "the dormant override's colour must not apply"
            );
            assert!(
                colors.contains(&Color::Green),
                "X's own [All Turns] AddColor(Green) is a DIFFERENT, self-granted persistent — \
                 untouched by the override buff's dormancy either way"
            );
        }
    }

    // Review triage (item 2): Q3031 (BT18-078's own Q&A) — a SECOND "change the original
    // color" effect overwrites the first ("the original color is changed to the most recent
    // color"). `effective_colors_with` picking the §15-12-2-3 winner among the `OverrideColors`
    // contributions (`winning_card_info`; both buffs here are timed, so recency decides
    // and the SECOND still wins — this case reads the same before and after that change) and the
    // Union unconditionally adding every `AddColor` are two independent mechanisms
    // that happen to share one function — nothing pinned that they compose correctly together.
    // `base_dp_from` has the equivalent "most-recent-override-wins" case in its own
    // `base_dp_truth_table` unit test above; this follows the same shape for colour, plus the
    // union half `base_dp_from` has no equivalent of.
    //
    // Board: X prints Red, self-grants `AddColor(Green)` unconditionally (`[All Turns]`, like the
    // DORM-X card above), then receives TWO `OverrideCardInfo` buffs in sequence — first Purple,
    // then Blue — as two independent "change the original colour" effects would land them
    // (`recipient_inst.buffs.iter().enumerate()` folds in push order, so the SECOND buff is last).
    // Both properties are asserted together: the SECOND override (Blue) is what lands, not the
    // first (Purple) or the printed Red, AND the effect-granted Green is still there.
    #[test]
    fn second_override_wins_but_union_with_gained_addcolor_still_holds() {
        static X: CardDef = grantor(
            "T-Q3031-X",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Green)]),
            }],
        );
        let reg = Registry::new(vec![&X]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T-Q3031-X"));
        for c in [Color::Purple, Color::Blue] {
            g.players[0].battle[0].buffs.push(Buff::from_effect(
                BuffKind::OverrideCardInfo {
                    name: None,
                    colors: vec![c],
                    base_dp: None,
                },
                crate::DurationData::Permanent,
                None,
            ));
        }
        let colors = effective_colors(&g, &reg, 1);
        assert!(
            colors.contains(&Color::Blue),
            "Q3031: the SECOND (most recent) override colour lands"
        );
        assert!(
            !colors.contains(&Color::Purple),
            "Q3031: the FIRST override colour is overwritten, not kept alongside the second"
        );
        assert!(
            !colors.contains(&Color::Red),
            "the printed colour was replaced by whichever override is live"
        );
        assert!(
            colors.contains(&Color::Green),
            "the [All Turns]-gained Green survives BOTH overrides — the two \
             mechanisms (most-recent-override-wins, and the AddColor union) are orthogonal"
        );
    }

    // Review triage (item 3): the union's `if !colors.contains(c)` dedup guard
    // (`effective_colors_with`) is untested — nothing exercises the override colour and a gained
    // `AddColor` being the SAME colour. Board: X prints Red, self-grants `AddColor(Green)`
    // unconditionally, and receives an override that ALSO changes the original colour to Green —
    // the union must not produce a duplicate Green entry.
    #[test]
    fn override_and_gained_addcolor_same_colour_does_not_duplicate() {
        static X: CardDef = grantor(
            "T-DEDUP-X",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Green)]),
            }],
        );
        let reg = Registry::new(vec![&X]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T-DEDUP-X"));
        g.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::OverrideCardInfo {
                name: None,
                colors: vec![Color::Green],
                base_dp: None,
            },
            crate::DurationData::Permanent,
            None,
        ));
        let colors = effective_colors(&g, &reg, 1);
        assert_eq!(
            colors.iter().filter(|c| **c == Color::Green).count(),
            1,
            "the override colour and the gained AddColor colour are the SAME (Green) — the union \
             dedup guard must produce exactly one entry, not two"
        );
        assert!(
            !colors.contains(&Color::Red),
            "the printed colour was replaced"
        );
    }

    // The CONTAINS mirror of `override_keeps_targets_gained_stack_name_q2082` — a direct
    // unit test of `name_matches_contains_at` (the BT11-043 card test exercises the `_is` sibling
    // only; both functions got the identical fix). A hand-built board so `gains_low_level_stack_names`
    // can be set without going through a real card's digivolution requirements.
    //
    #[test]
    fn override_contains_unions_with_gained_stack_name() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "グレイモン-like",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            gains_low_level_stack_names: Some(TurnScope::Always),
            ..CardDef::EMPTY
        };
        static UNDER: CardDef = CardDef {
            number: "T-UNDER",
            name: "アグモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&TOP, &UNDER]);
        let mut g = Game::new();
        let mut carrier = inst(1, "T-UNDER");
        carrier.stack_mut().push("T-TOP".into()); // T-TOP on top of the Lv.3 under-card
        g.players[0].battle.push(carrier);
        g.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::OverrideCardInfo {
                name: Some("スカモン".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::Permanent,
            None,
        ));
        assert!(
            name_matches_contains(&g, &reg, 1, "スカ"),
            "the override name matches"
        );
        assert!(
            name_matches_contains(&g, &reg, 1, "アグ"),
            "the gained under-card name [アグモン] still contains-matches \"Agu\""
        );
        assert!(
            !name_matches_contains(&g, &reg, 1, "Grey"),
            "the printed top name was REPLACED, not unioned"
        );
    }

    // A board whose modifier iteration has no fixed point.
    //
    // X prints 5000 DP. `OSC` grants ＜Blocker＞ while X has ≥4000 DP; `DRAIN` takes 2000 DP away
    // while X has ＜Blocker＞. Each level flips the pair, on a period of 4:
    //   S0 5000, no ＜Blocker＞   S1 5000 + ＜Blocker＞   S2 3000 + ＜Blocker＞
    //   S3 3000, no ＜Blocker＞   S4 5000, no ＜Blocker＞ (= S0) …
    // The official rules describe this state as "both persistent effects overlap" (§15-8-2-4) and
    // say nothing about what the resulting DP is — §18-3 governs only processing loops, and no
    // processing happens here. So the answer is whatever level the budget stops at: an engineering
    // decision, recorded as such, NOT a claim about official behaviour.
    #[test]
    fn oscillating_board_terminates_and_lands_on_a_cycle_value() {
        static OSC: CardDef = grantor(
            "T-OSC",
            &[Color::Red],
            Some(5000),
            &[],
            &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 4000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordReader(|pctx| {
                        if pctx.has_keyword(pctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                            vec![NonKeywordModifier::Dp(-2000)]
                        } else {
                            vec![]
                        }
                    }),
                },
            ],
        );
        let reg = Registry::new(vec![&OSC]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T-OSC"));
        // The cycle, level by level — this is the measurement the limitation entry cites.
        let by_level: Vec<i32> = (0..=8)
            .map(|d| effective_dp_at(&g, &reg, 1, ReadBudget::at(ReadDepth(d))))
            .collect();
        assert_eq!(
            by_level,
            vec![5000, 5000, 3000, 3000, 5000, 5000, 3000, 3000, 5000],
            "period-4 oscillation: no depth is a fixed point"
        );
        assert_eq!(
            settled_modifiers(&g, &reg, 1, ReadBudget::FULL).err(),
            Some(EngineFault::PersistentReadDidNotSettle { iid: 1 })
        );
    }

    // Count shared folds, rather than elapsed time, to catch repeated-query expansion.
    #[test]
    fn a_recipients_questions_cost_one_fold_per_level_not_one_each() {
        /// The recipient every source below interrogates: black, named [Vanillamon], no
        /// persistent of its own.
        static RECIPIENT: CardDef = CardDef {
            number: "T-MEMO-R",
            name: "Vanillamon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        /// One name-CONTAINS question per level, per instance of this card on the board.
        static ASK_CONTAINS: CardDef = grantor(
            "T-MEMO-N1",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourMatching(|d| d.name_contains("Vanilla")),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(100)]),
            }],
        );
        /// One name-IS question.
        static ASK_IS: CardDef = grantor(
            "T-MEMO-N2",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourMatching(|d| d.name_is("Vanillamon")),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(10)]),
            }],
        );
        /// One COLOUR question — the third read path through the same carrier.
        static ASK_COLOR: CardDef = grantor(
            "T-MEMO-C",
            &[Color::Red],
            Some(1000),
            &[],
            &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourMatching(|d| d.has_color(Color::Black)),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1)]),
            }],
        );

        // `copies` instances of each asker ⇒ k = 3 × copies questions about iid 1 per level.
        let folds_for = |copies: u32| -> u64 {
            let reg = Registry::new(vec![&RECIPIENT, &ASK_CONTAINS, &ASK_IS, &ASK_COLOR]);
            let mut g = Game::new();
            g.players[0].battle.push(inst(1, "T-MEMO-R"));
            let mut iid = 2;
            for _ in 0..copies {
                for card in ["T-MEMO-N1", "T-MEMO-N2", "T-MEMO-C"] {
                    g.players[0].battle.push(inst(iid, card));
                    iid += 1;
                }
            }
            let (mods, folds) = fold_count::measure(|| collect_modifiers(&g, &reg, 1));
            // Non-vacuity: all three questions were actually ASKED and answered true. A mutation
            // that skipped the scan entirely would also make the counts small and equal.
            for (m, who) in [
                (Modifier::Dp(100), "name_contains"),
                (Modifier::Dp(10), "name_is"),
                (Modifier::Dp(1), "has_color"),
            ] {
                assert!(
                    mods.contains(&m),
                    "the {who} question must have been asked and matched — otherwise the count \
                     below measures a scan that never ran"
                );
            }
            folds
        };

        let k3 = folds_for(1);
        let k9 = folds_for(3);
        // Repeated questions reuse each stable round.
        assert_eq!(k3, 3, "one fold per level, not one per question");
        assert_eq!(
            k9, k3,
            "tripling the questions about the same recipient at the same depth must not change \
             the number of folds — they are one question. Without the memo this is {k9} vs {k3}"
        );
    }

    // ── The read budget's floor covers EVERY handle method ───────────────────────────────────
    //
    // A persistent closure holds a `Board` carrying the fold's REMAINING budget, and every method
    // on it spends that budget — otherwise the recursion has no floor. Two methods used to hand
    // their board to an unbudgeted read instead: `effect_is_dormant` and `as_if_top` restarted at
    // `ReadDepth::FULL`, so a closure asking either one re-entered the whole fold, which re-ran
    // the closure, which restarted it again. Both tests below stack-overflow on that version.

    /// Withholds its grant while an opponent Digimon effect can't reach it — the §15-15-5
    /// question, asked from INSIDE the fold.
    static ASKS_DORMANCY: CardDef = grantor(
        "T-DORM",
        &[Color::Red],
        Some(3000),
        &[],
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordReader(|pctx| {
                let barred = pctx.game.runtime().effect_is_dormant(
                    pctx.registry.raw(),
                    pctx.runtime_iid(),
                    EffectProvenance {
                        source_iid: None,
                        granter: 1,
                        source_types: EffectTypeSet::of(EffectType::Digimon),
                    },
                );
                if barred {
                    Vec::new()
                } else {
                    vec![NonKeywordModifier::Dp(500)]
                }
            }),
        }],
    );

    #[test]
    fn a_closure_asking_about_dormancy_spends_the_folds_budget() {
        let reg = Registry::new(vec![&ASKS_DORMANCY]);
        let read = |immune: bool| -> (Vec<Modifier>, u64) {
            let mut g = Game::new();
            let mut me = inst(1, "T-DORM");
            if immune {
                me.buffs.push(Buff::rule(
                    BuffKind::Immune(Immunity::OpponentDigimonEffects),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].battle.push(me);
            fold_count::measure(|| collect_modifiers(&g, &reg, 1))
        };
        let (open, open_folds) = read(false);
        let (immune, immune_folds) = read(true);
        // Non-vacuity: the read really looks at the board — flipping the immunity flips the answer.
        assert!(
            open.contains(&Modifier::Dp(500)),
            "nothing bars the grant, so the closure keeps it"
        );
        assert!(
            !immune.contains(&Modifier::Dp(500)),
            "the closure saw the §15-15-5 bar"
        );
        // The stable rounds share their nested answers across the closure reads.
        assert_eq!(
            (open_folds, immune_folds),
            (3, 2),
            "the immunity read must spend the handle's budget, not start a fresh full one"
        );
    }

    /// The hypothetical top `ASKS_AS_IF_TOP` judges: printed blue, so a green answer can only come
    /// from the instance's own colour grants — the read that folds.
    static AS_IF_BLUE: CardDef = CardDef {
        number: "T-ASIF-B",
        name: "T-ASIF-B",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    /// Judges a hypothetical top from inside the fold — the `as_if_top` half of the same door.
    static ASKS_AS_IF_TOP: CardDef = grantor(
        "T-ASIF",
        &[Color::Red],
        Some(3000),
        &[],
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordReader(|pctx| {
                let green = pctx
                    .game
                    .runtime()
                    .as_if_top(pctx.registry.raw(), pctx.runtime_iid(), &AS_IF_BLUE)
                    .has_color(Color::Green);
                if green {
                    vec![NonKeywordModifier::Dp(700)]
                } else {
                    Vec::new()
                }
            }),
        }],
    );

    #[test]
    fn a_closure_judging_a_hypothetical_top_spends_the_folds_budget() {
        let reg = Registry::new(vec![&ASKS_AS_IF_TOP, &AS_IF_BLUE]);
        let read = |green: bool| -> (Vec<Modifier>, u64) {
            let mut g = Game::new();
            let mut me = inst(1, "T-ASIF");
            if green {
                me.buffs.push(Buff::rule(
                    BuffKind::AddColor(Color::Green),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].battle.push(me);
            fold_count::measure(|| collect_modifiers(&g, &reg, 1))
        };
        let (with, with_folds) = read(true);
        let (without, without_folds) = read(false);
        // Non-vacuity: the colour really comes off the board, not off the hypothetical print.
        assert!(
            with.contains(&Modifier::Dp(700)),
            "the instance's granted green reaches the as-if-top read"
        );
        assert!(
            !without.contains(&Modifier::Dp(700)),
            "a printed-blue hypothetical top is not green on its own"
        );
        assert_eq!(
            (with_folds, without_folds),
            (3, 2),
            "the as-if-top read must spend the handle's budget, not start a fresh full one"
        );
    }

    // ── §4-3 / Q2228 / Q2229: what a persistent source IS while it grants ────────────────────
    //
    // A persistent's §15-2-1-1 effect type used to be read off the source card's PRINTED
    // category, so a Tamer the board treats as a Digimon put its grant out as a Tamer effect
    // only — and a recipient that "isn't affected by your opponent's Digimon effects" took it
    // anyway. Q2228/Q2229 say the treated Tamer IS a Digimon while staying a Tamer, so the
    // grant is both.

    /// The recipient of the two provenance tests: a plain Digimon.
    static PROV_RECIPIENT: CardDef = CardDef {
        number: "T-449-R",
        name: "T-449-R",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };
    /// A TAMER printing "your opponent's Digimon get -1000 DP" — the shape the shipped pool
    /// cannot spell today (none of the cards an effect can turn into a Digimon prints a
    /// persistent), which is why the board is written out rather than found.
    static PROV_TAMER: CardDef = CardDef {
        number: "T-449-T",
        name: "T-449-T",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|_, _| true),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-1000)]),
        }],
        ..CardDef::EMPTY
    };

    /// P0's Digimon (iid 1) is immune to the opponent's DIGIMON effects; P1's Tamer (iid 2)
    /// reduces it by 1000, and `treated` decides whether the board also treats that Tamer as a
    /// 3000-DP Digimon for the turn.
    #[cfg(test)]
    fn prov_board(treated: bool) -> Vec<Modifier> {
        let reg = Registry::new(vec![&PROV_RECIPIENT, &PROV_TAMER]);
        let mut g = Game::new();
        let mut me = inst(1, "T-449-R");
        me.buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentDigimonEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(me);
        let mut them = inst(2, "T-449-T");
        if treated {
            them.buffs.push(Buff::rule(
                BuffKind::TreatTamerAsDigimon { dp: 3000 },
                crate::DurationData::ThisTurn,
            ));
        }
        g.players[1].battle.push(them);
        collect_modifiers(&g, &reg, 1)
    }

    #[test]
    fn a_treated_tamers_persistent_is_a_digimon_effect_too() {
        // Control: an untreated Tamer puts out a TAMER effect, which this immunity does not name.
        assert!(
            prov_board(false).contains(&Modifier::Dp(-1000)),
            "\"not affected by your opponent's DIGIMON effects\" must not bar a Tamer's effect"
        );
        // Q2228/Q2229: treated as a Digimon ⇒ the same grant is ALSO a Digimon effect ⇒ barred.
        assert!(
            !prov_board(true).contains(&Modifier::Dp(-1000)),
            "a Tamer the board treats as a Digimon grants as a Digimon effect (Q2228/Q2229), so \
             the recipient's \"not affected by your opponent's Digimon effects\" bars it"
        );
    }

    /// §4-3-1 (Q2228/Q2229) for the aura recipient gate: BT25-028's "none of your opponent's
    /// Digimon can suspend" reaches a Tamer the board treats as a Digimon, because that Tamer IS
    /// one of your opponent's Digimon while the treatment lasts.
    #[test]
    fn a_restriction_aura_reaches_a_tamer_treated_as_a_digimon() {
        let reg = Registry::new(vec![&PROV_TAMER]);
        let restricted_now = |treated: bool| -> (bool, u64) {
            let mut g = Game::new();
            let mut them = inst(2, "T-449-T");
            if treated {
                them.buffs.push(Buff::rule(
                    BuffKind::TreatTamerAsDigimon { dp: 3000 },
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[1].battle.push(them);
            g.timed_auras.push(TimedAura {
                display_origin: None,
                recipient: None,
                suspended: None,
                dp_source: None,
                id: 0,
                controller: 0,
                dp: 0,
                play_cost: 0,
                digimon_only: false,
                keyword: None,
                requires_keyword: None,
                attack_unsuspended_scope: None,
                restriction: Some(Restriction::Suspend),
                immunity: None,
                max_play_cost: None,
                max_digivolution_cards: None,
                min_level: None,
                max_level: None,
                required_trait: None,
                effect: None,
                side: AuraSide::Opponent,
                provenance: None,
                until: crate::DurationData::ThisTurn,
            });
            let (mods, folds) = fold_count::measure(|| collect_modifiers(&g, &reg, 2));
            (
                mods.contains(&Modifier::Restrict(Restriction::Suspend)),
                folds,
            )
        };
        assert!(
            !restricted_now(false).0,
            "a plain Tamer is not one of \"your opponent's Digimon\""
        );
        assert!(
            restricted_now(true).0,
            "a Tamer treated as a Digimon is (§4-3-1 / Q2228)"
        );
        assert_eq!(
            restricted_now(true).1,
            3,
            "classification shares the stable rounds"
        );
    }

    /// The threshold shares the caller's fold tree; this does not claim the separate
    /// PersistentScan hidden-observer limitation is repaired.
    #[test]
    fn cost_aura_uses_a_finite_fold_and_loads_legacy_without_threshold() {
        static RECIPIENT: CardDef = CardDef {
            number: "T-COST-AURA81",
            name: "Cost aura recipient",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&RECIPIENT]);
        let mut g = Game::new();
        g.players[1].battle.push(inst(1, RECIPIENT.number));
        g.timed_auras.push(TimedAura {
            display_origin: None,
            recipient: None,
            suspended: None,
            dp_source: None,
            id: 0,
            controller: 0,
            dp: 0,
            play_cost: 0,
            digimon_only: false,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: Some(Restriction::AttackPlayers),
            immunity: None,
            max_play_cost: Some(5),
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Opponent,
            provenance: None,
            until: crate::DurationData::ThisTurn,
        });
        let (mods, folds) = fold_count::measure(|| collect_modifiers(&g, &reg, 1));
        assert!(mods.contains(&Modifier::Restrict(Restriction::AttackPlayers)));
        assert_eq!(
            folds, 3,
            "one memoized fold per level after feedback checks"
        );
        let mut old = serde_json::to_value(&g.timed_auras[0]).unwrap();
        old.as_object_mut().unwrap().remove("max_play_cost");
        let restored: TimedAura = serde_json::from_value(old).unwrap();
        assert_eq!(restored.max_play_cost, None);
        assert_eq!(restored.restriction, Some(Restriction::AttackPlayers));
    }

    /// §16-30 half (a) + §4-3: the ＜Collision＞ ＜Blocker＞ grant comes from the ATTACKER, so it
    /// is a Digimon effect whenever the attacker is a Digimon — including a Tamer the board only
    /// treats as one. The defender's "not affected by your opponent's Digimon effects" then bars
    /// the grant (§15-15-5), exactly as it does against a printed Digimon attacker.
    #[test]
    fn a_treated_tamer_attacker_grants_collision_blocker_as_a_digimon() {
        static DEFENDER: CardDef = CardDef {
            number: "T-449-D",
            name: "T-449-D",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&DEFENDER, &PROV_TAMER]);
        let gains_blocker = |treated: bool| -> bool {
            let mut g = Game::new();
            let mut me = inst(1, "T-449-D");
            me.buffs.push(Buff::rule(
                BuffKind::Immune(Immunity::OpponentDigimonEffects),
                crate::DurationData::ThisTurn,
            ));
            g.players[0].battle.push(me);
            let mut attacker = inst(2, "T-449-T");
            attacker.buffs.push(Buff::rule(
                BuffKind::Keyword(Kw::Collision),
                crate::DurationData::ThisTurn,
            ));
            if treated {
                attacker.buffs.push(Buff::rule(
                    BuffKind::TreatTamerAsDigimon { dp: 3000 },
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[1].battle.push(attacker);
            g.current_attack = Some(crate::AttackStateData {
                attack_id: 1,
                attacker: 2,
                target: crate::AttackTargetData::Player,
                attacker_card: None,
                target_card: None,
                declared_target: Some(crate::AttackTargetData::Player),
                declared_target_card: None,
                ended: false,
                piercing_pending: false,
                by_execute: false,
            });
            has_keyword(&g, &reg, 1, Property::Blocker)
        };
        // Control: an untreated Tamer's ＜Collision＞ grant is a Tamer effect, which this immunity
        // does not name — the defender gains ＜Blocker＞ and is forced to block.
        assert!(
            gains_blocker(false),
            "\"not affected by your opponent's DIGIMON effects\" must not bar a Tamer's grant"
        );
        assert!(
            !gains_blocker(true),
            "an attacker the board treats as a Digimon grants ＜Blocker＞ as a Digimon effect \
             (Q2228/Q2229), so the immune defender does not gain it"
        );
    }

    /// A Tamer printing the SAME opponent-scoped reduction THREE times — same instances, three
    /// times the questions.
    static PROV_TAMER_3: CardDef = CardDef {
        number: "T-449-T3",
        name: "T-449-T3",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        persistent: &[
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::OpponentInstanceMatching(|_, _| true),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-100)]),
            },
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::OpponentInstanceMatching(|_, _| true),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-10)]),
            },
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::OpponentInstanceMatching(|_, _| true),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-1)]),
            },
        ],
        ..CardDef::EMPTY
    };

    /// Repeated source classification must share answers instead of multiplying folds.
    #[test]
    fn asking_a_source_what_it_is_now_costs_one_fold_per_instance_per_level() {
        // `card` is what BOTH sides play: one gateable entry per source, or three of them.
        let folds_for = |card: &'static CardDef, opponents: u32| -> u64 {
            let reg = Registry::new(vec![&PROV_RECIPIENT, card]);
            let mut g = Game::new();
            g.players[0].battle.push(inst(1, "T-449-R"));
            // A source on the RECIPIENT's own side too, so each opposing source's classification
            // is itself a fold with a source to classify — the alternating chain.
            g.players[0].battle.push(inst(2, card.number));
            for i in 0..opponents {
                g.players[1].battle.push(inst(3 + i, card.number));
            }
            let (mods, folds) = fold_count::measure(|| collect_modifiers(&g, &reg, 1));
            // Non-vacuity: the opponent-scoped grants really landed, so the count measures a scan
            // that ran rather than one that found nothing to gate.
            assert!(
                mods.iter().any(|m| matches!(m, Modifier::Dp(d) if *d < 0)),
                "the opponent-scoped reduction must have landed — otherwise the count below \
                 measures a scan that never happened"
            );
            folds
        };
        let one_entry = folds_for(&PROV_TAMER, 1);
        let three_entries = folds_for(&PROV_TAMER_3, 1);
        let three_sources = folds_for(&PROV_TAMER, 3);
        assert_eq!(one_entry, 9, "one static fold and shared stable rounds");
        assert_eq!(
            three_entries, one_entry,
            "tripling questions about the same instances must reuse their previous state"
        );
        assert_eq!(
            three_sources, 15,
            "two extra sources add folds linearly, without multiplying questions"
        );
    }
}

/// The current-state answers a [`LiveCard`] gives — DP, play cost, card-type
/// membership, keyword possession — versus the `printed_` reads, on a board that changed all of
/// them. Each question must agree with the engine's own single fold (`effective_dp`,
/// `effective_play_cost`, `has_keyword`, `Reader::is_field_digimon`), because it IS that fold.
#[cfg(test)]
mod reveal_reference_visibility_tests {
    use crate::*;

    static WARRIOR: CardDef = CardDef {
        number: "T444-W",
        name: "Warriormon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Rush],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T444-T",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T444-E",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: Iid, card: &str) -> Instance {
        Instance {
            iid,
            stack: vec![card.into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    fn board() -> (Game, Registry) {
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T444-W"));
        g.players[0].battle.push(inst(2, "T444-T"));
        g.players[0].battle.push(inst(3, "T444-E"));
        (g, Registry::new(vec![&WARRIOR, &TAMER, &EGG]))
    }

    /// The unprefixed questions answer the BOARD; the `printed_` ones answer the print. Revert
    /// any LiveCard current-state method to its printed field and the matching assertion here
    /// goes red (the mutation target for the machinery itself).
    #[test]
    fn a_live_card_answers_what_it_is_now_not_what_it_was_printed_as() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.extend([
            Buff::rule(BuffKind::Dp(2000), crate::DurationData::ThisTurn),
            Buff::rule(BuffKind::PlayCost(-2), crate::DurationData::ThisTurn),
            Buff::rule(
                BuffKind::Keyword(Kw::Blocker),
                crate::DurationData::ThisTurn,
            ),
        ]);

        let live = FieldCard::at(&g, &reg, 1).expect("iid 1 stands in battle");
        // DP: one fold — printed 4000 + 2000, while printed_dp stays the print.
        assert_eq!(live.dp(), 6000, "current DP folds the +2000 buff");
        assert_eq!(live.dp(), effective_dp(&g, &reg, 1), "same fold");
        assert_eq!(live.printed_dp(), 4000);
        // Play cost: one fold — printed 5 − 2, floored elsewhere at 0.
        assert_eq!(live.play_cost(), 3, "current cost folds the −2");
        assert_eq!(live.play_cost(), effective_play_cost(&g, &reg, 1));
        assert_eq!(live.printed_play_cost(), 5);
        // Keywords: printed icon AND granted keyword both answer; the print only the icon.
        assert!(live.has_keyword(Property::Rush), "printed icon");
        assert!(live.has_keyword(Property::Blocker), "granted keyword");
        assert!(live.printed_properties().contains(&Property::Rush));
        assert!(!live.printed_properties().contains(&Property::Blocker));
        // Levels: the questions route through the (today pass-through) effective_level hook.
        assert_eq!(live.effective_level(), 4);
        assert!(live.is_level(4) && live.is_level_at_most(4) && live.is_level_at_least(4));
    }

    /// §4-3 (BT12-092, N4): a Tamer under `TreatTamerAsDigimon` is ALSO a Digimon — and still a
    /// Tamer — and HAS DP (the granted base). The same truth `Reader::is_field_digimon` consumes,
    /// via the same `treated_as_digimon` marker read.
    #[test]
    fn a_treated_tamer_is_also_a_digimon_with_dp() {
        let (mut g, reg) = board();

        let plain = FieldCard::at(&g, &reg, 2).expect("the Tamer stands in battle");
        assert!(
            !plain.is_digimon() && !plain.is_digimon_card(),
            "a plain Tamer is no Digimon"
        );
        assert!(plain.is_tamer());
        assert!(!(plain.dp()).exists());

        g.players[0].battle[1].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        let treated = FieldCard::at(&g, &reg, 2).expect("still standing");
        assert!(treated.is_digimon(), "the marker makes it a Digimon");
        assert!(!treated.is_digimon_card());
        assert!(
            treated.is_tamer(),
            "\"also treated as\" — it never stops being a Tamer"
        );
        assert_eq!(
            treated.printed_card_type(),
            CardType::Tamer,
            "the print is untouched"
        );
        assert_eq!(
            treated.dp(),
            3000,
            "the granted base IS its DP (Q2230 path)"
        );
        assert_eq!(
            treated.is_digimon(),
            crate::sim::reader_is_field_digimon(&g, &reg, 2),
            "one truth with the Reader's gate"
        );
    }

    /// §4-3-1: a field Digi-Egg is a Digimon ON THE FIELD (`is_digimon`) without being a
    /// Digimon CARD (`is_digimon_card`) — the two membership questions stay distinct.
    #[test]
    fn a_field_egg_is_a_field_digimon_but_not_a_digimon_card() {
        let (g, reg) = board();
        let egg = FieldCard::at(&g, &reg, 3).expect("the egg stands in battle");
        assert!(egg.is_digimon());
        assert!(!egg.is_digimon_card());
        assert!(!egg.is_tamer());
    }

    #[test]
    fn an_option_keeps_its_printed_identity_when_treated_as_a_digimon() {
        static OPTION: CardDef = CardDef {
            number: "FIELD-OPTION",
            card_type: CardType::Option,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OPTION]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![OPTION.number.into()]));
        let plain = FieldCard::at(&game, &registry, 1).unwrap();
        assert!(plain.is_option() && plain.is_option_card());
        assert!(!plain.is_digimon() && !plain.is_tamer());
        game.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        let treated = FieldCard::at(&game, &registry, 1).unwrap();
        assert!(treated.is_digimon() && treated.is_option());
        assert!(treated.is_option_card() && !treated.is_digimon_card());
        assert!(!LiveCard::loose(&OPTION).is_digimon_card());
    }

    #[test]
    fn field_qualification_and_mixed_materials_keep_their_source_role() {
        let (mut game, registry) = board();
        let slot = XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            ..XrosMaterialSpec::EMPTY
        };
        let loose_egg = LiveCard::loose(&EGG);
        assert!(loose_egg.field().is_none());
        assert!(!slot.matches(&loose_egg));
        let field_egg = FieldCard::at(&game, &registry, 3).unwrap();
        assert!(slot.matches(&field_egg.into_card()));
        assert!(!field_egg.is_digimon_card());
        assert!(
            LiveCard::as_if_top(&game, &registry, 1, &EGG)
                .field()
                .is_none()
        );
        game.players[0].battle[1].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        let tamer = FieldCard::at(&game, &registry, 2).unwrap();
        assert!(slot.matches(&tamer.into_card()));
        assert!(!slot.matches(&LiveCard::loose(&TAMER)));
        assert!(tamer.is_tamer() && tamer.is_digimon() && tamer.is_tamer_card());
        let egg = game.players[0].battle.remove(2);
        game.players[0].breeding.push(egg);
        assert!(FieldCard::at(&game, &registry, 3).unwrap().is_digimon());
        assert!(FieldCard::in_battle(&game, &registry, 3).is_none());
        assert!(!crate::sim::reader_is_field_digimon(&game, &registry, 3));
    }

    /// A LOOSE card answers every current-state question from its print — there is no board
    /// under it to have changed anything.
    #[test]
    fn a_loose_card_answers_from_its_print() {
        let loose = LiveCard::loose(&WARRIOR);
        assert_eq!(loose.dp(), 4000);
        assert_eq!(loose.play_cost(), 5);
        assert!(loose.has_keyword(Property::Rush) && !loose.has_keyword(Property::Blocker));
        assert!(loose.is_digimon_card() && !loose.is_tamer_card());
    }

    /// Q843: a card that prints no play cost has no play cost on the field either.
    #[test]
    fn top_card_def_reads_live_information_from_the_scoped_board() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::ThisTurn,
        ));

        let dp = query_board(&g, 0, |board| {
            crate::cards::common::top_card_def(board, &reg, 1)
                .expect("present")
                .dp()
        })
        .expect("stable board");
        assert_eq!(dp, 5000);

        // A Tamer top with no printed play cost has no play cost ON the field either (ruling 56 /
        // Q843) — the live question and the printed existence question agree.
        let tamer = crate::cards::common::top_card_def(crate::state::Board::full(&g, 0), &reg, 2)
            .expect("present");
        assert!(!(tamer.play_cost()).exists());
        assert!(!(tamer.printed_play_cost()).exists());
    }

    // ── Stage 3A: the MECHANISM layer, one test per question (2026-08-22 ruling). ──
    //
    // The migration routed 1006 field-card reads in 769 card files through the questions below,
    // so the pipe is proved ONCE per field here: on a live top whose printed value and current
    // value DIFFER, the unprefixed question answers the current one and the `printed_` one the
    // print. Each test is the red target of exactly one mutation (flipping that question's
    // `Standing::Top` arm back to the printed field) — see the spec's mutation table.

    /// A second Digimon print for the `as_if_top` case — everything differs from WARRIOR.
    static SCOUT: CardDef = CardDef {
        number: "T444-S",
        name: "Scoutmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    /// The opponent's effect, as the §15-15-5 gate sees it.
    fn by_opponent() -> Option<EffectProvenance> {
        Some(EffectProvenance {
            source_iid: None,
            granter: 1,
            source_types: EffectTypeSet::of(EffectType::Digimon),
        })
    }

    /// The holder's OWN effect — the control for every dormancy assertion.
    fn by_self() -> Option<EffectProvenance> {
        Some(EffectProvenance {
            source_iid: None,
            granter: 0,
            source_types: EffectTypeSet::of(EffectType::Digimon),
        })
    }

    /// `has_color`: an `AddColor` grant ADDS, an `OverrideCardInfo{colors}` REPLACES the print
    /// (Q2080 "original colour"), and `printed_colors` never moves.
    #[test]
    fn colour_question_answers_the_grant_and_the_override_not_the_print() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert!(live.has_color(Color::Red), "printed colour still counts");
        assert!(live.has_color(Color::Blue), "the granted colour counts");
        assert!(!live.has_color(Color::Green));
        assert_eq!(
            live.printed_colors(),
            &[Color::Red],
            "the print is untouched"
        );

        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: None,
                colors: vec![Color::Green],
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert!(
            !live.has_color(Color::Red),
            "the override REPLACES the printed colour"
        );
        assert!(
            live.has_color(Color::Green),
            "the override's colour is current"
        );
        assert!(
            live.has_color(Color::Blue),
            "an effect-granted AddColor survives the override (Q2082/Q3030)"
        );
        assert_eq!(live.printed_colors(), &[Color::Red]);
    }

    /// `name_is` / `name_contains`: an `OverrideCardInfo{name}` is the current name; the printed
    /// name no longer matches either question. (There is deliberately no `printed_name` getter —
    /// the print is reachable only through a loose carrier.)
    #[test]
    fn name_questions_answer_the_override_not_the_print() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: Some("Renamedmon".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert!(
            live.matches_name(&crate::NameRef::test_exact("Renamedmon")),
            "the override is its name now"
        );
        assert!(
            !live.matches_name(&crate::NameRef::test_exact("Warriormon")),
            "the printed name is gone (Q2081)"
        );
        assert!(live.matches_name(&crate::NameRef::test_contains("Renamed")));
        assert!(!live.matches_name(&crate::NameRef::test_contains("Warrior")));
        let loose = LiveCard::loose(&WARRIOR);
        assert!(
            loose.matches_name(&crate::NameRef::test_exact("Warriormon"))
                && loose.matches_name(&crate::NameRef::test_contains("Warrior"))
        );
    }

    /// `play_cost`: a `PlayCost` delta on the instance moves the current cost (floored at 0,
    /// Q2647) and leaves `printed_play_cost` where it was.
    #[test]
    fn play_cost_question_answers_the_delta_not_the_print() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::PlayCost(-2),
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.play_cost(), 3);
        assert_eq!(live.printed_play_cost(), 5);

        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::PlayCost(-9),
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.play_cost(), 0, "floored at 0, never negative");
        assert_eq!(live.printed_play_cost(), 5);
    }

    /// `dp`: every DP-moving buff kind lands in the one fold — a `Dp` delta, a `SetBaseDp`
    /// override, an `OverrideCardInfo{base_dp}` override (deltas stack on top of either, Q2083)
    /// — and `printed_dp` never moves. The `TreatTamerAsDigimon` base is the fourth kind, in
    /// [`a_treated_tamer_is_also_a_digimon_with_dp`].
    #[test]
    fn dp_question_answers_every_dp_buff_kind_not_the_print() {
        let (mut g, reg) = board();
        let buffs = &mut g.players[0].battle[0].buffs;
        buffs.push(Buff::rule(
            BuffKind::Dp(2000),
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.dp(), 6000, "+2000 delta");
        assert_eq!(live.printed_dp(), 4000);

        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::SetBaseDp(1000),
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.dp(), 3000, "base 1000 (SetBaseDp) + 2000 delta");
        assert_eq!(live.printed_dp(), 4000);

        // A later timed override wins among timed ones (§15-12-2-3).
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: None,
                colors: Vec::new(),
                base_dp: Some(7000),
            },
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.dp(), 9000, "base 7000 (card-info override) + 2000");
        assert_eq!(live.printed_dp(), 4000);
    }

    /// `has_keyword`: a granted keyword is HAD (持つ) exactly like a printed icon, and
    /// `printed_properties` lists only the icon.
    #[test]
    fn keyword_question_answers_the_grant_not_the_print() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Keyword(Kw::Blocker),
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert!(live.has_keyword(Property::Blocker), "granted");
        assert!(live.has_keyword(Property::Rush), "printed");
        assert!(!live.has_keyword(Property::Jamming));
        assert_eq!(live.printed_properties(), &[Property::Rush]);
    }

    /// `is_digimon` + `is_tamer`: the N4 marker makes a Tamer BOTH at once — the reason the
    /// current card-type surface is membership predicates, not one `CardType` (§4-3, BT12-092).
    #[test]
    fn card_type_questions_answer_both_memberships_at_once() {
        let (mut g, reg) = board();
        g.players[0].battle[1].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 2).expect("present");
        assert!(live.is_digimon() && live.is_tamer(), "both, simultaneously");
        assert!(live.is_digimon());
        assert_eq!(live.printed_card_type(), CardType::Tamer);
    }

    /// §15-15-5 (Q6274–Q6276): a buff the opponent's effect landed on a card that "isn't affected
    /// by your opponent's effects" is DORMANT — no question may let it show through. Every
    /// question is asked twice on the same board: once against the dormant buffs (the print must
    /// come back) and once against identical buffs from the holder's OWN effect (the control —
    /// they apply), so a wrong answer cannot hide behind "the buff kind just doesn't work".
    #[test]
    fn no_question_lets_a_dormant_buff_show_through() {
        let opponent_buffs = |prov: Option<EffectProvenance>| {
            vec![
                Buff::from_effect(BuffKind::Dp(2000), crate::DurationData::ThisTurn, prov),
                Buff::from_effect(BuffKind::PlayCost(-2), crate::DurationData::ThisTurn, prov),
                Buff::from_effect(
                    BuffKind::Keyword(Kw::Blocker),
                    crate::DurationData::ThisTurn,
                    prov,
                ),
                Buff::from_effect(
                    BuffKind::AddColor(Color::Blue),
                    crate::DurationData::ThisTurn,
                    prov,
                ),
                Buff::from_effect(
                    BuffKind::OverrideCardInfo {
                        name: Some("Renamedmon".to_string()),
                        colors: vec![Color::Green],
                        base_dp: Some(1000),
                    },
                    crate::DurationData::ThisTurn,
                    prov,
                ),
            ]
        };
        let shielded = || {
            let (mut g, reg) = board();
            g.players[0].battle[0].buffs.push(Buff::rule(
                BuffKind::Immune(Immunity::OpponentAllEffects),
                crate::DurationData::ThisTurn,
            ));
            (g, reg)
        };

        let (mut g, reg) = shielded();
        g.players[0].battle[0]
            .buffs
            .extend(opponent_buffs(by_opponent()));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.dp(), 4000, "dormant Dp / base_dp");
        assert_eq!(live.play_cost(), 5, "dormant PlayCost");
        assert!(!live.has_keyword(Property::Blocker), "dormant Keyword");
        assert!(
            !live.has_color(Color::Blue) && !live.has_color(Color::Green),
            "dormant AddColor / colour override"
        );
        assert!(live.has_color(Color::Red), "its own printed colour stands");
        assert!(
            live.matches_name(&crate::NameRef::test_exact("Warriormon"))
                && !live.matches_name(&crate::NameRef::test_exact("Renamedmon")),
            "dormant name override"
        );

        let (mut g, reg) = shielded();
        g.players[0].battle[0]
            .buffs
            .extend(opponent_buffs(by_self()));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.dp(), 3000, "control: own base 1000 + 2000 applies");
        assert_eq!(live.play_cost(), 3, "control");
        assert!(live.has_keyword(Property::Blocker), "control");
        assert!(
            live.has_color(Color::Blue) && live.has_color(Color::Green),
            "control"
        );
        assert!(
            live.matches_name(&crate::NameRef::test_exact("Renamedmon")),
            "control"
        );

        // The N4 marker is gateable like any other buff: an opponent's "treat as a Digimon" on a
        // shielded Tamer leaves it a plain Tamer with no DP.
        let (mut g, reg) = shielded();
        g.players[0].battle[1].buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentAllEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle[1].buffs.push(Buff::from_effect(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
            by_opponent(),
        ));
        let tamer = FieldCard::at(&g, &reg, 2).expect("present");
        assert!(!tamer.is_digimon() && !tamer.is_digimon_card() && tamer.is_tamer());
        assert!(!(tamer.dp()).exists());
        g.players[0].battle[1].buffs.push(Buff::from_effect(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
            by_self(),
        ));
        let tamer = FieldCard::at(&g, &reg, 2).expect("present");
        assert!(tamer.is_digimon() && tamer.dp() == 3000, "control");
    }

    /// `as_if_top`: the hypothetical top answers from ITS print — the instance's DP / cost /
    /// keyword / name buffs belong to the card that is actually there, not to `def`. Only the
    /// instance's `AddColor` grants ride along (they belong to the instance and survive the
    /// ＜CS-cycle＞ this view exists for).
    #[test]
    fn an_as_if_top_card_answers_from_its_own_print() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.extend([
            Buff::rule(BuffKind::Dp(2000), crate::DurationData::ThisTurn),
            Buff::rule(BuffKind::PlayCost(-2), crate::DurationData::ThisTurn),
            Buff::rule(
                BuffKind::Keyword(Kw::Blocker),
                crate::DurationData::ThisTurn,
            ),
            Buff::rule(
                BuffKind::AddColor(Color::Green),
                crate::DurationData::ThisTurn,
            ),
            Buff::rule(
                BuffKind::OverrideCardInfo {
                    name: Some("Renamedmon".to_string()),
                    colors: Vec::new(),
                    base_dp: None,
                },
                crate::DurationData::ThisTurn,
            ),
        ]);
        let hypothetical = LiveCard::as_if_top(&g, &reg, 1, &SCOUT);
        assert_eq!(hypothetical.dp(), 3000);
        assert_eq!(hypothetical.play_cost(), 3);
        assert!(!hypothetical.has_keyword(Property::Blocker));
        assert!(!hypothetical.has_keyword(Property::Rush));
        assert!(
            hypothetical.matches_name(&crate::NameRef::test_exact("Scoutmon"))
                && !hypothetical.matches_name(&crate::NameRef::test_exact("Renamedmon"))
        );
        assert!(hypothetical.has_color(Color::Blue), "its own print");
        assert!(
            hypothetical.has_color(Color::Green),
            "the instance's AddColor rides along"
        );
        assert!(
            !hypothetical.has_color(Color::Red),
            "not the REAL top's print"
        );
        assert!(hypothetical.is_digimon_card() && !hypothetical.is_tamer_card());
        assert_eq!(hypothetical.effective_level(), 3);
    }

    /// The `printed_` family answers the print on a live top whatever is on the instance — the
    /// one half of the naming contract the other tests only check in passing.
    #[test]
    fn printed_questions_answer_the_print_on_a_buffed_live_top() {
        let (mut g, reg) = board();
        g.players[0].battle[0].buffs.extend([
            Buff::rule(BuffKind::Dp(2000), crate::DurationData::ThisTurn),
            Buff::rule(BuffKind::SetBaseDp(1000), crate::DurationData::ThisTurn),
            Buff::rule(BuffKind::PlayCost(-2), crate::DurationData::ThisTurn),
            Buff::rule(
                BuffKind::Keyword(Kw::Blocker),
                crate::DurationData::ThisTurn,
            ),
            Buff::rule(
                BuffKind::AddColor(Color::Green),
                crate::DurationData::ThisTurn,
            ),
            Buff::rule(
                BuffKind::OverrideCardInfo {
                    name: Some("Renamedmon".to_string()),
                    colors: vec![Color::Blue],
                    base_dp: Some(7000),
                },
                crate::DurationData::ThisTurn,
            ),
        ]);
        g.players[0].battle[1].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.printed_dp(), 4000);
        assert_eq!(live.printed_play_cost(), 5);
        assert_eq!(live.printed_colors(), &[Color::Red]);
        assert_eq!(live.printed_properties(), &[Property::Rush]);
        assert_eq!(live.printed_card_type(), CardType::Digimon);
        assert_eq!(live.printed_level(), 4);
        // …and the current answers on the same view differ from every one of them, so this is not
        // a board where the two halves happen to coincide.
        assert_ne!(live.dp(), live.printed_dp());
        assert_ne!(live.play_cost(), live.printed_play_cost());
        assert!(live.has_color(Color::Blue) && !live.has_color(Color::Red));
        assert!(live.has_keyword(Property::Blocker));
        let tamer = FieldCard::at(&g, &reg, 2).expect("present");
        assert_eq!(tamer.printed_card_type(), CardType::Tamer);
        assert!(tamer.is_digimon());
    }

    /// `effective_level`: no shipped effect changes a field card's level, so the hook is a
    /// pass-through of the print on every carrier — and the level questions route through it,
    /// which is the property that makes it the ONE place a future level effect plugs in. Deleting
    /// the shell breaks the build (`is_level*` call it); that is the guard, recorded in the spec.
    #[test]
    fn level_questions_route_through_the_effective_level_hook() {
        let (mut g, reg) = board();
        // A board full of every OTHER kind of change: none of them touches level.
        g.players[0].battle[0].buffs.extend([
            Buff::rule(BuffKind::Dp(2000), crate::DurationData::ThisTurn),
            Buff::rule(BuffKind::SetBaseDp(1000), crate::DurationData::ThisTurn),
            Buff::rule(BuffKind::PlayCost(-2), crate::DurationData::ThisTurn),
            Buff::rule(
                BuffKind::Keyword(Kw::Blocker),
                crate::DurationData::ThisTurn,
            ),
            Buff::rule(
                BuffKind::AddColor(Color::Green),
                crate::DurationData::ThisTurn,
            ),
            Buff::rule(
                BuffKind::OverrideCardInfo {
                    name: Some("Renamedmon".to_string()),
                    colors: vec![Color::Blue],
                    base_dp: Some(7000),
                },
                crate::DurationData::ThisTurn,
            ),
        ]);
        let live = FieldCard::at(&g, &reg, 1).expect("present");
        assert_eq!(live.effective_level(), live.printed_level());
        assert_eq!(live.effective_level(), 4);
        assert!(live.is_level(4) && !live.is_level(3));
        assert!(live.is_level_at_most(4) && !live.is_level_at_most(3));
        assert!(live.is_level_at_least(4) && !live.is_level_at_least(5));
        let loose = LiveCard::loose(&WARRIOR);
        assert_eq!(loose.effective_level(), 4);
        let hypothetical = LiveCard::as_if_top(&g, &reg, 1, &SCOUT);
        assert_eq!(hypothetical.effective_level(), 3);
    }

    /// The Q6029 at-cap read resolves the top's printed number itself: one recorded use of box 0
    /// on iid 1 is answered as 1 for that box, 0 for another box, 0 for an unknown instance.
    #[test]
    fn top_use_count_answers_the_current_tops_box() {
        let (mut g, reg) = board();
        assert_eq!(crate::Board::full(&g, 0).top_use_count(&reg, 1, 0), 0);
        g.set_top_use_count(1, 0, 1);
        assert_eq!(crate::Board::full(&g, 0).top_use_count(&reg, 1, 0), 1);
        assert_eq!(crate::Board::full(&g, 0).top_use_count(&reg, 1, 1), 0);
        assert_eq!(crate::Board::full(&g, 0).top_use_count(&reg, 99, 0), 0);
    }
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    fn pending() -> PendingEffect {
        PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 0,
            iid: None,
            source: "fixture".into(),
            effect_idx: 0,
            controller: 0,
            event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: PendingKind::Effect,
        }
    }

    #[test]
    fn old_save_identical_pending_get_distinct_deterministic_ids() {
        let mut g = Game::new();
        g.pending = vec![pending(), pending()];
        let mut old = serde_json::to_value(g).unwrap();
        old.as_object_mut().unwrap().remove("next_pending_sequence");
        for p in old["pending"].as_array_mut().unwrap() {
            p.as_object_mut().unwrap().remove("sequence");
        }
        let mut a: Game = serde_json::from_value(old.clone()).unwrap();
        let mut b: Game = serde_json::from_value(old).unwrap();
        a.ensure_pending_sequences();
        b.ensure_pending_sequences();
        assert_eq!(
            a.pending.iter().map(|p| p.sequence).collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(a.pending, b.pending);
        a.push_pending(pending()).unwrap();
        b.push_pending(pending()).unwrap();
        assert_eq!(a.pending[2].sequence, 3);
        assert_eq!(a.pending, b.pending);
        a.ensure_pending_sequences();
        assert_eq!(
            a.pending, b.pending,
            "normalization must not reassign valid IDs"
        );
    }
    #[test]
    fn duplicate_and_near_exhausted_saved_ids_are_repaired() {
        for (ids, counter, expected) in [
            (vec![9, 0, 9, 0, 3], 2, vec![9, 10, 11, 12, 3]),
            (vec![u64::MAX - 1, 0, 0], 0, vec![1, 2, 3]),
            (vec![4, 4, 0], u64::MAX, vec![1, 2, 3]),
        ] {
            let mut game = Game::new();
            game.next_pending_sequence = counter;
            game.pending = ids
                .into_iter()
                .map(|sequence| PendingEffect {
                    display_grant: None,
                    sequence,
                    ..pending()
                })
                .collect();
            let saved = serde_json::to_string(&game).unwrap();
            let mut replay: Game = serde_json::from_str(&saved).unwrap();
            game.ensure_pending_sequences();
            replay.ensure_pending_sequences();
            assert_eq!(
                game.pending.iter().map(|p| p.sequence).collect::<Vec<_>>(),
                expected
            );
            game.push_pending(pending()).unwrap();
            replay.push_pending(pending()).unwrap();
            assert_eq!(game.pending, replay.pending);
            assert_eq!(
                game.pending.last().unwrap().sequence,
                expected.iter().max().unwrap() + 1
            );
        }
    }

    #[test]
    fn active_enqueue_exhaustion_cannot_alias_an_id() {
        let mut game = Game::new();
        game.next_pending_sequence = u64::MAX - 1;
        game.push_pending(pending()).unwrap();
        assert!(game.push_pending(pending()).is_err());
        assert_eq!(game.pending.len(), 1);
        assert_eq!(game.pending[0].sequence, u64::MAX);
    }
}

#[cfg(test)]
mod reader_budget_tests {
    use super::*;

    #[test]
    fn direct_reader_callbacks_keep_full_budget_without_old_memo() {
        static OPTION: CardDef = CardDef {
            number: "T-READER-BUDGET",
            color_waiver: Some(|ctx| {
                assert_eq!(ctx.game.runtime().budget.depth, ReadDepth::FULL);
                assert!(ctx.game.runtime().budget.memo.is_none());
                assert_eq!(ctx.game.runtime().viewer(), ctx.controller);
                ctx.game.own_hand().is_empty()
            }),
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::PlayCostReduction,
                condition: Some(|ctx| {
                    assert_eq!(ctx.game.runtime().budget.depth, ReadDepth::FULL);
                    assert!(ctx.game.runtime().budget.memo.is_none());
                    ctx.game.own_hand().is_empty()
                }),
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OPTION]);
        let mut game = Game::new();
        game.players[0].hand.push("T-READER-BUDGET".into());
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["T-READER-BUDGET".into()]));
        let memo = FoldMemo::default();
        for observed in [false, true] {
            let reads = ProbeReads::new(1, 0, 0, true);
            let mut board = Board::at(
                &game,
                ReadBudget {
                    depth: ReadDepth::STATIC,
                    convergent: false,
                    source_history: false,
                    evaluating: None,
                    information: ReadInformation::All,
                    memo: Some(&memo),
                    cache: None,
                    probe_reads: observed.then_some(&reads),
                    read_fault: None,
                },
                1,
            );
            let reader = crate::sim::Reader::on(board, &registry);
            reader.option_color_ok(0, &OPTION);
            assert_eq!(reads.stopped.get(), observed);
            let reads = ProbeReads::new(1, 0, 0, true);
            board.budget.probe_reads = observed.then_some(&reads);
            rule_lock_source_on(board, &registry, |lock, _| {
                *lock == RuleLock::PlayCostReduction
            });
            assert_eq!(reads.stopped.get(), observed);
        }
    }
}

#[cfg(test)]
mod deletion_read_budget_tests {
    use super::*;

    const BODY: CardDef = CardDef {
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T-FACT-SOURCE",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                let delta = if ctx.game.own_hand().first().is_some_and(|c| c == "A") {
                    1000
                } else {
                    2000
                };
                vec![Modifier::Dp(delta), Modifier::PlayCost(delta / 1000)]
            }),
        }],
        ..BODY
    };
    static NESTED: CardDef = CardDef {
        number: "T-FACT-NESTED",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordReader(|ctx| {
                // Both questions must share the lower-level fold, including its observer.
                let dp = ctx.effective_dp(2);
                let again = ctx
                    .game
                    .live_top(ctx.registry.raw(), &ctx.game.test_reference(2))
                    .and_then(|c| c.dp().raw());
                vec![NonKeywordModifier::Dp(if again == Some(dp) {
                    dp
                } else {
                    20000
                })]
            }),
        }],
        ..BODY
    };

    fn board(hidden: &str) -> Game {
        let mut game = Game::new();
        game.players[1].hand.push(hidden.into());
        game.players[1].battle = vec![
            Instance::new(1, vec![NESTED.number.into()]),
            Instance::new(2, vec![SOURCE.number.into()]),
        ];
        game
    }

    #[test]
    fn facts_sample_only_the_requested_attribute() {
        let registry = Registry::new(vec![&SOURCE, &NESTED]);
        let game = board("A");
        let board = crate::Board::full(&game, 1);
        let (level, folds) =
            fold_count::measure(|| DeletedFactKind::Level.read(board, &registry, 2));
        assert_eq!(level, DeletedFact::Level(Some(4)));
        assert_eq!(folds, 0);
        let (cost, folds) =
            fold_count::measure(|| DeletedFactKind::PlayCost.read(board, &registry, 2));
        assert_eq!(cost, DeletedFact::PlayCost(Some(5)));
        assert!(folds > 0);
        for iid in [99, 3, 4] {
            let mut game = game.clone();
            game.players[1].battle.push(Instance::new(3, vec![]));
            game.players[1]
                .battle
                .push(Instance::new(4, vec!["unknown".into()]));
            let board = crate::Board::full(&game, 1);
            assert_eq!(
                DeletedFactKind::Level.read(board, &registry, iid),
                DeletedFact::Level(None)
            );
            assert_eq!(
                DeletedFactKind::PlayCost.read(board, &registry, iid),
                DeletedFact::PlayCost(None)
            );
        }
    }

    #[test]
    fn direct_and_nested_folds_observe_hidden_reads_after_memo_attachment() {
        let registry = Registry::new(vec![&SOURCE, &NESTED]);
        for (hidden, expected) in [("A", 9000), ("B", 10000)] {
            let game = board(hidden);
            let memo = FoldMemo::default();
            let warm = Board::at(
                &game,
                ReadBudget {
                    memo: Some(&memo),
                    ..ReadBudget::FULL
                },
                1,
            );
            assert_eq!(warm.live_top(&registry, 1).unwrap().dp(), expected);
            assert!(!memo.entries.borrow().is_empty());
            for iid in [1, 2] {
                let reads = ProbeReads::new(0, 0, 1, false);
                let tracked = warm.with_probe_reads(Some(&reads));
                assert_eq!(tracked.budget.depth, warm.budget.depth);
                assert!(tracked.budget.memo.is_none());
                tracked.live_top(&registry, iid).unwrap().play_cost();
                assert!(reads.stopped.get(), "{hidden}, iid {iid}");
            }
            // The public control keeps memo reuse within this root. A new chooser gets a fresh root.
            let public = ProbeReads::new(1, 0, 1, false);
            let tracked_memo = FoldMemo::default();
            let public_board = warm.with_probe_reads(Some(&public));
            let public_board = Board::at(
                &game,
                ReadBudget {
                    memo: Some(&tracked_memo),
                    ..public_board.budget
                },
                1,
            );
            let (dp, folds) =
                fold_count::measure(|| public_board.live_top(&registry, 1).unwrap().dp());
            assert_eq!(dp, expected);
            assert_eq!(folds, 2, "root plus one shared lower-level fold");
            let (_, folds) = fold_count::measure(|| public_board.effective_dp(&registry, 1));
            assert_eq!(folds, 0, "same tracked root reuses its answer");
            assert!(!public.stopped.get());
            let hidden_reads = ProbeReads::new(0, 0, 1, false);
            let other_session = public_board.with_probe_reads(Some(&hidden_reads));
            other_session.effective_play_cost(&registry, 1);
            assert!(
                hidden_reads.stopped.get(),
                "never reuse another chooser's cache"
            );
        }
    }

    #[test]
    fn every_persistent_source_location_keeps_the_observer() {
        const fn grant(active_at: ActiveAt) -> Persistent {
            Persistent {
                active_at,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    vec![Modifier::PlayCost(if ctx.game.own_hand().is_empty() {
                        2
                    } else {
                        1
                    })]
                }),
            }
        }
        static TOP: CardDef = CardDef {
            number: "T-BUDGET-TOP",
            persistent: &[grant(ActiveAt::Top)],
            ..BODY
        };
        static UNDER: CardDef = CardDef {
            number: "T-BUDGET-UNDER",
            persistent: &[grant(ActiveAt::Inherited)],
            ..BODY
        };
        static LINK: CardDef = CardDef {
            number: "T-BUDGET-LINK",
            persistent: &[grant(ActiveAt::Link)],
            ..BODY
        };
        static EGG: CardDef = CardDef {
            number: "T-BUDGET-EGG",
            persistent: &[grant(ActiveAt::BreedingTop)],
            ..BODY
        };
        static SECURITY: CardDef = CardDef {
            number: "T-BUDGET-SECURITY",
            persistent: &[grant(ActiveAt::Security)],
            ..BODY
        };
        static TARGET: CardDef = CardDef {
            number: "T-BUDGET-TARGET",
            ..BODY
        };
        let registry = Registry::new(vec![&TOP, &UNDER, &LINK, &EGG, &SECURITY, &TARGET]);
        for source in [&TOP, &UNDER, &LINK, &EGG, &SECURITY] {
            let mut game = Game::new();
            game.players[1].hand.push("A".into());
            let mut target = Instance::new(1, vec![TARGET.number.into()]);
            match source.number {
                "T-BUDGET-TOP" => game.players[1]
                    .battle
                    .push(Instance::new(2, vec![source.number.into()])),
                "T-BUDGET-UNDER" => target.stack_mut().insert(0, source.number.into()),
                "T-BUDGET-LINK" => target.links.push(source.number.into()),
                "T-BUDGET-EGG" => game.players[1]
                    .breeding
                    .push(Instance::new(2, vec![source.number.into()])),
                _ => game.players[1].security.push(SecCard {
                    card: source.number.into(),
                    faceup: true,
                }),
            }
            game.players[1].battle.push(target);
            for chooser in [0, 1] {
                let reads = ProbeReads::new(chooser, 0, 1, false);
                let board = crate::Board::full(&game, 1).with_probe_reads(Some(&reads));
                // Exercise the direct root branch as well as LiveCard's memo-root entry.
                let cost = board.effective_play_cost(&registry, 1);
                assert_eq!(reads.stopped.get(), chooser == 0, "{}", source.number);
                if chooser == 1 {
                    assert_eq!(cost, 5, "{}", source.number);
                }
            }
        }
    }

    #[test]
    fn ex6_031_marker_keeps_the_attack_probe_budget() {
        static TARGET: CardDef = CardDef {
            number: "T-SECURITY-BUDGET",
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    let value = if ctx.game.own_hand().first().is_some_and(|c| c == "A") {
                        -1
                    } else {
                        -2
                    };
                    vec![Modifier::Keyword(Property::SecurityAttack(value))]
                }),
            }],
            ..BODY
        };
        let source = &crate::cards::card_ex6_031::CARD;
        let registry = Registry::new(vec![source, &TARGET]);
        for (hidden, expected) in [("A", 1), ("B", 2)] {
            let mut game = Game::new();
            game.turn = 0;
            game.players[0].hand.push(hidden.into());
            game.players[0].battle = vec![
                Instance::new(1, vec![source.number.into()]),
                Instance::new(2, vec![TARGET.number.into()]),
            ];
            for chooser in [0, 1] {
                let reads = ProbeReads::new(chooser, 0, 1, false);
                let board = crate::Board::full(&game, 0).with_probe_reads(Some(&reads));
                let values =
                    effective_security_attack_instances_at(&game, &registry, 2, board.budget);
                assert_eq!(reads.stopped.get(), chooser == 1);
                if chooser == 0 {
                    assert_eq!(values, vec![expected]);
                }
                let exact_reads = ProbeReads::new(chooser, 0, 1, false);
                let exact_board = crate::Board::full(&game, 0).with_probe_reads(Some(&exact_reads));
                let exact =
                    exact_board.has_keyword(&registry, 2, Property::SecurityAttack(expected));
                assert_eq!(exact_reads.stopped.get(), chooser == 1);
                if chooser == 0 {
                    assert!(exact);
                }
            }
        }
    }

    #[test]
    fn stopped_folds_never_memoize_opaque_answers() {
        let registry = Registry::new(vec![&SOURCE, &NESTED]);
        let game = board("A");
        let reads = ProbeReads::new(0, 0, 1, false);
        let memo = FoldMemo::default();
        let tracked = crate::Board::full(&game, 1).with_probe_reads(Some(&reads));
        let tracked = Board::at(
            &game,
            ReadBudget {
                memo: Some(&memo),
                ..tracked.budget
            },
            1,
        );
        tracked.effective_play_cost(&registry, 1);
        assert!(reads.stopped.get());
        assert!(memo.entries.borrow().is_empty());
    }
}

#[cfg(test)]
mod event_card_facts_tests {
    use super::*;

    #[test]
    fn frozen_names_keep_alias_rules_overrides_and_collision_families() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT9-051".into()]));
        let initial = crate::CardAtEvent::capture(&game, &registry, 1).unwrap();
        assert!(initial.name_contains("レオモン"));
        assert!(!initial.name_is("レオモン"));
        game.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: Some("ベルスターモン".into()),
                colors: vec![],
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        let renamed = crate::CardAtEvent::capture(&game, &registry, 1).unwrap();
        assert!(!renamed.name_contains("レオモン"));
        assert!(!renamed.name_contains("スターモン"));
        assert!(renamed.name_is("ベルスターモン"));
        assert!(
            initial.name_contains("レオモン"),
            "the previous event is immutable"
        );

        const HACK: CardDef = CardDef {
            number: "T-EVENT-HACK",
            name: "ハックモン",
            card_type: CardType::Digimon,
            ..CardDef::EMPTY
        };
        static APP: CardDef = CardDef {
            number: "T-EVENT-APP-HACK",
            traits: &[crate::TypeTrait::APPMON],
            ..HACK
        };
        static DIGIMON: CardDef = HACK;
        let registry = Registry::new(vec![&APP, &DIGIMON]);
        for (card, same, other) in [(&APP, &APP, &DIGIMON), (&DIGIMON, &DIGIMON, &APP)] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![card.number.into()]));
            let frozen = crate::CardAtEvent::capture(&game, &registry, 1).unwrap();
            assert!(frozen.name_is_for(same, "ハックモン"));
            assert!(!frozen.name_is_for(other, "ハックモン"));
        }
    }
}

#[cfg(test)]
mod breeding_contract_tests {
    use crate::*;

    static BREED: CardDef = CardDef {
        number: "T-BREED-CONTRACT",
        name: "Breeding",
        card_type: CardType::Digimon,
        dp: CardNumber::new(0),
        level: CardNumber::new(2),
        colors: &[Color::Red],
        properties: &[Property::Blocker],
        persistent: &[
            Persistent {
                scope: Scope::This,
                active_at: ActiveAt::BreedingTop,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Dp(4000), Modifier::AddColor(Color::Blue)]
                }),
            },
            Persistent {
                scope: Scope::YourAll,
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(9000)]),
            },
        ],
        ..CardDef::EMPTY
    };

    #[test]
    fn breeding_persistents_respect_dp_reduction_immunity() {
        static IMMUNE: CardDef = CardDef {
            number: "T-BREED-IMMUNE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                scope: Scope::This,
                active_at: ActiveAt::BreedingTop,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Dp(-3000), Modifier::Immune(Immunity::DpReduction)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&IMMUNE]);
        let mut game = Game::new();
        game.players[0]
            .breeding
            .push(Instance::new(1, vec![IMMUNE.number.into()]));
        game.players[0].breeding[0].buffs.push(Buff::rule(
            BuffKind::Dp(-1000),
            crate::DurationData::ThisTurn,
        ));
        assert_eq!(FieldCard::at(&game, &reg, 1).unwrap().dp(), 5000);
    }

    #[test]
    fn breeding_reads_its_own_effects_without_admitting_ordinary_board_effects() {
        let reg = Registry::new(vec![&BREED]);
        let mut game = Game::new();
        game.players[0]
            .breeding
            .push(Instance::new(1, vec![BREED.number.into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec![BREED.number.into()]));
        game.players[0].breeding[0].buffs.push(Buff::rule(
            BuffKind::Dp(2000),
            crate::DurationData::ThisTurn,
        ));
        let card = FieldCard::at(&game, &reg, 1).expect("breeding top");
        assert_eq!(card.dp(), 4000);
        assert!(card.has_color(Color::Blue));
        assert!(!crate::has_keyword(&game, &reg, 1, Property::Blocker));
        assert_eq!(crate::effective_dp(&game, &reg, 2), 9000);
        for viewer in [0, 1] {
            let view = crate::player_view(&game, viewer, &reg).expect("board query settles");
            assert_eq!(view.players[0].breeding[0].effective_dp, Some(4000));
        }
        let mover = game.players[0].breeding.remove(0);
        game.players[0].battle.push(mover);
        assert_eq!(crate::effective_dp(&game, &reg, 1), 20000);
        assert!(crate::has_keyword(&game, &reg, 1, Property::Blocker));
    }
}

#[test]
fn live_traits_spend_the_same_budget_as_other_derived_information() {
    let def = crate::cards::card("EX7-010").unwrap();
    let registry = Registry::new(vec![def]);
    let mut game = Game::new();
    game.players[0]
        .battle
        .push(Instance::new(1, vec![def.number.into()]));
    assert!(
        FieldCard::at(&game, &registry, 1)
            .unwrap()
            .has_trait("三銃士")
    );
    let card =
        FieldCard::at_budget(&game, &registry, 1, ReadBudget::at(ReadDepth::STATIC)).unwrap();
    assert!(!card.has_trait("三銃士"));
    assert!(card.has_trait("突然変異型"));
}

#[test]
fn frozen_event_traits_and_display_do_not_rewrite_the_print() {
    let def = crate::cards::card("EX7-010").unwrap();
    let reg = Registry::new(vec![def]);
    let mut g = Game::new();
    g.players[0]
        .battle
        .push(Instance::new(1, vec![def.number.into()]));
    let frozen = CardAtEvent::capture(&g, &reg, 1).unwrap();
    assert!(frozen.has_trait("三銃士"));
    assert!(!frozen.has_trait_containing(""));
    let encoded = serde_json::to_string(&frozen).unwrap();
    let restored: CardAtEvent = serde_json::from_str(&encoded).unwrap();
    assert_eq!(frozen, restored);
    let view = crate::player_view(&g, 1, &reg).expect("board query settles");
    let json = serde_json::to_value(&view).unwrap();
    assert!(json.to_string().contains("Three Musketeers"));
    assert!(json.to_string().contains("三槍手"));
    assert!(json.to_string().contains("三枪手"));
    g.turn = 1;
    assert!(frozen.has_trait("三銃士"));
    assert!(
        !CardAtEvent::capture(&g, &reg, 1)
            .unwrap()
            .has_trait("三銃士")
    );
    assert!(
        !serde_json::to_string(&crate::player_view(&g, 1, &reg).expect("board query settles"))
            .unwrap()
            .contains("AddTrait")
    );
    assert!(!reg.get("EX7-010").unwrap().has_base_trait("三銃士"));
}

#[cfg(test)]
mod live_trait_tests {
    use crate::*;

    static TARGET: CardDef = CardDef {
        number: "LIVE-TRAIT-TARGET",
        card_type: CardType::Digimon,
        dp: CardNumber::new(7000),
        level: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            traits: &["三銃士"],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![crate::cards::card("EX7-010").unwrap(), &TARGET])
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["EX7-010".into()]));
        g.players[0].deck = vec!["EX7-010".into(); 8];
        g
    }
    fn has_trait(g: &Game, reg: &Registry, iid: Iid) -> bool {
        FieldCard::at(g, reg, iid)
            .unwrap()
            .matches_trait(&crate::TraitRef::test_exact("三銃士"))
    }

    #[test]
    fn deputymon_trait_is_live_only_on_its_turn_and_in_battle() {
        let reg = registry();
        let mut g = game();
        let def = reg.get("EX7-010").unwrap();
        assert!(!crate::TraitRef::test_exact("三銃士").matches(&LiveCard::loose(def)));
        assert!(!LiveCard::loose(def).matches_trait(&crate::TraitRef::test_exact("三銃士")));
        assert!(has_trait(&g, &reg, 1));
        assert!(
            FieldCard::at(&g, &reg, 1)
                .unwrap()
                .matches_trait(&crate::TraitRef::test_contains("銃"))
        );
        assert!(
            !FieldCard::at(&g, &reg, 1)
                .unwrap()
                .matches_trait(&crate::TraitRef::test_exact("銃"))
        );
        assert!(
            !FieldCard::at(&g, &reg, 1)
                .unwrap()
                .matches_trait(&crate::TraitRef::test_contains(""))
        );
        g.turn = 1;
        assert!(!has_trait(&g, &reg, 1));
        g.turn = 0;
        let card = g.players[0].battle.remove(0);
        g.players[0].breeding.push(card);
        assert!(!has_trait(&g, &reg, 1));
        let card = g.players[0].breeding.remove(0);
        g.players[0].battle.push(card);
        assert!(has_trait(&g, &reg, 1));
        g.players[0].battle[0].stack.push(TARGET.number.into());
        assert!(
            !has_trait(&g, &reg, 1),
            "the old top's grant is not inherited"
        );
        assert_eq!(
            FieldCard::at(&g, &reg, 1).unwrap().dp().raw().unwrap(),
            9000,
            "its actual inherited box still applies"
        );
        g.players[0].battle[0].stack.pop();
        assert!(
            has_trait(&g, &reg, 1),
            "becoming the top again restores the grant"
        );
    }

    #[test]
    fn candidates_materials_and_evolution_use_the_same_granted_trait() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand.push(TARGET.number.into());
        let material = XrosMaterialSpec {
            traits: &["三銃士"],
            ..XrosMaterialSpec::EMPTY
        };
        for turn in [0, 1] {
            g.turn = turn;
            let live = FieldCard::at(&g, &reg, 1).unwrap();
            assert_eq!(material.matches(&live.into_card()), turn == 0);
        }
        assert!(!material.matches(&LiveCard::loose(reg.get("EX7-010").unwrap())));
        g.turn = 0;
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut engine = Engine::new(g, &reg);
        assert_eq!(engine.act(action), StepResult::Idle);
        assert_eq!(
            engine.committed().players[0].battle[0].top().unwrap(),
            TARGET.number
        );
        assert_eq!(engine.committed().memory, 6);
        assert!(!has_trait(engine.committed(), &reg, 1));
    }

    static GRANT: CardDef = CardDef {
        number: "LIVE-TRAIT-GRANT",
        card_type: CardType::Digimon,
        dp: CardNumber::new(1000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::AddTrait("三銃士"), Modifier::AddTrait("三銃士")]
            }),
        }],
        ..CardDef::EMPTY
    };
    static FOLLOWER: CardDef = CardDef {
        number: "LIVE-TRAIT-FOLLOWER",
        card_type: CardType::Digimon,
        dp: CardNumber::new(1000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|c| c.matches_trait(&crate::TraitRef::test_exact("三銃士"))),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(2000)]),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn grant_chains_use_the_budget_and_never_change_printed_text() {
        let reg = Registry::new(vec![&TARGET, &GRANT, &FOLLOWER]);
        let mut g = Game::new();
        for (iid, def) in [(1, &TARGET), (2, &GRANT), (3, &FOLLOWER)] {
            g.players[0]
                .battle
                .push(Instance::new(iid, vec![def.number.into()]));
        }
        let live = FieldCard::at(&g, &reg, 1).unwrap();
        assert!(live.matches_trait(&crate::TraitRef::test_exact("三銃士")));
        assert_eq!(
            live.trait_identities().count(),
            live.trait_identities()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
        assert_eq!(live.dp(), 9000);
        assert!(!crate::card_text::has_three_musketeers_in_text(&live));
        assert!(!crate::TraitRef::test_exact("三銃士").matches(&LiveCard::loose(&TARGET)));
        assert!(
            !LiveCard::as_if_top(&g, &reg, 1, &TARGET)
                .matches_trait(&crate::TraitRef::test_exact("三銃士"))
        );
    }

    #[test]
    fn immunity_suppresses_a_trait_without_destroying_the_grant() {
        static OPPOSING: CardDef = CardDef {
            number: "LIVE-TRAIT-OPPOSING",
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::OpponentInstanceMatching(|_, _| true),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddTrait("三銃士")]),
            }],
            card_type: CardType::Digimon,
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&TARGET, &OPPOSING]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![TARGET.number.into()]));
        g.players[1]
            .battle
            .push(Instance::new(2, vec![OPPOSING.number.into()]));
        assert!(has_trait(&g, &reg, 1));
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentAllEffects),
            crate::DurationData::ThisTurn,
        ));
        assert!(!has_trait(&g, &reg, 1));
        assert!(
            !serde_json::to_string(&player_view(&g, 0, &reg).expect("board query settles"))
                .unwrap()
                .contains("AddTrait")
        );
        g.players[0].battle[0].buffs.clear();
        assert!(has_trait(&g, &reg, 1));
    }

    #[test]
    fn only_explicit_breeding_grants_apply_in_breeding() {
        static BREEDING: CardDef = CardDef {
            number: "LIVE-TRAIT-BREEDING",
            persistent: &[Persistent {
                active_at: ActiveAt::BreedingTop,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddTrait("三銃士")]),
            }],
            card_type: CardType::Digimon,
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&BREEDING, &GRANT]);
        let mut g = Game::new();
        g.players[0]
            .breeding
            .push(Instance::new(1, vec![BREEDING.number.into()]));
        g.players[0]
            .battle
            .push(Instance::new(2, vec![GRANT.number.into()]));
        assert!(has_trait(&g, &reg, 1));
        g.players[0].breeding[0].stack.push(GRANT.number.into());
        assert!(
            !has_trait(&g, &reg, 1),
            "a battle grant cannot spill into breeding"
        );
    }

    #[test]
    fn trait_target_selection_survives_every_pause_and_restore() {
        static PICK: PromptRef = PromptRef::new("Choose", "選ぶ", "選擇", "选择");
        static CHOOSER: CardDef = CardDef {
            number: "LIVE-TRAIT-CHOOSER",
            card_type: CardType::Tamer,
            effects: &[
                Effect::new(
                    When::Main,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 1,
                        condition: None,
                        run: |ctx| {
                            let Some(iid) = ctx.pick_digimon_prompt(
                                crate::FilterData::your_digimon()
                                    .with_trait(const { &crate::TraitRef::test_exact("三銃士") })
                                    .any_traits(const { &[&crate::TraitRef::test_contains("銃")] }),
                                false,
                                &PICK,
                            )?
                            else {
                                return Ok(crate::OutcomeData::Nothing);
                            };
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid,
                            }]))
                        },
                    },
                ),
                Effect::new(
                    When::OnAnyDeletion,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            if ctx
                                .event
                                .deletions()
                                .iter()
                                .any(|m| m.facts.as_ref().is_some_and(|f| f.has_trait("三銃士")))
                            {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: 1,
                                    },
                                ]))
                            } else {
                                Ok(crate::OutcomeData::Nothing)
                            }
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![crate::cards::card("EX7-010").unwrap(), &CHOOSER]);
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["EX7-010".into()]));
        g.players[0]
            .battle
            .push(Instance::new(3, vec![CHOOSER.number.into()]));
        let mut expected = None;
        for restore in [false, true] {
            let mut engine = Engine::new(g.clone(), &reg);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 3 }),
                StepResult::AwaitDecision
            );
            let DecisionKind::ChooseDigimon { options, .. } = &engine.decision().unwrap().kind
            else {
                panic!("expected a trait-filtered pick")
            };
            assert_eq!(options, &[1, 2]);
            if restore {
                let before = engine.decision().cloned();
                let wire = serde_json::to_string(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_str(&wire).unwrap(), &reg);
                assert_eq!(engine.decision(), before.as_ref());
            }
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![2])),
                StepResult::Idle
            );
            assert_eq!(engine.committed().players[0].trash.len(), 1);
            assert_eq!(
                engine.committed().memory,
                9,
                "deletion observes the trait from before the card left"
            );
            assert!(has_trait(engine.committed(), &reg, 1));
            let state = serde_json::to_value(engine.committed()).unwrap();
            if let Some(before) = &expected {
                assert_eq!(&state, before);
            }
            expected = Some(state);
        }
    }

    #[test]
    fn base_and_revealed_traits_include_form_attribute_and_rule_traits() {
        static CARD: CardDef = CardDef {
            number: "LIVE-TRAIT-BASE",
            traits: &[crate::TypeTrait::MUTANT],
            form: Form::Champion,
            attribute: Attribute::Vaccine,
            rule_traits: &["ハイブリッド体"],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, crate::cards::card("EX7-010").unwrap()]);
        let mut g = game();
        g.players[0].deck = vec!["EX7-010".into(), CARD.number.into()];
        let revealed = crate::revealed::reveal_fixture(&g, &reg, 0, 2);
        for name in ["突然変異型", "成熟期", "ワクチン種", "ハイブリッド体"] {
            assert!(crate::TraitRef::test_exact(name).matches(&crate::LiveCard::loose(&CARD)));
            assert!(revealed[0].has_trait(name));
        }
        assert!(
            !revealed[1].has_trait("三銃士"),
            "revealing does not activate a battle-only effect"
        );
    }

    #[test]
    fn timed_aura_traits_are_live_and_terminate_at_base_traits() {
        static SOURCE: CardDef = CardDef {
            number: "LIVE-TRAIT-AURA",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(
                            ["三銃士", "突然変異型"]
                                .into_iter()
                                .map(|name| crate::OpData::AddTimedAura {
                                    suspended: None,
                                    recipient: None,
                                    controller: ctx.controller,
                                    dp: 1000,
                                    keyword: None,
                                    requires_keyword: None,
                                    attack_unsuspended_scope: None,
                                    restriction: None,
                                    immunity: None,
                                    max_digivolution_cards: None,
                                    min_level: None,
                                    max_level: None,
                                    required_trait: Some(name.into()),
                                    effect: None,
                                    side: AuraSide::Own,
                                    duration: crate::DurationData::ThisTurn,
                                })
                                .collect(),
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            crate::cards::card("EX7-010").unwrap(),
            &SOURCE,
            &TARGET,
        ]);
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(2, vec![SOURCE.number.into()]));
        g.players[0]
            .battle
            .push(Instance::new(3, vec![TARGET.number.into()]));
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 2 }),
            StepResult::Idle
        );
        let mut g = engine.committed().clone();
        assert_eq!(
            FieldCard::at(&g, &reg, 1).unwrap().dp().raw().unwrap(),
            8000,
            "base and granted trait auras both apply"
        );
        assert_eq!(
            FieldCard::at(&g, &reg, 3).unwrap().dp().raw().unwrap(),
            7000,
            "nonmatching recipients stay unchanged"
        );
        g.turn = 1;
        assert_eq!(
            FieldCard::at(&g, &reg, 1).unwrap().dp().raw().unwrap(),
            7000,
            "losing the granted trait removes only its aura"
        );
    }
}

#[cfg(test)]
mod event_projection_tests {
    use super::*;
    use crate::internals::reference::{ExposeReferences, ForeignReference, LowerReferences};

    fn game() -> Game {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(50, vec!["T-REFERENCE".into()]));
        game.ensure_card_ids();
        game
    }

    #[test]
    fn projected_subjects_keep_numeric_wire_and_share_board_references() {
        let game = game();
        let event = crate::LiveEvent::MainActivated { iid: Some(50) };
        assert_eq!(
            serde_json::to_value(&event).unwrap(),
            serde_json::json!({"MainActivated":{"iid":50}})
        );
        assert_eq!(
            serde_json::to_value(crate::AttackTarget::Digimon(50)).unwrap(),
            serde_json::json!({"Digimon":50})
        );
        let projected: CardEvent = event
            .clone()
            .map_references(&mut ExposeReferences::new(&game))
            .unwrap();
        let live = query_board(&game, 0, |board| {
            board.battle(0).next().unwrap().reference()
        })
        .unwrap();
        assert_eq!(projected.subject(), Some(live));
        let lowered: Event = projected
            .map_references(&mut LowerReferences::new(&game))
            .unwrap();
        assert_eq!(event, lowered);
        assert_eq!(
            serde_json::to_value(event).unwrap(),
            serde_json::to_value(lowered).unwrap()
        );
    }

    #[test]
    fn nested_event_facts_hide_physical_and_actor_numbers() {
        let mut game = game();
        game.players[1]
            .battle
            .push(Instance::new(51, vec!["T-COUNTERPART".into()]));
        game.ensure_card_ids();
        let counterpart_card = game.players[1].battle[0].stack[0].card.identity;
        let card = game.players[0].battle[0].stack[0].card.identity;
        let facts = crate::CardAtEventData {
            owner: 0,
            suspended: Some(false),
            level: Some(3),
            dp: Some(1000),
            play_cost: Some(0),
            text_families: vec![],
            colors: vec![Color::Red],
            is_digimon: true,
            is_tamer: false,
            printed_card_type: Some(CardType::Digimon),
            has_blocker: false,
            trashed_under_cards: vec![card],
            names: vec![("Reference".into(), false)],
            name_fragments: vec![],
            traits: vec![],
        };
        let event = crate::LiveEvent::Deleted {
            members: vec![crate::DeletionData {
                battle_opponent: Some(crate::BattleCounterpartData {
                    iid: 51,
                    facts: crate::CardAtEventData {
                        trashed_under_cards: vec![counterpart_card],
                        ..facts.clone()
                    },
                }),
                by: Some(crate::EventEffectData {
                    display_origin: None,
                    source_iid: Some(50),
                    source_types: None,
                    effect_ref: None,
                    source: "T-REFERENCE".into(),
                    actor: Some(50),
                    actor_facts: Some(facts.clone()),
                    controller: 0,
                    granter: None,
                }),
                facts: Some(facts),
                iid: 50,
                top: "T-REFERENCE".into(),
                owner: 0,
                cause: Cause::Effect,
                had_digivolution: false,
                digivolution_cards: vec![],
            }],
        };
        let projected: CardEvent = event
            .clone()
            .map_references(&mut ExposeReferences::new(&game))
            .unwrap();
        let debug = format!("{projected:?}");
        assert!(!debug.contains("Some(50)"));
        assert!(!debug.contains("iid: 50"));
        assert!(!debug.contains("iid: 51"));
        assert!(!debug.contains("Cid("));
        assert!(!debug.contains("generation:"));
        assert!(debug.contains("CardLifetimeRef(..)"));
        assert!(projected.deleted_facts().unwrap().dp().equal_to(1000));
        let lowered: Event = projected
            .map_references(&mut LowerReferences::new(&game))
            .unwrap();
        assert_eq!(event, lowered);
        let graph = crate::internals::loop_references::ReferenceGraph::capture(&event).unwrap();
        use crate::internals::loop_references::LoopReference;
        assert_eq!(
            graph
                .occurrences
                .iter()
                .filter(|r| **r == LoopReference::Instance(51))
                .count(),
            1
        );
        assert_eq!(
            graph
                .occurrences
                .iter()
                .filter(|r| **r == LoopReference::Card(counterpart_card))
                .count(),
            1
        );
        assert_eq!(
            graph
                .occurrences
                .iter()
                .filter(|r| **r == LoopReference::Copy(counterpart_card.cid))
                .count(),
            1
        );
        let mut legacy = serde_json::to_value(&event).unwrap();
        legacy["Deleted"]["members"][0]
            .as_object_mut()
            .unwrap()
            .remove("battle_opponent");
        let saved = test_event_from_save(legacy);
        assert!(saved.deletions()[0].battle_opponent.is_none());
    }

    #[test]
    fn projections_cannot_lower_against_another_game() {
        let original = game();
        let other = game();
        let event = crate::LiveEvent::Attacking {
            facts: None,
            iid: 50,
            target: crate::AttackTargetData::Digimon(50),
        };
        let projected: CardEvent = event
            .clone()
            .map_references(&mut ExposeReferences::new(&original))
            .unwrap();
        assert_eq!(
            projected
                .clone()
                .map_references(&mut LowerReferences::new(&other)),
            Err(ForeignReference)
        );
        assert_eq!(
            projected
                .map_references(&mut LowerReferences::new(&original.clone()))
                .unwrap(),
            event
        );
    }
}

#[cfg(test)]
mod card_board_tests {
    use super::*;

    #[test]
    fn foreign_field_query_discards_effects_with_either_area_occupied() {
        static CARD: CardDef = CardDef {
            number: "T-FIELD-QUERY",
            name: "Querymon",
            card_type: CardType::Digimon,
            level: crate::CardNumber::new(3),
            dp: crate::CardNumber::new(3000),
            play_cost: crate::CardNumber::new(0),
            effects: &[crate::Effect::new(
                When::OnPlay,
                crate::EffectBox {
                    turn: crate::TurnScope::Unmarked,
                    active_at: crate::EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let other = Game::new();
                        let foreign = crate::InstanceRef::new(&other.reference_domain, 50);
                        let _ = find_field_instance(ctx.game, &foreign);
                        Ok(crate::CardOutcome::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for zone in [FieldZone::Battle, FieldZone::Breeding] {
            let mut game = Game::new();
            let existing = Instance::new(50, vec![CARD.number.into()]);
            match zone {
                FieldZone::Battle => game.players[0].battle.push(existing),
                FieldZone::Breeding => game.players[0].breeding.push(existing),
            }
            game.players[0].hand.push(CARD.number.into());
            let reference = crate::InstanceRef::new(&game.reference_domain, 50);
            let absent = crate::InstanceRef::new(&game.reference_domain, 99);
            let fault = Cell::new(None);
            let board =
                CardBoard::from_runtime(Board::full(&game, 0).with_read_fault(Some(&fault)));
            assert_eq!(find_field_instance(board, &reference), Some((0, zone, 0)));
            assert_eq!(find_field_instance(board, &absent), None);
            assert!(fault.get().is_none());
            let mut engine = crate::Engine::new(game, &registry);
            let before = serde_json::to_value(engine.committed()).unwrap();
            assert_eq!(
                engine.act(crate::Action::PlayFromHand { player: 0, idx: 0 }),
                crate::StepResult::Failed(EngineFault::InvalidCardIdentity),
                "{zone:?}"
            );
            assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
            assert!(engine.events().is_empty());
            assert!(engine.decision().is_none());
        }
    }

    #[test]
    fn opaque_board_queries_reject_foreign_domains_and_keep_the_first_fault() {
        static CARD: CardDef = CardDef {
            number: "T-QUERY",
            name: "Querymon",
            card_type: CardType::Digimon,
            level: crate::CardNumber::new(3),
            dp: crate::CardNumber::new(3000),
            ..CardDef::EMPTY
        };
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(50, vec![CARD.number.into()]));
        let registry = Registry::new(vec![&CARD]);
        let restored: Game = serde_json::from_value(serde_json::to_value(&game).unwrap()).unwrap();
        let foreign = crate::InstanceRef::new(&restored.reference_domain, 50);
        let fault = Cell::new(None);
        let board = Board::full(&game, 0).with_read_fault(Some(&fault));
        let card = CardBoard::from_runtime(board);
        let facts = CardAtEvent::capture(&game, &registry, 50)
            .unwrap()
            .map_references(&mut crate::internals::reference::ExposeReferences::new(
                &game,
            ))
            .unwrap();
        let checks: &[&dyn Fn()] = &[
            &|| {
                let _ = card.instance(&foreign);
            },
            &|| {
                let _ = BoardRead::instance(card, &foreign);
            },
            &|| {
                let _ = find_instance(card, &foreign);
            },
            &|| {
                let _ = find_field_instance(card, &foreign);
            },
            &|| {
                let _ = ScopedBoardRead::live_top(card, &registry, &foreign);
            },
            &|| {
                let _ = ScopedBoardRead::live_field_top(card, &registry, &foreign);
            },
            &|| {
                let _ = ScopedBoardRead::is_battle_option(card, &registry, &foreign);
            },
            &|| {
                let _ = card.legal(
                    &registry,
                    &crate::InstanceFilter::your_digimon().exclude(Some(foreign.clone())),
                    0,
                );
            },
            &|| {
                let _ = card.matching(
                    &registry,
                    crate::InstanceFilter::your_digimon().exclude(Some(foreign.clone())),
                    0,
                );
            },
            &|| {
                let _ = facts.shares_name_with(card, &registry, &foreign);
            },
            &|| {
                let _ = board.instance_by_reference(&foreign);
            },
        ];
        for (index, check) in checks.iter().enumerate() {
            fault.set(None);
            check();
            assert_eq!(
                fault.get(),
                Some(EngineFault::InvalidCardIdentity),
                "query {index}"
            );
            let earlier = EngineFault::PersistentReadDidNotSettle { iid: 50 };
            fault.set(Some(earlier));
            check();
            assert_eq!(fault.get(), Some(earlier));
        }
        fault.set(None);
        let cloned = game.clone();
        let same = crate::InstanceRef::new(&cloned.reference_domain, 50);
        assert!(card.instance(&same).is_some());
        assert!(facts.shares_name_with(card, &registry, &same));
        let absent = crate::InstanceRef::new(&game.reference_domain, 99);
        assert!(card.instance(&absent).is_none());
        assert!(ScopedBoardRead::live_top(card, &registry, &absent).is_none());
        assert!(fault.get().is_none());
    }

    #[test]
    fn card_views_preserve_authority_and_reject_a_guessed_game() {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(50, vec!["T-VIEW".into()]));
        let other = game.clone();
        let mut guessed = Game::new();
        guessed.players[0]
            .battle
            .push(Instance::new(50, vec!["T-VIEW".into()]));
        let card = CardBoard::from_runtime(crate::Board::full(&game, 0));
        let id = card.battle(0).next().unwrap().iid();
        let copied = CardBoard::from_runtime(crate::Board::full(&other, 0));
        assert_eq!(id, copied.battle(0).next().unwrap().iid());
        let fake = CardBoard::from_runtime(crate::Board::full(&guessed, 0))
            .battle(0)
            .next()
            .unwrap()
            .iid();
        assert_ne!(id, fake);
        assert!(card.instance(&fake).is_none());
        assert!(card.instance(&id).is_some());
        assert!(BoardRead::instance(card, &fake).is_none());
        assert_eq!(BoardRead::instance(card, &id).unwrap().iid(), id);
        assert_eq!(find_instance(card, &id), Some((0, 0)));
        assert_eq!(find_instance(card, &fake), None);
        let saved = serde_json::to_string(&game).unwrap();
        let restored: Game = serde_json::from_str(&saved).unwrap();
        let restored = CardBoard::from_runtime(crate::Board::full(&restored, 0));
        assert!(restored.instance(&id).is_none());
        assert_ne!(restored.battle(0).next().unwrap().iid(), id);
        assert_eq!(format!("{id:?}"), "InstanceRef(..)");
    }

    #[test]
    fn card_adapter_keeps_the_existing_budget_viewer_and_fault_channel() {
        let game = Game::new();
        let fault = Cell::new(None);
        let memo = FoldMemo::default();
        let reads = ProbeReads::new(1, 0, 0, true);
        let numeric = Board::at(
            &game,
            ReadBudget {
                depth: ReadDepth::STATIC,
                convergent: false,
                source_history: true,
                evaluating: Some(2),
                information: ReadInformation::Dp,
                memo: Some(&memo),
                cache: None,
                probe_reads: Some(&reads),
                read_fault: Some(&fault),
            },
            1,
        );
        let card = CardBoard::from_runtime(numeric);
        let recovered = card.runtime();
        assert!(std::ptr::eq(numeric.game, recovered.game));
        assert_eq!(numeric.viewer, recovered.viewer);
        assert_eq!(numeric.budget.depth, recovered.budget.depth);
        assert_eq!(numeric.budget.convergent, recovered.budget.convergent);
        assert_eq!(
            numeric.budget.source_history,
            recovered.budget.source_history
        );
        assert_eq!(numeric.budget.evaluating, recovered.budget.evaluating);
        assert!(numeric.budget.information == recovered.budget.information);
        assert!(std::ptr::eq(&memo, recovered.budget.memo.unwrap()));
        assert!(std::ptr::eq(&reads, recovered.budget.probe_reads.unwrap()));
        assert!(std::ptr::eq(
            numeric.read_fault().unwrap(),
            recovered.read_fault().unwrap()
        ));
        assert_eq!(numeric.memory(), card.memory());
        assert_eq!(numeric.turn(), card.turn());
    }

    #[test]
    fn battle_callback_references_use_the_existing_read_session() {
        let mut game = Game::new();
        game.players[0]
            .security
            .push(SecCard::down("T-VIEW".into()));
        game.players[0]
            .battle
            .push(Instance::new(7, vec!["T-VIEW".into()]));
        game.players[1]
            .battle
            .push(Instance::new(50, vec!["T-UNDER".into(), "T-VIEW".into()]));
        let registry = Registry::new(vec![]);
        let reads = ProbeReads::new(1, 0, 0, true);
        let board = crate::Board::full(&game, 0).with_probe_reads(Some(&reads));
        let context = crate::BattleCtx::on_board(board, &registry, 7, 0, Some(50));
        assert_eq!(
            context.self_iid.clone(),
            context.game.battle(0).next().unwrap().iid()
        );
        assert_eq!(
            context.opponent,
            Some(context.game.battle(1).next().unwrap().iid())
        );
        assert_eq!(context.opponent_digivolution_cards(), 1);
        assert!(!reads.stopped.get());
        let _ = context
            .game
            .own_security_matching(&registry, crate::CardFilter::any())
            .count();
        assert!(reads.stopped.get());
        let security = crate::BattleCtx::on_board(board, &registry, 7, 0, None);
        assert_eq!(security.opponent_digivolution_cards(), 0);
    }

    #[test]
    fn persistent_sources_and_counting_controller_keep_the_same_viewer() {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(7, vec!["T-VIEW".into()]));
        game.players[0].hand.push("T-OWN-HAND".into());
        game.players[1].hand.push("T-OTHER-HAND".into());
        let registry = Registry::new(vec![]);
        let source = crate::PersistentCtx::on_board(crate::Board::full(&game, 0), &registry, 7, 0);
        assert_eq!(
            source.self_iid.as_ref(),
            Some(&source.game.battle(0).next().unwrap().iid())
        );
        assert!(source.this_instance().is_some());
        assert!(
            source
                .count_battle(Side::Yours, |_| true)
                .nonzero()
                .is_some()
        );
        let opponent = source.for_controller(1);
        assert_eq!(opponent.self_iid, source.self_iid);
        assert!(
            opponent
                .count_battle(Side::Yours, |_| true)
                .nonzero()
                .is_none()
        );
        assert_eq!(
            opponent.game.own_hand().get(0).map(String::as_str),
            Some("T-OWN-HAND")
        );
        let off_field =
            crate::PersistentCtx::on_board(source.game.runtime(), &registry, Iid::MAX, 0);
        assert!(off_field.self_iid.is_none());
        assert!(off_field.this_instance().is_none());
        assert!(off_field.this_card().is_none());
        assert!(
            off_field
                .count_battle(Side::Yours, |_| true)
                .nonzero()
                .is_some()
        );
    }
}

#[allow(private_bounds)]
impl<I: crate::internals::reference::ReadIdentity> CardAtEventData<I> {
    pub fn shares_name_with<'g, B: ScopedBoardRead<'g, Identities = I>>(
        &self,
        board: B,
        registry: impl RegistryRead<'g>,
        iid: impl std::borrow::Borrow<I::Instance>,
    ) -> bool {
        let board = board.read_board(board_seal::READ_KEY);
        let Some(iid) = board.resolve_reference::<I>(iid.borrow()) else {
            return false;
        };
        let registry = registry.read_registry().raw();
        answered_names_in(board.game, registry, iid, board.budget)
            .iter()
            .any(|(name, family)| {
                self.names.iter().any(|(other, other_family)| {
                    crate::same_name_identity((name, *family), (other, *other_family))
                })
            })
    }
}

impl crate::internals::loop_references::LoopReferences for Player {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            hand,
            deck,
            egg_deck,
            trash,
            security,
            battle,
            breeding,
            security_buffs,
            hidden,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(hand, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(deck, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(egg_deck, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(trash, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(security, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(battle, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(breeding, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            security_buffs,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(hidden, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for Instance {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            iid,
            stack,
            links,
            suspended: _,
            played_this_turn: _,
            installed,
            buffs,
            entered_turn: _,
            entered_by_effect: _,
            digivolved_by_effect: _,
        } = self;
        *iid = mapper.instance(*iid)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(stack, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(links, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(installed, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(buffs, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for SecCard {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self { card, faceup: _ } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(card, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for StackCard {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self { card, face_down: _ } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(card, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for Installed {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            id,
            source: _,
            effect_idx: _,
            expires,
            granter: _,
            granted_source,
            display_origin,
        } = self;
        *display_origin = None;
        *id = mapper.grant(*id)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(expires, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            granted_source,
            mapper,
        )?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for GrantedSource {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            iid,
            types: _,
            inherited: _,
        } = self;
        if let Some(id) = iid {
            *id = mapper.instance(*id)?;
        }
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for EffectProvenance {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            granter: _,
            source_iid,
            source_types: _,
        } = self;
        if let Some(id) = source_iid {
            *id = mapper.instance(*id)?;
        }
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for AcquisitionStep {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            absorber,
            donor,
            grant: _,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(absorber, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(donor, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for DpAttribution {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            granted: _,
            effect_ref: _,
            iid,
            source: _,
            invoked_from: _,
            source_owner: _,
            delta: _,
            expires,
            when: _,
            inherited: _,
            link: _,
            by_effect,
        } = self;
        *iid = mapper.instance(*iid)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(expires, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(by_effect, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for TimedAura {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            display_origin,
            recipient: _,
            suspended: _,
            id,
            controller: _,
            dp: _,
            play_cost: _,
            digimon_only: _,
            keyword: _,
            requires_keyword: _,
            attack_unsuspended_scope: _,
            restriction: _,
            immunity: _,
            max_digivolution_cards: _,
            max_play_cost: _,
            min_level: _,
            max_level: _,
            required_trait: _,
            side: _,
            effect: _,
            provenance,
            until,
            dp_source: _,
        } = self;
        *display_origin = None;
        *id = mapper.grant(*id)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(provenance, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(until, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for TimedFieldRestriction {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            origin,
            controller: _,
            restriction: _,
            side: _,
            recipient: _,
            provenance,
            until,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(provenance, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(until, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(origin, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for NextUnsuspendPhaseLock {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            digimon_only: _,
            origin,
            player: _,
            provenance,
            phase_turn: _,
            max_dp: _,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(provenance, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(origin, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for SecurityBuff {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            origin,
            delta: _,
            duration,
            controller: _,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(duration, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(origin, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for PendingMemory {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            player: _,
            delta: _,
            by,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(by, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for PendingReturn {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            iid,
            controller: _,
            by,
        } = self;
        *iid = mapper.instance(*iid)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(by, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for PendingEotDelete {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            expires_turn: _,
            iid,
            by_player: _,
            by,
        } = self;
        *iid = mapper.instance(*iid)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(by, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for FuturePlay {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            controller: _,
            when_turn_count: _,
            card: _,
            from_zones: _,
            mandatory: _,
            source: _,
            by,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(by, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for FutureLeave {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            repeat: _,
            controller: _,
            when_turn_count: _,
            iid,
            kind: _,
            at: _,
            by,
        } = self;
        *iid = mapper.instance(*iid)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(by, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for OwnedReveal {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            requested: _,
            root: _,
            player: _,
            slots,
            from_hand: _,
            security: _,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(slots, mapper)?;
        Ok(())
    }
}

impl<E: crate::internals::loop_references::LoopReferences>
    crate::internals::loop_references::LoopReferences for PendingEffectData<E>
{
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            display_grant,
            processing,
            prior_position: _,
            origin,
            sequence: _,
            iid,
            source: _,
            effect_idx: _,
            controller: _,
            event,
            generation: _,
            owned_scan: _,
            added_timing: _,
            granter: _,
            granted_source,
            anchor,
            kind,
        } = self;
        *display_grant = None;
        crate::internals::loop_references::LoopReferences::map_loop_references(processing, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(origin, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(event, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            granted_source,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(anchor, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(kind, mapper)?;
        if let Some(id) = iid {
            *id = mapper.instance(*id)?;
        }
        Ok(())
    }
}

impl LoopReferences for EffectOrigin {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        match self {
            Self::Card(card) => card.map_loop_references(mapper)?,
            Self::Absorbed {
                host,
                absorber,
                donor,
                grant: _,
                via,
            } => {
                *host = mapper.instance(*host)?;
                absorber.map_loop_references(mapper)?;
                donor.map_loop_references(mapper)?;
                via.map_loop_references(mapper)?;
            }
            Self::Granted { host, id } => {
                *host = mapper.instance(*host)?;
                *id = mapper.grant(*id)?;
            }
            Self::BoardGrant {
                host,
                actor,
                donor,
                acquisition,
                grant: _,
            } => {
                *host = mapper.instance(*host)?;
                if let Some(actor) = actor {
                    *actor = mapper.instance(*actor)?;
                }
                donor.map_loop_references(mapper)?;
                acquisition.map_loop_references(mapper)?;
            }
        }
        Ok(())
    }
}

impl LoopReferences for KeywordCopy {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        match self {
            Self::Printed { card, index: _ } | Self::InheritedDecode { card, index: _ } => {
                card.map_loop_references(mapper)?
            }
            Self::Acquired { origin, index: _ }
            | Self::Persistent {
                origin,
                index: _,
                grant: _,
            } => origin.map_loop_references(mapper)?,
            Self::Buff { host, id, index: _ } => {
                *host = mapper.instance(*host)?;
                *id = mapper.grant(*id)?;
            }
            Self::Aura { id } => *id = mapper.grant(*id)?,
        }
        Ok(())
    }
}

impl LoopReferences for PendingKind {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        match self {
            Self::Effect | Self::Processing | Self::Fortitude | Self::Ascension => {}
            Self::Piercing { attack_id } => *attack_id = mapper.attack(*attack_id)?,
            Self::Alliance {
                attack_id,
                copy,
                active_at: _,
            }
            | Self::Raid {
                attack_id,
                copy,
                active_at: _,
            } => {
                *attack_id = mapper.attack(*attack_id)?;
                copy.map_loop_references(mapper)?;
            }
            Self::Retaliation { target } => *target = mapper.instance(*target)?,
            Self::Vortex { copy, active_at: _ }
            | Self::Overclock { copy, active_at: _ }
            | Self::Execute { copy, active_at: _ }
            | Self::Engage { copy, active_at: _ } => copy.map_loop_references(mapper)?,
        }
        Ok(())
    }
}

impl LoopReferences for PendingProcessing {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        match self {
            Self::Burst {
                iid,
                controller: _,
                origin,
            } => {
                *origin = None;
                *iid = mapper.instance(*iid)?;
            }
            Self::Play(value) => value.map_loop_references(mapper)?,
            Self::Memory(value) => value.map_loop_references(mapper)?,
            Self::Return(value) => value.map_loop_references(mapper)?,
            Self::Leave(value) => value.map_loop_references(mapper)?,
            Self::Delete(value) => value.map_loop_references(mapper)?,
        }
        Ok(())
    }
}

impl LoopReferences for ZoneAnchor {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        match self {
            Self::Under {
                host,
                pile: _,
                ix: _,
            } => *host = mapper.instance(*host)?,
            Self::Trash { owner: _, ix: _ }
            | Self::Hand { owner: _, ix: _ }
            | Self::Deck { owner: _, ix: _ }
            | Self::EggDeck { owner: _, ix: _ }
            | Self::Security { owner: _, ix: _ }
            | Self::Departed => {}
        }
        Ok(())
    }
}

impl LoopReferences for ZoneId {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        match self {
            Self::Under(host, _) => *host = mapper.instance(*host)?,
            Self::Trash(_)
            | Self::Hand(_)
            | Self::Deck(_)
            | Self::EggDeck(_)
            | Self::Security(_) => {}
        }
        Ok(())
    }
}

impl LoopReferences for TimedOptionLock {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        let Self(_, duration, origin) = self;
        origin.map_loop_references(mapper)?;
        duration.map_loop_references(mapper)
    }
}

#[cfg(test)]
mod held_timing_projection_tests {
    use super::*;
    #[test]
    fn held_timing_ignores_unrelated_dp_cycles_for_positive_and_negative_answers() {
        const OSCILLATION: &[Persistent] = &[
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpThresholdKeyword {
                    min_dp: 4000,
                    grants: &[Property::Blocker],
                },
            },
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::KeywordReader(|ctx| {
                    if ctx
                        .self_iid
                        .as_ref()
                        .is_some_and(|iid| ctx.has_keyword(iid, Property::Blocker))
                    {
                        vec![NonKeywordModifier::Dp(-2000)]
                    } else {
                        vec![]
                    }
                }),
            },
        ];
        const BOX: EffectBox = EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(OutcomeData::Nothing),
        };
        const WITH_EFFECTS: &[Effect] = &[
            Effect::new(When::OnPlayOrDigivolving, BOX),
            Effect::new(When::WhenDigivolving, BOX),
        ];
        const WITHOUT_EFFECTS: &[Effect] = &[Effect::new(When::WhenDigivolving, BOX)];
        const fn fixture(number: &'static str, effects: &'static [Effect]) -> CardDef {
            CardDef {
                number,
                name: number,
                card_type: CardType::Digimon,
                dp: CardNumber::new(5000),
                level: CardNumber::new(3),
                effects,
                persistent: OSCILLATION,
                ..CardDef::EMPTY
            }
        }
        static WITH: CardDef = fixture("T590-PROJECTION-WITH", WITH_EFFECTS);
        static WITHOUT: CardDef = fixture("T590-PROJECTION-WITHOUT", WITHOUT_EFFECTS);
        const TIMING_GRANT: &[Modifier] = &[Modifier::AddTiming {
            from: When::WhenDigivolving,
            added: When::OnPlay,
        }];
        static STABLE_TIMING: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: TIMING_GRANT,
                },
            }],
            ..fixture("T590-STABLE-TIMING", &[])
        };
        static DEPENDENT_TIMING: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |ctx| ctx.dp(&ctx.game.test_reference(1)).at_least(4000),
                    grants: TIMING_GRANT,
                },
            }],
            ..fixture("T590-DEPENDENT-TIMING", &[])
        };
        let registry = Registry::new(vec![&WITH, &WITHOUT, &STABLE_TIMING, &DEPENDENT_TIMING]);
        let mut answers = Vec::new();
        for (card, expected) in [(&WITH, true), (&WITHOUT, false)] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![card.number.into()]));
            for viewer in [0, 1] {
                answers.push((
                    expected,
                    query_board(&game, viewer, |board| {
                        board.has_effect_timing(&registry, 1, When::OnPlay)
                    }),
                ));
                assert!(matches!(
                    query_board(&game, viewer, |board| board.dp(&registry, 1)),
                    Err(EngineFault::PersistentReadDidNotSettle { iid: 1 })
                ));
            }
        }
        assert_eq!(
            answers,
            vec![
                (true, Ok(true)),
                (true, Ok(true)),
                (false, Ok(false)),
                (false, Ok(false))
            ]
        );
        for (source, readable) in [(&STABLE_TIMING, true), (&DEPENDENT_TIMING, false)] {
            let mut game = Game::new();
            game.players[0].battle = vec![
                Instance::new(1, vec![WITHOUT.number.into()]),
                Instance::new(10, vec![source.number.into()]),
            ];
            for viewer in [0, 1] {
                let result = query_board(&game, viewer, |board| {
                    board.has_effect_timing(&registry, 1, When::OnPlay)
                });
                if readable {
                    assert_eq!(result, Ok(true));
                } else {
                    assert!(matches!(
                        result,
                        Err(EngineFault::PersistentReadDidNotSettle { .. })
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod frozen_orientation_tests {
    use super::*;
    static CARD: CardDef = CardDef {
        number: "T-FROZEN-ORIENTATION",
        name: "Orientation",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: crate::CardNumber::new(3),
        dp: crate::CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    fn setup(suspended: bool) -> (Game, Registry) {
        let mut game = Game::new();
        game.players[0].battle =
            vec![Instance::new(1, vec![CARD.number.into()]).with_suspended(suspended)];
        game.ensure_card_ids();
        (game, Registry::new(vec![&CARD]))
    }
    #[test]
    fn event_orientation_is_immutable_after_the_live_card_changes() {
        for original in [false, true] {
            let (mut game, registry) = setup(original);
            let facts = CardAtEvent::capture(&game, &registry, 1).unwrap();
            game.players[0].battle[0].suspended = !original;
            assert_eq!(facts.suspended, Some(original));
            assert_eq!(
                CardAtEvent::capture(&game, &registry, 1).unwrap().suspended,
                Some(!original)
            );
        }
    }
    #[test]
    fn old_events_keep_unknown_orientation_without_inventing_a_current_value() {
        let (game, registry) = setup(true);
        let facts = CardAtEvent::capture(&game, &registry, 1).unwrap();
        let mut old = serde_json::to_value(facts).unwrap();
        assert_eq!(
            old.as_object_mut().unwrap().remove("suspended"),
            Some(serde_json::Value::Bool(true))
        );
        let restored: CardAtEvent = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(restored.suspended, None);
        assert_eq!(serde_json::to_value(restored).unwrap(), old);
    }
    #[test]
    fn nested_event_reference_mapping_preserves_known_and_unknown_orientation() {
        for orientation in [None, Some(false), Some(true)] {
            let (game, registry) = setup(false);
            let mut facts = CardAtEvent::capture(&game, &registry, 1).unwrap();
            facts.suspended = orientation;
            let event = crate::LiveEvent::WouldLeaveBoard {
                members: vec![crate::DepartureData {
                    iid: 1,
                    by_player: Some(1),
                    battle: false,
                    kind: crate::LeaveKind::ReturnedToHandOrDeck,
                    facts: Some(facts),
                }],
            };
            let projected: crate::CardEvent = event
                .clone()
                .map_references(&mut crate::internals::reference::ExposeReferences::new(
                    &game,
                ))
                .unwrap();
            let restored: crate::Event = projected
                .map_references(&mut crate::internals::reference::LowerReferences::new(
                    &game,
                ))
                .unwrap();
            assert_eq!(
                serde_json::to_value(&event).unwrap(),
                serde_json::to_value(&restored).unwrap()
            );
            let crate::LiveEvent::WouldLeaveBoard { members } = restored else {
                panic!("departure event")
            };
            assert_eq!(members[0].facts.as_ref().unwrap().suspended, orientation);
        }
    }
}
