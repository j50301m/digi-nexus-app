//! Owns attached card storage and its lifecycle transitions.

use super::*;
use crate::internals::card_instance::{CardArea, Cid};
use crate::internals::decision::information::KnownIdentity;
use crate::internals::zone_placement::{PlacementDeparture, RawPlacement};
use std::collections::BTreeSet;
mod pending;
pub(in crate::internals) mod zones;
pub(in crate::internals) use pending::GameRestore;
#[cfg(test)]
pub(crate) use pending::{test_event_from_save, test_pending_from_save};

/// The serializable game state the pausable engine pauses/resumes by serializing.
/// Effects are referenced by card id and re-resolved against the static registry on
/// read (no `fn` pointers).
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(PartialEq))]
pub struct Game {
    #[serde(skip)]
    pub(in crate::internals) reference_domain:
        std::sync::Arc<crate::internals::reference::ReferenceDomain>,
    /// Draft-only arrivals are bound to an explicit processing cause before trigger delivery.
    #[serde(skip)]
    pub(in crate::internals) placements: Vec<RawPlacement>,
    /// Display provenance for legacy player-scoped markers; rules never read it.
    #[serde(default)]
    pub(in crate::internals) field_effect_origins: BTreeMap<String, FieldEffectOrigin>,
    #[serde(default)]
    pub(in crate::internals) persistent_order: crate::internals::persistent_order::PersistentOrder,
    pub turn: Pid,
    pub phase: Phase,
    /// §4-1: one shared marker. Tracked from player 0's view (`+` = toward p0).
    pub memory: i32,
    #[serde(flatten)]
    board: OwnedBoard,
    /// Turns elapsed since the game began (§6-3-1-1: the first player draws 0 on
    /// `turn_count == 0`, their very first turn).
    pub turn_count: u32,
    /// §1-2 / §18-3: the authoritative verdict, once play has ended.
    #[serde(default, alias = "winner")]
    pub result: Option<GameResult>,
    /// When set, the §6-4 breeding phase ALWAYS pauses for the turn player — even when
    /// "nothing" is the only option — so a human skips it manually instead of it auto-resolving and
    /// vanishing. Production match creation (api hotseat/bot + online) sets it; the engine default
    /// (and every test) leaves it false, preserving the auto-skip turn flow. `#[serde(default)]`
    /// keeps saves predating this field loadable (resume as false).
    #[serde(default)]
    pub manual_breeding_skip: bool,
    pub(crate) next_iid: Iid,
    pub(in crate::internals) next_cid: u64,
    pub(crate) next_grant_id: u64,
    /// Sequence for attack scopes and their client events. Persisted because an attack may pause
    /// and resume; `#[serde(default)]` keeps older continuations loadable.
    #[serde(default = "default_next_attack_id")]
    pub(crate) next_attack_id: u64,
    /// §15-4-4 work queue: triggered effects awaiting activation (NOT raw events —
    /// the event is transient; what we order & drain are the triggered effects).
    ///
    /// Round 4: sealed to the engine (`pub(in crate::internals)`), like the four fields
    /// below — each entry carries a `source: CardId` and the `Event` it answers, and those name
    /// cards on the board. A card file never reads the queue; the engine drains it.
    #[serde(deserialize_with = "pending::deserialize")]
    pub(in crate::internals) pending: Vec<PendingEffect>,
    #[serde(default)]
    pub(in crate::internals) next_pending_sequence: u64,
    #[serde(default)]
    pub(in crate::internals) stopped_loops: BTreeSet<Vec<u8>>,
    /// §15-14-1: each physical rules lifetime or individual grant owns its use allowance.
    #[serde(with = "used_counts_serde")]
    pub(in crate::internals) used_counts: BTreeMap<(EffectOrigin, CardId, usize), u8>,
    /// Deterministic, serializable PRNG state (SplitMix64) — drives deck shuffles
    /// (§5-2-1-1) and tutor re-shuffles. Kept *in* `Game` so the replay model
    /// (re-simulating an action on a clone) and pause/resume produce identical
    /// card orders; never sourced from wall-clock / global RNG. `#[serde(default)]`
    /// keeps a `Game`/`Continuation` serialized *before* this field was added (no
    /// `rng` key) deserializable — it resumes with the standard seed.
    #[serde(default = "default_rng_seed")]
    pub(crate) rng: u64,
    /// §8-3-2-1 pending processing: instances that burst-digivolved THIS turn. At the
    /// end of the turn they digivolved, each one's top card is trashed iff a stacked card
    /// remains AND that top card is still a Digimon — §8-3-2-1 carries both conditions
    /// ("if there are no stacked cards, or that card is not a Digimon, nothing is trashed").
    /// The list is consumed (cleared) at end-of-turn. `#[serde(default)]` keeps saves
    /// predating this field loadable.
    #[serde(default)]
    pub(crate) burst_pending: Vec<PendingBurst>,
    /// N2: whether the **turn player has declared an attack with a Digimon this turn**
    /// (§11-2). Set true on each legal attack declaration in `Sim::attack`, reset to false
    /// at the turn handover. Read by `[End of Opponent's Turn]` effects keyed on "if your
    /// opponent didn't attack with a Digimon this turn" (ST5-04 ToyAgumon / ST5-06 Greymon).
    /// `#[serde(default)]` keeps saves predating this field loadable (resume as "not yet").
    #[serde(default)]
    pub(crate) digimon_attacked_this_turn: bool,
    /// A8 ＜Delay＞ payload: a one-shot, this-turn digivolve-cost discount ("the next time one of
    /// your Digimon would digivolve this turn, reduce the digivolution cost by N", ST12-15). Added
    /// by `Op::AddNextDigivolveDiscount`, applied inside `Reader::digivolve_costs` (floored at 0),
    /// CONSUMED (reset to 0) by the next standard `Sim::digivolve`, and reset at each turn end.
    /// `#[serde(default)]` keeps older saves loadable (resume as no discount).
    #[serde(default)]
    pub(crate) next_digivolve_discount: i32,
    /// DISPLAY ONLY: who applied each DP modifier, so a §17-1-3-1 rule deletion can
    /// tell the player whose effect pushed the Digimon to 0. Nothing in the rules may read it —
    /// a card that cares who deleted it uses `Cause` / the `delete()`-threaded `by_player`, which
    /// this deliberately does NOT touch (those two drive ＜Decoy＞ and §15-1-3, and a rule
    /// deletion must keep them empty).
    ///
    /// A side table rather than a field on [`Buff`]: `Buff` is built as a struct literal in ~96
    /// places and `Instance` in thousands, so widening either shape is a repo-wide edit, while
    /// `Game` is only ever built through `new()`. Entries age with the same [`Duration`] as the
    /// buff they describe; a stale entry can only ever make a sentence vaguer, never wrong,
    /// because iids are never reused.
    ///
    /// Round 4: sealed to the engine. Each entry's `source` is the printed id of a card on
    /// the board — left `pub`, the round-1 seal on [`dp_reducers`] was decorative, since a card file
    /// could rebuild that list from this table in one `filter`. "Nothing in the rules may read it"
    /// is now the compiler's statement, not the doc's.
    #[serde(default)]
    pub(in crate::internals) dp_attribution: Vec<DpAttribution>,
    /// V5: the in-flight attack ([`AttackState`]) — the single source of truth for its target while a
    /// `Sim::attack` call runs. `target` is mutated in place by every §11-2-7-2/3 switch (＜Raid＞ /
    /// block / `Op::SwitchAttackTarget`); `Sim::attack` saves the outer attack here and restores it on
    /// exit (so a nested force-attack can't clobber it, and it never leaks past the attack). `None`
    /// outside any attack. `#[serde(default)]` keeps older saves loadable (resume as no attack).
    #[serde(default)]
    pub(crate) current_attack: Option<AttackState>,
    /// The revealed Security Digimon the checker is battling RIGHT NOW (§13-1-8-3) —
    /// display-only, read by `Engine::pause` so a mid-battle gate (＜Barrier＞-style prevents)
    /// can say "battling the revealed X" instead of the stale "attacking the player". Set
    /// around the security-battle block, cleared on its completion; a pause leaves it set on
    /// the DRAFT only (discarded on replay). `#[serde(default)]` keeps older saves loadable.
    #[serde(default)]
    pub(crate) current_security_battle: Option<CardId>,
    /// The DP comparison of the battle `current_security_battle` names. Set and
    /// cleared with it (same two statements) so the pair can never describe a different
    /// battle than the card does. Display-only, same discarded-draft lifetime.
    #[serde(default)]
    pub(crate) current_security_battle_dp: Option<SecurityBattleDp>,
    /// Memory changes applied at each end timing of this turn, cleared at actual handover.
    /// Each activation keeps its own entry even after its source leaves (Q882).
    #[serde(default)]
    pub(crate) pending_eot_memory: Vec<PendingMemory>,
    /// M9 (BT5-109 Mega Digimon Fusion!): field instances queued to RETURN to their
    /// owner's deck bottom at the genuine turn handover ("at the end of the turn, return the Digimon
    /// that digivolved this way to the bottom of your deck"). Pushed when a
    /// [`DigivolveDiscountCond`] with `return_at_eot` is actually CONSUMED by a matching digivolve
    /// (bound to that specific digivolving instance); drained in `advance_phase`'s Main branch ONLY
    /// at the real handover (alongside `pending_eot_memory`), applying an `Op::ReturnToDeckBottom`
    /// (§4-7-8 trashes its digivolution cards) per still-present iid, then cleared. Mirrors
    /// `pending_eot_memory`. `#[serde(default)]` keeps older saves loadable (resume empty).
    #[serde(default)]
    pub(crate) pending_eot_returns: Vec<PendingReturn>,
    /// M1 (BT6-087 Tai Kamiya / BT6-088 Matt Ishida): field instances scheduled to be
    /// DELETED at the genuine turn handover ("at the end of the turn, delete that Digimon"). Pushed
    /// UNCONDITIONALLY by `Op::DeleteAtEndOfTurn` — the §15-3/Q1474 CONDITION snapshot ("if you had
    /// ≥1 security card when the effect resolved") lives in the CARD's `run` (it pushes the op only
    /// when the condition held at resolution; Q1475: two copies each snapshot independently). Drained
    /// in `advance_phase`'s Main branch ONLY at the real handover (alongside `pending_eot_memory` /
    /// `pending_eot_returns`), where each iid is deleted through the normal delete path (§15-4 / Q5525:
    /// it co-orders with the other end-of-turn pendings, and the deletion still emits
    /// `ClientEvent::Deleted` + fires `[On Deletion]` / `When::OnAnyDeletion`). The direct sibling of
    /// `pending_eot_returns` ("schedule a leave at handover"). `#[serde(default)]` keeps older saves
    /// loadable (resume empty).
    #[serde(default)]
    pub(crate) pending_eot_deletes: Vec<PendingEotDelete>,
    /// G: a one-shot, this-turn CONDITIONAL digivolve-cost discount ("the next time
    /// you would digivolve a green Digimon from level 5 to level 6, reduce the cost by 4",
    /// BT1-109). Parallels the flat ＜Delay＞ `next_digivolve_discount`, but only applies /
    /// is consumed when the in-flight digivolve matches [`DigivolveDiscountCond`]. Set by
    /// `Op::SetNextDigivolveDiscountConditional`, applied in `Reader::digivolve_costs`,
    /// consumed by the matching standard digivolve, and reset at turn end. `#[serde(default)]`
    /// keeps older saves loadable (resume as no discount).
    #[serde(default)]
    pub(crate) next_digivolve_discount_cond: Option<DigivolveDiscountCond>,
    pub(crate) next_digivolve_return_effects: Vec<EventEffect>,
    /// (BT1-007 Tanemon): whether a digivolution has happened THIS turn ("if you've
    /// digivolved this turn"). Set at the single `Sim::emit_digivolved` choke (covers standard /
    /// DNA / burst / blast / from-trash / from-hand) and the §3-4-7 breeding digivolve; reset at
    /// the turn handover. Only the turn player digivolves on their turn, so a bool suffices (the
    /// mirror of `digimon_attacked_this_turn`). `#[serde(default)]` keeps older saves loadable.
    #[serde(default)]
    pub(crate) digivolved_this_turn: bool,
    /// NEW-8 (BT3-099 We Have to Stop Fighting!): "Neither player's Digimon can be
    /// deleted in battle for the turn" — a TURN-level rule flag (not a per-instance buff snapshot)
    /// so it also covers Digimon that enter play LATER this turn. Consulted at the single
    /// `Sim::delete` choke for `Cause::Battle` ONLY (§14 battle / §13-1-8-3 security battle; a
    /// ＜Retaliation＞ cross-delete is `Cause::Effect` and not "deleted in battle", so it is
    /// unaffected — but a blocked battle deletion means no Retaliation either). Set by
    /// `Op::SetNoBattleDeletionThisTurn`, reset at the turn handover. `#[serde(default)]` keeps
    /// older saves loadable. Mirrors the `RuleLock` family philosophy (rewrites a game rule, not
    /// instance stats).
    #[serde(default)]
    pub(crate) no_battle_deletion_this_turn: bool,
    /// M5 (BT8-097 Crimson Blaze): "your opponent can't play Digimon by effects until the
    /// end of their turn" — a TURN-level flag holding WHICH player (`Some(pid)`) is currently barred
    /// from EFFECT-DRIVEN Digimon PLAYS (a normal play-from-hand / digivolve are unaffected — those
    /// aren't "played by an effect"). Mirrors `no_battle_deletion_this_turn` (a turn flag, not a
    /// per-instance buff, so it also covers Digimon an effect would try to play LATER this turn),
    /// but carries the locked `Pid` because the lock is ONE-SIDED. Set by
    /// `Op::SetOpponentCantPlayDigimonByEffect`; consulted at every effect-driven Digimon-play choke
    /// (`Reader::cant_play_digimon_by_effect`); RESET at the locked player's turn handover. Q4662: a
    /// reveal-then-play is REVEALED but the specified card is NOT played. `#[serde(default)]` keeps
    /// older saves loadable (resume as `None` = no lock).
    #[serde(default)]
    pub(crate) cant_play_digimon_by_effect: Option<Pid>,
    /// G-B (BT20-020 Imperialdramon: Fighter Mode, Q6245): the TAMER-play twin of
    /// `cant_play_digimon_by_effect` — "your opponent can't play Digimon OR TAMERS by effects until
    /// the end of their turn" needs a SEPARATE one-sided flag because the BT8-097 Digimon lock must
    /// NOT also bar Tamers. Holds WHICH player (`Some(pid)`) is barred from EFFECT-DRIVEN TAMER plays
    /// (a normal play-from-hand is unaffected — it isn't "played by an effect"; Q6245: the bar covers
    /// effect-plays into the breeding area too). Set by `Op::SetOpponentCantPlayTamerByEffect`;
    /// consulted at the single card-aware effect-play choke (`Reader::cant_effect_play_card`, the Tamer
    /// branch); RESET at the locked player's turn handover (same discipline as the Digimon lock).
    /// `#[serde(default)]` keeps older saves loadable (resume as `None` = no lock).
    #[serde(default)]
    pub(crate) cant_play_tamer_by_effect: Option<Pid>,
    /// N6 (BT23-014 Gallantmon, Q5226/Q6249): "until your opponent's turn ends, their
    /// effects can't play Digimon or Tamers FROM THE TRASH" — the from-trash-scoped sibling of
    /// `cant_play_digimon_by_effect` / `cant_play_tamer_by_effect`. ONE flag covers both card
    /// types (the card names both); the scope lives in the CHOKE, not here: every effect-play
    /// path threads its SOURCE ZONE into `Reader::cant_effect_play_card`, and only a `Zone::Trash`
    /// play is barred (Q6249: an effect-play from the trash into the BREEDING AREA is barred too;
    /// plays from hand/deck/security/under-cards stay legal). Set by
    /// `Op::SetOpponentCantPlayFromTrashByEffect`; RESET at the locked player's turn handover
    /// (same discipline as the full-zone locks). `#[serde(default)]` keeps older saves loadable.
    #[serde(default)]
    pub(crate) cant_play_from_trash_by_effect: Option<Pid>,
    /// M4 (EX3-012 Volcanicdramon): the ONE-SHOT, DP-thresholded twin of
    /// `cant_play_digimon_by_effect` — "your opponent can't play Digimon with ≤`dp` DP until the end
    /// of their turn" set BY an `[On Play]` effect (contrast the persistent BT14-017 Dinorexmon aura,
    /// which is a `RuleLock` derived while-in-play). Holds `(barred player, dp cap)`. Set by
    /// `Op::SetOpponentCantPlayDigimonUnderDpByEffect`; FOLDED into the single
    /// `Reader::cant_play_digimon_under_dp` scan alongside the persistent lock, so it gates the same
    /// hard-play AND effect-play (incl. breeding, Q6508) chokes. RESET at the locked player's turn
    /// handover (same "clear iff the ending turn is the locked one" discipline as its full-zone
    /// twins). `#[serde(default)]` keeps older saves loadable (resume as `None` = no lock).
    #[serde(default)]
    pub(crate) cant_play_digimon_under_dp_by_effect: Option<(Pid, i32)>,
    /// GAP-14move (EX7-014 Volcanicdramon): the turn-level "`player` can't MOVE Digimon with
    /// ≤`dp` DP (breeding→battle §6-4-1-2 promotion) until the end of their turn" flag. A DELIBERATELY
    /// SEPARATE twin of `cant_play_digimon_under_dp_by_effect`: EX3-012 / BT14-017 say only "can't
    /// PLAY" (they must NOT block a ≤DP Digimon already sitting in breeding from graduating), whereas
    /// EX7-014 says "can't play OR move" — so the move gate reads THIS flag, never the shared play
    /// reader. Consulted only at the breeding-move choke (`Sim::breeding_move_candidate`). RESET at the
    /// locked player's turn handover (same "clear iff the ending turn is the locked one" discipline as
    /// the play twin). `#[serde(default)]` keeps older saves loadable (resume as `None` = no lock).
    #[serde(default)]
    pub(crate) cant_move_digimon_under_dp_by_effect: Option<(Pid, i32)>,
    /// P2-1 (BT20-037 Chaosmon: Valdur Arm, Q4348): "none of their Digimon or Tamers can
    /// activate [On Play] effects until the end of their turn" — a TURN-level flag holding WHICH player
    /// (`Some(pid)`) currently CAN'T activate `[On Play]` effects. The per-instance `Restriction::OnPlayEffects`
    /// snapshot only catches cards ALREADY on the field when the box resolved; this player-scoped twin ALSO
    /// bars a card the locked player PLAYS LATER that turn (a fresh play gets a new iid that never carried
    /// the per-instance grant, Q4348). Consulted at the single `Sim::emit_trigger` `Event::Played` choke
    /// (alongside the per-instance check); RESET at the locked player's turn handover (same discipline as
    /// `cant_play_digimon_by_effect`/`cant_play_tamer_by_effect`). `#[serde(default)]` keeps older saves
    /// loadable (resume as `None` = no lock).
    #[serde(default)]
    pub(crate) cant_on_play_effects_by: Option<Pid>,
    /// M4 (BT9-103 Kongou): "until the end of your opponent's turn, cards can't be added to
    /// security stacks by your opponent's effects" — a TURN-level flag holding WHICH player
    /// (`Some(pid)`) is currently barred from EFFECT-DRIVEN security ADDS (the structural twin of
    /// `cant_play_digimon_by_effect`; the locked player = the Kongou controller's OPPONENT). Consulted
    /// at every effect-driven security-add choke (`source.is_some()`): the surrounding effect still
    /// runs but the add is a NO-OP (Q1908 "the effects will activate, but cards still can't be added").
    /// A §13 check / shuffle (`source == None`) is never locked. Set by
    /// `Op::SetOpponentCantAddSecurityByEffect`; RESET at the locked player's turn handover (same
    /// discipline as the play-by-effect lock). `#[serde(default)]` keeps older saves loadable (`None`).
    #[serde(default)]
    pub(crate) no_effect_security_adds_for: Option<Pid>,
    /// M5 (EX3-073 Imperialdramon: Fighter Mode): "none of your opponent's [Security]
    /// effects can activate for the turn" — holds the SUPPRESSOR (`Some(pid)` = the effect
    /// controller who set it, i.e. IF:FM's owner). Broadens the option-only per-checker
    /// `Modifier::SuppressCheckedOptionSecurity` to EVERY revealed security card type (Digimon /
    /// Tamer / Option): consulted in `Sim::security_check`, where the checked card's [Security]
    /// effect is skipped (`SecResolve::Trash`) when the attacker's owner is the suppressor. A revealed
    /// Security Digimon still fights the §13-1-8-3 battle (that is a §14 battle, not a [Security]
    /// effect). RESET at the SUPPRESSOR's own turn handover ("for the turn" = the turn it was set, on
    /// which the attack happens). `#[serde(default)]` keeps older saves loadable (`None` = no lock).
    #[serde(default)]
    pub(crate) security_effects_suppressed_by: Option<Pid>,
    /// GG8 (BT13-075 Alphamon Q2312): "all of your opponent's play cost 10 or higher
    /// Digimon can't attack players until the end of their turn" — a TURN-level RETROACTIVE bar
    /// `Some((restricted_pid, expire_turn_count))`. Unlike the per-iid `Op::Restrict` snapshot (which
    /// only catches the Digimon at cost ≥10 WHEN the box resolved), this is RE-EVALUATED at
    /// attack-legality time (`Sim::attack_legal`): a Digimon that climbs to play cost ≥10 LATER is
    /// barred too (Q2312), and one that drops below 10 is freed. `restricted_pid` = Alphamon's
    /// controller's OPPONENT; `expire_turn_count` = the §15-12 end of that opponent's turn (the
    /// `UntilEndOfOpponentsNextTurn`-resolved count). The play cost read is the attacker's top printed
    /// `play_cost` (§2-x). Set by `Op::SetOpponentCost10PlusCantAttackPlayers`; consulted live (no
    /// per-instance modifier); also cleared at the restricted player's turn handover for tidiness.
    /// `#[serde(default)]` keeps older saves loadable (resume as `None` = no bar).
    #[serde(default)]
    pub(crate) opp_cost10plus_cant_attack_players: Option<(Pid, u32)>,
    /// N5 (BT23-024 Poseidomon, Q5247–Q5252/Q6025): "other than their highest play cost
    /// Digimon, none of your opponent's Digimon can suspend until their turn ends" — a TURN-level
    /// LIVE bar `Some((locked_pid, expire_turn_count))`, the structural twin of
    /// `opp_cost10plus_cant_attack_players`. The exemption is RE-COMPUTED at every read
    /// ([`suspend_locked_by_highest_cost`]): a Digimon that becomes the highest LATER frees itself
    /// and locks the previous highest (Q5250/Q5251), one that stops being the highest re-locks, ties
    /// all stay exempt (Q5249), and a Digimon with NO printed play cost can never be the highest —
    /// if none has a play cost, ALL are locked (Q6025). The comparison reads `effective_play_cost`
    /// (the single source), so board play-cost debuffs shift who is highest. Set by
    /// `Op::SetOpponentCantSuspendExceptHighestCost`; consulted live via the single `restriction_active`
    /// fold (`Restriction::Suspend` reads — the §11-2-5 attack declaration, the §12-1-4 blocker
    /// filter, every suspend-as-cost candidate filter, and the `Sim::suspend` hard backstop); also
    /// cleared at the locked player's turn handover. `#[serde(default)]` keeps older saves loadable.
    #[serde(default)]
    pub(crate) opp_cant_suspend_except_highest: Option<(Pid, u32)>,
    /// NEW-4 (BT3-103 Hidden Potential Discovered!): a one-shot, this-turn INTERACTIVE
    /// ＜Digisorption＞-shaped window — "the next time one of your green Digimon digivolves this
    /// turn, you may suspend 1 of your Digimon to reduce the digivolution cost by 5". Unlike the
    /// FLAT auto discounts (`next_digivolve_discount` / `_cond`), this offers a may-suspend cost
    /// inside `poll_would_digivolve` (pool-4). Set by `Op::SetNextDigisorptionWindow`, CONSUMED
    /// (set to `None`) on the first matching digivolve, reset at turn end. `#[serde(default)]`
    /// keeps older saves loadable (resume as no window).
    #[serde(default)]
    pub(crate) next_digisorption_window: Option<DigisorptionWindow>,
    /// M13 (BT4-098 Atomic Inferno `[Security]`): SOURCELESS timed keyword auras — "all
    /// of your Digimon gain ＜X＞ until the end of your next turn" (incl. Digimon that enter LATER
    /// this window, Q1255). Unlike a per-instance `BuffKind::Keyword` (snapshotted on the Digimon
    /// present at apply time), this is a CONTROLLER-scoped board grant with no instance source, so a
    /// later-entering Digimon also gets ＜X＞. Consulted by the single `collect_modifiers` (a cheap
    /// `is_empty` gate on the hot path) and aged at turn-end alongside buffs (`clear_expiring_buffs`,
    /// the `until` resolved at apply time like a buff `Duration`). Pushed by `Op::AddTimedAura`.
    /// `#[serde(default)]` keeps older saves loadable (resume as no auras). See [`TimedAura`].
    /// Round 4: sealed to the engine — an aura's `effect` names its granting card.
    #[serde(default)]
    pub(in crate::internals) timed_auras: Vec<TimedAura>,
    #[serde(default)]
    pub(in crate::internals) timed_field_restrictions: Vec<TimedFieldRestriction>,
    #[serde(default)]
    pub(in crate::internals) next_unsuspend_phase_locks: Vec<NextUnsuspendPhaseLock>,
    /// NEW-1 (EX1-072 Emergency Program Shutdown!): sourceless timed "`(player)` can't use
    /// Option cards" locks — the Game-level, duration-bounded sibling of the field-source
    /// `RuleLock::OpponentUseOption` (BT8-057). An Option trashes itself on resolution (§9-1-5), so
    /// its lock can't ride a live field source; it lives here instead. Consulted by the ONE
    /// `option_use_locked` reader (alongside `rule_lock_active`) and aged at turn-end in
    /// `clear_expiring_buffs` (the `until` resolved at apply time like a buff `Duration`, relative to
    /// the LOCKED player). `#[serde(default)]` keeps older saves loadable (resume as no locks).
    #[serde(default)]
    pub(crate) timed_option_locks: Vec<TimedOptionLock>,
    /// Detached cards staged by the current play's Would processing. The play preparation
    /// isolates nested windows and returns these cards for its own instance's stack (§4-4-2).
    /// A paused draft retains unresolved materials here; resume rebuilds the preparation from
    /// the committed base. Older saves default to an empty buffer.
    #[serde(default)]
    pub(in crate::internals) pending_play_under_cards: Vec<CardInstance>,
    /// A2 (BT13-089 Ravemon): one-shot plays scheduled for a FUTURE turn-end — "at the
    /// NEXT end of your opponent's turn, you may play 1 [Ravemon] from your trash for free". Ravemon
    /// DELETES ITSELF as the cost NOW, so the schedule can't live on the (gone) instance → it lives
    /// game-level here. Pushed by [`crate::Op::ScheduleFuturePlay`]; drained at the
    /// `When::EndOfOpponentTurn` dispatch (`Sim::drain_future_plays`) for the entry whose
    /// `controller` is the non-turn player AND whose `when_turn_count` matches the ending turn's
    /// `turn_count`. The mirror of the `pending_eot_*` family, but keyed to a TARGET turn_count (a
    /// future opponent turn-end) instead of "the current handover". `#[serde(default)]` keeps older
    /// saves loadable (resume empty).
    #[serde(default)]
    pub(crate) pending_future_play: Vec<FuturePlay>,
    /// Reserved field departures collected at an eligible turn-end timing (§18-1).
    /// First-only entries are consumed at collection (Q5534); recurring entries remain (Q5561).
    #[serde(default)]
    pub(crate) pending_future_leaves: Vec<FutureLeave>,
    /// Cards being revealed remain counted in their source zone, but cannot be selected there.
    /// Kept in the draft so a nested question or snapshot cannot lose the outer reveal.
    #[serde(default)]
    pub(in crate::internals) owned_reveals: Vec<Option<OwnedReveal>>,
    /// First handle in the live reveal interval; completed intervals are never reused.
    #[serde(default)]
    pub(in crate::internals) owned_reveal_base: usize,
    /// §15-15-3: declared cards count in their source until placement, without remaining selectable.
    #[serde(default)]
    pub(in crate::internals) declared_cards: Vec<DeclaredCard>,
}

