//! Player-facing decisions: the [`Action`]s the engine replays, the [`Answer`]s
//! fed back, the [`Decision`] it pauses on, and target [`Filter`]ing.

pub(in crate::internals) mod candidates;
pub(in crate::internals) mod gateway;
pub(in crate::internals) mod information;
pub(in crate::internals) mod loop_count;

use crate::*;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

mod action;
mod filter;
mod materials;
pub(crate) mod prompt;
mod sums;
pub use action::*;
pub use filter::*;
pub use materials::*;
pub use prompt::{
    HeadingRef, PromptDeclaration, PromptGroup, PromptKind, PromptRef, RevealedPrompt,
    prompt_declarations,
};
pub use sums::*;

/// An answer the player gives to a [`Decision`]. The engine appends these to its
/// `answers` list and re-runs the action, feeding them back in order.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Answer {
    /// Chosen field instances (a single pick is `Iids(vec![x])`; declining = `vec![]`).
    Iids(Vec<Iid>),
    /// Chosen positions in a presented list (cards in a zone / a stack / revealed set).
    Indices(Vec<usize>),
    /// A declared number (also carries a mode index for `pick_mode`).
    Number(i32),
    /// A yes/no answer.
    Bool(bool),
    /// The answer to a [`DecisionKind::ChooseRevealedRoles`] window — one option-index
    /// set per role, parallel to the kind's `roles` (an empty set = that role takes nothing).
    ///
    /// Serde is additive-only here: `answers` persist inside a [`crate::Continuation`], so new
    /// variants go at the END and existing ones never change. Old saves (which cannot carry this
    /// variant) load under new code, but a save paused on this answer does NOT load under
    /// legacy code — deployment is one-way, and a rollback strands any match paused on a
    /// merged reveal window.
    RoleIndices(Vec<Vec<usize>>),
    /// Decline this optional decision, or submit its complete selection.
    Optional(Option<Box<Answer>>),
    /// §18-3-3: a decimal declaration without a machine integer rules limit.
    LoopCount(String),
}

/// A question the engine pauses on. `kind` carries the legal options, computed from
/// the live (simulated) board at the choice point.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Decision {
    pub chooser: Pid,
    pub kind: DecisionKind,
    /// Display-only context: which card's effect raised this, at what timing, and what
    /// the pick is for. The rules engine NEVER reads this back — it does not affect
    /// legality, the answer cursor, or replay determinism (strip the whole field and the
    /// game plays bit-for-bit identically). It exists so the UI can explain the choice
    /// ("Greymon's [When Attacking] effect — choose a Digimon to delete") instead of
    /// showing a bare prompt.
    pub prompt: DecisionPrompt,
}

impl Decision {
    /// Does this decision carry enough context for a player to understand what
    /// they are choosing and why? True iff any of:
    /// - a `label` ([`PromptText`]) — the authored per-pick explanation;
    /// - a `source` card — the UI shows its face + effect box;
    /// - an `attack` context — block/counter picks are explained by the attack line itself;
    /// - a self-explanatory engine-system intent ([`PickIntent::Mulligan`] /
    ///   [`PickIntent::Breeding`]), which the UI renders as a dedicated panel.
    ///
    /// Enforced mechanically at the single construction point ([`NeedDecision::new`],
    /// test builds only) and by the bot-vs-bot soak harness — a bare, unexplained prompt
    /// is a bug (the audit class), not a style issue.
    pub fn is_explained(&self) -> bool {
        let p = &self.prompt;
        p.label.is_some()
            || p.source.is_some()
            || p.attack.is_some()
            || matches!(p.intent, PickIntent::Mulligan | PickIntent::Breeding)
    }
}

/// A predicted, display-only consequence of answering the open decision a particular way.
///
/// Two things a player must not meet by surprise: a legal but self-destructive choice (a lone
/// HiAndromon deleting itself, a DP-less Digimon dying to the §17 check the moment it enters),
/// and a legal choice that does NOTHING (— §15-15-5 keeps such a target choosable, so
/// the engine says so instead of hiding it). Predicted by `Engine::probe_choice_warnings` on a
/// throwaway clone, where replay determinism makes the prediction exact, or stamped by the
/// asking site for the cases only it can see. Never stored in a Continuation and never read
/// back by the rules.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChoiceWarning {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<BlockedProcessing>,
    /// The source area before this choice; never inferred from the destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_zone: Option<Zone>,
    /// Which choice this warns about: `None` = answering YES (a gate); `Some(i)` = picking
    /// the kind's `options[i]` / mode `i`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<usize>,
    pub kind: WarningKind,
    /// The card the consequence lands on (display).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardId>,
}

/// An actual denied operation, never a prediction reconstructed from the final board.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockedProcessing {
    pub action: BlockedAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<BlockingSource>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum BlockedAction {
    EffectPlay,
    PlayCostReduction,
    DigivolveCostReduction,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockingSource {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<Pid>,
    pub card: CardId,
    pub turn: TurnScope,
}

/// See [`ChoiceWarning`].
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum WarningKind {
    /// The asking effect's own instance leaves the field as a direct result of the choice.
    SourceLeaves,
    /// A card that ENTERS the field during the resolution dies again before it settles.
    EnteredDies,
    /// The option is perfectly legal and picking it accomplishes NOTHING — and this
    /// is why. §15-15-5 ("such cards can still be chosen, but aren't affected") is the rule
    /// this exists to serve: the engine lists the option and says what it will do, rather than
    /// deciding for the player that a wasted choice should not exist.
    ///
    /// All consequence kinds retain their option scope, even when the affected card differs
    /// from the candidate being chosen.
    NoEffect(NoEffectReason),
}

/// Why picking an option accomplishes nothing — see [`WarningKind::NoEffect`].
///
/// **Never re-derived from the board.** Each variant is read off something that already knows:
/// the [`crate::FailReason`] the refusing line recorded (ADR-0007/0008), or the one detector that
/// owns the case ([`Self::UndoneImmediately`], [`Self::ResolvesToNothing`]). A case that dry-runs
/// as inert but cannot say why gets NO warning — a plausible-looking reason is the failure this
/// type exists to prevent, and silence is the honest answer.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum NoEffectReason {
    /// §15-1-3 / §15-15-5: the target carries protection this op asks about, so the op refuses
    /// on arrival. The player's next move is a different one — the protection has to go first.
    Immune,
    /// §16-12: the target still HOLDS digivolution cards, but its top card is at the level
    /// floor — taking one would leave a level-3-or-lower card on top, which the rule forbids.
    BelowFloor,
    /// §16-12: the target has no digivolution cards at all, so there is nothing to take.
    /// Apart from [`Self::BelowFloor`] because they are different sentences to a player.
    NothingToPeel,
    /// The activation WOULD resolve, and the very next rule check undoes it — a
    /// §17 DpZero prevent whose payment cannot lift the leaver's DP above 0. The cost is paid
    /// and the Digimon dies anyway.
    UndoneImmediately,
    /// The effect activates and processes nothing (§15-1-4..6 — activation happens
    /// even when there is nothing to do). Detected by the viability dry run that used to hide
    /// the option outright, in the §11-3 counter window and the §15-4-3 pending picker.
    ///
    /// Deliberately NOT [`Self::UndoneImmediately`]: nothing is undone, nothing ever happened.
    /// What activating COSTS is a property of the window, not of this reason — in the counter
    /// window it burns the defender's one §11-3 activation for the attack (§11-3-2, Q6850);
    /// in the pending picker it costs only the ordering.
    ResolvesToNothing,
    /// §15-7-5: answering YES to this "by X, Y" gate really pays X, and Y then does nothing.
    /// The rule keeps the choice the player's ("the player may choose to execute the content
    /// regardless of whether the post-condition processing can be executed"), so the engine
    /// offers the gate and says what answering yes buys.
    ///
    /// Deliberately NOT [`Self::ResolvesToNothing`], which is a whole effect that costs the
    /// player nothing but the window: here the cost is REALLY PAID — the hand card is gone, the
    /// Digimon is suspended — and the player may well want it for that alone (a trash target, a
    /// deletion trigger of their own). It is also not the §15-7-2 "the by X content was not
    /// executed" line ([`ClientEvent::ProcessingConditionUnmet`]), which is the opposite case:
    /// there the cost did NOT go through.
    PaidForNothing,
}

impl NoEffectReason {
    /// Read a display reason off the [`crate::FailReason`] the refusing line recorded. `None`
    /// where the refusal channel's answer does not map onto something a player can act on —
    /// which is the whole point of returning an `Option`: an unmapped refusal produces no
    /// marker at all rather than a marker that says the wrong thing.
    pub(crate) fn from_fail(reason: FailReason) -> Option<Self> {
        match reason {
            FailReason::Immune => Some(Self::Immune),
            FailReason::LevelFloor => Some(Self::BelowFloor),
            // Only ever the TARGET's own digivolution cards — the placement sites that used to
            // share this variant say `NothingToPlace` instead, because "the hand it would take a
            // card from is empty" is not "this Digimon has no digivolution cards".
            FailReason::NothingToActOn => Some(Self::NothingToPeel),
            // `PaidForNothing` has no case here on purpose: it is not an op's refusal but the
            // shape of a whole resolution, so it rides its own channel ([`crate::NoteKind`]).
            // Deliberately unmapped. `Gone`/`Malformed`/`NoContext` describe the run, not the
            // player's choice; `Prohibited`/`PlayerLocked`/`NotEligible`/`NoChange`/`Prevented`/
            // `NothingToPlace` each need player-facing wording that no card face has been checked
            // against yet. Adding one here without that check is how a coined term ships.
            FailReason::Prohibited
            | FailReason::Prevented
            | FailReason::PlayerLocked
            | FailReason::Gone
            | FailReason::NothingToPlace
            | FailReason::NoChange
            | FailReason::NotEligible
            | FailReason::NoContext
            | FailReason::Malformed => None,
        }
    }
}

