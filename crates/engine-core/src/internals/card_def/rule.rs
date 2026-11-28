use super::*;

/// A continuous effect that rewrites a GAME RULE (not an instance's stats) while its
/// carrying card is a live source — the third declarative family next to
/// [`CardDef::effects`] (event-fired) and [`CardDef::persistent`] (instance modifiers,
/// which must land on a recipient instance and so can't express a rule rewrite).
/// Scanned ONLY by the single [`crate::sim::Reader::rule_lock_active`] board-read; the per-rule
/// semantic wrappers (`play_cost_reduction_suppressed` / `digivolve_cost_reduction_suppressed`
/// / `memory_gain_suppressed`) stay the one home of each rule's direction and exemptions.
pub struct RuleEffect {
    /// WHERE the card must sit to be a live source. Every current user is
    /// [`ActiveAt::Top`] — an active battle-area TOP card, so the rule lapses
    /// automatically when the carrier leaves the field or becomes a digivolution
    /// card. The scan gates on this explicitly: a future non-Top source (e.g. a
    /// face-up Security card) is a conscious extension, not an accident.
    pub active_at: ActiveAt,
    /// WHEN the rule is live, relative to the carrying card's controller — the
    /// printed `[All Turns]` / `[Your Turn]` / `[Opponent's Turn]` label, same
    /// convention as [`Persistent::turn`].
    pub turn: TurnScope,
    pub lock: RuleLock,
    /// M4 (BT8-057 Shivamon): an additional board condition the rule is gated on, beyond
    /// `active_at`/`turn` — "While all of your Digimon are suspended, …". Evaluated over a
    /// [`PersistentCtx`] whose `self_iid` is the carrying instance and `controller` its owner
    /// (`holder`), like a [`Persistent::condition`]. Almost every lock is unconditional, so the
    /// idiom is `condition: None` (the [`RuleEffect::UNCONDITIONAL`] constant for readability).
    /// Read inside the single [`crate::sim::Reader::rule_lock_active`] scan after the `active_at`/`turn`
    /// gate.
    pub condition: Option<fn(&PersistentCtx) -> bool>,
}

impl RuleEffect {
    /// The default "always on (subject to `active_at`/`turn`)" condition — for the locks that carry
    /// no extra board gate (every one except M4 BT8-057's suspend gate).
    pub const UNCONDITIONAL: Option<fn(&PersistentCtx) -> bool> = None;
}