impl Game {
    pub fn winner(&self) -> Option<Pid> {
        self.result.and_then(GameResult::winner)
    }

    /// Sample a hypothetical arrangement for search, without applying game moves or resetting uses.
    /// Only call this on a search clone; face-up security and the observer's hand stay in place.
    pub fn shuffle_hidden_for_search(
        &mut self,
        observer: Pid,
        mut shuffle: impl FnMut(&mut [usize]),
    ) {
        fn permute(cards: &mut [CardInstance], shuffle: &mut impl FnMut(&mut [usize])) {
            let mut order: Vec<_> = (0..cards.len()).collect();
            shuffle(&mut order);
            let mut sorted = order.clone();
            sorted.sort_unstable();
            if sorted.iter().copied().ne(0..cards.len()) {
                return;
            }
            let previous = cards.to_vec();
            for (card, index) in cards.iter_mut().zip(order) {
                *card = previous[index].clone();
            }
        }
        if observer >= self.board.players.len() {
            return;
        }
        for (owner, player) in self.board.players.iter_mut().enumerate() {
            let hand_count = if owner == observer {
                0
            } else {
                player.hand.len()
            };
            let deck_count = player.deck.len();
            let mut pool = Vec::new();
            if owner != observer {
                pool.append(&mut player.hand);
            }
            pool.append(&mut player.deck);
            for slot in &mut player.security {
                if !slot.faceup {
                    pool.push(std::mem::replace(&mut slot.card, CardInstance::new("")));
                }
            }
            permute(&mut pool, &mut shuffle);
            let mut dealt = pool.into_iter();
            for mut card in dealt.by_ref().take(hand_count) {
                card.area = Some(CardArea::Hand(owner));
                player.hand.push(card);
            }
            for mut card in dealt.by_ref().take(deck_count) {
                card.area = Some(CardArea::Deck(owner));
                player.deck.push(card);
            }
            for slot in &mut player.security {
                if !slot.faceup
                    && let Some(mut card) = dealt.next()
                {
                    card.area = Some(CardArea::Security(owner));
                    slot.card = card;
                }
            }
            permute(&mut player.egg_deck, &mut shuffle);
        }
    }
}