/// One card a reveal turned face up, as the dialog has to draw it.
///
/// This replaced two position-aligned arrays (`revealed` + `revealed_eligible`). Two
/// arrays already needed the reader to trust that entry N of one described entry N of the other;
/// the three things the dialog was still unable to say — which copy is which, why a card is
/// greyed out, and why a Lv.5 card is being offered for a Lv.6 slot — would each have added
/// another. One entry per card says all of it and cannot fall out of step with itself.
///
/// Every field is display-only. The engine stamps them as it pauses and never reads them back:
/// strip the whole list and the game replays bit-for-bit identically.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevealedView {
    /// Stable position in the original revealed batch, including consumed slots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordinal: Option<usize>,
    /// The card, for the art and the name.
    pub card: CardId,
    /// Which slot of the pick's `options` this card is, or `None` when the pick was not offered
    /// it. This is what the UI needs to put one ordinal on BOTH rows — the reveal row and the
    /// picker below it — so that two copies of the same card can be told apart in the row the
    /// player actually clicks. Matching by card number cannot do that (BT19-017 turns up two
    /// identical Digimon and offers one), which is what the previous shape got wrong.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_index: Option<usize>,
    /// An earlier pick in this same effect already took this card. The engine knows this as a
    /// fact — the position was the answer to a previous question — where "does not qualify" is
    /// only an inference from its absence, and a wrong one: in BT19-017's second pick the copy
    /// the player just took qualifies perfectly well.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taken: bool,
    /// This question tested the reveal against a filter, and this card did not pass.
    ///
    /// NOT a synonym for "has no `option_index`". A grouped pick offers every revealed card as a
    /// tile — each one HAS an option slot — while the groups underneath are where the filtering
    /// actually happened; and a question the reveal merely explains tested nothing at
    /// all, so calling any of its tiles unqualified would state a test that never ran. Only the
    /// asking side knows which of the two it is, so it says so: [`crate::Ctx`] splits its reveal
    /// entry points by whether a filter ran, and the answer arrives here already decided.
    ///
    /// Negative naming is deliberate: the common case is "available", so the default (false) is
    /// the safe end AND the one that stays off the wire.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unavailable: bool,
    /// reveal-scoped extra level (BT17-068 Mephistomon is Lv.5 and also Lv.6 while revealed,
    /// Q2826). Sent as the FACT, never as a finished sentence: the four-language wording is the
    /// UI's job, and the card face's own words are the only permitted source for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub also_level: Option<u8>,
    /// reveal-scoped extra name (BT15-060 Omekamon answers to [Omnimon] here and nowhere
    /// else, Q2543). Same contract as [`Self::also_level`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_named: Vec<String>,
}

pub(crate) fn reveal_order_views(cards: &[(usize, CardId)]) -> Vec<RevealedView> {
    cards
        .iter()
        .enumerate()
        .map(|(i, (offset, card))| RevealedView {
            ordinal: Some(offset + 1),
            card: card.clone(),
            option_index: Some(i),
            taken: false,
            unavailable: false,
            also_level: None,
            also_named: vec![],
        })
        .collect()
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingSkip {
    pub active: bool,
    pub can_skip: bool,
    /// Picker indices with a proven no-effect result that can resolve without selecting the row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ineffective_options: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrivateInspection {
    pub zone: CardZone,
    pub cards: Vec<RevealedView>,
}

/// Why the last submitted answer was rejected; presentation only, not a saved answer.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnswerRejection {
    CannotCompletePayment,
}

/// See [`Decision::prompt`]. Built from the asking effect's [`Ctx`] (source card +
/// timing) plus a per-pick [`PickIntent`]; engine-system decisions (block / mulligan)
/// use [`DecisionPrompt::system`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecisionPrompt {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing_label: Option<PromptText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_ref: Option<EffectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause_effect_ref: Option<EffectRef>,
    /// The engine's explicit route for cards left after this reveal selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reveal_rest: Option<RevealRemainder>,
    /// The card whose effect is asking (the top of the effect's instance at pause time).
    /// `None` for engine-system decisions with no card source.
    pub source: Option<CardId>,
    /// The timing that triggered the asking effect, when it maps to a known label.
    pub timing: Option<EffectTiming>,
    /// What this particular pick is for (display only).
    pub intent: PickIntent,
    /// Display only: choosing a Counter here spends this attack's one counter opportunity.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub counter_window: bool,
    /// For a block decision: who is attacking what (display only — drives the indicator
    /// line). `None` for every other prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack: Option<AttackContext>,
    /// When the asking effect is an INHERITED (digivolution-source) effect, the source card
    /// it is printed on (e.g. an attacker shows its own top card as `source`, but a
    /// `<Garurumon>` underneath is the `inherited_from`). `None` for a top/printed effect.
    /// Display only — lets the UI show "this Digimon's effect, inherited from X".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited_from: Option<CardId>,
    /// Borrowed printed Top box. `source` remains the acting card; quote this donor's
    /// printed effect, never its inherited effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoked_from: Option<CardId>,
    /// §4-3-5: `inherited_from` is a LINK CARD, not a digivolution source — a `[Link Effect]`
    /// comes from a card plugged in sideways, never placed under the Digimon. The UI must not
    /// call it a digivolution source, and must quote the link card's PRINTED effect (which holds
    /// the `[Link Effect]` box; the inherited box never does).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub link: bool,
    /// What THIS pick is for — a card-specific [`PromptText`] (4 languages, authored in the card),
    /// so a multi-pick effect tells the player which step each pause is and exactly what to choose.
    /// `None` ⇒ the generic intent label suffices. Display only — never affects legality/replay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<PromptText>,
    /// The FIELD instance whose effect raised this pick — so the UI can point at the EXACT Digimon
    /// firing when several copies of the same card are on the board (3× ST22-07 all firing at the
    /// start of Main would otherwise show identical, indistinguishable prompts). `None` for an
    /// off-field source (a card with no live instance) or an engine-system decision. Display only —
    /// the engine NEVER reads it back; strip it and the game replays bit-for-bit identically.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_iid: Option<Iid>,
    /// A protection keyword's actual payment holder and candidate recipients; display only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prevention: Option<PreventionContext>,
    /// The card whose RESOLVING EFFECT made this decision happen, when that effect
    /// is controlled by someone other than the chooser — the true "caused by" (a ＜Guard＞
    /// yes/no names the opponent card whose deletion op it interrupts; your own triggers name
    /// nothing). Stamped by the engine as the pause unwinds through the effect-application
    /// frames ([`crate::sim`] `apply_sequence`), never guessed from event order. Display only.
    ///
    /// Widened this for one case: a pause unwinding out of `delete` names the deleting
    /// effect even when it is the chooser's OWN, because a paid prevent gate is asked of the
    /// dying Digimon's controller and "what is killing it" is the whole question — a self-inflicted
    /// cost is exactly as worth naming as an opponent's removal. `cause_owner` says whose it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<CardId>,
    /// The borrowed printed box used by `cause`; the causing actor is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause_invoked_from: Option<CardId>,
    /// Which player's card `cause` is — the causing effect's controller (for a
    /// GRANTED box, the GRANTER recorded at grant time: the run's controller is the
    /// recipient, so a cross-side curse would otherwise be attributed to the cursed side).
    /// Lets the UI say "your 〈X〉" vs "the opponent's 〈X〉". `None` = side unknown (old
    /// wire/replay data, or a granted box whose grant predates the granter record) — the
    /// UI then falls back to its legacy wording. Display only, like every `cause_*` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause_owner: Option<Pid>,
    /// When the pause happened inside §17-1-3-1 rule processing rather than inside an
    /// effect, the cause is not one effect that ran — it is every card whose DP reduction left
    /// the Digimon at 0. All of them are listed: naming only the one that happened to cross the
    /// line would be a guess dressed as an explanation. `cause` above holds the single card when
    /// there IS only one, so the dialog can still quote its box; with several it stays empty and
    /// the UI summarises this list. Display only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cause_cards: Vec<CardId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dp_explanations: Vec<DpExplanation>,
    /// The causing box's timing — stamped with `cause` so the UI can quote the
    /// exact printed box of the causing card. The engine must carry this: a mid-effect pause
    /// delivers NO events, so the frontend cannot recover the timing by correlating the
    /// batch's `EffectActivated`s (it used to guess exactly that way, and showed a bare card
    /// name whenever the pause preceded the emit). Display only, like every `cause_*` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause_timing: Option<EffectTiming>,
    /// The causing box was GRANTED by `cause`'s effect — quote the donor's printed
    /// effect (which contains the granted text), not a box of its own timing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cause_granted: bool,
    /// The causing box is an INHERITED one printed on `cause` — quote `cause`'s
    /// inherited box, not its printed effect.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cause_inherited: bool,
    /// §4-3-5: the causing box is a `[Link Effect]` and `cause` is the LINK CARD it is printed on
    /// — quote that card's PRINTED effect WHOLE. Not a variant of `cause_inherited`: a link card
    /// is plugged in sideways, never placed under the Digimon, and its inherited box never holds
    /// that text, so the inherited branch shows the player nothing. Whole rather than
    /// timing-cropped because BT24-036/057 print an `[On Deletion]` in the printed box AND in
    /// the link box — cropping by timing quotes whichever comes first, which is the other effect.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cause_link: bool,
    /// Every card this reveal turned face up, in reveal order (entry 0 = deck top),
    /// each entry carrying everything the dialog needs to describe it. The pick's `options` hold
    /// only the ones that qualify, so without this the player is asked to "choose from the revealed
    /// cards" while seeing only the eligible ones — no way to tell whether the effect turned up one
    /// card or five, or what they are giving up. §3-1-2 makes revealed cards public, so this leaks
    /// nothing. Display only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revealed: Vec<RevealedView>,
    /// Chooser-only presentation of a legally authorized private inspection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inspection: Option<PrivateInspection>,
    /// Display projection; backend scope, never this DTO, authorizes a decline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_skip: Option<PendingSkip>,
    /// Lowest-cost index when the offered requirements differ only in ordinary payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_cost_option: Option<usize>,
    /// For a YesNo question, this answer is proven unable to complete the declared payment.
    /// Display projection only; backend prefix validation remains authoritative.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable_bool_answer: Option<bool>,
    /// These source options are placed top-to-bottom in their selection order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selection_order: Vec<usize>,
    /// Source-cost options that cannot be trashed; still visible for inspection.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub untrashable_options: Vec<usize>,
    /// The last submission could not complete this declaration. Cleared on the next replay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_rejection: Option<AnswerRejection>,
    /// The deletion this decision is about, and how it was caused. A paid prevent
    /// gate (＜Evade＞/＜Barrier＞/＜Armor Purge＞/＜Scapegoat＞/＜Fragment＞) asks the player to
    /// spend real resources, but the keywords have no printed text — without this the window
    /// cannot say WHAT is being prevented, and "is it worth two digivolution cards?" is
    /// unanswerable. Stamped as the pause unwinds out of `delete()`, where the cause is
    /// authoritative; `cause`/`cause_cards` name the card(s) behind it. Display only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause_deletion: Option<Cause>,
    /// The display-only consequences of the possible answers (see [`ChoiceWarning`]).
    ///
    /// Two producers, one list. The engine stamps what only the asking site knows as it pauses
    /// the §11-3 counter window's and the §15-4-3 picker's inert options, and
    /// futile prevents (a §17 DpZero prevent whose payment cannot lift DP above 0, so the rule
    /// check re-deletes right after; folded that flag in here, menu and single-gate
    /// alike, so a player never meets two different marks meaning the same thing). The delivery
    /// layer then APPENDS `Engine::probe_choice_warnings`, which is a dry run and cannot be
    /// computed here. Display only, like every prompt field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<ChoiceWarning>,
    /// Current material availability for visible play candidates, keyed by card and source zone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assembly_notes: Vec<(CardId, CardZone, PromptText)>,
}