/// WHICH game rule a [`RuleEffect`] locks. Variant payloads are deliberately minimal:
/// the affected SIDE is baked into each variant's meaning (both players vs the holder's
/// opponent) — that is more honest than a generic `side` field, since the three current
/// locks each bind a different combination (both / opponent / opponent + exemption).
/// Rule boundaries (§1-3-9 "free ≠ reduced", the Tamer exemption, "rule processing is
/// not an effect") belong to the semantic wrappers / call sites, not the data model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleLock {
    /// A2 (ST12-03 Solarmon / ST13-08 Chikurimon): "Players can't reduce play costs" —
    /// BOTH players' play-cost reductions are void: the `play_cost_mods` self-reduction,
    /// the §7-2-2-1 DigiXros per-material reduction, and the M6 `When::WouldBePlayed`
    /// reduce window are all skipped inside the single cost functions
    /// (`Reader::play_cost_reduction_suppressed`). Does NOT block "play without paying
    /// the cost" (§1-3-9: a free play is not a reduction) or digivolve/use costs.
    PlayCostReduction,
    /// M5 (ST20-07 Tentomon): "your opponent can't reduce digivolution costs" — the lock
    /// is one-sided by definition: it always lands on the holder's OPPONENT, never its own
    /// controller. Suppressed: the [`DigivolveCostMod`] Σ in `Reader::digivolve_costs` and
    /// the ＜Delay＞ one-shot `next_digivolve_discount` (every deduction site, see
    /// `Reader::digivolve_cost_reduction_suppressed`). NOT suppressed (the §1-3-9
    /// reduction boundary, mirroring [`RuleLock::PlayCostReduction`]): a "without paying
    /// the cost" digivolution (a waiver, e.g. §16-26 ＜Blast Digivolve＞ /
    /// `Op::BlastDigivolve`) and a cheaper alternative requirement LINE (§8-1-2-1 — each
    /// line's printed/granted cost stands on its own).
    OpponentDigivolveCostReduction,
    /// M3 (BT8-059 Kokuwamon): "[All Turns] Players can't ignore digivolution
    /// requirements." — SYMMETRIC like [`RuleLock::PlayCostReduction`]: it binds BOTH players (so
    /// the holder is irrelevant). While live, every digivolution path that BYPASSES the printed
    /// `digivolve` requirement check (`digivolve_line_ok`) is suppressed — the four "ignoring its
    /// digivolution requirements" paths: the source-side granted alternate line (`digivolve_grants`,
    /// O1), the target-side conditional alternate line (`conditional_digivolve_from`, N6), and the
    /// two fixed-cost ops [`crate::Op::EffectDigivolveFromTrash`] (M2 ST14-02) / [`crate::Op::EffectDigivolveFromHand`]
    /// (A7 ST17-10, also BT7-110's "ignoring its level", Q1741: ignoring PART of the reqs is also
    /// blocked). A blocked grant/conditional line simply isn't offered (its cost never joins the
    /// `digivolve_costs` list); a blocked op is a no-op. NOT suppressed (the official boundary):
    /// DNA digivolution / Burst Digivolve / app-fusion (Q1739 — their own requirement systems, not
    /// "ignored"), and every "without paying the cost" digivolve (§1-3-9 / Q1740 — a COST waiver is
    /// not a requirement-ignore: §16-26 ＜Blast Digivolve＞ / `Op::BlastDigivolve`,
    /// `Op::DigivolveThisSecurityCard` A9, the owned reveal batch BT1-078 — all VALIDATE
    /// `digivolve_line_ok` and only waive the cost). The standard printed-line digivolve already
    /// enforces requirements, so it is unaffected.
    IgnoreDigivolveRequirements,
    /// M3 (BT9-033 Pillomon / BT9-047 Pomumon): "[All Turns] Players can't play Digimon by
    /// effects." — SYMMETRIC like [`RuleLock::PlayCostReduction`] / [`RuleLock::IgnoreDigivolveRequirements`]:
    /// it binds BOTH players (so the holder is irrelevant), `RuleEffect::UNCONDITIONAL` +
    /// `TurnScope::Always`. While live, every EFFECT-DRIVEN Digimon play is suppressed at the single
    /// `Reader::cant_play_digimon_by_effect` choke (the `enter_played_card` Digimon branch behind
    /// `Op::PlayCardFromZone` / the owned reveal batch, `Op::PlayUnderCardAsDigimon`,
    /// `play_security_card_self`, and the breeding-area effect-move) — so a blocked Digimon simply
    /// doesn't enter (Q4662: a reveal-then-play still REVEALS, but does not play). Q1831/Q1846: an
    /// Option-card effect that plays a Digimon is an effect like any other → also blocked. Q5205/Q5206:
    /// also blocks playing a Digimon into the BREEDING area by effect. NOT suppressed (Q1832/Q1845):
    /// effects that ONLY reduce a play cost (no Digimon play). Normal play-from-hand / digivolve are
    /// not "plays by an effect" and never route through this choke, so they stay legal.
    NoEffectDigimonPlays,
    /// G1 (ST21-02 Gomamon): "Your opponent can't gain memory other than by Tamer
    /// effects." — one-sided like the M5 lock: it lands on the holder's OPPONENT only.
    /// The opponent's memory GAINS by non-Tamer effects are suppressed
    /// (`Sim::memory_gain_suppressed`, gating [`crate::Op::GainMemory`] with a positive
    /// delta and a [`crate::Op::SetMemory`] that would increase the gainer's memory —
    /// §4-1-4: a gain moves the marker toward the gainer's side). Tamer-sourced effects
    /// are exempt regardless of whose Tamer. RULE processing (pass §6-5-1 / paying costs
    /// §4-2-2 / the turn-handover marker reset) writes `game.memory` directly — it is not
    /// an effect and is never gated. Memory LOSSES are untouched (＜Overflow＞ included).
    OpponentMemoryGain,
    /// C5 (BT25-079 Hyemon): "[All Turns] Players can't gain memory other than by Tamer
    /// effects." — the SYMMETRIC sibling of [`Self::OpponentMemoryGain`]: it binds BOTH players
    /// (like [`Self::PlayCostReduction`] / [`Self::IgnoreDigivolveRequirements`], so the holder is
    /// irrelevant — matched WITHOUT the `holder != gainer` gate). Everything else is shared in
    /// `Sim::memory_gain_suppressed`: Tamer-sourced effect gains are exempt regardless of whose
    /// Tamer, RULE processing (pass / paying costs / the turn-handover marker reset — not an
    /// effect) is never gated, and memory LOSSES are untouched (＜Overflow＞ included).
    MemoryGain,
    /// M4 (BT8-057 Shivamon): "[Opponent's Turn] While all of your Digimon are suspended,
    /// your opponent can't use Option cards." — ONE-SIDED like [`RuleLock::OpponentMemoryGain`]: it
    /// lands on the holder's OPPONENT only (never its own controller, hence `holder != actor`). The
    /// "while all your Digimon are suspended" condition is checked by the carrier card's own
    /// `RuleEffect::turn`/`active_at` + a printed condition is NOT expressible in `RuleEffect` —
    /// BT8-057 instead authors it via a `condition`-gated grant pattern; the lock variant itself just
    /// means "this player can't use Options". Suppresses §9-1 USING an Option: the `Action::UseOption`
    /// path (`can_use_option` → so `legal_actions` never offers it, and `use_option` no-ops) and the
    /// effect-driven [`crate::Op::UseOptionFree`]. NOT suppressed: a ＜Delay＞ `ActivateMain` on an
    /// Option ALREADY in the battle area (Q1737 — activating a placed Option is not "using an Option
    /// card"), a `[Security]` Option resolution (§4-22 activating-without-using), and the use cost
    /// economy (memory is untouched — this is a legality gate, not a cost change).
    OpponentUseOption,
    /// E3 (BT12-112 Shoutmon X7: Superior Mode): "[Your Turn] all of your opponent's
    /// [Security] effects on Option cards don't activate." — ONE-SIDED like [`Self::OpponentMemoryGain`]
    /// / [`Self::OpponentUseOption`]: it lands on the holder's OPPONENT only (`holder != defender`).
    /// While live, a §13 security check by the holder of an opponent's Option security card SKIPS that
    /// Option's [Security] effect (the Option is still trashed normally, §13-1-8-4) — a BOARD aura
    /// extension of the per-checker [`Modifier::SuppressCheckedOptionSecurity`] (ST13-05), read by
    /// `Sim::suppresses_checked_option_security` so the single `security_check` gate covers both.
    /// Distinct from suppressing a CHECKED Option per-attacker: this is the holder's whole-turn aura.
    OpponentOptionSecurity,
    /// A3 (BT13-007 King Drasil_7D6): "[Breeding][Your Turn] all of your Digimon can't
    /// digivolve." — a SELF-permission LOCK (it binds the HOLDER's own Digimon, never the opponent,
    /// hence `holder == digivolver`), and — uniquely — its source sits in the holder's BREEDING area,
    /// so its `RuleEffect::active_at` is [`ActiveAt::Breeding`] (every other lock holder is a battle
    /// TOP card). The [`crate::sim::Reader::rule_lock_active`] scan therefore ALSO scans the breeding area
    /// for an [`ActiveAt::Breeding`] source (gated explicitly so no existing battle-top lock leaks
    /// into breeding). While live, the holder's standard/DNA/burst/app-fusion digivolves AND the
    /// §8-1-treat-Tamer-as-a-Lv3 spirit digivolve are all blocked (Q2259/Q2260) — gated at the
    /// `digivolve_costs` / `dna_cost` / `burst_cost` / `app_fusion_plan` legality chokes via the
    /// [`crate::sim::Reader::digivolve_locked_by_breeding`] wrapper. NOT blocked (Q2261): a PRINTED
    /// digivolve-from-Tamer requirement LINE (a `digivolve` line whose source is a Tamer) — that is a
    /// §8-1 Digimon digivolving FROM a Tamer source, not a Digimon "in the breeding area" digivolving,
    /// and the official ruling leaves it legal. The `digivolve_costs` gate keeps such Tamer-source
    /// printed lines while dropping every Digimon-source and spirit line.
    OwnDigivolveWhileBreeding,
    /// A3d (BT14-017 Dinorexmon): "[All Turns] While your opponent has 1 or more memory,
    /// they can't play Digimon with `dp` DP or less." — ONE-SIDED like [`Self::OpponentMemoryGain`]:
    /// it lands on the holder's OPPONENT only (`holder != actor`). The "while your opponent has ≥1
    /// memory" half is the carrier card's `RuleEffect::condition` (reading the opponent's memory side
    /// via `crate::state::memory_from`); the DP threshold is THIS variant's `dp` payload (the FIRST
    /// payload-carrying lock — the family's variant payloads are minimal, but a generic DP bound is
    /// not expressible by a bare unit variant). The DP judgement is on the played card's BASE/PRINTED
    /// DP (Q2382: an entry-boost beyond `dp` is STILL blocked, since the printed DP gates it); so the
    /// comparison `card_dp <= dp` lives at the consult SITE (`Reader::cant_play_digimon_under_dp`),
    /// not in the `rule_lock_active` predicate (which sees only `(lock, holder)`). It gates BOTH the
    /// §7-1 hard-play-from-hand choke (`can_play_from_hand`) AND every effect-driven Digimon-play
    /// choke (`Reader::cant_play_digimon_by_effect`, Q2380 "even from effects"; Q2381 tokens), unlike
    /// [`Self::NoEffectDigimonPlays`] which is effect-only. NOT blocked: a Tamer/Option play, or a
    /// DP-above-threshold Digimon.
    OpponentCantPlayDigimonUnderDp {
        /// The inclusive DP ceiling at-or-below which the opponent can't play a Digimon (6000).
        dp: i32,
    },
    /// A3c (BT14-081 Fenriloogamon): "[Your Turn] The turn end condition is the opponent
    /// having 3 or more memory." — a SELF-scoped rule on the turn player's field (`holder ==
    /// game.turn`, enforced by both the `[Your Turn]` `turn_scope_active` gate inside
    /// `rule_lock_active` and an explicit `holder == turn` consult predicate). While live, the single
    /// [`crate::sim::Reader::turn_should_end`] handover threshold shifts from "opponent has ≥1 memory"
    /// to "opponent has ≥3 memory" — but ONLY the §6-1-4 turn-end handover, NOT the §16-16 ≥1
    /// attack-window threshold (Q2452: a ＜Blitz＞ attack is still gated at ≥1 via
    /// `Sim::blitz_attack`). Carries no payload — the "3" is the fixed
    /// printed condition.
    TurnEndConditionOppMemory3,
    /// (BT17-092 Menoa Bellucci): "[All Turns] While you have [Eosmon], none of your
    /// opponent's Tamers' [On Play] effects activate." — ONE-SIDED like [`Self::OpponentMemoryGain`] /
    /// [`Self::OpponentUseOption`]: it lands on the holder's OPPONENT only (the holder's own Tamers'
    /// `[On Play]` are untouched). The "while you have [Eosmon]" board condition is the carrier card's
    /// `RuleEffect::condition` (scanning the holder's field for an [Eosmon]-named Digimon, like the
    /// other condition-gated locks). While live, when the holder's OPPONENT plays a Tamer the played
    /// Tamer's own `[On Play]` (`Event::Played` → `When::OnPlay`) is NOT emitted — gated at the single
    /// Tamer-`Played` emit choke via [`crate::sim::Reader::opponent_tamer_on_play_suppressed`]. The
    /// broadcast `When::WhenTamerPlayed` reactor (a DIFFERENT card reacting to "your opponent played a
    /// Tamer") is NOT suppressed — only the played Tamer's OWN `[On Play]` is (Q for the printed text:
    /// "their [On Play] effects don't activate").
    OpponentTamerOnPlay,
}