impl Game {
    pub(in crate::internals) fn owned_reveal(&self, handle: usize) -> Option<&OwnedReveal> {
        self.owned_reveals
            .get(handle.checked_sub(self.owned_reveal_base)?)?
            .as_ref()
    }

    pub(in crate::internals) fn owned_public_security(
        &self,
        handle: usize,
    ) -> Option<&OwnedReveal> {
        self.owned_reveal(handle).filter(|batch| {
            !batch.from_hand
                && batch.requested == 1
                && batch.slots.len() == 1
                && batch.slots[0].is_some()
                && self.players.get(batch.player).is_some()
                && batch.security.as_ref().is_some_and(|metadata| {
                    metadata.kind == crate::state::SecurityRevealKind::PublicSingle
                        && metadata.viewer == batch.player
                        && metadata.known.len() == 1
                        && metadata.known[0].is_public()
                        && metadata.faces.len() == 1
                })
        })
    }

    /// A serialized receipt must also match the held source before any card is read.
    pub(in crate::internals) fn owned_deck_reveal(&self, handle: usize) -> Option<&OwnedReveal> {
        self.owned_reveal(handle)
            .filter(|batch| batch.security.is_none() && !batch.from_hand)
    }

    pub(in crate::internals) fn owned_reveal_slot_mut(
        &mut self,
        handle: usize,
    ) -> Option<&mut Option<OwnedReveal>> {
        self.owned_reveals
            .get_mut(handle.checked_sub(self.owned_reveal_base)?)
    }