/// Public field references captured before a protection keyword's sacrifice.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreventionContext {
    pub payer: CardRef,
    pub targets: Vec<CardRef>,
    /// Decoy protects one; Guard protects every eligible recipient.
    #[serde(default)]
    pub choose_one: bool,
}

impl DecisionPrompt {
    /// Display-only origin, shared by Ctx questions and decisions raised while applying an Op.
    pub(crate) fn effect(
        source: Option<CardId>,
        timing: Option<EffectTiming>,
        source_iid: Option<Iid>,
        printed_on: Option<crate::ctx::PrintedOn>,
        intent: PickIntent,
        label: Option<PromptText>,
    ) -> Self {
        let mut prompt = Self::system(intent);
        prompt.source = source;
        prompt.timing = timing;
        prompt.source_iid = source_iid;
        prompt.inherited_from = printed_on
            .as_ref()
            .filter(|p| !p.invoked)
            .map(|p| p.card.clone());
        prompt.invoked_from = printed_on
            .as_ref()
            .filter(|p| p.invoked)
            .map(|p| p.card.clone());
        prompt.link = printed_on.as_ref().is_some_and(|p| p.link);
        prompt.label = label;
        prompt
    }

    /// Build the private display from the capability's already-read cards and eligible positions.
    /// No caller may infer authorization or answer validity from this display object.
    pub(crate) fn with_inspection(
        mut self,
        zone: CardZone,
        cards: &[CardId],
        eligible: Option<&[usize]>,
    ) -> Self {
        self.inspection = Some(PrivateInspection {
            zone,
            cards: cards
                .iter()
                .enumerate()
                .map(|(index, card)| RevealedView {
                    ordinal: Some(index + 1),
                    card: card.clone(),
                    option_index: eligible
                        .and_then(|positions| positions.iter().position(|&p| p == index)),
                    taken: false,
                    unavailable: eligible.is_some_and(|positions| !positions.contains(&index)),
                    also_level: None,
                    also_named: Vec::new(),
                })
                .collect(),
        });
        self
    }

    /// A prompt for an engine-system decision with no card source (block / mulligan /
    /// rule choice).
    pub fn system(intent: PickIntent) -> Self {
        DecisionPrompt {
            processing_label: None,
            effect_ref: None,
            cause_effect_ref: None,
            reveal_rest: None,
            source: None,
            timing: None,
            intent,
            counter_window: false,
            attack: None,
            inherited_from: None,
            invoked_from: None,
            link: false,
            label: None,
            source_iid: None,
            prevention: None,
            cause: None,
            cause_invoked_from: None,
            cause_owner: None,
            cause_cards: Vec::new(),
            dp_explanations: Vec::new(),
            cause_timing: None,
            cause_granted: false,
            cause_inherited: false,
            cause_link: false,
            revealed: Vec::new(),
            inspection: None,
            pending_skip: None,
            minimum_cost_option: None,
            unavailable_bool_answer: None,
            selection_order: Vec::new(),
            untrashable_options: Vec::new(),
            answer_rejection: None,
            cause_deletion: None,
            warnings: Vec::new(),
            assembly_notes: Vec::new(),
        }
    }

    /// NEW-4: an engine-driven decision that still carries a card `source` +
    /// `label` — for the one-shot ＜Digisorption＞ window (whose BT3-103 source is off the field by
    /// poll time, so the prompt source/label ride the window, not a live instance).
    pub fn system_labeled(intent: PickIntent, source: CardId, label: PromptText) -> Self {
        DecisionPrompt {
            processing_label: None,
            effect_ref: None,
            cause_effect_ref: None,
            reveal_rest: None,
            source: Some(source),
            timing: None,
            intent,
            counter_window: false,
            attack: None,
            inherited_from: None,
            invoked_from: None,
            link: false,
            label: Some(label),
            source_iid: None,
            prevention: None,
            cause: None,
            cause_invoked_from: None,
            cause_owner: None,
            cause_cards: Vec::new(),
            dp_explanations: Vec::new(),
            cause_timing: None,
            cause_granted: false,
            cause_inherited: false,
            cause_link: false,
            revealed: Vec::new(),
            inspection: None,
            pending_skip: None,
            minimum_cost_option: None,
            unavailable_bool_answer: None,
            selection_order: Vec::new(),
            untrashable_options: Vec::new(),
            answer_rejection: None,
            cause_deletion: None,
            warnings: Vec::new(),
            assembly_notes: Vec::new(),
        }
    }

    /// An engine-system decision with a `label` but NO single card `source`
    /// (the Counter pick offers SEVERAL cards — its own options are the cards; the label just
    /// frames the question "activate a Counter?").
    pub fn system_with_label(intent: PickIntent, label: PromptText) -> Self {
        DecisionPrompt {
            processing_label: None,
            effect_ref: None,
            cause_effect_ref: None,
            reveal_rest: None,
            source: None,
            timing: None,
            intent,
            counter_window: false,
            attack: None,
            inherited_from: None,
            invoked_from: None,
            link: false,
            label: Some(label),
            source_iid: None,
            prevention: None,
            cause: None,
            cause_invoked_from: None,
            cause_owner: None,
            cause_cards: Vec::new(),
            dp_explanations: Vec::new(),
            cause_timing: None,
            cause_granted: false,
            cause_inherited: false,
            cause_link: false,
            revealed: Vec::new(),
            inspection: None,
            pending_skip: None,
            minimum_cost_option: None,
            unavailable_bool_answer: None,
            selection_order: Vec::new(),
            untrashable_options: Vec::new(),
            answer_rejection: None,
            cause_deletion: None,
            warnings: Vec::new(),
            assembly_notes: Vec::new(),
        }
    }

    /// A block decision's prompt, carrying the attack context for the indicator line.
    pub fn block(attacker: Iid, target: AttackTarget) -> Self {
        DecisionPrompt {
            processing_label: None,
            effect_ref: None,
            cause_effect_ref: None,
            reveal_rest: None,
            source: None,
            timing: None,
            intent: PickIntent::Block,
            counter_window: false,
            attack: Some(AttackContext {
                attacker,
                target,
                attacker_card: None,
                target_card: None,
                security_battle: None,
                security_battle_dp: None,
                original_target: None,
                original_target_card: None,
            }),
            inherited_from: None,
            invoked_from: None,
            link: false,
            label: None,
            source_iid: None,
            prevention: None,
            cause: None,
            cause_invoked_from: None,
            cause_owner: None,
            cause_cards: Vec::new(),
            dp_explanations: Vec::new(),
            cause_timing: None,
            cause_granted: false,
            cause_inherited: false,
            cause_link: false,
            revealed: Vec::new(),
            inspection: None,
            pending_skip: None,
            minimum_cost_option: None,
            unavailable_bool_answer: None,
            selection_order: Vec::new(),
            untrashable_options: Vec::new(),
            answer_rejection: None,
            cause_deletion: None,
            warnings: Vec::new(),
            assembly_notes: Vec::new(),
        }
    }

    /// A block decision that ALSO carries a `label` + `source` card (the
    /// ＜Blocker＞ keyword step), so the prompt reads "block with a ＜Blocker＞?" — not a bare
    /// "choose one" — on top of the attacker→target indicator line.
    pub fn block_labeled(
        attacker: Iid,
        target: AttackTarget,
        source: CardId,
        label: PromptText,
    ) -> Self {
        DecisionPrompt {
            processing_label: None,
            effect_ref: None,
            cause_effect_ref: None,
            reveal_rest: None,
            source: Some(source),
            timing: None,
            intent: PickIntent::Block,
            counter_window: false,
            attack: Some(AttackContext {
                attacker,
                target,
                attacker_card: None,
                target_card: None,
                security_battle: None,
                security_battle_dp: None,
                original_target: None,
                original_target_card: None,
            }),
            inherited_from: None,
            invoked_from: None,
            link: false,
            label: Some(label),
            source_iid: None,
            prevention: None,
            cause: None,
            cause_invoked_from: None,
            cause_owner: None,
            cause_cards: Vec::new(),
            dp_explanations: Vec::new(),
            cause_timing: None,
            cause_granted: false,
            cause_inherited: false,
            cause_link: false,
            revealed: Vec::new(),
            inspection: None,
            pending_skip: None,
            minimum_cost_option: None,
            unavailable_bool_answer: None,
            selection_order: Vec::new(),
            untrashable_options: Vec::new(),
            answer_rejection: None,
            cause_deletion: None,
            warnings: Vec::new(),
            assembly_notes: Vec::new(),
        }
    }
}

