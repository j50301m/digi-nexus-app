//! [`FailReason`] — why a board action refused — and the [`Refusal`] record that carries it out
//! of the simulation.
//!
//! `OpReport::Failed` says an op did not happen; it cannot say why, and the answer exists only
//! inside the handler that refused. A board diff and an event tail cannot recover it afterwards
//! either — "the target was immune" and "the pile was already empty" both reach an observer as
//! the same silence. This channel is where the refusing line writes that answer down.
//!
//! Built the consumer: `Engine::probe_choice_warnings` dry-runs each candidate on a
//! throwaway clone and reads the refusals in the tail, turning the one that names the candidate
//! into a [`crate::WarningKind::NoEffect`] the player sees on that card. The reason is never
//! re-derived from the board — [`crate::NoEffectReason::from_fail`] is the whole mapping, and a
//! reason it does not cover produces no marker rather than a guess.

use crate::Iid;
use serde::{Deserialize, Serialize};

/// Declares [`FailReason`] and [`FailReason::ALL`] from ONE list of variants.
///
/// The membership has to be enumerable, and it has to come from the declaration itself rather
/// than from a second list kept beside it. `every_fail_reason_names_a_refusal_that_really_happens`
/// used to compare a hand-written count against its own hand-written cases; that shape let
///  `LevelFloor` ship with no case while the test still reported "one case per
/// variant". A count cannot notice a variant nobody wrote down — a generated list can.
macro_rules! declare_fail_reasons {
    (
        $(#[$outer:meta])*
        pub enum $name:ident {
            $( $(#[$variant_doc:meta])* $variant:ident ),+ $(,)?
        }
    ) => {
        $(#[$outer])*
        pub enum $name {
            $( $(#[$variant_doc])* $variant, )+
        }

        impl $name {
            /// Every variant, generated alongside the type — it cannot fall behind the
            /// declaration. Iterate this; never count.
            pub const ALL: &'static [$name] = &[ $( $name::$variant, )+ ];
        }
    };
}

declare_fail_reasons! {
    /// Why a board action refused.
    ///
    /// **Display-only.** The rules never read this back, nothing in a [`crate::Continuation`] stores
    /// it, and stripping the whole channel must leave replay byte-identical — a `FailReason` is a
    /// note about a decision already taken, never an input to one. It exists so the dry-run probe can
    /// tell a player WHY a legal choice will do nothing.
    ///
    /// **Closed on purpose, and deliberately without a catch-all.** Every variant names a condition
    /// some line in the engine actually tests; a `Unknown`/`Other` member would let a new refusal site
    /// look answered while saying nothing, which is the exact failure this type exists to prevent. A
    /// refusal whose reason none of these fits is a reason to add a variant (or to report that the
    /// site cannot answer yet), not to reach for a spare.
    ///
    /// **A recorded refusal does not mean the op failed.** The op's own `OpReport` says whether it
    /// took effect; this channel says what some line turned down on the way there, and the two can
    /// disagree. `Sim::op_de_digivolve` on a stack with nothing peelable is the standing example:
    /// §16-12 peeling fewer than asked is the rule working rather than a block, so the op still
    /// reports a complete peel count while the channel records the floor it hit — that
    /// record is the only statement of the floor anywhere. A consumer must read "a refusal exists"
    /// alongside the report, never as a substitute for it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub enum FailReason {
        /// §15-1-3: the target carries an immunity this op asks about — one of the `Sim::immune_to_*`
        /// family (`Modifier::Immune(…)`): "isn't affected by your opponent's Digimon effects", "can't
        /// be returned by effects", "can't have its DP reduced", "isn't affected by ＜De-Digivolve＞",
        /// "your opponent's effects can't trash its digivolution cards".
        Immune,
        /// A "can't be X" PROHIBITION blocks the action, rather than an immunity on the target's
        /// identity: a `Restriction` the target is carrying (＜can't suspend＞, the §11-2-7-2/3
        /// attack-target lock), or the turn-level BT3-099 ban on battle deletions. Kept apart from
        /// [`Self::Immune`] because the card text a player reads is a different sentence.
        Prohibited,
        /// §15-8-5: a would-be-X responder paid a cost to stop this one — a prevention (＜Evade＞,
        /// ＜Guard＞, a card-authored `Outcome::Prevent`) or a `Replace::MoveTo` redirect that sent
        /// the card somewhere other than where the op asked.
        Prevented,
        /// The ACTING player is locked out of this class of action, whatever the target is: BT9-103
        /// "can't add cards to security by effects", BT8-097 / BT14-017 / BT23-014 "can't play
        /// Digimon by effects". The subject is the player, not the card, so it is not
        /// [`Self::Prohibited`].
        PlayerLocked,
        /// What the op names is not where the op needs it: a field instance that has already left
        /// (an earlier op in the same batch, an observer's reaction), or a zone slot that is empty or
        /// past the end.
        Gone,
        /// The target is present and nothing forbids the action, but IT holds nothing for this op
        /// to take: an empty face-down digivolution pile, a stack with no digivolution card left
        /// under the top, a set of stack indices that named only the active top.
        ///
        /// Strictly about the TARGET's own cards. [`crate::NoEffectReason::from_fail`] turns this
        /// into "this Digimon has no digivolution cards" and draws that on the card the player is
        /// about to pick, so a refusal meaning anything else must not arrive here — see
        /// [`Self::NothingToPlace`], which review split out for exactly that reason.
        NothingToActOn,
        /// §16-12: the target HOLDS what the op wants, and a level floor is what stops it — a
        /// ＜De-Digivolve＞ may not leave a level-3-or-lower card on top, so a stack whose top has
        /// already reached the floor gives up nothing however many cards sit under it.
        ///
        /// Split from [`Self::NothingToActOn`] rather than folded into it: both stop the
        /// same op, but only the walk in `Sim::de_digivolve_peelable` can tell an empty stack from a
        /// floored one, and they are different sentences to the player who has to pick a target —
        /// "it has no digivolution cards" says try another target, "its top card is Lv.3" says this
        /// one is finished for good.
        LevelFloor,
        /// The op found its target and nothing forbids the move; what is missing is the CARD it
        /// would move there: an empty source stack (`Op::PlaceUnder` on a lone Digimon), a hand
        /// index past the end, an empty hand to take a blind card from (the blind place-under
        /// reads the HOST OWNER's hand, never the host's own stack), a set of trash indices that
        /// resolved to nothing. Also the answer for a pile that is not a digivolution stack —
        /// a Digimon's link cards (§4-3-5), the cards stored under a Tamer (§4-4-2) — so that
        /// an empty one is never read back as "this Digimon has no digivolution cards".
        ///
        /// Split out of [`Self::NothingToActOn`] by review, before it could misfire
        /// instead of after: one label was answering for two unrelated questions — what the TARGET
        /// holds, and what the SOURCE of the move holds — and only the first is the "no
        /// digivolution cards" sentence [`crate::NoEffectReason::from_fail`] turns it into. No
        /// shipped card reached the wrong sentence, because their authors pre-guard the empty hand
        /// by convention; that is why it stayed invisible, not why it was safe.
        NothingToPlace,
        /// The target is already in the state this op would put it in — re-suspending a suspended
        /// Digimon. Apart from [`Self::NothingToActOn`] because the op found exactly what it was
        /// looking for; there was simply no transition left to make, which is a different sentence to
        /// a player.
        NoChange,
        /// The target is present, but is not a thing this op can act on: §2-5-3 a card with no DP,
        /// a host that is not the acting player's, a host whose top is not a Digimon, a §16-28 host
        /// that already carries a Tamer, a card asked to be placed under itself.
        NotEligible,
        /// The op needs an in-flight context this run does not have: no attack to switch the target
        /// of, or a `{Security}`-only op that reached `Sim::apply_op` outside the security check that
        /// owns it.
        NoContext,
        /// The op names something that does not exist in this game — an out-of-range player id, an
        /// unregistered card id. A B1 no-panic guard against a malformed (but serde-valid) input,
        /// never a rule; no legal play reaches it.
        Malformed,
    }
}

/// One refusal recorded while an action resolved: WHAT it was about, and WHY it refused.
///
/// `iid` is the instance the refusal concerned — `None` when the refusal is about no particular
/// instance (a player lock, a missing attack context, a malformed op). It is deliberately not a
/// zone/index: an instance keeps naming the same thing across the board moves an index would stop
/// describing.
///
/// It is what the refusal was ABOUT, which is not always something the refused decision offered.
/// The `SwitchAttackTarget` lock is read off the ATTACKER while the decision behind it offers
/// TARGETS, so that record can never carry an offered iid. Matching candidates to refusals by iid
/// therefore works for some sites and not others: a consumer that does it must treat an unmatched
/// refusal as unattributed, not hand it to whichever candidate is nearest.
///
/// See [`FailReason`] for the display-only invariant that governs the whole channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub iid: Option<Iid>,
    pub reason: FailReason,
}

impl Refusal {
    pub fn new(iid: Option<Iid>, reason: FailReason) -> Self {
        Refusal { iid, reason }
    }
}