    pub(in crate::internals) fn declared_count(&self, zone: ZoneId) -> usize {
        self.declared_cards
            .iter()
            .filter(|held| held.1 == zone)
            .count()
    }

    pub(in crate::internals) fn finish_declaration(&mut self, card: CardRefId) {
        self.declared_cards.retain(|held| held.0 != card);
    }

    /// Revealing retains the hand count until the held card is placed in an area.
    pub(in crate::internals) fn hand_count(&self, player: Pid) -> usize {
        self.board
            .players
            .get(player)
            .map_or(0, |side| side.hand.len())
            + self.declared_count(ZoneId::Hand(player))
            + self
                .owned_reveals
                .iter()
                .flatten()
                .filter(|batch| batch.player == player && batch.from_hand)
                .map(|batch| batch.slots.iter().flatten().count())
                .sum::<usize>()
    }

    /// Public deck count includes the cards still held by an in-flight reveal.
    pub(in crate::internals) fn deck_count(&self, player: Pid) -> usize {
        self.board.players.get(player).map_or(0, |pl| pl.deck.len())
            + self.declared_count(ZoneId::Deck(player))
            + self
                .owned_reveals
                .iter()
                .flatten()
                .filter(|batch| {
                    batch.player == player && batch.security.is_none() && !batch.from_hand
                })
                .map(|batch| batch.slots.iter().flatten().count())
                .sum::<usize>()
    }

    pub(in crate::internals) fn security_count(&self, player: Pid) -> usize {
        self.board
            .players
            .get(player)
            .map_or(0, |side| side.security.len())
            + self.declared_count(ZoneId::Security(player))
            + self
                .owned_reveals
                .iter()
                .flatten()
                .filter(|batch| batch.player == player && batch.security.is_some())
                .map(|batch| batch.slots.iter().flatten().count())
                .sum::<usize>()
    }

    /// Board equality, excluding allocator nonces that do not represent rule-processing progress.
    ///
    /// Round 3: `PartialEq` on [`Game`] / [`Player`] / [`Instance`] is `cfg(test)`-only,
    /// because a derived `==` is a card-identity ORACLE. `Instance::new` is public by design
    /// ("supplying values is not learning them"), so with `==` a card file can walk
    /// `Registry::all()` asking `Instance::new(iid, under + [guess]) == *inst` and name the sealed
    /// top card, a face-down digivolution card and a stored face-down card — every read this spec
    /// exists to close. `Player::battle` being `pub` makes `Game`'s and `Player`'s derives the
    /// same oracle one clone later, so all three go together. `pub(in crate::internals)` puts the
    /// comparison exactly where the wall already puts the fields: `crate::cards` cannot name it.
    ///
    /// Exhaustive destructuring, deliberately: this is what the derive bought for free. A field
    /// added to [`Game`] fails to compile here instead of silently leaving the comparison — and a
    /// field silently missing would make `sim/deletion.rs`'s §17-1-2-1 re-check answer "the board
    /// did not change" and SKIP a rule check it owes.
    pub(in crate::internals) fn board_eq(&self, other: &Game) -> bool {
        let Game {
            reference_domain: _,
            placements: _,
            persistent_order,
            turn,
            phase,
            memory,
            board: OwnedBoard { players },
            turn_count,
            result,
            manual_breeding_skip,
            next_iid,
            next_cid,
            next_grant_id,
            next_attack_id,
            pending,
            next_pending_sequence: _,
            stopped_loops,
            used_counts,
            rng,
            burst_pending,
            digimon_attacked_this_turn,
            next_digivolve_discount,
            dp_attribution,
            current_attack,
            current_security_battle,
            current_security_battle_dp,
            pending_eot_memory,
            pending_eot_returns,
            pending_eot_deletes,
            next_digivolve_discount_cond,
            next_digivolve_return_effects,
            digivolved_this_turn,
            no_battle_deletion_this_turn,
            cant_play_digimon_by_effect,
            cant_play_tamer_by_effect,
            cant_play_from_trash_by_effect,
            cant_play_digimon_under_dp_by_effect,
            cant_move_digimon_under_dp_by_effect,
            cant_on_play_effects_by,
            no_effect_security_adds_for,
            security_effects_suppressed_by,
            opp_cost10plus_cant_attack_players,
            opp_cant_suspend_except_highest,
            next_digisorption_window,
            timed_auras,
            timed_field_restrictions,
            next_unsuspend_phase_locks,
            timed_option_locks,
            pending_play_under_cards,
            pending_future_play,
            pending_future_leaves,
            owned_reveals,
            owned_reveal_base: _,
            declared_cards,
            field_effect_origins: _,
        } = self;
        *persistent_order == other.persistent_order
            && *stopped_loops == other.stopped_loops
            && *turn == other.turn
            && *phase == other.phase
            && *memory == other.memory
            && players[0].board_eq(&other.players[0])
            && players[1].board_eq(&other.players[1])
            && *turn_count == other.turn_count
            && *result == other.result
            && *manual_breeding_skip == other.manual_breeding_skip
            && *next_iid == other.next_iid
            && *next_cid == other.next_cid
            && *next_grant_id == other.next_grant_id
            && *next_attack_id == other.next_attack_id
            && *pending == other.pending
            && *used_counts == other.used_counts
            && *rng == other.rng
            && *burst_pending == other.burst_pending
            && *digimon_attacked_this_turn == other.digimon_attacked_this_turn
            && *next_digivolve_discount == other.next_digivolve_discount
            && *dp_attribution == other.dp_attribution
            && *current_attack == other.current_attack
            && *current_security_battle == other.current_security_battle
            && *current_security_battle_dp == other.current_security_battle_dp
            && *pending_eot_memory == other.pending_eot_memory
            && *pending_eot_returns == other.pending_eot_returns
            && *pending_eot_deletes == other.pending_eot_deletes
            && *next_digivolve_discount_cond == other.next_digivolve_discount_cond
            && *next_digivolve_return_effects == other.next_digivolve_return_effects
            && *digivolved_this_turn == other.digivolved_this_turn
            && *no_battle_deletion_this_turn == other.no_battle_deletion_this_turn
            && *cant_play_digimon_by_effect == other.cant_play_digimon_by_effect
            && *cant_play_tamer_by_effect == other.cant_play_tamer_by_effect
            && *cant_play_from_trash_by_effect == other.cant_play_from_trash_by_effect
            && *cant_play_digimon_under_dp_by_effect == other.cant_play_digimon_under_dp_by_effect
            && *cant_move_digimon_under_dp_by_effect == other.cant_move_digimon_under_dp_by_effect
            && *cant_on_play_effects_by == other.cant_on_play_effects_by
            && *no_effect_security_adds_for == other.no_effect_security_adds_for
            && *security_effects_suppressed_by == other.security_effects_suppressed_by
            && *opp_cost10plus_cant_attack_players == other.opp_cost10plus_cant_attack_players
            && *opp_cant_suspend_except_highest == other.opp_cant_suspend_except_highest
            && *next_digisorption_window == other.next_digisorption_window
            && *timed_auras == other.timed_auras
            && *timed_field_restrictions == other.timed_field_restrictions
            && *next_unsuspend_phase_locks == other.next_unsuspend_phase_locks
            && *timed_option_locks == other.timed_option_locks
            && *pending_play_under_cards == other.pending_play_under_cards
            && *pending_future_play == other.pending_future_play
            && *pending_future_leaves == other.pending_future_leaves
            && *owned_reveals == other.owned_reveals
            && *declared_cards == other.declared_cards
    }