/// The **category** of a pending pick, for the UI to phrase the question (localized).
/// This is derived from WHICH pick primitive / engine-system decision raised it — it is
/// NOT a per-card label: the substantive "what for" comes from the source card's printed
/// effect text shown alongside (so a "delete a Digimon" effect reads its own text, not a
/// `Delete` tag here). Hence the small, shape-/system-level set below. NEVER affects which
/// options are legal or how an answer is matched.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum PickIntent {
    /// Generic "choose a target/card" — every field/card pick an effect puts to its OWN
    /// controller (the player reads the effect text for the verb). Cross-seat picks carry
    /// [`Self::AnswerOpponentEffect`] instead.
    #[default]
    Choose,
    /// The ACTIVATION gate (`Ctx::activation_gate`): the yes/no that decides whether the effect
    /// activates at all, so "no" means nothing of it happens. The only yes/no titled this way.
    MayActivate,
    /// An optional processing (§15-9-2) of an effect that IS activated — every yes/no that is not
    /// an activation gate, the run's first question included. §15-1-6: selecting the processing to
    /// execute activates the effect, and §15-4-1-1/-1-2 (Q2620) keep it activated whatever the
    /// answer, so "no" skips this one processing and the rest of the effect still resolves.
    /// Titling it "activate this effect?" would promise a switch the answer does not have.
    ///
    /// Which primitive asked settles this, NOT where the answer cursor sits: a mandatory `[On
    /// Play]` can open with a `pick_yesno` (EX10-054 "suspend 2 of your Digimon?" — declining
    /// skips the suspend and the `Then` half runs regardless), and a cursor test would call that
    /// an activation decision.
    OptionalStep,
    /// ANY pick put to the player who is NOT the effect's controller — a yes/no ("your opponent
    /// may trash their top security card"), a target ("your opponent may delete 1 of THEIR Digimon
    /// or Tamers"), a search, a number, a mode. Stamped by `Ctx::need` from the one fact that
    /// settles it (`chooser != controller`), not from which pick primitive asked.
    ///
    /// The other intents are all written from the controller's side of the table, and read wrong
    /// from the other side: a yes/no title promises a switch the answer does not have (the effect
    /// resolves either way; the chooser only picks which half lands on them), and
    /// [`Self::Choose`]'s "choose a target" promises a beneficiary while the window lists the
    /// answering player's own cards to lose.
    AnswerOpponentEffect,
    /// Search a non-field zone for a card (the tutor primitive `pick_zone_cards`).
    Search(CardZone),
    /// Declare a number (`pick_number` — `<De-Digivolve x>`, "reduce by up to X"). WHICH end of
    /// the range serves the declarer is [`DecisionKind::ChooseNumber`]'s `sense`, not this tag.
    DeclareNumber,
    /// The §16-12 declaration; clients may record an automatic maximum answer.
    DeDigivolve,
    /// Choose one of several modes ("Choose one — …", `pick_mode`).
    ModeChoice,
    /// Choose which qualifying digivolve line's COST to pay (§8-1-2-1, several lines at
    /// distinct costs) — the options are the costs themselves.
    DigivolveCost,
    /// Declare a blocker (§12) — an engine-system optional choice.
    Block,
    /// Keep or redraw the opening hand (§5-2 mulligan) — an engine-system decision.
    Mulligan,
    /// §4-20 ＜Arts Digivolve＞: pick the field Digimon to digivolve into the just-used
    /// DUAL card — the dialog titles itself with the keyword, not a generic "choose".
    ArtsDigivolve,
    /// The per-turn breeding-phase choice (hatch / move / nothing) — an engine-system
    /// decision the UI renders as its own inline panel. A dedicated variant (not a bare
    /// `ModeChoice`) so [`Decision::is_explained`] can admit exactly this decision without
    /// admitting unexplained mode picks in general.
    Breeding,
}

/// What the MAGNITUDE of a declared number means for the player declaring it — the one
/// thing an automated answerer needs that `min`/`max` cannot say. Authored at the asking site
/// (`Ctx::pick_number*` / `Sim::choose_number_labeled` take it as an argument), because only the
/// effect knows which way is good; it rides on [`DecisionKind::ChooseNumber`] next to the bounds
/// it describes, the way a [`ReactionOption`]'s display fields ride on the reaction menu.
///
/// It is a HINT for a brain choosing a number, never a legality claim: every value in
/// `[min, max]` stays legal whatever the sense says.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum NumberSense {
    /// The number is spent ON THE OPPONENT and costs the declarer nothing, so more is strictly
    /// better: the §16-12 ＜De-Digivolve x＞ declaration (how many of the opponent's digivolution
    /// cards come off).
    AgainstOpponent,
    /// The number is paid out of the declarer's OWN resources and nothing in this effect scales
    /// with it — an optional "trash up to N from the top of YOUR deck" mill. Less is the safe
    /// answer.
    SelfCost,
    /// Neither end dominates: the number is a cost that BUYS a proportional benefit
    /// (＜Digi-Burst up to 4＞'s trash → −3000 DP per card, "pay up to 5 memory" → +1000 DP each,
    /// "trash security" → memory / cost reduction). A brain that cannot evaluate the trade must
    /// stay at the conservative end rather than guess — which is why this is the `Default`, and
    /// what an unknown/legacy sense degrades to.
    #[default]
    Tradeoff,
    /// The number is not a magnitude at all but an INDEX naming which card (BT24-018's "trash any
    /// 1 of your opponent's security cards" = the position from the top). No end is better or
    /// worse; enumerating min/max is meaningless rather than merely uninformed.
    Position,
}

/// A card-specific, ALREADY-LOCALIZED pick prompt — the four UI languages authored right in the
/// card file (whole-card ownership). EVERY pausing pick / yes-no tags itself with one via the
/// `_prompt` pick variants, so the player always sees which effect/step a pause is and exactly what
/// to choose. The engine carries all four strings; the api forwards them as-is (no extra server
/// layer) and the UI just reads the active language's field — NOT i18n. `Cow<'static, str>` so a
/// card can build one as a `static`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptText {
    pub en: Cow<'static, str>,
    pub ja: Cow<'static, str>,
    pub zh_hant: Cow<'static, str>,
    pub zh_hans: Cow<'static, str>,
}

impl PromptText {
    /// Author a prompt from the four language strings (const so a card can hold a `static`).
    pub const fn new(
        en: &'static str,
        ja: &'static str,
        zh_hant: &'static str,
        zh_hans: &'static str,
    ) -> Self {
        PromptText {
            en: Cow::Borrowed(en),
            ja: Cow::Borrowed(ja),
            zh_hant: Cow::Borrowed(zh_hant),
            zh_hans: Cow::Borrowed(zh_hans),
        }
    }

    /// The four language strings BUILT at runtime — for an engine-fixed label whose wording
    /// depends on data (a ＜Partition＞ slot's colour and level), where a `static` cannot say it.
    pub fn owned(en: String, ja: String, zh_hant: String, zh_hans: String) -> Self {
        PromptText {
            en: Cow::Owned(en),
            ja: Cow::Owned(ja),
            zh_hant: Cow::Owned(zh_hant),
            zh_hans: Cow::Owned(zh_hans),
        }
    }

    /// A language-neutral label (the same string in every field) — for engine-system mode
    /// labels that are SLUGS the frontend localizes by key (`nothing`/`hatch`/`decline`…)
    /// or bare numbers, never card-authored display text.
    pub fn uniform(s: impl Into<String>) -> Self {
        let s: String = s.into();
        PromptText {
            en: Cow::Owned(s.clone()),
            ja: Cow::Owned(s.clone()),
            zh_hant: Cow::Owned(s.clone()),
            zh_hans: Cow::Owned(s),
        }
    }
}

/// A coarse timing label for [`DecisionPrompt`] / [`ClientEvent::EffectActivated`],
/// derived from the triggering [`When`]. Best-effort — timings without a distinct
/// label resolve to `None`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum EffectTiming {
    OnPlay,
    OnDigivolve,
    WhenAttacking,
    OnDeletion,
    Security,
    Main,
    /// §11-3 `[Counter]` — split from `Main` so a counter-window activation reads as one
    /// in the log/feed (its own tag + the card's `[Counter]` box).
    Counter,
    /// A would-X replacement that was ACCEPTED (＜Guard＞-style "prevent by paying …",
    /// prevent-deletion responders). No printed box tag — the log line carries the tag only.
    Prevent,
    /// An `[All Turns]` observer box (the would-leave/would-be-deleted SELF observer
    /// family — reacts to a leave, never prevents it). Coarse: a rare observer printed under a
    /// narrower header ([Your Turn]…) still tags AllTurns; its box crop then misses and the UI
    /// falls back to the full printed text.
    AllTurns,
    /// `[Start of Your Turn]` (`When::StartOf(Unsuspend)`).
    StartOfYourTurn,
    /// `[Start of Your Main Phase]` (`When::StartOf(Main)`).
    StartOfYourMain,
    /// `[Start of Opponent's Turn]`.
    StartOfOpponentTurn,
    /// `[Start of Opponent's Main Phase]`.
    StartOfOpponentMain,
    /// `[End of Your Turn]` (also crops an `[End of All Turns]` box).
    EndOfYourTurn,
    /// `[End of Opponent's Turn]` (also crops an `[End of All Turns]` box).
    EndOfOpponentTurn,
    /// (triage): `[End of Attack]` — the standalone attack-window box.
    EndOfAttack,
}

impl EffectTiming {
    /// Resolve only printed multi-timing headers; observers retain their own label.
    pub(crate) fn trigger_when(registered: When, event: &crate::Event) -> When {
        let actual = event.matches();
        if matches!(
            registered,
            When::OnPlayOrDigivolving
                | When::WhenPlayedDigivolvingOrAttacking
                | When::WhenDigivolvingOrAttacking
                | When::WhenPlayedOrAttacking
                | When::EndOfAttackOrEndOfOpponentTurn
                | When::WhenDigivolvingOrEndOfAttack
        ) && registered.responds_to(actual)
        {
            actual
        } else {
            registered
        }
    }