    /// Whether `self` and `other` describe the same BOARD — full-state equality
    /// ([`Game::board_eq`], every field included by construction) modulo the in-flight
    /// attack/battle bookkeeping (`current_attack` / `current_security_battle` /
    /// `current_security_battle_dp`). Those fields describe the ACTION being resolved, not the
    /// board: no view projects them (only a pause's decision prompt reads them, and a pause
    /// never reaches this comparison), and every commit has them cleared ([`crate::Sim`]
    /// restores/clears them on exit).
    ///
    /// Only `current_attack` is EMPIRICALLY load-bearing (pinned by
    /// `a_battle_settling_at_its_end_counts_as_the_committed_board`): an attack's final settle
    /// point is photographed while the transaction is still open, so comparing the field raw
    /// would tag every attack's last frame as "not the committed board" and re-send a board no
    /// view distinguishes. The two security-battle fields are DEFENSIVE only: no capture mark
    /// falls between their set and clear (`sim/security.rs` — the block in between only
    /// deletes/enqueues, and the settle marks live in the later drains), so today no frame
    /// carries them as `Some` (verified: normalizing `current_attack` alone leaves the whole
    /// suite green) — an unreachable state a test cannot pin. They are normalized anyway
    /// because they are the same kind of transient (display-only, commit-cleared), and the
    /// cost if they ever become reachable without normalization would only be a duplicate
    /// frame (over-send), never a lost board.
    ///
    /// Normalizing by clone + a whole-struct comparison (rather than a field-by-field compare
    /// list) is deliberate: a future field is included automatically — [`Game::board_eq`]'s
    /// destructuring makes forgetting one a compile error — and a future TRANSIENT field missing
    /// from the normalization below can only make this return `false`, so the delivery layers KEEP
    /// a duplicate frame (harmless over-send) instead of dropping a real one.
    pub(crate) fn board_equals(&self, other: &Game) -> bool {
        fn normalized(g: &Game) -> Game {
            let mut g = g.clone();
            g.current_attack = None;
            g.current_security_battle = None;
            g.current_security_battle_dp = None;
            g
        }
        normalized(self).board_eq(&normalized(other))
    }

    /// B1 no-panic player access: an out-of-range [`Pid`] reads as `None`, so every
    /// caller degrades to a no-op instead of an index panic. `Pid` is a bare `usize`
    /// (card authors compute opponent ids by hand), so this is the one guard between a
    /// bad pid and `players: [Player; 2]`.
    pub fn player(&self, pid: Pid) -> Option<&Player> {
        self.board.players.get(pid)
    }

    /// See [`Game::player`] — the mutable twin.
    #[cfg(test)]
    pub fn player_mut(&mut self, pid: Pid) -> Option<&mut Player> {
        self.board.players.get_mut(pid)
    }