    /// Map a [`When`] to a coarse UI timing. `None` for timings with no distinct label
    /// (the prompt then just names the source card).
    pub(crate) fn from_when(when: When) -> Option<Self> {
        Some(match when {
            When::OnPlay => Self::OnPlay,
            When::WhenDigivolving => Self::OnDigivolve,
            When::WhenAttacking => Self::WhenAttacking,
            // Registration-only fallback when no matching trigger event is available.
            When::WhenPlayedOrYouDigivolve
            | When::OnPlayOrDigivolving
            | When::WhenPlayedDigivolvingOrAttacking
            | When::WhenPlayedOrAttacking
            | When::WhenPlayedOrOptionPlacedInBattle => Self::OnPlay,
            When::WhenDigivolvingOrAttacking => Self::OnDigivolve,
            When::OnDeletion | When::OnAnyDeletion => Self::OnDeletion,
            // BUG 7: a `[Security] at the end of the battle` effect (`When::SecurityEndOfBattle`,
            // BT6-056/111) is still a §13 security-check effect — surface it with the Security
            // timing, not `None`.
            When::Security | When::SecurityEndOfBattle => Self::Security,
            When::Main => Self::Main,
            When::Counter => Self::Counter,
            // Printed All Turns observers keep that timing rather than a prevention label.
            When::WouldBeDeletedSelf | When::WouldLeaveSelf | When::AnyLeftBattle => Self::AllTurns,
            // The turn/phase-boundary boxes.
            When::StartOf(crate::Phase::Unsuspend) => Self::StartOfYourTurn,
            When::StartOf(crate::Phase::Main) => Self::StartOfYourMain,
            When::StartOfOpponentTurn => Self::StartOfOpponentTurn,
            When::StartOfOpponentMainPhase => Self::StartOfOpponentMain,
            When::EndOfTurn => Self::EndOfYourTurn,
            When::EndOfAttack => Self::EndOfAttack,
            When::EndOfOpponentTurn | When::EndOfAttackOrEndOfOpponentTurn => {
                Self::EndOfOpponentTurn
            }
            // The prevent-capable family: their in-flight decision prompts tag as a prevent
            // window. The accepted-prevent LOG event itself doesn't route through here
            // (`push_prevent_activated` sets the timing explicitly).
            When::WouldBeDeleted | When::WouldLeave | When::WouldLeaveBoard => Self::Prevent,
            _ => return None,
        })
    }
}

/// Engine-owned group headings with translations in every supported locale.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum GroupKey {
    DnaTarget,
    DnaMaterials,
}

impl GroupKey {
    pub const ALL: [Self; 2] = [Self::DnaTarget, Self::DnaMaterials];
}

/// What a [`PickGroup`]'s heading SAYS — one column, two meanings, told apart by the compiler.
///
/// A slug the UI looks up and text the UI prints used to share one `String` field, and the UI
/// could only guess which it held: it localized `play.group.<slug>` and fell back to printing the
/// raw value, so a DigiXros material heading reached the player as the comparison string itself.
/// With the two spelled out, printing a key is not a thing this type can express.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum GroupLabel<T = PromptText> {
    /// A front-end i18n key (`play.group.<key>`) — the engine-fixed and per-card group slugs.
    Key(GroupKey),
    /// Text the engine already wrote in all four languages, read the way every [`PromptText`]
    /// is: the active language's field, no i18n.
    Text(T),
}

/// A visible field source. `position` is a bottom-first pile slot; absent for the top card.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: Serialize",
    deserialize = "I::Instance: Deserialize<'de>"
))]
pub struct PickLocationData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub position: Option<usize>,
}

pub type PickLocation = PickLocationData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> PickLocationData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<PickLocationData<J>, M::Error> {
        let Self { iid, position } = self;
        Ok(PickLocationData {
            iid: mapper.instance(iid)?,
            position,
        })
    }
}

#[cfg(test)]
mod pick_location_reference_tests {
    use super::*;
    use crate::internals::reference::{ExposeReferences, LowerReferences};

    #[test]
    fn location_keeps_its_slot_and_rejects_a_foreign_game() {
        let game = crate::Game::new();
        let location = crate::PickLocationData {
            iid: 50,
            position: Some(2),
        };
        let wire = serde_json::to_string(&location).unwrap();
        assert_eq!(wire, r#"{"iid":50,"position":2}"#);
        let projected = location
            .map_references(&mut ExposeReferences::new(&game))
            .unwrap();
        assert_eq!(format!("{:?}", projected.iid), "InstanceRef(..)");
        assert_eq!(projected.position, Some(2));
        let restored: PickLocation = projected
            .clone()
            .map_references(&mut LowerReferences::new(&game))
            .unwrap();
        assert_eq!(serde_json::to_string(&restored).unwrap(), wire);
        assert!(
            projected
                .map_references(&mut LowerReferences::new(&crate::Game::new()))
                .is_err()
        );
    }
}

/// One independent count-constrained requirement within a [`DecisionKind::ChooseGrouped`]: pick
/// `min..=max` of the option indices listed in `eligible`. Groups MAY overlap (one card listed
/// by two requirements) — `valid_grouped` then enforces assignment semantics, each chosen card
/// filling exactly one group. `label` is display only, either half of [`GroupLabel`]. The
/// predicate that produced `eligible` lives in the card's Rust, never on the wire — so a new
/// "what's eligible" condition never changes this type.
///
/// No stored decision has to migrate when this field changes shape: a paused match keeps its
/// `Continuation` (board + action + answers) and re-derives the pause by replaying it, so the
/// running engine always builds the `Decision` with its own fields.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PickGroup<T = PromptText> {
    pub label: GroupLabel<T>,
    pub eligible: Vec<usize>,
    pub min: u8,
    pub max: u8,
}

/// A total selection cap for one source zone, independent of group assignment.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PickZoneLimit {
    pub zone: CardZone,
    pub max: usize,
}

impl PickZoneLimit {
    /// Validate the complete proposed selection, including replacements within a group.
    pub fn accepts(&self, indices: &[usize], zones: &[CardZone]) -> bool {
        indices
            .iter()
            .filter(|&&i| zones.get(i) == Some(&self.zone))
            .count()
            <= self.max
    }
}

/// One role of a [`DecisionKind::ChooseRevealedRoles`] window — ONE of the questions
/// the effect used to ask serially over the same reveal, keeping its own authored label (the
/// role's ACTION: "add up to 2 … to your hand" / "play 1 …") and its own count constraints.
/// `groups` mirrors [`DecisionKind::ChooseGrouped`]: a role's question may itself have several
/// requirement groups, and the single-requirement "flat" reveals are a one-group role — 30 of
/// the 101 mergeable effects are that shape, so the type expresses both without a special case.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevealRole {
    /// The role's own question text (card-authored, 4 languages) — what taking a card here DOES.
    pub label: PromptText,
    pub groups: Vec<PickGroup>,
}

/// One pending triggered effect offered by a [`DecisionKind::ChoosePendingEffect`]
/// picker — display-only (the answer is the option's INDEX; the engine re-derives the queue
/// entry from its own state, never from this view). Mirrors the `run_effect` display naming:
/// `card` is the acting instance's current face (or the effect's own card when off-field),
/// `inherited_from` names the under-card an inherited box is printed on, `granted` flags an
/// installed/donated box (the UI quotes the donor's printed text).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingEffectView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing_label: Option<PromptText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_ref: Option<EffectRef>,
    pub card: CardId,
    /// Current visible position, never a persistent identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_position: Option<PromptText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iid: Option<Iid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<EffectTiming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited_from: Option<CardId>,
    /// §4-3-5: `inherited_from` is a LINK CARD, not a digivolution source — a `[Link Effect]`
    /// comes from a card plugged in sideways, never placed under the Digimon. The UI must not
    /// call it a digivolution source, and must quote the link card's PRINTED effect (which holds
    /// the `[Link Effect]` box; the inherited box never does).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub link: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub granted: bool,
    /// For a granted box, the player whose effect installed it (from
    /// [`crate::Installed::granter`]) — the UI tints a hostile grant (a curse from the
    /// opponent) differently from the player's own buffs. Display only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granter: Option<Pid>,
    /// Round 2 (Q6866/Q6815): for an engine-fixed §16 keyword pending riding the
    /// deletion's §15-4-3 batch (＜Fortitude＞ §16-27 / ＜Ascension＞ §16-43), the FE keyword
    /// identifier ("Fortitude" / "Ascension" — the `play.kw.*` strings, the
    /// [`ReactionLabel::Keyword`] convention). `None` for an ordinary effect-box pending.
    /// Display only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
}

/// (§15-8-5-4): one activatable reaction offered by a
/// [`DecisionKind::ChooseReaction`] menu — display-only (the answer is the option's INDEX;
/// the engine re-derives the candidate from its own state, never from this view). `card`
/// is the acting face: the LEAVING card for its own §16 keywords (＜Evade＞/＜Fragment＞/…
/// and the ＜Guard＞/＜Decoy＞ sacrifices, which today's prompts also frame around the
/// protected card), the responder's current face for a worded card-effect box. Mirrors
/// [`PendingEffectView`]'s naming conventions for `inherited_from` / `granted`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReactionOption {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_ref: Option<EffectRef>,
    pub card: CardId,
    /// Current visible position, never a persistent identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_position: Option<PromptText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iid: Option<Iid>,
    pub label: ReactionLabel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited_from: Option<CardId>,
    /// §4-3-5: `inherited_from` is a LINK CARD, not a digivolution source — a `[Link Effect]`
    /// comes from a card plugged in sideways, never placed under the Digimon. The UI must not
    /// call it a digivolution source, and must quote the link card's PRINTED effect (which holds
    /// the `[Link Effect]` box; the inherited box never does).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub link: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub granted: bool,
    /// The granting player for a granted box (see [`PendingEffectView::granter`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granter: Option<Pid>,
}