    /// Repair old or duplicate enqueue IDs deterministically before replay starts.
    pub(in crate::internals) fn ensure_pending_sequences(&mut self) {
        let max = self.pending.iter().map(|p| p.sequence).max().unwrap_or(0);
        self.next_pending_sequence = self.next_pending_sequence.max(max);
        // Reserve room for every repair and the next enqueue before assigning anything.
        if self
            .next_pending_sequence
            .checked_add(self.pending.len() as u64)
            .and_then(|n| n.checked_add(1))
            .is_none()
        {
            self.next_pending_sequence = 0;
            for pe in &mut self.pending {
                pe.sequence = 0;
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for pe in &mut self.pending {
            if pe.sequence == 0 || !seen.insert(pe.sequence) {
                self.next_pending_sequence += 1;
                pe.sequence = self.next_pending_sequence;
                seen.insert(pe.sequence);
            }
        }
    }

    pub(in crate::internals) fn push_pending(
        &mut self,
        mut pe: PendingEffect,
    ) -> Result<(), EngineFault> {
        let next = self
            .next_pending_sequence
            .checked_add(1)
            .ok_or(EngineFault::PendingSequenceExhausted)?;
        self.next_pending_sequence = next;
        pe.sequence = next;
        self.pending.push(pe);
        Ok(())
    }

    /// Reserve instance ids below `min`: a playground scenario builder pre-places
    /// instances with its own iids, and the engine must allocate fresh ones strictly above
    /// them — otherwise a later play would mint a duplicate iid and iid-keyed reads
    /// (`find_instance`, pending effects, attack state) would hit the wrong instance.
    pub fn ensure_next_iid(&mut self, min: Iid) {
        self.next_iid = self.next_iid.max(min);
    }

    /// Setup assigns copies before execution; replayed copies retain their identity.
    pub(crate) fn ensure_card_ids(&mut self) {
        let mut next = self.next_cid;
        self.visit_owned_cards(|card, _| next = next.max(card.identity.cid.0.saturating_add(1)));
        self.visit_owned_cards(|card, area| {
            if card.identity.cid.0 == 0 {
                card.identity.cid = Cid(next);
                next = next.saturating_add(1);
            }
            if card.area.is_none() {
                card.area = area;
            }
        });
        self.next_cid = next;
        let grants = self
            .board
            .players
            .iter_mut()
            .flat_map(|p| p.battle.iter_mut().chain(&mut p.breeding))
            .flat_map(|i| {
                i.installed.iter_mut().map(|grant| &mut grant.id).chain(
                    i.buffs
                        .iter_mut()
                        .filter(|b| b.has_keyword_identity())
                        .map(|b| &mut b.keyword_id),
                )
            })
            .chain(self.timed_auras.iter_mut().map(|aura| &mut aura.id));
        let mut ids: Vec<_> = grants.collect();
        self.next_grant_id = self.next_grant_id.max(
            ids.iter()
                .map(|id| **id)
                .max()
                .unwrap_or(0)
                .saturating_add(1),
        );
        for id in &mut ids {
            if **id == 0 {
                **id = self.next_grant_id;
                self.next_grant_id = self.next_grant_id.saturating_add(1);
            }
        }
    }

    /// Validate ownership before execution and before publishing a draft, including a pause.
    /// MAX is reserved as exhaustion: saturating lifecycle arithmetic can never commit aliases.
    pub(crate) fn identity_fault(&mut self) -> Option<crate::EngineFault> {
        let mut seen = std::collections::BTreeSet::new();
        let mut invalid = self.next_cid == u64::MAX || self.next_grant_id == u64::MAX;
        self.visit_owned_cards(|card, area| {
            invalid |= card.identity.cid.0 == 0
                || card.identity.cid.0 == u64::MAX
                || card.identity.generation == u64::MAX
                || !seen.insert(card.identity.cid)
                || area.is_some_and(|area| card.area != Some(area));
        });
        let mut grants = std::collections::BTreeSet::new();
        for id in self
            .board
            .players
            .iter()
            .flat_map(|p| p.battle.iter().chain(&p.breeding))
            .flat_map(|i| {
                i.installed.iter().map(|grant| grant.id).chain(
                    i.buffs
                        .iter()
                        .filter(|b| b.has_keyword_identity())
                        .map(|b| b.keyword_id),
                )
            })
            .chain(self.timed_auras.iter().map(|aura| aura.id))
        {
            invalid |= id == 0 || id == u64::MAX || !grants.insert(id);
        }
        invalid.then_some(crate::EngineFault::InvalidCardIdentity)
    }

    pub(crate) fn allocate_grant_id(&mut self) -> u64 {
        let id = self.next_grant_id;
        self.next_grant_id = id.saturating_add(1);
        id
    }

    pub(crate) fn card_lifetime_bounds(&mut self) -> BTreeMap<Cid, u64> {
        let mut bounds = BTreeMap::new();
        self.visit_owned_cards(|card, _| {
            bounds.insert(card.identity.cid, card.identity.generation);
        });
        bounds
    }

    /// Representation finalization must not duplicate a card already placed by its prefix.
    pub(in crate::internals) fn owns_physical_card(&mut self, card: &CardInstance) -> bool {
        let mut present = false;
        self.visit_owned_cards(|owned, _| present |= owned.identity.cid == card.identity.cid);
        present
    }

    fn visit_owned_cards(&mut self, mut visit: impl FnMut(&mut CardInstance, Option<CardArea>)) {
        for (p, player) in self.board.players.iter_mut().enumerate() {
            for (zone, area) in [
                (&mut player.hand, CardArea::Hand(p)),
                (&mut player.deck, CardArea::Deck(p)),
                (&mut player.egg_deck, CardArea::EggDeck(p)),
                (&mut player.trash, CardArea::Trash(p)),
                (&mut player.hidden, CardArea::Hidden(p)),
            ] {
                for card in zone {
                    visit(card, Some(area));
                }
            }
            for card in &mut player.security {
                visit(&mut card.card, Some(CardArea::Security(p)));
            }
            for host in player.battle.iter_mut().chain(&mut player.breeding) {
                for card in &mut host.stack {
                    visit(&mut card.card, Some(CardArea::Field(p)));
                }
                for card in &mut host.links {
                    visit(card, Some(CardArea::Field(p)));
                }
            }
        }
        for card in &mut self.pending_play_under_cards {
            visit(card, None);
        }
        for batch in self.owned_reveals.iter_mut().flatten() {
            for card in batch.slots.iter_mut().flatten() {
                visit(card, None);
            }
        }
    }

    pub(in crate::internals) fn arrive_card(
        &mut self,
        mut card: CardInstance,
        destination: PlacementZone,
        face_up: bool,
    ) -> CardInstance {
        let Some(area) = destination.area() else {
            card.effect_placed = false;
            return card;
        };
        let changed_position = card.area != Some(area)
            || card
                .departure
                .as_ref()
                .is_some_and(|from| from.zone != destination);
        if changed_position
            || !matches!(
                destination,
                PlacementZone::Battle(_) | PlacementZone::Breeding(_)
            )
        {
            card.effect_placed = false;
        }
        if changed_position {
            self.note_placement_faced(&card, destination, false, face_up);
        }
        card.departure = None;
        self.finish_declaration(card.identity);
        if card.identity.cid.0 == 0 {
            card.identity.cid = Cid(self.next_cid);
            self.next_cid = self.next_cid.saturating_add(1);
        }
        if card.area.is_some_and(|from| from != area) {
            card.renew();
        }
        card.area = Some(area);
        card
    }

    /// Every actual field entry adopts its cards; a cancelled reservation never enters here.
    pub(in crate::internals) fn land_field(&mut self, arrival: FieldArrival) {
        let option_placement = matches!(&arrival, FieldArrival::Option(_));
        let (player, zone, mut inst) = match arrival {
            FieldArrival::Play(v) => v.into_parts(),
            FieldArrival::Evolution(v) => v.into_parts(),
            FieldArrival::Hatch(v) => v.into_parts(),
            FieldArrival::Move(v) => v.into_parts(),
            FieldArrival::Option(v) => v.into_parts(),
        };
        if self.board.players.get(player).is_none() {
            return;
        }
        let top = inst.stack.len().saturating_sub(1);
        for (index, slot) in inst.stack.iter_mut().enumerate() {
            let destination = if index == top {
                PlacementZone::field(player, zone)
            } else {
                PlacementZone::Under {
                    owner: player,
                    host: inst.iid,
                }
            };
            slot.card = self.arrive_card(slot.card.clone(), destination, !slot.face_down);
        }
        if option_placement && let Some(top) = inst.stack.last_mut() {
            top.card.effect_placed = true;
        }
        for card in &mut inst.links {
            *card = self.arrive_card(
                card.clone(),
                PlacementZone::Link {
                    owner: player,
                    host: inst.iid,
                },
                true,
            );
        }
        match zone {
            FieldZone::Battle => self.board.players[player].battle.push(inst),
            FieldZone::Breeding => self.board.players[player].breeding.push(inst),
        }
    }

    pub fn new() -> Self {
        Game {
            reference_domain: Default::default(),
            placements: Vec::new(),
            persistent_order: Default::default(),
            turn: 0,
            phase: Phase::Main,
            memory: 0,
            board: OwnedBoard {
                players: Default::default(),
            },
            turn_count: 0,
            result: None,
            manual_breeding_skip: false,
            next_iid: 1,
            next_cid: 1,
            next_grant_id: 1,
            next_attack_id: default_next_attack_id(),
            pending: Vec::new(),
            next_pending_sequence: 0,
            stopped_loops: BTreeSet::new(),
            used_counts: BTreeMap::new(),
            pending_eot_memory: Vec::new(),
            pending_eot_returns: Vec::new(),
            pending_eot_deletes: Vec::new(),
            next_digivolve_discount_cond: None,
            next_digivolve_return_effects: Vec::new(),
            // Fixed default seed: existing tests don't shuffle, so this keeps them
            // deterministic; `setup` overrides it with the caller's seed.
            rng: default_rng_seed(),
            burst_pending: Vec::new(),
            digimon_attacked_this_turn: false,
            digivolved_this_turn: false,
            next_digivolve_discount: 0,
            dp_attribution: Vec::new(),
            current_attack: None,
            current_security_battle: None,
            current_security_battle_dp: None,
            no_battle_deletion_this_turn: false,
            cant_play_digimon_by_effect: None,
            cant_play_tamer_by_effect: None,
            cant_play_from_trash_by_effect: None,
            cant_play_digimon_under_dp_by_effect: None,
            cant_move_digimon_under_dp_by_effect: None,
            cant_on_play_effects_by: None,
            no_effect_security_adds_for: None,
            security_effects_suppressed_by: None,
            opp_cost10plus_cant_attack_players: None,
            field_effect_origins: BTreeMap::new(),
            opp_cant_suspend_except_highest: None,
            next_digisorption_window: None,
            timed_auras: Vec::new(),
            timed_field_restrictions: Vec::new(),
            next_unsuspend_phase_locks: Vec::new(),
            timed_option_locks: Vec::new(),
            pending_play_under_cards: Vec::new(),
            pending_future_play: Vec::new(),
            pending_future_leaves: Vec::new(),
            owned_reveals: Vec::new(),
            owned_reveal_base: 0,
            declared_cards: Vec::new(),
        }
    }
}

/// Round 4: the TEST-ONLY read/write surface on the sealed `Game` fields — the same
/// shape as the `#[cfg(test)] impl Instance` below (-04). A card test staging a `[Once Per Turn]`
/// use, pushing a timed aura, or pre-loading the play-under buffer is asserting about the engine's
/// own bookkeeping, which a test may; this `impl` does not exist in a production build, so the
/// wall the fields' `pub(in crate::internals)` raises is untouched. Only the three fields a test
/// outside `internals` actually touches get a pair; `pending` and `dp_attribution` have no such
/// test and get nothing.
#[cfg(test)]
impl Game {
    pub(crate) fn used_counts(&self) -> &BTreeMap<(EffectOrigin, CardId, usize), u8> {
        &self.used_counts
    }
    pub(crate) fn set_top_use_count(&mut self, iid: Iid, idx: usize, count: u8) {
        self.ensure_card_ids();
        let (p, zone, at) = find_field_instance(&*self, iid).expect("fixture host");
        let inst = match zone {
            FieldZone::Battle => &self.board.players[p].battle[at],
            FieldZone::Breeding => &self.board.players[p].breeding[at],
        };
        let card = &inst.stack.last().expect("fixture top").card;
        self.used_counts.insert(
            (
                EffectOrigin::Card(card.identity),
                card.number().clone(),
                idx,
            ),
            count,
        );
    }

    pub fn timed_auras(&self) -> &[TimedAura] {
        &self.timed_auras
    }
    pub fn timed_auras_mut(&mut self) -> &mut Vec<TimedAura> {
        &mut self.timed_auras
    }
    pub fn pending_play_under_cards(&self) -> &[CardInstance] {
        &self.pending_play_under_cards
    }
    pub fn pending_play_under_cards_mut(&mut self) -> &mut Vec<CardInstance> {
        &mut self.pending_play_under_cards
    }
}

/// B7: run the §5-2 pre-game from a [`PreGame`] config consuming mulligan answers in
/// order — first the FIRST player's yes/no, then the opponent's (§5-2-1-4). Returns the
/// built [`Game`] when both answers are present, or raises [`NeedDecision`] (a `YesNo`
/// for the player whose turn it is to decide). This is the engine-driven Method B that
/// replaces the parameter-only [`setup`] (Method A, still provided for direct callers).
pub(crate) fn setup_with_decisions(
    cfg: &PreGame,
    answers: &[Answer],
    used: &mut usize,
) -> Result<Game, NeedDecision> {
    // §5-2-1-4: opening hands of 5 are dealt; the FIRST player decides a mulligan first,
    // then the opponent. The decisions are gathered before the security stacks are taken
    // (Method A processes the same order; here the player answers them live). B1 no-panic:
    // clamp a malformed `first` (a deserialized config could carry >1) to a valid `Pid` so
    // `1 - first` never underflows and `mull[p]` never indexes out of range.
    let first = if cfg.first >= 2 { 0 } else { cfg.first };
    let order = [first, 1 - first];
    let mut mull = [false; 2];
    for &p in &order {
        // consume one yes/no per player, in turn order.
        match answers.get(*used) {
            Some(Answer::Bool(b)) => {
                mull[p] = *b;
                *used += 1;
            }
            _ => {
                return Err(NeedDecision::new(Decision {
                    chooser: p,
                    kind: DecisionKind::YesNo,
                    prompt: DecisionPrompt::system(PickIntent::Mulligan),
                }));
            }
        }
    }
    Ok(setup(
        Deck {
            main: cfg.d0_main.clone(),
            eggs: cfg.d0_eggs.clone(),
        },
        Deck {
            main: cfg.d1_main.clone(),
            eggs: cfg.d1_eggs.clone(),
        },
        first,
        mull,
        cfg.seed,
    ))
}

/// B7: a viewable snapshot of the pre-game AT the current mulligan decision point — decks
/// shuffled, opening hands of 5 dealt, and each ALREADY-ANSWERED player's mulligan applied
/// in turn order. Security is not yet taken; the board is oriented to the deciding seat at
/// the phase the game will open at (`Unsuspend`). This exists only so the engine can show a
/// player the opening hand they are judging while the §5-2 flow is paused (without it, the
/// committed board is an empty placeholder `Game` so the hand would be invisible). Built
/// from the same `seed`/`first`/answers as the eventual [`setup`], so the hand shown is the
/// hand committed.
pub(crate) fn pregame_preview(cfg: &PreGame, answers: &[Answer]) -> Game {
    let first = if cfg.first >= 2 { 0 } else { cfg.first };
    let mut g = shuffle_and_deal(
        Deck {
            main: cfg.d0_main.clone(),
            eggs: cfg.d0_eggs.clone(),
        },
        Deck {
            main: cfg.d1_main.clone(),
            eggs: cfg.d1_eggs.clone(),
        },
        cfg.seed,
    );
    // Apply only the mulligans already decided, in turn order [first, opponent]; the current
    // decider (and anyone after) keeps their freshly-dealt 5. A non-Bool answer is treated
    // as "no mulligan" (mirrors `setup_with_decisions`, no-panic).
    let order = [first, 1 - first];
    for (&p, ans) in order.iter().zip(answers) {
        if matches!(ans, Answer::Bool(true)) {
            apply_mulligan(&mut g, p);
        }
    }
    // Orient to the seat that must decide now so the UI's turn indicator reads "your turn"
    // (not "opponent's turn") during that player's own mulligan; show the phase the first
    // turn opens at rather than the placeholder default.
    g.turn = order.get(answers.len()).copied().unwrap_or(first);
    g.phase = Phase::Unsuspend;
    g
}

/// §5-2 pre-game setup. Shuffles both players' decks + Digi-Egg decks with `seed`,
/// draws opening hands of 5 (§5-2-1-4), applies each player's mulligan flag
/// (§5-2-1-5, first player decided first — modelled as a caller-supplied
/// `mulligan[player]`), takes the top 5 of each deck as the face-down security
/// stack (§5-2-1-6: the deck's top card becomes the stack's *bottom*), sets memory
/// to 0 (§5-2-1-7) and opens `first`'s turn at the Unsuspend phase (§5-2-1-8).
///
/// Mulligan is a parameter rather than an in-engine decision (design
/// note: the richer pre-game decision flow is deferred). No-panic throughout: short
/// decks simply yield smaller hands / security stacks.
pub fn setup(d0: Deck, d1: Deck, first: Pid, mulligan: [bool; 2], seed: u64) -> Game {
    // B1 no-panic: a caller-supplied out-of-range `first` must not index-panic into the
    // 2-player arrays / underflow `1 - first` — clamp it to a valid `Pid`.
    let first = if first >= 2 { 0 } else { first };
    // §5-2-1-1/-2/-4: shuffle decks + Digi-Egg decks and deal opening hands of 5.
    let mut g = shuffle_and_deal(d0, d1, seed);
    // §5-2-1-4/-5: mulligan decisions, processed **starting with the first player**
    // (whole hand back, reshuffle, redraw 5). Order matters because each reshuffle
    // advances the shared `rng`, so the first player's reshuffle must come first.
    for &p in &[first, 1 - first] {
        if mulligan[p] {
            apply_mulligan(&mut g, p);
        }
    }
    // §5-2-1-6: top 5 → security, one at a time, FACE DOWN (deck top becomes stack bottom).
    // Through the zone exit like every other deck removal (no pending exists yet in
    // a §5-2 setup, so the anchor rewrite is vacuous — uniformity is the point).
    for p in 0..2 {
        for _ in 0..5 {
            if let Some(c) = crate::sim::zone_exit::remove_top(&mut g, ZoneId::Deck(p)) {
                crate::sim::zone_exit::insert_security_at(&mut g, p, usize::MAX, SecCard::down(c));
            }
        }
    }
    // §5-2-1-7/-8: memory at 0; the first player's turn begins (at Unsuspend, so the
    // standard phase loop runs their first-turn no-draw etc.).
    g.memory = 0;
    g.turn = first;
    g.turn_count = 0;
    g.phase = Phase::Unsuspend;
    g
}

/// §5-2-1-1/-2/-4: shuffle both players' decks + Digi-Egg decks with `seed` into a fresh
/// game and deal opening hands of 5. The advanced PRNG state is stored in `g.rng` so a
/// later mulligan reshuffle ([`apply_mulligan`]) continues the SAME deterministic stream.
/// Shared by [`setup`] (Method A) and [`pregame_preview`] (the in-flight view) so both
/// derive identical opening hands from the same `seed`.
fn shuffle_and_deal(mut d0: Deck, mut d1: Deck, seed: u64) -> Game {
    let mut rng = seed;
    let mut g = Game::new();
    shuffle(&mut rng, &mut d0.main);
    shuffle(&mut rng, &mut d0.eggs);
    shuffle(&mut rng, &mut d1.main);
    shuffle(&mut rng, &mut d1.eggs);
    g.board.players[0].deck = d0.main.into_iter().map(CardInstance::from).collect();
    g.board.players[0].egg_deck = d0.eggs.into_iter().map(CardInstance::from).collect();
    g.board.players[1].deck = d1.main.into_iter().map(CardInstance::from).collect();
    g.board.players[1].egg_deck = d1.eggs.into_iter().map(CardInstance::from).collect();
    g.ensure_card_ids();
    // §5-2-1-4: both draw 5 (deck top is the LAST element, so a draw is `pop()`).
    for p in 0..2 {
        draw_n(&mut g, p, 5);
    }
    g.rng = rng;
    g
}

/// §5-2-1-5: apply player `p`'s mulligan — whole hand back, reshuffle THEIR deck, redraw 5
/// — advancing `g.rng`. No-panic: an out-of-range `p` is a no-op.
fn apply_mulligan(g: &mut Game, p: Pid) {
    let mut rng = g.rng;
    let Some(player) = g.board.players.get_mut(p) else {
        return;
    };
    // A whole-take of an ATTACHED zone — the one such site outside the detached
    // whitelist, sanctioned because it is PRE-GAME (§5-2: no pending can exist yet, so no
    // anchor can go stale) and the guard's needle can't see `mem::take` anyway (a documented
    // limit in `sim/zone_exit.rs::guard`, not a loophole to copy).
    let hand = std::mem::take(&mut player.hand);
    for card in hand {
        crate::sim::zone_exit::insert_at(g, ZoneId::Deck(p), usize::MAX, card);
    }
    shuffle(&mut rng, &mut g.board.players[p].deck);
    g.rng = rng;
    draw_n(g, p, 5);
}

/// Draw `n` from the deck top (`pop`); fewer if the deck runs out (no-panic). Routes through
/// the zone exit (vacuous pre-game — no pending exists — but the one door stays one).
fn draw_n(g: &mut Game, p: Pid, n: usize) {
    for _ in 0..n {
        if let Some(c) = crate::sim::zone_exit::remove_top(g, ZoneId::Deck(p)) {
            crate::sim::zone_exit::insert_at(g, ZoneId::Hand(p), usize::MAX, c);
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(PartialEq))]
pub struct OwnedBoard {
    pub players: [Player; 2],
}

impl std::ops::Deref for Game {
    type Target = OwnedBoard;
    fn deref(&self) -> &OwnedBoard {
        &self.board
    }
}

// Fixtures may construct arbitrary boards; production contracts compile without this capability.
#[cfg(test)]
impl std::ops::DerefMut for Game {
    fn deref_mut(&mut self) -> &mut OwnedBoard {
        &mut self.board
    }
}

impl Game {
    pub fn from_players(players: [Player; 2]) -> Self {
        Self::new().with_players(players)
    }

    /// Consume a setup/snapshot and adopt detached players; live storage is never lent out.
    pub fn with_players(mut self, players: [Player; 2]) -> Self {
        self.board = OwnedBoard { players };
        self.ensure_card_ids();
        self
    }
}

/// Mutation of instance state never lends its physical card containers.
pub(in crate::internals) struct InstanceStateMut<'a> {
    pub iid: Iid,
    pub entered_turn: u32,
    pub suspended: &'a mut bool,
    pub played_this_turn: &'a mut bool,
    pub digivolved_by_effect: &'a mut bool,
    pub buffs: BuffsMut<'a>,
    pub installed: &'a mut Vec<Installed>,
}

/// Live modifiers can only be installed by their executor; maintenance cannot replace them.
pub(in crate::internals) struct BuffsMut<'a>(&'a mut Vec<Buff>);

impl std::ops::Deref for BuffsMut<'_> {
    type Target = [Buff];
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl BuffsMut<'_> {
    pub(in crate::internals) fn push(&mut self, buff: crate::sim::PreparedBuff) {
        self.0.push(buff.into_buff());
    }

    pub(in crate::internals) fn retain(&mut self, keep: impl FnMut(&Buff) -> bool) {
        self.0.retain(keep);
    }

    pub(in crate::internals) fn age(&mut self, mut keep: impl FnMut(&mut Duration) -> bool) {
        self.0.retain_mut(|buff| keep(&mut buff.duration));
    }
}

impl InstanceStateMut<'_> {
    fn of(instance: &mut Instance) -> InstanceStateMut<'_> {
        InstanceStateMut {
            iid: instance.iid,
            entered_turn: instance.entered_turn,
            suspended: &mut instance.suspended,
            played_this_turn: &mut instance.played_this_turn,
            digivolved_by_effect: &mut instance.digivolved_by_effect,
            buffs: BuffsMut(&mut instance.buffs),
            installed: &mut instance.installed,
        }
    }
}

impl Game {
    pub(in crate::internals) fn field_state_mut(
        &mut self,
        player: Pid,
        zone: FieldZone,
        index: usize,
    ) -> InstanceStateMut<'_> {
        let player = &mut self.board.players[player];
        InstanceStateMut::of(match zone {
            FieldZone::Battle => &mut player.battle[index],
            FieldZone::Breeding => &mut player.breeding[index],
        })
    }

    pub(in crate::internals) fn field_states_mut(
        &mut self,
        player: Pid,
        zone: FieldZone,
    ) -> impl Iterator<Item = InstanceStateMut<'_>> {
        let player = &mut self.board.players[player];
        let instances = match zone {
            FieldZone::Battle => &mut player.battle,
            FieldZone::Breeding => &mut player.breeding,
        };
        instances.iter_mut().map(InstanceStateMut::of)
    }

    pub(in crate::internals) fn all_field_states_mut(
        &mut self,
    ) -> impl Iterator<Item = InstanceStateMut<'_>> {
        self.board
            .players
            .iter_mut()
            .flat_map(|p| p.battle.iter_mut().chain(&mut p.breeding))
            .map(InstanceStateMut::of)
    }

    pub(in crate::internals) fn install_security_buff(
        &mut self,
        player: Pid,
        buff: crate::sim::PreparedSecurityBuff,
    ) {
        self.board.players[player]
            .security_buffs
            .push(buff.into_buff());
    }

    pub(in crate::internals) fn age_security_buffs(
        &mut self,
        player: Pid,
        mut keep: impl FnMut(&mut Duration) -> bool,
    ) {
        self.board.players[player]
            .security_buffs
            .retain_mut(|buff| keep(&mut buff.duration));
    }

    pub(in crate::internals) fn flip_security(
        &mut self,
        player: Pid,
        faceup: bool,
    ) -> Option<CardId> {
        let card = self
            .board
            .players
            .get_mut(player)?
            .security
            .iter_mut()
            .rev()
            .find(|s| s.faceup != faceup)?;
        card.faceup = faceup;
        Some(card.card.number().clone())
    }

    pub(in crate::internals) fn detach_field(
        &mut self,
        player: Pid,
        zone: FieldZone,
        index: usize,
    ) -> Instance {
        let side = &mut self.board.players[player];
        let mut inst = match zone {
            FieldZone::Battle => side.battle.remove(index),
            FieldZone::Breeding => side.breeding.remove(index),
        };
        let top = inst.stack.len().saturating_sub(1);
        for (index, slot) in inst.stack.iter_mut().enumerate() {
            slot.card.departure = Some(PlacementDeparture {
                zone: if index == top {
                    PlacementZone::field(player, zone)
                } else {
                    PlacementZone::Under {
                        owner: player,
                        host: inst.iid,
                    }
                },
                stored_tamer: None,
                residue: index != top,
                facedown_digivolution: false,
                known: if slot.face_down {
                    KnownIdentity::private(player)
                } else {
                    KnownIdentity::PUBLIC
                },
            });
        }
        for card in &mut inst.links {
            card.departure = Some(PlacementDeparture {
                zone: PlacementZone::Link {
                    owner: player,
                    host: inst.iid,
                },
                stored_tamer: None,
                residue: true,
                facedown_digivolution: false,
                known: KnownIdentity::PUBLIC,
            });
        }
        inst
    }

    pub(in crate::internals) fn note_placement(
        &mut self,
        card: &CardInstance,
        to: PlacementZone,
        deemed: bool,
    ) {
        self.note_placement_faced(card, to, deemed, true);
    }

    fn note_placement_faced(
        &mut self,
        card: &CardInstance,
        to: PlacementZone,
        deemed: bool,
        face_up: bool,
    ) {
        let from = card.departure.clone().unwrap_or(PlacementDeparture {
            zone: PlacementZone::from_area(card.area),
            stored_tamer: None,
            residue: false,
            facedown_digivolution: false,
            known: PlacementZone::from_area(card.area).knowledge(true),
        });
        self.placements.push(RawPlacement {
            card: card.number().clone(),
            known: from.known.union(to.knowledge(face_up)),
            from,
            has_information: !matches!(to, PlacementZone::Under { .. }) || face_up,
            to,
            deemed,
        });
    }

    pub(in crate::internals) fn allocate_generated_card(
        &mut self,
        mut card: CardInstance,
    ) -> CardInstance {
        card.identity.cid = Cid(self.next_cid);
        self.next_cid = self.next_cid.saturating_add(1);
        card
    }

    pub(in crate::internals) fn shuffle_deck(&mut self, player: Pid) {
        zones::shuffle_zone_slots(self, ZoneId::Deck(player));
    }

    pub(in crate::internals) fn shuffle_security(&mut self, player: Pid) {
        if let Some(side) = self.board.players.get_mut(player) {
            for card in &mut side.security {
                card.faceup = false;
            }
        }
        zones::shuffle_zone_slots(self, ZoneId::Security(player));
    }
}