/// What a [`ReactionOption`] IS: an engine-fixed §16 keyword — the tag is the FE keyword
/// identifier ("Evade" / "Barrier" / "ArmorPurge" / "Scapegoat" / "Fragment" / "Guard" /
/// "Decoy", the same strings `ModifierView` keywords localize by) — or a worded
/// card-effect box with its coarse timing.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReactionLabel {
    Keyword(String),
    Effect(Option<EffectTiming>),
}

/// The `options` entry of a [`DecisionKind::ChooseCards`] option whose identity the chooser may
/// not see (its `hidden` flag is set).
pub const HIDDEN_OPTION: &str = "?";

/// Every decision is "choose between `min` and `max` of these options" or a small
/// scalar. They ALL share one machinery ([`Ctx`]'s `pick_*` + the replay cursor):
/// each new card shape that appears adds at most one variant here + one `pick_*`.
///
/// Nothing stores a `DecisionKind`: a paused match keeps only its `Continuation` (the committed
/// board, the in-flight action, the answers so far) and re-derives the pause by replaying it, so a
/// resume always builds the decision with the running engine's own fields. The only reader of a
/// serialized decision is the online bus, which carries a `StepOutput` between instances — so every
/// `#[serde(default)]` below covers exactly one case, a step written by an OLDER engine during a
/// rolling deploy, and each default states what that older step meant.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DecisionKind {
    /// Choose `min..=max` field Digimon from `options` (§15-10 "X" / "up to X").
    ChooseDigimon {
        options: Vec<Iid>,
        min: u8,
        max: u8,
        /// An empty answer may decline this step; nonempty answers still satisfy min/max.
        #[serde(default)]
        allow_none: bool,
    },
    /// Choose EXACTLY `count` field Digimon from `options` WITH REPETITION — the same instance
    /// may be picked up to `caps[i]` times (`caps` parallels `options`). The §15-7 "by trashing
    /// `count` bottom face-down cards from under ANY of your Tamers" cost as ONE window: every
    /// Tamer holding stored cards is an option, selectable up to its stored-card count, until
    /// `count` are chosen (ST24-06). The answer is an [`Answer::Iids`] MULTISET of length `count`
    /// (duplicates allowed); the engine re-validates every iid is in `options` and no iid appears
    /// more than its `caps` entry.
    ChooseDigimonMulti {
        options: Vec<Iid>,
        count: u8,
        caps: Vec<u8>,
    },
    /// O4: choose **any number** of field cards from `options` whose **total on `axis`** adds up to
    /// `dp_cap` or less ("choose any number of … whose total DP adds up to N or less", ST7-12 Atomic
    /// Blaster). M6: the `axis` generalises the cap — [`SumAxis::Dp`] (effective DP, the
    /// original Digimon-only behaviour) or [`SumAxis::PrintedPlayCost`] (each member's PRINTED play
    /// cost — BT8-105 Q1785, ADR-0012 operation 2; the pool may include Tamers, BT8-105/070). The
    /// selection must contain at least one card (§1-3-6); optional processing wraps this kind in
    /// [`DecisionKind::Optional`]. The engine re-validates the sum on the same `axis`.
    /// `values` is parallel to `options` — each candidate's value on `axis`, read by the SAME
    /// engine function that validates the answer — so the UI gates its running total on the
    /// number the engine will sum, whatever the axis; it never derives a value itself (the
    /// [`DecisionKind::ChooseCardsSumCapped`] contract). `axis` stays on the wire for the log /
    /// replay to say which yardstick was used, not for the client to compute with.
    /// The cap field keeps its legacy wire name `dp_cap` (now a generic cap on `axis`) so the existing
    /// api / FE / match-ai consumers stay byte-compatible; `axis` and `values` are the additions,
    /// both `#[serde(default)]`.
    ChooseDigimonSumCapped {
        options: Vec<Iid>,
        /// `#[serde(default)]`: a step from an older engine carries no per-candidate values. The
        /// engine never reads them back either way — the answer is re-validated from its own axis
        /// read.
        #[serde(default)]
        values: Vec<i32>,
        dp_cap: i32,
        /// `#[serde(default)]`: a step from an older engine had no `axis` and was always the DP
        /// cap, so it reads back as `SumAxis::Dp` — the original ST7-12 behaviour exactly.
        #[serde(default)]
        axis: SumAxis,
    },
    /// Choose `min..=max` cards from a presented list (hand / trash / security /
    /// a Digimon's stack / a revealed set). The answer is indices into `options`.
    ChooseCards {
        /// Visible source host and real pile slot; absent for a loose zone card.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        locations: Vec<Option<PickLocation>>,
        options: Vec<CardId>,
        min: u8,
        max: u8,
        /// An empty answer may decline this step; nonempty answers still satisfy min/max.
        #[serde(default)]
        allow_none: bool,
        /// Per-option SOURCE zone, parallel to `options` (display only) — lets the UI tag each
        /// candidate "hand"/"trash" when one pick draws from SEVERAL zones at once (ST23-15 "play 1
        /// … from your hand or trash"), so two copies of the same card — one in each zone — are
        /// distinguishable. Empty ⇒ single-zone pick, no tag needed. The engine NEVER reads it back
        /// (the answer is still `Indices`); `#[serde(default)]`: an older engine's step is untagged.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        zones: Vec<CardZone>,
        /// Per-option NAME KEY, parallel to `options` — present when the pick requires
        /// pairwise-DISTINCT names (§7-3 Assembly `distinct_names`), so the UI greys the other
        /// copies of an already-selected name live instead of letting an illegal set reach the
        /// validator. Keys are `crate::base_name(CardDef::name)` — the same comparison the
        /// `assembly_fit` validator uses, so 「ベルゼブモンACE」 and 「ベルゼブモン」 share one key
        /// on both sides (§2-3-1-4: the ACE is not part of the name). Empty ⇒ no distinctness
        /// constraint. The engine re-validates
        /// the answer on resume regardless; `#[serde(default)]`: an older engine's step has none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        name_keys: Vec<String>,
        /// Per-option FACE flag, parallel to `options`: `true` marks a face-down card the chooser
        /// may not identify (§4-7-9/10 — a face-down digivolution card picked by its opponent),
        /// whose `options` entry is the [`HIDDEN_OPTION`] placeholder; the client draws a card
        /// back with the slot's position. Empty ⇒ every option is a named card. The engine never
        /// reads it back (the answer is still `Indices`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hidden: Vec<bool>,
        /// Per-option PILE, parallel to `options`: the field instance whose pile the option sits
        /// in, each pile listed bottom first. Present for a pick over the cards under one or
        /// more instances, so the client can group the tiles by host, number each tile by its
        /// position in its own pile, and name the pile by the host's card type (a Tamer's cards
        /// are not digivolution cards, §4-8). Empty ⇒ not a pile pick. Display only.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        piles: Vec<Iid>,
        /// Per-option SLOT, parallel to `options`: the option's real index in its pile, counted
        /// from the bottom (0 = the bottom card) — the same index the ops that act on a slot take.
        /// A pick that offers only SOME of a pile's cards must send it: the client otherwise
        /// numbers the tiles by counting the options it was given, which stops matching the pile
        /// the moment the list is filtered, and §4-7-3 (stacking order can't be changed) makes that depth the fact the label claims.
        /// Empty ⇒ the client counts (correct only for the picks that offer a whole pile).
        /// Display only; the answer is still `Indices` into `options`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        positions: Vec<usize>,
    },
    /// M14 (BT24-078): choose **any number** of cards from a presented ZONE list whose
    /// **total value** adds up to `cap` or less ("play up to 4 play cost's total worth of … cards
    /// from your trash") — the zone-card mirror of [`DecisionKind::ChooseDigimonSumCapped`].
    /// `values` is parallel to `options`; `axis` identifies its unit for the UI. The engine
    /// re-validates the chosen subset against the values supplied by the effect. The
    /// `min_total` defaults to zero for "up to"; equal bounds require an exact sum.
    /// Answer = `Indices` into `options`.
    ChooseCardsSumCapped {
        #[serde(default)]
        min_count: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_count: Option<usize>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        owners: Vec<Pid>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        locations: Vec<Option<PickLocation>>,
        /// Original host and slot of each selected digivolution card.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        piles: Vec<Iid>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        positions: Vec<usize>,
        options: Vec<CardId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        zones: Vec<CardZone>,
        values: Vec<i32>,
        cap: i32,
        #[serde(default)]
        min_total: i32,
        #[serde(default = "printed_play_cost_axis")]
        axis: SumAxis,
    },
    /// Select each physical copy once; any legal requirement assignment suffices.
    ChooseMaterials {
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<PickLocation>>,
        requirements: Vec<GroupLabel>,
        constraints: MaterialConstraints,
        min: usize,
        #[serde(default)]
        optional: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        preview: Option<MaterialPreview>,
    },
    /// The answer orders every selected index, top first; the default is also a real answer.
    OrderCards {
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<PickLocation>>,
        constraints: MaterialConstraints,
        selected: Vec<usize>,
    },
    /// Choose from a presented list under PER-GROUP count constraints — one labelled [`PickGroup`]
    /// per independent requirement (ST17-11: "add 1 green Digimon AND 1 green Tamer among the top
    /// 3"). `options` is the full presented set (shown in order). The engine pre-computes each
    /// group's eligible indices by whatever predicate (colour / type / trait / …), so the wire
    /// format stays index-based and the UI only enforces the counts. Answer = the chosen indices
    /// into `options` (re-validated against every group).
    ChooseGrouped {
        /// Empty may decline; nonempty answers must still satisfy every group.
        #[serde(default)]
        allow_none: bool,
        options: Vec<CardId>,
        groups: Vec<PickGroup>,
        /// Visible host and pile position, parallel to the options. Loose cards have no field source.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        locations: Vec<Option<PickLocation>>,
        /// Per-option SOURCE zone, parallel to `options` (display only) — the same
        /// contract as [`DecisionKind::ChooseCards`]'s `zones`. Lets a mixed-zone grouped pick
        /// (DigiXros materials: hand / battle / under-Tamer / trash) tag each candidate's origin.
        /// Empty ⇒ no tags. `#[serde(default)]`: an older engine's step is untagged.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        zones: Vec<CardZone>,
        /// Finite source-zone caps across all groups. Missing caps impose no extra limit.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        zone_limits: Vec<PickZoneLimit>,
        /// Minimum TOTAL picks across all groups (0 = unconstrained — the legacy
        /// behaviour and serde default). Expresses §7-2-2-4 "placing 0 cards is not a DigiXros"
        /// on the one grouped material pick, where every per-group `min` is 0.
        #[serde(default)]
        min_total: u8,
        /// When non-empty, a legal answer must be EXACTLY one of these option-index
        /// sets (order-insensitive) — the cross-group dependency a per-group `eligible` cannot
        /// express (an effect-driven DNA digivolution's legal partners depend on WHICH hand
        /// target was chosen, Q6724/Q6725). The engine materializes the sets (cards supply a
        /// predicate); the UI greys options that extend the current selection into no combo,
        /// and the bot answers with the first combo. Empty = unconstrained (the legacy
        /// behaviour and serde default, so an older engine's step reads back unconstrained).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        combos: Vec<Vec<usize>>,
        /// Per-option PRINTED colour sets, parallel to `options` — present when the
        /// chosen cards must have "different colors" (BT12-086), so the UI greys clashing
        /// options live, the way [`DecisionKind::ChooseCards`]'s `name_keys` does for distinct
        /// names. §4-25 / Q6099 semantics: a chosen pair is illegal ONLY when both cards are
        /// mono-colour of the SAME colour — a multi-colour card's colours may be referenced as
        /// differing combinations, so it pairs with anything (two red/blue duals included).
        /// Sets are the engine's own registry read (`CardDef::colors` — an off-field revealed
        /// card has no instance), and the engine re-validates the answer on resume from that
        /// same read, NEVER from this field. Empty ⇒ no colour constraint. `#[serde(default)]`:
        /// an older engine's step has none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        color_sets: Vec<Vec<Color>>,
        /// Whether a group's heading is printed even when it is the only group. A card-authored
        /// prompt already states the one condition its sole group selects, so the UI prints no
        /// heading there; the DigiXros material window asks with the engine-fixed "choose the
        /// materials" prompt, and the heading is the only place its single line's requirement
        /// (EX3-014 「特徴に「竜」を含む名称の異なるデジモンカード5枚」) appears. Display only.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        headings_always: bool,
    },
    /// Declare a number in `[min, max]` (e.g. `<De-Digivolve x>`, "reduce by up to X").
    /// `sense` says what the MAGNITUDE means for the declaring player — see [`NumberSense`];
    /// `#[serde(default)]`: a step from an older engine reads back as the conservative
    /// [`NumberSense::Tradeoff`].
    ChooseNumber {
        min: i32,
        max: i32,
        #[serde(default)]
        sense: NumberSense,
    },
    /// Choose one of these modes ("Choose one — …"). `labels` carry one display text
    /// per mode, in order, so the UI can show what each choice does instead of "Option N".
    /// Card-authored modes carry all four languages ([`PromptText`], like every other
    /// prompt); engine-system modes (breeding's `nothing`/`hatch`/`move`, attack-window
    /// `decline`/`player`/`<iid>`) carry a language-neutral slug in every field
    /// ([`PromptText::uniform`]) that the frontend localizes by key. Answer = the chosen index.
    ChooseMode {
        labels: Vec<PromptText>,
        /// Index of a separately rendered decline action, when this selection is optional.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        decline: Option<usize>,
        /// Parallel to `labels` when non-empty: the field Digimon each mode targets (attack
        /// windows), `None` for non-Digimon modes (`decline`/`player`). Display-only — lets
        /// the UI render the actual card instead of a bare iid; the answer stays the index.
        /// `#[serde(default)]`: an older engine's step arrives empty (plain labels).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        target_iids: Vec<Option<Iid>>,
    },
    /// A yes/no — e.g. an optional "by X, …" cost (§15-7) or "you may" (§15-9).
    YesNo,
    /// (§15-4-3): several pending triggered effects of one controller are
    /// simultaneously ready — choose which resolves NEXT. Raised only when ≥2 options have
    /// distinct display identities (all-identical copies resolve in queue order unasked).
    /// Answer = `Number(n)`:
    /// * `n < options.len()` — resolve option `n` now, with its activation gate pre-answered
    ///   YES (clicking IS the §15-6 intent to activate; no second confirmation).
    /// * `n == options.len()` — resolve the batch in default queue order, asking each gate
    ///   as usual (today's behaviour; the bot's standing answer).
    /// * `n == options.len() + 1` — skip ALL: each gated optional is pre-answered NO
    ///   (§15-14-1: a declined effect burns no once-per-turn use); mandatory effects still
    ///   resolve (the rules give no way to skip them).
    ChoosePendingEffect { options: Vec<PendingEffectView> },
    /// (§15-8-5-4): several immediate/replacement reactions can respond to ONE
    /// pending leave-family event (a deletion / bounce / return-to-deck / move-to-security,
    /// or a digivolution-card trash) — the controller chooses which ONE activates now.
    /// Raised only when ≥2 candidates are activatable (a single candidate keeps its own
    /// direct gate — no menu). Answer = `Number(n)`:
    /// * `n < options.len()` — activate option `n`: its activation gate is pre-answered
    ///   YES (clicking IS the §15-6 intent to activate); the reaction's own sub-picks
    ///   (which digivolution cards to trash, which Digimon to sacrifice, …) still ask.
    /// * `n == options.len()` — activate none: the event proceeds (optional reactions are
    ///   declined; a mandatory replacement still fires — the rules give no way to skip it).
    ///
    /// A reaction that activates without resolving the event is excluded from the
    /// re-raised menu (§15-8-5-4: the same immediate can't re-fire for the same cause);
    /// a NEW event (e.g. the §17 re-check after a futile prevent) re-offers everything.
    ChooseReaction { options: Vec<ReactionOption> },
    /// ONE window for a reveal that used to be asked as SERIAL questions ("add 2 cards
    /// with [Blue Flare] … to your hand, AND play 1 [Kiriha Aonuma] among them" — BT10-097). Split
    /// in two, the first answer is made blind to the second question's existence; merged, every
    /// role is on screen at once. `options` is the whole reveal in list order — every revealed
    /// card is a tile, exactly as in a grouped reveal pick — and each [`RevealRole`] is one of
    /// the old questions with its own label and count constraints. Answer =
    /// [`Answer::RoleIndices`], one index set per role, parallel to `roles` (re-validated
    /// role-by-role against the same rules the serial questions enforced).
    ///
    /// Cross-role exclusivity is UNCONDITIONAL — one card satisfies at most one role.
    /// C2 audit found no counter-example in the whole corpus: 99 of the 101 mergeable effects
    /// exclude the first answer from the second in code, and the remaining two (BT15-011,
    /// BT14-063) have structurally disjoint role predicates, so an `exclusive: bool` would have
    /// been a parameter that is always true — it was judged out, not left out.
    ChooseRevealedRoles {
        options: Vec<CardId>,
        roles: Vec<RevealRole>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// Confirm fixed processing; only a true answer accepts it.
    Confirm,
    /// The selection and the right to decline are one atomic answer.
    Optional { selection: Box<DecisionKind> },
    /// §18-3-3: declare repetitions before using a proven stopping method.
    DeclareLoopCount,
}