pub(in crate::internals) enum FieldArrival {
    Play(crate::sim::PlayArrival),
    Evolution(crate::sim::EvolutionArrival),
    Hatch(crate::sim::HatchArrival),
    Move(crate::sim::MoveArrival),
    Option(crate::sim::OptionArrival),
}

impl crate::internals::loop_references::LoopReferences for OwnedBoard {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self { players } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(players, mapper)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for Game {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        for origin in self.field_effect_origins.values_mut() {
            crate::internals::loop_references::LoopReferences::map_loop_references(origin, mapper)?;
        }
        let Self {
            reference_domain: _,
            placements,
            field_effect_origins: _,
            persistent_order,
            turn: _,
            phase: _,
            memory: _,
            board,
            turn_count: _,
            result: _,
            manual_breeding_skip: _,
            next_iid: _,
            next_cid: _,
            next_grant_id: _,
            next_attack_id: _,
            pending,
            next_pending_sequence: _,
            stopped_loops: _,
            used_counts,
            rng: _,
            burst_pending,
            digimon_attacked_this_turn: _,
            next_digivolve_discount: _,
            dp_attribution,
            current_attack,
            current_security_battle: _,
            current_security_battle_dp: _,
            pending_eot_memory,
            pending_eot_returns,
            pending_eot_deletes,
            next_digivolve_discount_cond: _,
            next_digivolve_return_effects,
            digivolved_this_turn: _,
            no_battle_deletion_this_turn: _,
            cant_play_digimon_by_effect: _,
            cant_play_tamer_by_effect: _,
            cant_play_from_trash_by_effect: _,
            cant_play_digimon_under_dp_by_effect: _,
            cant_move_digimon_under_dp_by_effect: _,
            cant_on_play_effects_by: _,
            no_effect_security_adds_for: _,
            security_effects_suppressed_by: _,
            opp_cost10plus_cant_attack_players: _,
            opp_cant_suspend_except_highest: _,
            next_digisorption_window: _,
            timed_auras,
            timed_field_restrictions,
            next_unsuspend_phase_locks,
            timed_option_locks,
            pending_play_under_cards,
            pending_future_play,
            pending_future_leaves,
            owned_reveals,
            owned_reveal_base: _,
            declared_cards,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(board, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(pending, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            persistent_order,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            used_counts,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            dp_attribution,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            current_attack,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            pending_eot_memory,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            pending_eot_returns,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            pending_eot_deletes,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            next_digivolve_return_effects,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            timed_auras,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            timed_field_restrictions,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            next_unsuspend_phase_locks,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            timed_option_locks,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            pending_play_under_cards,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            pending_future_play,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            pending_future_leaves,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            owned_reveals,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            declared_cards,
            mapper,
        )?;
        crate::internals::loop_references::LoopReferences::map_loop_references(
            burst_pending,
            mapper,
        )?;
        if !placements.is_empty() {
            return Err(crate::internals::loop_references::Uncertified);
        }
        Ok(())
    }
}

#[cfg(test)]
mod ownership_tests {
    use super::*;

    #[test]
    fn board_owner_preserves_the_flat_saved_game() {
        let mut players: [Player; 2] = Default::default();
        players[0].hand.push("ST1-03".into());
        players[1].security.push(SecCard::down("ST1-04".into()));
        let game = Game::from_players(players);
        let value = serde_json::to_value(&game).unwrap();
        assert!(value.get("players").is_some());
        assert!(value.get("board").is_none());
        let restored: Game = serde_json::from_value(value).unwrap();
        assert!(game.board_eq(&restored));
    }

    #[test]
    fn search_callback_cannot_duplicate_or_replace_hidden_cards() {
        let mut players: [Player; 2] = Default::default();
        players[0].deck = vec!["ST1-03".into(), "ST1-04".into()];
        let mut game = Game::from_players(players);
        let before = game.clone();
        game.shuffle_hidden_for_search(0, |order| order.fill(0));
        assert!(before.board_eq(&game));
        game.shuffle_hidden_for_search(0, |order| order.reverse());
        assert_eq!(
            game.players[0].deck[0].identity,
            before.players[0].deck[1].identity
        );
        assert_eq!(
            game.players[0].deck[1].identity,
            before.players[0].deck[0].identity
        );
        assert!(game.identity_fault().is_none());
    }
}