impl DecisionKind {
    pub fn selection_kind(&self) -> &Self {
        match self {
            Self::Optional { selection } => selection,
            kind => kind,
        }
    }

    pub fn selected_answer(&self, answer: Answer) -> Answer {
        match self {
            Self::Optional { .. } => Answer::Optional(Some(Box::new(answer))),
            _ => answer,
        }
    }
}

/// M6: which value a [`DecisionKind::ChooseDigimonSumCapped`] sums + caps. `Dp` is the
/// original ST7-12 behaviour (effective DP, Digimon-only); `PrintedPlayCost` (BT8-105/070) caps on
/// the play cost each member PRINTS and lets the candidate pool include Tamers. `Default` is `Dp`
/// so a save / caller predating the axis behaves unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SumAxis {
    #[default]
    Dp,
    /// ADR-0012 operation 2 ([`crate::PlayCostQuestion::TotalBudget`]): a budget spent across
    /// SEVERAL members. BT8-105 **Q1785** (A+, EN and JA) answers a question that names
    /// cost-reducing EFFECTS with "only the play cost **printed on the card** is counted for this
    /// card's effect" — so this axis reads the print, and the variant is named for it. That the
    /// name and the yardstick cannot drift apart is the point: there is no `PlayCost` variant to
    /// pick by accident, so a total-cost cap cannot be authored on the current value.
    ///
    /// (had made this read `effective_play_cost`, which Q1785 contradicts head-on;
    /// ruling ㊸ reversed it. The 10 cards on this axis — BT8-105/070, BT11-107, BT14-068/098,
    /// BT17-057/060, BT19-096, EX4-073's [When Digivolving] half, EX11-034 — all read the print,
    /// and three of them already said so in their own headers.)
    PrintedPlayCost,
    /// N4 (BT17-051 Argomon): cap on the summed LEVELS ("delete up to N levels' total
    /// worth"). The value is the chosen Digimon's printed level; Q2807 — a level-less Digimon
    /// (`level: None`, e.g. a card de-digivolved into a Tamer) has NO level, so it CANNOT be chosen
    /// for a levels-total deletion. The exclusion is enforced in `Ctx::choose_sum_capped` (a
    /// level-less candidate is dropped from the option pool before the pick), keeping the axis read
    /// total (a chosen card always has a level).
    Level,
}

fn printed_play_cost_axis() -> SumAxis {
    SumAxis::PrintedPlayCost
}

/// A non-field card collection a choice can draw from (§3-1). Used by
/// [`Ctx::pick_cards`] / [`Ctx::pick_zone_cards`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardZone {
    /// Display-only source: the card currently resolving its own effect.
    Resolving,
    Hand,
    Trash,
    Security,
    /// The deck (top is the LAST element — `pop()` draws). Searching it should
    /// shuffle afterwards (real RNG shuffle is deferred).
    Deck,
    /// A battle-area card offered in a pick (a DigiXros field material). Display only —
    /// like every zone tag, the engine never reads it back.
    Battle,
    /// A face-up card stored UNDER one of the player's Tamers (M9a DigiXros material).
    UnderTamer,
    /// A card sitting under a field instance generally (digivolution cards etc.) —
    /// the generic tag for future under-stack picks.
    Under,
    /// Display-only source: a face-up link card attached to a battle-area Digimon.
    Link,
    /// A private Digi-Egg deck inspection; not a generic searchable collection.
    EggDeck,
}

/// The outcome of an [`Engine`] step (`act` / `resume`): stable, paused on a
/// [`Decision`], or abandoned because the engine could not finish resolving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepResult {
    Idle,
    AwaitDecision,
    /// The action was ABANDONED: nothing committed, the board is exactly what it was before
    /// the call, and [`EngineFault`] says what the engine could not do. A caller that logs it
    /// learns of a board the engine cannot resolve; a caller that ignores it sees an action
    /// that did nothing, which is still not a half-resolved effect.
    Failed(EngineFault),
}

/// What stopped the engine mid-resolution. Not a rules outcome and not a refused player action
/// (those are ordinary no-ops): a limit inside the engine that a real board reached.
///
/// It travels out through [`StepResult::Failed`] rather than through the run's `Result` error,
/// which is the replay PAUSE and is caught at every one of the ~24 run sites. Recorded on the
/// `Sim`, drained where the engine already drains a run's events, and checked before either
/// commit or pause — so no site can catch it and carry on with a half-resolved effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineFault {
    /// Rule processing exceeded the engineering budget without settling; no rules result.
    RuleChecksTooLong { limit: usize },
    /// Pending processing exceeded its budget without a certified rules result.
    PendingEffectsTooLong { limit: usize },
    /// §18-3-3 forbids performing the same stopped loop again.
    LoopRestartForbidden,
    /// Duplicate ownership, an invalid area, or exhausted physical/effect identity space.
    InvalidCardIdentity,
    /// The information needed by this action has no verified stable derived answer.
    PersistentReadDidNotSettle { iid: Iid },
    /// A capped effect reached execution without its actual allowance owner.
    MissingEffectOrigin,
    /// Enqueue identities cannot wrap while a resolution is active.
    PendingSequenceExhausted,
    /// One effect's `Then` continuation chain hit the engine's step bound. Repeated processing
    /// is authored as a chain, so a board can reach it with data alone — 17+ face-up security
    /// cards for BT18-052, 34+ Tamers for BT17-075. The chain used to stop there and the run
    /// ended in `Nothing`, doing part of the effect with nothing on screen to say so.
    ThenChainTooLong {
        /// Which printed box overflowed, or `None` for a run with no printed box at all (a
        /// keyword body, an engine-driven site). Deliberately an `Option` rather than a sentinel
        /// index: `usize::MAX` printed as "(no effect box)" for a box the search simply failed to
        /// find, which is a different fact from a run that has none.
        box_id: Option<EffectBoxId>,
        /// The bound that was exceeded.
        limit: usize,
    },
    /// A §15-8-5 "would trash digivolution cards" redirect chain hit the engine's nesting bound —
    /// a FAIL-SAFE that no board reaches, kept behind the rule that actually stops the chain.
    /// §18-2-4: overwrite processing for immediate-type effects can't be interrupted, so a
    /// redirect's payment on the responder's own stack does not re-open the window for another
    /// responder. Before that was carried, two responders whose piles never shrink (every card
    /// guarded) traded the trash for as long as their controller kept saying yes, and unbounded
    /// that is native recursion. The engine may not crash on a rule regressing, so the bound stays
    /// and the action is abandoned instead.
    RedirectChainTooLong {
        /// The responder box that would have nested past the bound, or `None` when the card it is
        /// printed on is not in the registry. Same `Option` reading as `ThenChainTooLong`.
        box_id: Option<EffectBoxId>,
        /// The bound that was exceeded.
        limit: usize,
    },
}

/// One printed effect box, named the way a reader can find it: the card that PRINTS it, its
/// index in that card's `effects`, and where the box is live.
///
/// The card is not the acting instance's top card. An inherited box belongs to the digivolution
/// card it is printed on, and naming the top card there sends the reader to a card whose `effects`
/// does not contain the box at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectBoxId {
    pub card: &'static str,
    pub index: usize,
    pub active_at: crate::ActiveAt,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_window_is_explicit_and_defaults_off_for_legacy_prompts() {
        let mut prompt = DecisionPrompt::system(PickIntent::MayActivate);
        let legacy = serde_json::to_value(&prompt).unwrap();
        assert!(legacy.get("counter_window").is_none());
        assert!(
            !serde_json::from_value::<DecisionPrompt>(legacy)
                .unwrap()
                .counter_window
        );
        prompt.counter_window = true;
        let wire = serde_json::to_value(&prompt).unwrap();
        assert_eq!(wire["counter_window"], true);
        assert_eq!(
            serde_json::from_value::<DecisionPrompt>(wire).unwrap(),
            prompt
        );
    }

    #[test]
    fn legacy_card_sum_defaults_to_optional_printed_play_cost() {
        let legacy = serde_json::json!({"ChooseCardsSumCapped": {
            "options": ["A"], "values": [3], "cap": 5
        }});
        let kind: DecisionKind = serde_json::from_value(legacy).unwrap();
        assert!(matches!(
            kind,
            DecisionKind::ChooseCardsSumCapped {
                min_total: 0,
                axis: SumAxis::PrintedPlayCost,
                ..
            }
        ));
        assert_eq!(
            serde_json::from_value::<DecisionKind>(serde_json::to_value(&kind).unwrap()).unwrap(),
            kind
        );
    }

    #[test]
    fn grouped_zone_limits_restore_legacy_and_count_replacements_once() {
        let legacy = serde_json::json!({"ChooseGrouped": {
            "options": ["A", "B", "C"],
            "groups": [{"label": {"Key": "dnaMaterials"}, "eligible": [0, 1, 2], "min": 0, "max": 1}],
            "zones": ["UnderTamer", "UnderTamer", "Trash"],
            "min_total": 1
        }});
        let mut kind: DecisionKind = serde_json::from_value(legacy).unwrap();
        assert!(
            serde_json::to_value(&kind).unwrap()["ChooseGrouped"]
                .get("zone_limits")
                .is_none()
        );
        let DecisionKind::ChooseGrouped {
            zone_limits, zones, ..
        } = &mut kind
        else {
            panic!("grouped");
        };
        zone_limits.push(PickZoneLimit {
            zone: CardZone::UnderTamer,
            max: 1,
        });
        zone_limits.push(PickZoneLimit {
            zone: CardZone::Trash,
            max: 0,
        });
        for index in [0, 1] {
            assert!(
                zone_limits
                    .iter()
                    .all(|limit| limit.accepts(&[index], zones))
            );
        }
        assert!(
            !zone_limits
                .iter()
                .all(|limit| limit.accepts(&[0, 1], zones))
        );
        assert!(!zone_limits.iter().all(|limit| limit.accepts(&[2], zones)));
        let json = serde_json::to_value(&kind).unwrap();
        assert_eq!(
            json["ChooseGrouped"]["zone_limits"][1],
            serde_json::json!({"zone":"Trash", "max":0})
        );
        assert_eq!(serde_json::from_value::<DecisionKind>(json).unwrap(), kind);
    }

    fn bare(intent: PickIntent) -> Decision {
        Decision {
            chooser: 0,
            kind: DecisionKind::YesNo,
            prompt: DecisionPrompt::system(intent),
        }
    }

    // The explained-decision predicate — each context source is sufficient on its
    // own, and a bare generic prompt is not.
    #[test]
    fn is_explained_truth_table() {
        assert!(!bare(PickIntent::Choose).is_explained());
        assert!(!bare(PickIntent::MayActivate).is_explained());
        assert!(!bare(PickIntent::ModeChoice).is_explained());
        // Self-explanatory engine-system intents (dedicated UI panels).
        assert!(bare(PickIntent::Mulligan).is_explained());
        assert!(bare(PickIntent::Breeding).is_explained());
        // A label explains.
        let mut d = bare(PickIntent::Choose);
        d.prompt.label = Some(PromptText::uniform("x"));
        assert!(d.is_explained());
        // A source card explains (its face + effect box are shown).
        let mut d = bare(PickIntent::Choose);
        d.prompt.source = Some("ST1-01".to_string());
        assert!(d.is_explained());
        // An attack context explains (block/counter indicator line).
        let d = Decision {
            chooser: 0,
            kind: DecisionKind::YesNo,
            prompt: DecisionPrompt::block(1, crate::AttackTargetData::Player),
        };
        assert!(d.is_explained());
    }

    // The construction gate must reject an unexplained decision in test builds —
    // this is the mechanical enforcement the whole card corpus runs under.
    #[test]
    #[should_panic(expected = "unexplained decision")]
    fn gate_rejects_unexplained_decision() {
        let _ = NeedDecision::new(bare(PickIntent::Choose));
    }

    #[test]
    fn gate_accepts_explained_decision() {
        let mut d = bare(PickIntent::Choose);
        d.prompt.label = Some(PromptText::uniform("x"));
        let _ = NeedDecision::new(d);
    }
}

impl crate::internals::loop_references::LoopReferences for Answer {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        match self {
            Self::Iids(ids) => {
                for id in ids {
                    *id = mapper.instance(*id)?;
                }
            }
            Self::Optional(answer) => {
                crate::internals::loop_references::LoopReferences::map_loop_references(
                    answer, mapper,
                )?
            }
            Self::Indices(_)
            | Self::Number(_)
            | Self::Bool(_)
            | Self::RoleIndices(_)
            | Self::LoopCount(_) => {}
        }
        Ok(())
    }
}
