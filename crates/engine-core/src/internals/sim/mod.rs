//! [`Sim`] — one simulation pass over a CLONE of the committed game. **Internal**:
//! only [`Sim::run_action`] is `pub(crate)`; [`Engine`] is the sole driver. Every
//! method returns `Result<_, NeedDecision>` so a `?` unwinds the whole draft on a
//! pause without committing half-done state.

use crate::card_def::{RawCardFacts as _, RawCardTraits as _};
use crate::decision::gateway::{AnswerPolicy, DecisionScope, DecisionState};
use crate::decision::information::{KnownIdentity, Recipients};
use crate::*;

/// One preparation in this replay pass. Rebuilt from the committed action and tape;
/// neither card identity nor a serializable continuation of an unfinished closure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PaymentScope {
    ordinal: usize,
    payer: Pid,
}

#[derive(Default)]
struct PaymentScopes {
    next: usize,
    active: Vec<PaymentScope>,
    // Local preparation result; nested scopes save/restore their parent's value.
    insufficient_memory: bool,
    question: Vec<PaymentScope>,
    target: Option<PaymentScope>,
    result: Option<play::payable::Payability>,
}

/// O3: the fate of a revealed `[Security]` card after its `[Security]` effect resolves —
/// the mutually-exclusive outcomes of a §13-1-8 security check, decided by
/// [`Sim::run_security_effect`] and acted on by [`Sim::security_check`].
#[derive(Clone, serde::Serialize)]
enum SecResolve {
    /// Default (§13-1-8-3 / §13-1-8-4): a Security-Digimon battle if it is a Digimon, then
    /// trash the revealed card.
    Trash,
    /// A4 [`Op::PlayThisSecurityCard`] / M3 [`Op::ReturnThisSecurityCard`]: the revealed card
    /// was consumed immediately (played/placed to field or returned to hand) — skip BOTH the security
    /// battle and the trash.
    ConsumedNow,
    /// O3 [`Op::PlayThisSecurityCardEndOfBattle`] (ST7-06 GeoGreymon): still fight the
    /// §13-1-8-3 battle as a Security Digimon, then play the card to the field for free instead
    /// of trashing it (its `[On Play]` fires).
    ///
    /// `delete_by` (BT23-025 "At turn end, delete this Digimon") carries the
    /// rider that must ride the instance this play really creates. The play resolves here, after
    /// the effect that asked for it has ended, so the card cannot name that instance — it states
    /// what should happen to it and `security_check` applies that to the iid it actually minted.
    PlayAfterBattle {
        by: EventEffect,
        delete_by: Option<Box<EventEffect>>,
    },
    /// A9 [`Op::DigivolveThisSecurityCard`] (ST17-13 Magnamon `[Security]`): still fight the
    /// §13-1-8-3 battle as a Security Digimon, then — instead of trashing it — let the defender
    /// digivolve one of their field Digimon INTO the revealed card for free (requirements still
    /// enforced, §16-26-style). If no one digivolves (no legal source / declined) the card is
    /// trashed normally (§13-1-8-4). Parallels `PlayAfterBattle`.
    DigivolveAfterBattle { by: EventEffect },
}

/// One registered responder to an in-flight event: the instance plus a handle to
/// the effect (`source` card + `effect_idx`) it declared for this event.
#[derive(Clone, Debug)]
struct Responder {
    display_grant: Option<FieldEffectOrigin>,
    origin: Option<crate::state::EffectOrigin>,
    iid: Option<Iid>,
    source: CardId,
    effect_idx: usize,
    controller: Pid,
    /// Revalidate the exact card or grant source and its current recipient
    /// before activation (§15-4-4).
    owned: bool,
    /// §15-15-5: the player whose effect GRANTED this box to `iid`, for the three grant
    /// sub-scans (installed record / board grant / timed aura); `None` for a box the responder
    /// owns by itself (printed, inherited, link, absorbed, breeding, trash). Carried here because
    /// `emit_trigger` is the single `Responder` → [`crate::state::PendingEffect`] conversion point
    /// for all eight sub-scans: without it the side has no route from the scan that knows it to
    /// the pending that needs it, and `None` there would compile and fail open in silence.
    granter: Option<Pid>,
    granted_source: Option<crate::state::GrantedSource>,
    /// (§15-4-4 / Q6819): the responder card's zone slot for an OFF-FIELD responder —
    /// today only the `[Trash]` reactor scan sets it (the card sits in the trash at a known
    /// index). Copied verbatim onto the [`crate::state::PendingEffect`] at every conversion
    /// site, exactly like `granter`.
    anchor: Option<ZoneAnchor>,
}

impl Responder {
    /// Preserve the exact source and granting player across every activation entry point.
    fn into_pending(self, event: Event) -> PendingEffect {
        PendingEffect {
            display_grant: self.display_grant.clone(),
            processing: None,
            prior_position: None,
            origin: self.origin,
            sequence: 0,
            iid: self.iid,
            source: self.source,
            effect_idx: self.effect_idx,
            controller: self.controller,
            event,
            generation: 0,
            owned_scan: self.owned,
            added_timing: None,
            granter: self.granter,
            granted_source: self.granted_source,
            anchor: self.anchor,
            kind: PendingKind::Effect,
        }
    }
}

/// D7 (Q6496/Q6497/Q6498): an op batch's effect SOURCE — the card id plus how its
/// ops TYPE for the §15-1-3 source-scoped immunities. `option_side: true` marks ops produced
/// by a DUAL card's **Option side** (a §9-1 use, or a BT25-104 "activate 1 [Main] effect on
/// this card's Option side" activation): those are Option-card effects regardless of the
/// card's printed `card_type` (a DUAL card prints `Digimon`), so an opposing
/// `Immunity::OpponentDigimonEffects` must NOT block them and `OpponentOptionEffects` must.
/// Threaded explicitly with the ops (no ambient state) — the `Option<EffectSource>` shape
/// replaces the former `Option<&str>` source parameter, so every pass-through site compiles
/// unchanged and only the type-reading sinks (`immune_to_current_effect`,
/// `memory_gain_suppressed`) look at `option_side`.
/// WHICH printed box of the source card a batch resolves — the coverage anchor's
/// second coordinate. Required (not `Option`) so a new construction site cannot silently
/// produce card-only attribution again: the compiler enumerates every site that must say
/// which box it acts for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BoxIdx {
    /// `CardDef::effects[i]` — printed / inherited / granted (index in the DONOR's list) /
    /// zone / `[Security]` boxes all live in this one flat list.
    Effect(usize),
    /// `CardDef::dual.option_effect[i]` — the DUAL Option side is a separate slice, not part
    /// of `effects`. Plain Option cards do NOT use this: their `[Main]` is `effects[i]`.
    DualOption(usize),
    /// Engine keyword/icon machinery acting on the card's behalf (＜Ascension＞, …): the "box"
    /// is a `Property` or a granted keyword, not an `effects[]` entry — there is no index to
    /// name. Excluded from the per-box coverage universe.
    Keyword,
}

impl BoxIdx {
    /// The trace spelling appended to the source column (`CARD#3` / `CARD#d0` / `CARD#kw`).
    #[cfg(test)]
    pub(crate) fn suffix(&self) -> String {
        match self {
            BoxIdx::Effect(i) => i.to_string(),
            BoxIdx::DualOption(i) => format!("d{i}"),
            BoxIdx::Keyword => "kw".to_string(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct EffectSource<'s> {
    pub card: &'s str,
    pending_origin: Option<&'s EventEffect>,
    display_grant: Option<&'s FieldEffectOrigin>,
    acquired: bool,
    pub invoked_from: Option<&'s str>,
    /// Printed program identity is independent of the acting card.
    pub program: Option<(&'s str, BoxIdx)>,
    /// The printed box this batch resolves (see [`BoxIdx`]). Read only by the trace's
    /// source column ([`EffectSource::traced`]), which is test-only.
    #[cfg_attr(not(test), allow(dead_code))]
    pub box_idx: BoxIdx,
    pub option_side: bool,
    /// The batch comes from a GRANTED box ([`ActiveAt::Granted`]) — the run acts as the
    /// RECIPIENT's own, so a pause inside it never crosses a controller≠chooser frame;
    /// this flag lets the pause stamping still name the donor card as `prompt.cause`.
    pub granted: bool,
    /// With `granted`: the player whose effect granted the box (from the carrier's
    /// [`crate::Installed`] record). The run's `controller` is the RECIPIENT, so the
    /// cause-side stamp (`prompt.cause_owner`) needs the donor's side carried separately.
    /// `None` = unknown (pre-field grant / carrier no longer readable) — the stamp then
    /// leaves the side unstated. Always `None` on non-granted sources.
    pub granter: Option<Pid>,
    /// The resolving box's registered timing — display-only context for the pause-stamped
    /// `prompt.cause_timing`. A caused decision quotes the causing card's exact printed box
    /// from this; the frontend can't recover it from events, because a mid-effect pause
    /// delivers none (the draft is discarded). `None` where the caller has no box in hand.
    pub when: Option<When>,
    /// The resolving box is an INHERITED ([`ActiveAt::Inherited`]) one — a caused decision
    /// must quote `card`'s inherited box, not its printed effect.
    pub inherited: bool,
    /// §4-3-5: the resolving box is a `[Link Effect]` ([`ActiveAt::Link`]) — "a Digimon gains the
    /// link effects on its link card", where the link card is plugged in SIDEWAYS and is never
    /// placed under the Digimon (§4-3-3's relation). So it is neither `inherited` nor `granted`,
    /// and a caused decision must quote `card`'s PRINTED effect WHOLE: the `[Link Effect]` box
    /// lives there (the inherited box never holds it), and a card printing two boxes of the
    /// same timing — BT24-036/057 print an `[On Deletion]` in both — cannot be cropped by timing
    /// without quoting the other one. Display only, unlike `inherited` (which §15-3-2 also reads
    /// for classification).
    pub link: bool,
    /// Resolving instance; a gained effect is executed by its recipient (Q2362).
    pub iid: Option<Iid>,
    pub actor: Option<Iid>,
    pub actor_facts: Option<&'s CardAtEvent>,
    /// The actual source's off-field classification survives leaving during this effect.
    source_types: Option<EffectTypeSet>,
    source_inherited: bool,
    /// §18-2-4: these ops ARE an immediate-type effect's overwrite processing — "overwrite
    /// processing for immediate-type effects can't be interrupted". Carried on the source rather
    /// than kept on `Sim` so it belongs to one batch of ops and cannot leak into the next; the
    /// checkpoint reads it to keep the §15-8-5 redirect window shut while a replacement is being
    /// carried out. A nested resolution the replacement causes builds its own source and is
    /// therefore its own event again, which is what the rule means.
    pub overwrite_processing: bool,
    pub(in crate::internals) decision_scope: DecisionScope,
}

impl EffectSource<'_> {
    fn loop_value(
        &self,
        mapper: &mut impl crate::internals::loop_references::LoopMapper,
    ) -> Result<serde_json::Value, crate::internals::loop_references::Uncertified> {
        use crate::internals::loop_references::LoopReferences;
        use serde_json::json;
        let Self {
            card,
            pending_origin,
            display_grant: _,
            acquired: _,
            invoked_from,
            program,
            box_idx,
            option_side,
            granted,
            granter,
            when,
            inherited,
            link,
            iid,
            actor,
            actor_facts,
            source_types,
            source_inherited,
            overwrite_processing,
            decision_scope: _,
        } = self;
        let box_value = |index: BoxIdx| match index {
            BoxIdx::Effect(index) => json!(["Effect", index]),
            BoxIdx::DualOption(index) => json!(["DualOption", index]),
            BoxIdx::Keyword => json!(["Keyword"]),
        };
        let mut pending_origin = pending_origin.cloned();
        pending_origin.map_loop_references(mapper)?;
        let iid = iid.map(|id| mapper.instance(id)).transpose()?;
        let actor = actor.map(|id| mapper.instance(id)).transpose()?;
        let actor_facts = actor_facts
            .cloned()
            .map(|facts| facts.map_references(mapper))
            .transpose()?;
        Ok(
            json!({"card": card, "pending_origin": pending_origin, "invoked_from": invoked_from, "program": program.map(|(card, index)| (card, box_value(index))), "box": box_value(*box_idx), "option_side": option_side, "granted": granted, "granter": granter, "when": when, "inherited": inherited, "link": link, "iid": iid, "actor": actor, "actor_facts": actor_facts, "source_types": source_types, "source_inherited": source_inherited, "overwrite_processing": overwrite_processing}),
        )
    }
}

/// Display provenance survives deferred attack processing without retaining an effect frame.
#[derive(Clone, serde::Serialize)]
pub(super) struct PauseCause {
    effect_ref: Option<EffectRef>,
    card: CardId,
    invoked_from: Option<CardId>,
    controller: Pid,
    owner: Option<Pid>,
    timing: Option<EffectTiming>,
    granted: bool,
    inherited: bool,
    link: bool,
}

impl PauseCause {
    fn new(source: EffectSource<'_>, controller: Pid, registry: &Registry) -> Self {
        Self {
            effect_ref: source.effect_ref(registry),
            card: source.card.to_owned(),
            invoked_from: source.invoked_from.map(str::to_owned),
            controller,
            owner: if source.granted {
                source.granter
            } else {
                Some(controller)
            },
            timing: source.when.and_then(EffectTiming::from_when),
            granted: source.granted,
            inherited: source.inherited,
            link: source.link,
        }
    }

    fn stamp(&self, decision: &mut Decision) {
        if decision.prompt.cause.is_none()
            && (self.controller != decision.chooser
                || self.granted
                || decision.prompt.intent == PickIntent::DigivolveCost)
        {
            decision.prompt.cause_effect_ref = self.effect_ref.clone();
            decision.prompt.cause = Some(self.card.clone());
            decision.prompt.cause_invoked_from = self.invoked_from.clone();
            decision.prompt.cause_owner = self.owner;
            decision.prompt.cause_timing = self.timing;
            decision.prompt.cause_granted = self.granted;
            decision.prompt.cause_inherited = self.inherited;
            decision.prompt.cause_link = self.link;
        }
    }
}

/// The card an effect resolves from, as the client names it — every "unaffected by" line's
/// `source`. It names the card only: the source's `iid` is dropped, so the line reads as a card
/// name rather than pointing at one instance of it.
impl From<EffectSource<'_>> for CardRef {
    fn from(source: EffectSource<'_>) -> Self {
        CardRef::named(source.card.to_owned())
    }
}

impl Responder {
    fn effect_source(
        &self,
        effect: &Effect,
        board: Board<'_>,
        registry: &Registry,
    ) -> EffectSource<'_> {
        let source = if matches!(
            self.origin,
            Some(EffectOrigin::Granted { .. } | EffectOrigin::BoardGrant { .. })
        ) {
            EffectSource::granted(&self.source, self.granter, BoxIdx::Effect(self.effect_idx))
                .on_instance(self.iid)
        } else {
            EffectSource::effect(&self.source, BoxIdx::Effect(self.effect_idx))
                .on_instance(self.iid)
        };
        let mut source = source
            .resolving(effect.when, effect.active_at)
            .with_source_fallback(board, registry);
        source.display_grant = self.display_grant.as_ref();
        source.acquired = matches!(self.origin, Some(EffectOrigin::Absorbed { .. }));
        source
    }
}

impl<'s> EffectSource<'s> {
    pub(super) fn pending(
        pending: &'s PendingEffect,
        effect: &Effect,
        board: Board<'_>,
        registry: &Registry,
    ) -> Self {
        let source = if matches!(
            pending.origin,
            Some(EffectOrigin::Granted { .. } | EffectOrigin::BoardGrant { .. })
        ) {
            Self::granted(
                &pending.source,
                pending.granter,
                BoxIdx::Effect(pending.effect_idx),
            )
            .on_instance(pending.iid)
        } else {
            Self::effect(&pending.source, BoxIdx::Effect(pending.effect_idx))
                .on_instance(pending.iid)
        };
        let mut source = source
            .resolving(
                EffectTiming::trigger_when(effect.when, &pending.event),
                effect.active_at,
            )
            .with_source_fallback(board, registry);
        source.display_grant = pending.display_grant.as_ref();
        source.acquired = matches!(pending.origin, Some(EffectOrigin::Absorbed { .. }));
        source
    }

    fn with_registered_box(mut self, registry: &Registry) -> Self {
        let (card, index) = self.program.unwrap_or((self.card, self.box_idx));
        let effect = registry.get(card).and_then(|card| match index {
            BoxIdx::Effect(index) => card.effects.get(index),
            BoxIdx::DualOption(index) => card.dual.as_ref()?.option_effect.get(index),
            BoxIdx::Keyword => None,
        });
        if self.when.is_none()
            && let Some(effect) = effect
        {
            self = self.resolving(effect.when, effect.active_at);
        }
        // Receipt dormancy supplies the donor explicitly; an executing grant supplies its recipient.
        if self.iid.is_none() && !self.granted {
            self.iid = self.actor;
        }
        self
    }

    fn dp_reduction(self, registry: &Registry, controller: Pid, delta: i32) -> DpReduction {
        DpReduction {
            source: self.card.to_owned(),
            source_owner: if self.granted {
                self.granter.unwrap_or(controller)
            } else {
                controller
            },
            effect_ref: self.effect_ref(registry),
            invoked_from: self.invoked_from.map(str::to_owned),
            when: self.when,
            inherited: self.inherited,
            link: self.link,
            granted: self.granted,
            delta,
            count: 1,
            persistent_index: None,
        }
    }

    pub(in crate::internals) fn field_origin(
        self,
        registry: &Registry,
        controller: Pid,
    ) -> FieldEffectOrigin {
        if let Some(frozen) = self
            .pending_origin
            .and_then(|by| by.display_origin.as_ref())
        {
            return frozen.clone();
        }
        let mut granted_by = Vec::new();
        if let Some(parent) = self.display_grant {
            let mut parent = parent.clone();
            let ancestors = std::mem::take(&mut parent.granted_by);
            granted_by.push(parent);
            granted_by.extend(ancestors);
        }
        FieldEffectOrigin {
            card: self.card.to_owned(),
            controller: Some(controller),
            effect_ref: self.effect_ref(registry),
            actor: self.actor,
            source_instance: if self.granted {
                self.display_grant
                    .filter(|origin| origin.card == self.card)
                    .and_then(|origin| origin.source_instance)
            } else {
                self.iid
            },
            granter: self.granter,
            inherited: self.inherited,
            link: self.link,
            granted: self.granted,
            acquired: self.acquired,
            invoked_from: self.invoked_from.map(str::to_owned),
            granted_by,
        }
    }

    fn effect_ref(self, registry: &Registry) -> Option<EffectRef> {
        if let Some(by) = self.pending_origin {
            return by.effect_ref.clone();
        }
        let (number, box_idx) = self.program.unwrap_or((self.card, self.box_idx));
        let card = registry.get(number)?;
        let index = match box_idx {
            BoxIdx::Effect(index) => index,
            BoxIdx::DualOption(index) => card.effects.len().checked_add(index)?,
            BoxIdx::Keyword => return None,
        };
        card.effect_ref(index)
    }

    /// An ordinary effect source — typed by the card's printed `card_type`.
    pub(crate) fn effect(card: &'s str, box_idx: BoxIdx) -> Self {
        Self {
            card,
            pending_origin: None,
            display_grant: None,
            acquired: false,
            invoked_from: None,
            program: None,
            box_idx,
            option_side: false,
            granted: false,
            granter: None,
            when: None,
            inherited: false,
            link: false,
            iid: None,
            actor: None,
            actor_facts: None,
            source_types: None,
            source_inherited: false,
            overwrite_processing: false,
            decision_scope: DecisionScope::default(),
        }
    }

    pub(super) fn with_decision_scope(mut self, scope: DecisionScope) -> Self {
        self.decision_scope = scope;
        self
    }

    /// Resume the same effect's pending processing without borrowing a new live source.
    pub(super) fn scheduled(by: &'s EventEffect, registry: &Registry) -> Self {
        let mut source = Self::effect(&by.source, BoxIdx::Keyword);
        source.pending_origin = Some(by);
        source.actor = by.actor;
        source.actor_facts = by.actor_facts.as_ref();
        source.granter = by.granter;
        if let Some(reference) = &by.effect_ref
            && let Some(card) = registry.get(&reference.card)
            && let Some(text) = card
                .effect_texts
                .iter()
                .find(|text| text.id == reference.id)
            && let Some(&index) = text.registrations.first()
        {
            let index = if index < card.effects.len() {
                BoxIdx::Effect(index)
            } else {
                source.option_side = true;
                BoxIdx::DualOption(index.saturating_sub(card.effects.len()))
            };
            source.program = Some((&reference.card, index));
            source.box_idx = index;
            source = source.with_registered_box(registry);
        }
        source.iid = by.source_iid;
        source
    }

    /// A DUAL card's Option-side source — typed as an Option card (Q6498).
    pub(crate) fn option_side(card: &'s str, box_idx: BoxIdx) -> Self {
        Self {
            card,
            pending_origin: None,
            display_grant: None,
            acquired: false,
            invoked_from: None,
            program: None,
            box_idx,
            option_side: true,
            granted: false,
            granter: None,
            when: None,
            inherited: false,
            link: false,
            iid: None,
            actor: None,
            actor_facts: None,
            source_types: None,
            source_inherited: false,
            overwrite_processing: false,
            decision_scope: DecisionScope::default(),
        }
    }

    /// A granted box's source (the DONOR card) — see the `granted` / `granter` fields.
    pub(crate) fn granted(card: &'s str, granter: Option<Pid>, box_idx: BoxIdx) -> Self {
        Self {
            card,
            pending_origin: None,
            display_grant: None,
            acquired: false,
            invoked_from: None,
            program: None,
            box_idx,
            option_side: false,
            granted: true,
            granter,
            when: None,
            inherited: false,
            link: false,
            iid: None,
            actor: None,
            actor_facts: None,
            source_types: None,
            source_inherited: false,
            overwrite_processing: false,
            decision_scope: DecisionScope::default(),
        }
    }

    /// Attach the resolving box's timing + WHICH text box holds it (the `cause_*` display
    /// context). Takes the [`ActiveAt`] rather than the derived flags: §4-3-3 and §4-3-5 are
    /// different relations and a caller handed two bools can swap them silently.
    pub(crate) fn resolving(mut self, when: When, active_at: ActiveAt) -> Self {
        self.when = Some(when);
        self.granted |= active_at == ActiveAt::Granted;
        self.inherited = active_at == ActiveAt::Inherited;
        self.link = active_at == ActiveAt::Link;
        self
    }

    /// Name the FIELD INSTANCE this box resolves from — see [`Self::iid`].
    pub(crate) fn on_instance(mut self, iid: Option<Iid>) -> Self {
        self.iid = iid;
        self.actor = iid;
        self
    }

    fn with_granted_source(mut self, source: Option<crate::state::GrantedSource>) -> Self {
        if let Some(source) = source {
            self.iid = source.iid;
            self.source_types = Some(source.types);
            self.source_inherited = source.inherited;
        }
        self
    }

    fn granted_source(self, board: Board<'_>, registry: &Registry) -> crate::state::GrantedSource {
        let source = self
            .with_registered_box(registry)
            .with_source_fallback(board, registry);
        crate::state::GrantedSource {
            iid: source.iid.filter(|_| !source.option_side),
            inherited: source.inherited || source.source_inherited,
            types: if source.option_side || source.inherited || source.link {
                source.card_types(board, registry)
            } else {
                source
                    .source_types
                    .unwrap_or_else(|| source.card_types(board, registry))
            },
        }
    }

    fn with_source_fallback(mut self, board: Board<'_>, registry: &Registry) -> Self {
        if !self.inherited
            && !self.link
            && let Some(card) = self.iid.and_then(|iid| board.live_field_top(registry, iid))
        {
            self.source_types = Some(EffectTypeSet::classify(
                card.into_card().definition().card_type,
                crate::state::SourceStanding::OffField,
            ));
        }
        self
    }

    pub(super) fn acting_as(mut self, actor: Option<Iid>, facts: Option<&'s CardAtEvent>) -> Self {
        self.actor = actor;
        self.actor_facts = facts;
        self
    }

    pub(super) fn event(
        self,
        board: Board<'_>,
        registry: &Registry,
        controller: Pid,
    ) -> EventEffect {
        EventEffect {
            display_origin: Some(self.field_origin(registry, controller)),
            source_iid: self.iid,
            source_types: Some(self.card_types(board, registry)),
            effect_ref: self.effect_ref(registry),
            source: self.card.to_owned(),
            actor: self.actor,
            controller,
            granter: self.granter,
            actor_facts: self
                .actor
                .and_then(|iid| CardAtEvent::capture_on(board, registry, iid))
                .or_else(|| self.actor_facts.cloned()),
        }
    }

    /// §18-2-4: mark this batch as an immediate-type effect's overwrite processing — see
    /// [`Self::overwrite_processing`].
    pub(crate) fn carrying_out_an_overwrite(mut self) -> Self {
        self.overwrite_processing = true;
        self
    }

    /// WHICH §15-2 EFFECT TYPES this effect counts as, for the §15-1-3 source-scoped immunities.
    /// A SET, because §4-3 lets a source be two at once, and the clauses are
    /// ADDITIVE, never an `else if` (ADR-0011 / ADR-0014: Q2229 rules that such a card's effect is
    /// a Digimon effect *and* a Tamer effect).
    ///
    /// The inputs are what the source IS RIGHT NOW plus whether the box is an inherited one —
    /// **not** the source card's printed category (ADR-0014 red line 1). The printed category is
    /// consulted only where there is no field instance to ask, and even then it cannot produce a
    /// type outside [`EffectType`]'s three (red line 3).
    ///
    /// * A DUAL card's Option-side ops (a §9-1 use or an `Op::ActivateOptionSideMain` activation)
    ///   are EXACTLY `{Option}` — whatever the card's printed `card_type` says (D7, Q6496/Q6498),
    ///   and deliberately NOT the print UNIONED in: a DUAL card prints `Digimon`, and unioning it
    ///   would start barring its Option-side effects under "isn't affected by your opponent's
    ///   Digimon effects" — a bar the official answer does not give.
    /// * An INHERITED box always CONTAINS `Digimon` (§15-3-2, ADR-0013: "regardless of the
    ///   digivolution card's card category"), so a Digi-Egg lying in the digivolution cards puts
    ///   out its host's Digimon effect. `self.card` is deliberately NOT rewritten to the host
    ///   (ADR-0013 red line 2): §15-3-4 keeps "this card" pointing at the digivolution card
    ///   itself, which ＜Fortitude＞/＜Ascension＞ act on. Two fields, both live.
    /// * A source standing on the field is asked the LIVE questions, each independently: a Digimon
    ///   (§15-2-1-1's second column — which is where a field Digi-Egg lands via §4-2-1, e.g.
    ///   BT22-007 Mother Eater) adds `Digimon`; a Tamer adds `Tamer`; an Option top adds `Option`.
    ///   A Tamer an effect treats as a Digimon answers YES to two of them and gets both — real
    ///   card: BT13-099 Spencer Damon, whose own `[End of Your Turn]` makes it a 3000-DP Digimon
    ///   and whose `[All Turns]` −1000 DP then resolves as a Digimon's effect as well as a
    ///   Tamer's.
    /// * With no live source, use the actual source's saved printed category. Old installed
    ///   grants without saved source identity use the donor's category (`EffectTypeSet::classify`).
    /// * An empty set = nothing can be claimed (the card is not in the registry, or it is an
    ///   off-field Digi-Egg card, which §15-2 gives no effect type); every clause misses, the same
    ///   fail-open the old `None` had.
    ///
    /// The ONE mapping: the apply-time check (`Sim::immune_to_current_effect`) and the
    /// [`crate::EffectProvenance`] a buff records for the §15-15-5 read-time gate must classify a
    /// source identically, or an effect could be barred at one and let through at the other. What
    /// immunity then does with the answer is bar the EFFECT, never the choice (Q6088 — see
    /// [`crate::state::immunity_bars_source`]).
    pub(crate) fn card_types<'g>(&self, game: Board<'g>, registry: &'g Registry) -> EffectTypeSet {
        if let Some(types) = self.pending_origin.and_then(|by| by.source_types) {
            return types;
        }
        // Asked first and alone: Q6496/Q6498 give the Option side EXACTLY `{Option}`.
        if self.option_side {
            return EffectTypeSet::of(EffectType::Option);
        }
        let mut set = EffectTypeSet::EMPTY;
        if self.inherited || self.source_inherited {
            set = set.with(EffectType::Digimon);
        }
        // `FieldCard::at`, not `in_battle`: §4-2-1 says "on the field", and the glossary's own
        // entry for the term Digimon reads "Digimon/Digi-Egg cards currently in the battle OR
        // BREEDING area" — a `{Breeding}` box is exactly the kind §3-4-7-3 lets act there.
        match self.iid.and_then(|i| game.live_field_top(registry, i)) {
            Some(live) => {
                // Three independent questions (ADR-0011 red line 1). `is_field_digimon` is the
                // §4-3-1 one — printed Digimon or Digi-Egg, plus the N4 treat-as-Digimon marker.
                if live.is_digimon() {
                    set = set.with(EffectType::Digimon);
                }
                if live.is_tamer() {
                    set = set.with(EffectType::Tamer);
                }
                if live.is_option() {
                    set = set.with(EffectType::Option);
                }
            }
            None => {
                if let Some(types) = self.source_types {
                    return set.union(types);
                }
                let card_type = (if self.inherited || self.link {
                    None
                } else {
                    self.actor_facts.and_then(|facts| facts.printed_card_type)
                })
                .or_else(|| registry.get(self.card).map(|card| card.card_type));
                if let Some(card_type) = card_type {
                    set = set.union(EffectTypeSet::classify(
                        card_type,
                        crate::state::SourceStanding::OffField,
                    ));
                }
            }
        }
        set
    }

    /// The §15-15-5 provenance a buff applied by this effect carries: its `controller` plus
    /// [`Self::card_types`].
    pub(crate) fn provenance<'g>(
        &self,
        controller: Pid,
        game: Board<'g>,
        registry: &'g Registry,
    ) -> EffectProvenance {
        EffectProvenance {
            source_iid: self.iid,
            granter: controller,
            source_types: self.card_types(game, registry),
        }
    }

    /// The trace's source column: `card#<box>`, so the coverage anchor can tell WHICH box
    /// of the card produced a record, not just that some box did.
    #[cfg(test)]
    pub(crate) fn traced(&self) -> String {
        format!("{}#{}", self.card, self.box_idx.suffix())
    }
}

/// One simulation pass over a CLONE of the committed game (the "draft"). All its
/// processing returns `Result<_, NeedDecision>`: a `?` anywhere unwinds the whole
/// draft so [`Engine::advance`] can pause without saving any half-done state.
/// `used` threads answer consumption across every choice of the whole action.
///
/// Internal to the crate: [`Engine`] constructs one per `advance` and the ONLY
/// entry point exposed to it is [`Sim::run_action`]; every other method is a
/// private implementation detail.
pub(crate) struct Sim<'a> {
    loop_births: loop_certificate::BirthWitness,
    loop_execution: loop_execution::ExecutionJournal,
    payments: PaymentScopes,
    pub(crate) probe: Option<ProbeRun>,
    read_invocations: usize,
    /// Dynamically scoped op execution root. Restored even when a child asks a question.
    applying_read_root: Option<usize>,
    /// Completion ownership differs from an inline child's independent read scope.
    applying_completion_root: Option<usize>,
    pending_effect_attacks: Vec<(Option<usize>, attack::AttackContinuation)>,
    pub(crate) asking_read_scope: Option<(usize, usize)>,
    game: &'a mut Game,
    registry: &'a Registry,
    answers: &'a [Answer],
    used: usize,
    decisions: DecisionState,
    /// The player-facing fact stream recorded while resolving the action (the UI replays
    /// it on commit). WRITE-ONLY within the simulation — nothing here is ever read back,
    /// so it cannot affect resolution; the engine extracts it via [`Sim::take_events`]
    /// only when the action commits (a paused run's `Sim` is dropped, discarding its
    /// partial log). See [`ClientEvent`].
    events: EventLog,
    /// The refusals recorded while resolving the action: every board action a rule turned down,
    /// and WHY (see [`crate::FailReason`]). The sibling of [`Self::events`] in every respect —
    /// WRITE-ONLY within the simulation, extracted by [`Sim::take_refusals`], never stored in a
    /// [`crate::Continuation`], re-derived from scratch on every replay pass.
    ///
    /// It exists because a board and an event tail cannot say why nothing happened: the dry-run
    /// probe ([`crate::Engine::probe_choice_warnings`]) diffs exactly those two, so "the target is
    /// immune" and "the pile is already empty" reach it as the same silence. Deliberately NOT
    /// `ClientEvent`s: an event is a thing that HAPPENED and a refusal is the absence of one, so
    /// one stream would make every existing consumer (log, animation, frozen replay) responsible
    /// for filtering out non-events.
    ///
    /// Nothing in the rules may read this back. Stripping the whole channel must leave resolution
    /// and replay byte-identical — `sim::actual_operation_outcomes_tests` pins that.
    refusals: Vec<Refusal>,
    /// The [`ResolutionNote`]s recorded while resolving the action: display-only facts about how a
    /// resolution ENDED, which no op refused and no board diff shows (see [`crate::NoteKind`]).
    /// Same lifecycle and same invariants as [`Self::refusals`] — write-only inside the
    /// simulation, drained by [`Sim::take_notes`], never stored in a [`crate::Continuation`],
    /// re-derived from scratch on every replay pass.
    notes: Vec<ResolutionNote>,
    /// The [`EngineFault`] that abandoned this run, if one did. Set once, never cleared inside
    /// the simulation, and drained by [`Sim::take_fault`] where the engine drains the events —
    /// which is BEFORE the engine decides between commit and pause, so a fault cannot be
    /// overtaken by either. Transient like the other two channels (a replay pass re-derives it).
    fault: std::cell::Cell<Option<EngineFault>>,
    /// One frame per processing; simultaneous members share it, sequential operations do not.
    apply_frames: Vec<u64>,
    next_frame: u64,
    /// Rebuilt on replay; shared by nested reactions until the original cause resolves.
    immediate_window: Option<deletion::ImmediateWindow>,
    /// How deep the §15-8-5 "would trash digivolution cards" redirect is currently nested — a
    /// redirect's cost lands on the responder's own stack, and that trash re-opens the same
    /// window for the next responder. Bounded by [`deletion::MAX_REDIRECT_STEPS`]: two responders
    /// whose piles are entirely guarded never shrink, so the pair can trade the trash forever and
    /// the nesting is real Rust recursion. Transient, like `apply_frames`.
    redirect_depth: usize,
    /// Intermediate settled boards captured at batch boundaries (see [`crate::BoardFrame`]).
    /// A pure observation: recorded only when `record_frames` is on, never read back by
    /// resolution, and — like `events` — re-derived on every replay pass. Off by default so
    /// direct `Sim` construction (tests, cost previews) pays no clone cost; [`Engine`] opts in.
    frames: Vec<crate::BoardFrame>,
    /// Whether to capture [`Self::frames`] — set by the engine, defaults off.
    pub(crate) record_frames: bool,
}

use crate::decision::prompt::catalog::engine_sim_shared::PROBE_UNKNOWN;

use crate::decision::prompt::catalog::engine_sim_shared::PROBE_EFFECT;

// A warning owns one selected resolution and the reads it is allowed to make.
#[derive(Clone)]
pub(crate) struct ProbeRun {
    payment: Option<play::payable::PaymentProbe>,
    pub(crate) chooser: Pid,
    pub(crate) answer_index: usize,
    pub(crate) effect_stop: bool,
    pub(crate) hidden_stop: bool,
    pub(crate) read_stop: bool,
    pub(crate) asking_read_scope: Option<(usize, usize)>,
    baseline_sequence: Option<u64>,
    pub(crate) deep: bool,
    pub(crate) ordering_stop: bool,
    hidden_exit: bool,
    loop_cycle: Option<loops::CycleProbe>,
    // Only the op that encountered an unknown read owns an atomic rollback.
    hidden_rollback_frame: Option<u64>,
    pub(crate) stopped_before_answer: bool,
    parked: Vec<PendingEffect>,
}

impl ProbeRun {
    pub(crate) fn new(chooser: Pid, answer_index: usize) -> Self {
        Self {
            chooser,
            answer_index,
            payment: None,
            effect_stop: true,
            hidden_stop: true,
            read_stop: true,
            asking_read_scope: None,
            baseline_sequence: None,
            deep: false,
            ordering_stop: false,
            hidden_exit: false,
            loop_cycle: None,
            hidden_rollback_frame: None,
            stopped_before_answer: false,
            parked: Vec::new(),
        }
    }

    fn after_answer(&self, used: usize) -> bool {
        self.deep || used > self.answer_index
    }

    fn pause(&self, prompt: &PromptText) -> NeedDecision {
        NeedDecision::new(Decision {
            chooser: self.chooser,
            kind: DecisionKind::YesNo,
            prompt: DecisionPrompt::system_with_label(PickIntent::Choose, prompt.clone()),
        })
    }
}

mod assembly;
mod attack;
mod buffs;
pub use buffs::Buff;
use buffs::KeywordGrant;
pub(in crate::internals) use buffs::{PreparedBuff, PreparedSecurityBuff};
mod checkpoint;
// The protection checkpoint's answer, read by the op dispatcher in the sibling `ops`.
use checkpoint::Checked;
use deletion::PileExit;
use triggers::PlacedUnder;
mod deletion;
mod leave;
mod loop_certificate;
mod loop_execution;
mod loop_lifetimes;
mod loop_procedure;
mod loop_processing;
mod loop_word;
mod loops;
use leave::{BattleMove, MoveDestination};
// N11b: the attack-legality waiver bundle, shared by the sibling domain files (the
// `Action::Attack` dispatch here, the op handlers, and their tests).
pub(crate) use attack::AttackFlags;
mod digivolve;
pub(in crate::internals) use digivolve::DigivolveOrigin;
mod economy;
mod effect_box;
mod effect_probe;
mod ops;
mod owned_reveal;
mod placement_order;
use placement_order::PlacementDestination;
mod play;
pub use play::{CardPlay, CardPlayData, CardPlayFacts, CardPlayFactsData};
mod preview;
mod protection;
mod reveal;
mod security;
mod security_ops;
use effect_probe::EffectProbe;
pub(in crate::internals) use effect_probe::ProbeVerdict;
pub(in crate::internals) use triggers::RunPermit;
mod triggers;
// The run-site identity every effect-run site keeps for its `Then` continuations.
pub(crate) use triggers::RunSite;
use triggers::{Activation, ReplacementWindow};
mod pending_processing;
mod stack_top_movement;
mod turn;
mod under_cards;
use under_cards::NamedPick;
mod xros_link;
// ADR 0009: THE zone exit — the only file allowed to remove from / mid-insert into
// the nine card zones (it rewrites every pending's ZoneAnchor as it does). `pub(in
// crate::internals)` so the §5-2 pre-game setup in `state.rs` routes through the same door.
mod deck_trash;
#[cfg(test)]
mod deck_trash_tests;
mod placement;
#[cfg(test)]
mod repeated_hudie_effect_tests;
pub(in crate::internals) mod zone_exit;
mod zone_moves;

// The engine-built label builders, for the guard that holds their brackets to the display
// table. Test-only: nothing in the shipped engine needs the labels a card COULD show.
#[cfg(test)]
pub(crate) use deletion::every_partition_label;
#[cfg(test)]
pub(crate) use digivolve::every_requirement_label;
#[cfg(test)]
pub(crate) use xros_link::every_xros_label;

impl Reader<'_> {
    fn has_dp(&self, iid: Iid) -> bool {
        self.board.has_dp(self.registry, iid)
    }

    fn card_ref(&self, iid: Iid) -> CardRef {
        CardRef {
            iid: Some(iid),
            card: field_top_card(self.game, iid).map(FieldTop::into_face),
        }
    }
}

impl Reader<'_> {
    fn dp(&self, iid: Iid) -> Option<i32> {
        self.board.dp(self.registry, iid).raw()
    }

    fn effective_dp(&self, iid: Iid) -> i32 {
        self.board.effective_dp(self.registry, iid)
    }
}

#[cfg(test)]
mod attack_and_digivolution_effects_tests;
#[cfg(test)]
mod conditional_grants_tests;
#[cfg(test)]
mod deferred_leave_and_placement_tests;
#[cfg(test)]
mod deletion_cap_and_zone_locks_tests;
#[cfg(test)]
mod material_save_and_redirection_tests;
#[cfg(test)]
mod placement_and_arrival_reactions_tests;
#[cfg(test)]
mod security_add_and_card_movement_tests;
#[cfg(test)]
mod spirit_evolution_and_attacks_tests;
// DigiXros material permissions, wildcards, under-Tamer placement, and staging.
#[cfg(test)]
mod breeding_reactions_and_play_cost_tests;
#[cfg(test)]
mod live_card_overrides_tests;
#[cfg(test)]
mod staged_digixros_tests;
#[cfg(test)]
mod tamer_treatment_and_security_tests;

#[cfg(test)]
mod mind_link_and_breeding_discount_tests;

#[cfg(test)]
mod future_leave_and_text_lines_tests;

// Exercises BT17 mechanisms through real engine paths.
#[cfg(test)]
mod deletion_replacement_and_dna_resume_tests;

#[cfg(test)]
mod iceclad_and_live_predicates_tests;

// Deletion caps, face-up security placement, Option trash triggers, paid material permits,
// and repeated Alliance grants.
#[cfg(test)]
mod deletion_bonus_and_alliance_tests;
#[cfg(test)]
mod execute_and_dna_material_tests;

#[cfg(test)]
mod tamer_evolution_and_progress_tests;

// The §15-8-5 redirect nesting bound: a chain that cannot converge abandons the action.
#[cfg(test)]
mod redirect_chain_tests;
// The `Then` step bound: a chain past it abandons the action instead of resolving a prefix.
#[cfg(test)]
mod then_chain_tests;

// The breeding area's §4-3-3 position split: a printed `{Breeding}` box is live only off the
// stack's top card, an inherited one from any digivolution card (Q4943).
#[cfg(test)]
mod breeding_scope_tests;

#[cfg(test)]
mod decode_and_pile_cleanup_tests;

#[cfg(test)]
mod security_orientation_and_attack_limits_tests;

#[cfg(test)]
mod hand_trash_and_evolution_cost_tests;

#[cfg(test)]
mod ascension_and_link_provenance_tests;

#[cfg(test)]
mod link_cost_and_self_placement_tests;

#[cfg(test)]
mod effect_battle_and_free_play_tests;

#[cfg(test)]
mod blind_placement_and_leave_reactions_tests;
#[cfg(test)]
mod dual_card_play_restrictions_tests;
#[cfg(test)]
mod effect_order_picker_tests;
#[cfg(test)]
mod engage_and_material_conditions_tests;
#[cfg(test)]
mod granted_effect_ownership_tests;
#[cfg(test)]
mod inert_options_and_prompt_gates_tests;
#[cfg(test)]
mod inherited_decode_source_tests;
#[cfg(test)]
mod inherited_observer_removal_tests;
#[cfg(test)]
mod keyword_activation_logging_tests;
#[cfg(test)]
mod leave_reaction_picker_tests;
#[cfg(test)]
mod link_trash_and_effect_cost_tests;
#[cfg(test)]
mod memory_and_attack_context_tests;
#[cfg(test)]
mod raid_ties_and_armor_purge_tests;
#[cfg(test)]
mod serial_effect_advisories_tests;
#[cfg(test)]
mod shared_usage_and_partition_tests;
#[cfg(test)]
mod would_leave_self_tests;

// A 0-DP rule deletion names the effect that pushed it there, over a display-only
// channel — the rules channel (`by_player` / `source`, which drive ＜Decoy＞ and §15-1-3) stays
// empty, exactly as §17-1-3-1 requires.
#[cfg(test)]
mod aura_recipient_tests;
#[cfg(test)]
mod persistent_entry_grouping_tests;
#[cfg(test)]
mod phase_lock_lifetimes_tests;
#[cfg(test)]
mod rule_check_attribution_tests;
#[cfg(test)]
mod start_of_turn_processing_tests;

#[cfg(test)]
mod deletion_prompt_causes_tests;

#[cfg(test)]
mod grouped_reveal_provenance_tests;
#[cfg(test)]
mod reveal_before_choice_tests;
#[cfg(test)]
mod reveal_candidate_details_tests;
#[cfg(test)]
mod reveal_prompt_provenance_tests;
#[cfg(test)]
mod revealed_card_overrides_tests;

#[cfg(test)]
mod digivolution_source_area_tests;

#[cfg(test)]
mod digivolution_discount_consumption_tests;

// The engine facts second read-source round rests on.
#[cfg(test)]
mod pile_membership_and_hand_arrivals_tests;

#[cfg(test)]
mod grouped_role_decisions_tests;

#[cfg(test)]
mod committed_board_frames_tests;

#[cfg(test)]
mod granted_effect_immunity_tests;

#[cfg(test)]
mod committed_effect_coverage_tests;
#[cfg(test)]
mod interrupted_digivolution_tests;
#[cfg(test)]
mod movement_restrictions_tests;
#[cfg(test)]
mod partition_batch_redirect_tests;
#[cfg(test)]
mod timed_modifier_immunity_tests;

#[cfg(test)]
mod own_turn_scheduled_leave_tests;

#[cfg(test)]
mod aura_immunity_tests;

#[cfg(test)]
mod timed_markers_and_immunity_tests;

#[cfg(test)]
mod deferred_deletion_immunity_tests;

#[cfg(test)]
mod unsuspend_marker_expiration_tests;

#[cfg(test)]
mod cost_reduction_immunity_tests;

impl<'a> Sim<'a> {
    /// Preserve the asking effect's origin for decisions raised inside an Op.
    pub(super) fn effect_prompt(
        &self,
        source: Option<EffectSource<'_>>,
        intent: PickIntent,
        label: &PromptText,
    ) -> DecisionPrompt {
        let Some(source) = source else {
            return DecisionPrompt::system_labeled(intent, String::new(), label.clone());
        };
        let printed_on = if let Some(donor) = source.invoked_from {
            Some(crate::ctx::PrintedOn::invoked(donor.to_owned()))
        } else if source.link {
            Some(crate::ctx::PrintedOn::link(source.card.to_owned()))
        } else if source.inherited {
            Some(crate::ctx::PrintedOn::inherited(source.card.to_owned()))
        } else {
            None
        };
        let face = if printed_on.is_some() {
            source
                .iid
                .and_then(|iid| self.top_face(iid))
                .unwrap_or_else(|| source.card.to_owned())
        } else {
            source.card.to_owned()
        };
        DecisionPrompt::effect(
            Some(face),
            source.when.and_then(EffectTiming::from_when),
            source.iid,
            printed_on,
            intent,
            Some(label.clone()),
        )
    }

    fn read_answer<T>(
        &mut self,
        scope: DecisionScope,
        chooser: Pid,
        decline: Option<Answer>,
        automatic: Option<Answer>,
        parse: impl FnMut(&Answer) -> Option<T>,
    ) -> Option<T> {
        crate::decision::gateway::read(
            self.answers,
            &mut self.used,
            Some(&self.decisions),
            AnswerPolicy {
                chooser,
                scope,
                decline,
                automatic,
            },
            parse,
        )
    }
    /// Build a fresh pass over `game` (a draft clone owned by the caller), replaying
    /// `answers`. The answer cursor starts at 0.
    #[cfg(test)]
    pub(crate) fn test_cost_body(
        effect: &'static Effect,
        ctx: &ActivationCtx,
        answers: &[Answer],
    ) -> Result<(Outcome, Game), NeedDecision> {
        let mut game = ctx.runtime_board().raw().clone();
        let site = RunSite::new(
            effect,
            ctx.runtime_actor(),
            None,
            ctx.controller,
            ctx.event
                .clone()
                .map_references(&mut crate::internals::reference::LowerReferences::new(
                    ctx.reference_game(),
                ))
                .unwrap(),
        );
        let mut sim = Sim::new(&mut game, ctx.registry.raw(), answers);
        let outcome = sim.run_at(&site)?;
        let (terminal, _) = sim.resolve_body(outcome, &site, |sim, ops| {
            sim.apply_sequence(ops, None, ctx.controller, 0)
        })?;
        Ok((terminal.test_outcome(), game))
    }

    pub(crate) fn new(game: &'a mut Game, registry: &'a Registry, answers: &'a [Answer]) -> Self {
        game.ensure_card_ids();
        game.ensure_pending_sequences();
        let identity_fault = game.identity_fault();
        Sim {
            loop_births: loop_certificate::BirthWitness::from_game(game),
            loop_execution: loop_execution::ExecutionJournal::default(),
            payments: PaymentScopes::default(),
            probe: None,
            read_invocations: 0,
            applying_read_root: None,
            applying_completion_root: None,
            pending_effect_attacks: Vec::new(),
            asking_read_scope: None,
            registry,
            answers,
            used: 0,
            decisions: DecisionState::default(),
            events: EventLog::default(),
            refusals: Vec::new(),
            notes: Vec::new(),
            fault: std::cell::Cell::new(identity_fault),
            apply_frames: Vec::new(),
            next_frame: 0,
            immediate_window: None,
            redirect_depth: 0,
            game,
            frames: Vec::new(),
            record_frames: false,
        }
    }

    /// Take the recorded [`ClientEvent`] log, leaving an empty one. The engine calls this
    /// once, on commit, to hand the action's facts to the UI.
    pub(super) fn flush_inspections(&mut self) {
        for event in self.decisions.take_inspections() {
            self.events.push_private(event);
        }
    }

    pub(crate) fn take_events(&mut self) -> EventLog {
        self.flush_inspections();
        std::mem::take(&mut self.events)
    }

    fn queue_pending(&mut self, pe: PendingEffect) -> Result<(), NeedDecision> {
        if pe.kind == PendingKind::Effect
            && let Some(eff) = self.resolve(&pe.source, pe.effect_idx)
        {
            if !crate::state::turn_scope_active(self.game.turn, pe.controller, eff.turn) {
                return Ok(());
            }
            if self.at_cap(&pe.source, pe.effect_idx, eff, pe.origin.clone()) {
                return Ok(());
            }
            if let Some(EffectCondition::AtTrigger(test)) = eff.condition {
                let reads = self.query_reads(None);
                let site = RunSite::pending(eff, &pe, self.game);
                let ctx = Ctx::new(
                    self.game,
                    self.registry,
                    pe.iid,
                    self.run_display_source(&site, false),
                    pe.controller,
                    pe.event.clone(),
                    eff.when,
                    self.run_printed_on(&site),
                    self.run_security_slot(&site),
                    self.run_hand_index(&site),
                    &[],
                    0,
                )
                .with_probe_reads(reads.as_ref())
                .with_read_fault(Some(&self.fault))
                .with_deletion_source(self.run_deletion_source(&site));
                let eligible = test(&ctx);
                self.finish_reads(reads.as_ref())?;
                if !eligible {
                    return Ok(());
                }
            }
        }
        if let Err(fault) = self.game.push_pending(pe) {
            self.fault.set(self.fault.get().or(Some(fault)));
        }
        Ok(())
    }

    fn queue_effects(
        &mut self,
        pending: impl IntoIterator<Item = PendingEffect>,
    ) -> Result<(), NeedDecision> {
        for pe in pending {
            self.queue_pending(pe)?;
        }
        Ok(())
    }

    // Restrict before entering a reentrant drain, not after its siblings have run.
    fn restrict_probe_pending(&mut self) {
        let Some(p) = &mut self.probe else {
            return;
        };
        if !p.effect_stop || !p.after_answer(self.used) {
            return;
        }
        let Some(baseline) = p.baseline_sequence else {
            return;
        };
        let mut descendants = Vec::new();
        for pe in self.game.pending.drain(..) {
            if pe.sequence <= baseline {
                p.parked.push(pe);
            } else {
                descendants.push(pe);
            }
        }
        self.game.pending = descendants;
    }

    pub(crate) fn restore_probe_siblings(&mut self) {
        if let Some(probe) = &mut self.probe {
            self.game
                .pending
                .splice(0..0, std::mem::take(&mut probe.parked));
        }
    }

    /// Take the recorded [`Refusal`]s, leaving an empty list. Paired with [`Sim::take_events`]:
    /// the engine takes both off the same run, on the same two paths (commit and pause).
    pub(crate) fn take_refusals(&mut self) -> Vec<Refusal> {
        std::mem::take(&mut self.refusals)
    }

    /// Take the recorded [`ResolutionNote`]s, leaving an empty list. Drained on the same two
    /// paths as the events and refusals.
    pub(crate) fn take_notes(&mut self) -> Vec<ResolutionNote> {
        std::mem::take(&mut self.notes)
    }

    fn allocate_instance_id(&mut self, body: &CardInstance) -> Option<Iid> {
        if self.fault.get().is_some() {
            return None;
        }
        let iid = self.game.next_iid;
        let Some(next) = iid.checked_add(1) else {
            self.fault.set(Some(EngineFault::InvalidCardIdentity));
            return None;
        };
        self.game.next_iid = next;
        self.loop_births.record_field(iid, body);
        Some(iid)
    }

    /// Take the [`EngineFault`] that abandoned this run, if any. Taken on the SAME two paths as
    /// the events and refusals, and read before either of them is used — see [`Sim::fault`].
    pub(crate) fn take_fault(&mut self) -> Option<EngineFault> {
        self.fault.take().or_else(|| self.game.identity_fault())
    }

    /// Record that a board action on `iid` refused, and why (see [`Refusal`]). Call it AT the
    /// line that refuses, so the reason is the one that line actually tested rather than a guess
    /// reconstructed by the caller from a boolean. Display-only: this may never gate anything.
    pub(super) fn selected_under_position(
        &mut self,
        card: SelectedUnderCard,
        empty: FailReason,
    ) -> Option<usize> {
        let position = card.resolve(self.game);
        if position.is_none() {
            let reason = if crate::state::field_instance(self.game, card.host()).is_none() {
                FailReason::Gone
            } else {
                empty
            };
            self.refuse(Some(card.host()), reason);
        }
        position
    }

    pub(super) fn refuse(&mut self, iid: Option<Iid>, reason: FailReason) {
        self.refusals.push(Refusal::new(iid, reason));
    }

    /// The "shrugged it off" line: `card` stayed where it was against `source`'s effect. The one
    /// place that spells it, so the checkpoint and the two handlers that answer a per-card guard
    /// after the pick cannot drift apart on the wording.
    pub(super) fn say_unaffected(&mut self, card: CardRef, source: impl Into<CardRef>) {
        self.events.push(ClientEvent::EffectUnaffected {
            card,
            source: source.into(),
        });
    }

    /// A protection refusal that happens OUTSIDE the checkpoint, told the same way: the "shrugged
    /// it off" line, then the refusal. Its callers are all `Sim::delete`, the one funnel the
    /// checkpoint cannot own — fourteen of its fifteen callers never reach the dispatcher, and it
    /// reads the deletion's cause-player. Silent without a `source` — a battle or rule departure
    /// has no effect to be unaffected by.
    pub(super) fn refuse_immune(&mut self, iid: Iid, source: Option<EffectSource<'_>>) {
        if let Some(source) = source {
            let card = self.card_ref(iid);
            self.say_unaffected(card, source);
        }
        self.refuse(Some(iid), FailReason::Immune);
    }

    /// The refusal for a pick the per-card guard held. §15-15-5: the card that "can still be
    /// chosen, but isn't affected" is the DIGIVOLUTION CARD, so each one the player picked and the
    /// guard kept gets its own line, in pick order; `iid` is only the Digimon whose stack kept
    /// them, and the op still refuses once. Two entry points, both settling a guard that only the
    /// player's pick can resolve: the 「選んで」 trash, through the dispatcher, and the
    /// ＜Fragment≪n≫＞ reaction, through the delete path's prevent poll — a §16-37 keyword
    /// reaction is not an op, so it never reaches the dispatcher.
    pub(super) fn refuse_immune_chosen(
        &mut self,
        iid: Iid,
        chosen: &[CardId],
        source: Option<&str>,
    ) {
        self.say_unaffected_cards(chosen, source);
        self.refuse(Some(iid), FailReason::Immune);
    }

    /// §15-15-5 per card: each digivolution card the player picked and the guard kept gets its
    /// own line, whether or not the rest of the pick went — the refusal is a separate question
    /// (only a pick that took NOTHING refuses). Silent without a `source`: a rule departure has
    /// no effect to be unaffected by.
    pub(super) fn say_unaffected_cards(&mut self, cards: &[CardId], source: Option<&str>) {
        if let Some(source) = source {
            for card in cards {
                let src = CardRef::named(source.to_owned());
                self.say_unaffected(CardRef::named(card.clone()), src);
            }
        }
    }

    /// §15-7-2: `source`'s "by X" cost was not executed (in full), so nothing after it happened.
    /// One line, shared by every payer — an effect's `Outcome::PaidSequence`, a card's `Outcome::Prevent`
    /// cost, the ＜Fragment≪n≫＞ payment and a clicked `[Counter]` that had nothing to pay with —
    /// pushed after the cost's own facts so the log explains the benefit that never came.
    pub(super) fn say_processing_condition_unmet(&mut self, source: CardRef, owner: Pid) {
        self.events
            .push(ClientEvent::ProcessingConditionUnmet { source, owner });
    }

    /// §15-7-5: the "by X" content WAS executed in full and the processing after it did nothing.
    /// The log half of [`crate::NoteKind::PaidForNothing`] — the note stays the probe's channel
    /// (it is a stable prefix the dry-runs read), this is what the player and the replay see.
    /// §8-1-2-6: the chosen digivolution line no longer holds after the §15-8-5 window, so the
    /// card goes back where it came from. A requirement, not a cost — a separate line from
    /// [`Sim::say_processing_condition_unmet`], and named for the effect, not for its target.
    pub(super) fn say_digivolution_requirement_lost(
        &mut self,
        source: CardRef,
        from: CardRef,
        card: CardRef,
        owner: Pid,
    ) {
        self.events.push(ClientEvent::DigivolutionRequirementLost {
            source,
            from,
            card,
            owner,
        });
    }

    pub(super) fn say_paid_for_nothing(&mut self, source: CardRef, owner: Pid) {
        self.events
            .push(ClientEvent::PaidForNothing { source, owner });
    }

    /// Take the captured intermediate boards (see [`crate::BoardFrame`]); empty when
    /// `record_frames` is off. Paired with [`Sim::take_events`] — the frames' `events_len`
    /// indices refer to the list that call returns.
    pub(crate) fn take_frames(&mut self) -> Vec<crate::BoardFrame> {
        std::mem::take(&mut self.frames)
    }

    /// True while the board must NOT be photographed: inside a §15-8 rules batch. Every
    /// rule-simultaneous group now IS an `apply_frames` batch (the §17 sweep and the
    /// §14-2-2 mutual battle destruction each push their own), so no separate
    /// observation-only hold is needed.
    fn capture_held(&self) -> bool {
        !self.apply_frames.is_empty()
    }

    /// Capture a settled intermediate board, if anything new happened. A no-op unless
    /// recording is on, the board is OUTSIDE every simultaneity grouping ([`Sim::capture_held`])
    /// — a batch's events share the batch-end board, and a mid-batch capture would show half
    /// a mutation — and at least one event landed since the last capture. Emit sites
    /// themselves never call this: events are pushed mid-mutation, so the capture points are
    /// the CLOSED batch boundaries (see `crate::frame` for the list).
    pub(super) fn mark_settled(&mut self) {
        if !self.record_frames || self.capture_held() {
            return;
        }
        let n = self.events.len();
        if n > self.frames.last().map_or(0, |f| f.events_len) {
            self.frames.push(crate::BoardFrame {
                events_len: n,
                kind: crate::FrameKind::Settled,
                board: self.game.clone(),
            });
        }
    }

    /// Capture the §6-6 turn-handover board UNCONDITIONALLY (no new-event gate): the
    /// handover mutates turn/phase/locks without emitting any event, so the flip would
    /// otherwise have no frame of its own. Still suppressed inside a simultaneity grouping
    /// (never the case on the handover path; defensive).
    pub(super) fn mark_turn_handover(&mut self) {
        if !self.record_frames || self.capture_held() {
            return;
        }
        self.frames.push(crate::BoardFrame {
            events_len: self.events.len(),
            kind: crate::FrameKind::TurnHandover,
            board: self.game.clone(),
        });
    }

    /// Resolve one [`Action`] to the next stable state (the sole entry point).
    pub(crate) fn run_action(&mut self, action: &Action) -> Result<(), NeedDecision> {
        if self.fault.get().is_some() || self.game.result.is_some() {
            return Ok(());
        }
        // B1 no-panic: a deserialized `Game` could carry an out-of-range `turn`; every
        // internal `players[t]` / `1 - t` read derives from it by induction (setup clamps,
        // handover flips 0↔1), so reject the whole action once at the boundary.
        if self.game.turn >= 2 {
            return Ok(());
        }
        // B1 no-panic: a malformed-but-serde-valid `Action` carrying an out-of-range
        // player id must NOT index-panic into `[Player; 2]` — reject it as a no-op.
        // (`iid`-carrying actions are safe: `find_instance` returns None for unknown ids.)
        let bad_player = match action {
            Action::PlayFromHand { player, .. }
            | Action::ActivateHandMain { player, .. }
            | Action::ActivateTrashMain { player, .. }
            | Action::Digivolve { player, .. }
            | Action::UseOption { player, .. }
            | Action::Link { player, .. }
            | Action::DigiXros { player, .. }
            | Action::Assembly { player, .. }
            | Action::DnaDigivolve { player, .. }
            | Action::BurstDigivolve { player, .. }
            | Action::AppFusion { player, .. } => *player >= 2,
            _ => false,
        };
        if bad_player {
            return Ok(());
        }
        // Replays used to prove preparation already carry a probe. Do not recursively
        // start another declaration search or alter a warning's own read boundary.
        if self.probe.is_none()
            && !Self::declaration_payment_allows(self.game, self.registry, action)
        {
            return Ok(());
        }
        self.refresh_persistent_order()?;
        match action {
            Action::PlayFromHand { player, idx } => self.play_from_hand(*player, *idx)?,
            Action::ActivateMain { iid } => self.activate_main(*iid)?,
            Action::ActivateHandMain { player, hand_idx } => {
                self.activate_hand_main(*player, *hand_idx)?
            }
            Action::ActivateTrashMain { player, trash_idx } => {
                self.activate_trash_main(*player, *trash_idx)?
            }
            Action::Digivolve {
                player,
                hand_idx,
                target,
            } => {
                let scope = triggers::RunScope::default();
                self.begin_run(&scope);
                let result = self.digivolve(*player, *hand_idx, *target, false);
                self.finish_scope(&scope, result)?;
            }
            Action::UseOption { player, hand_idx } => self.use_option(*player, *hand_idx)?,
            Action::Link {
                player,
                source,
                target,
            } => self.link(*player, *source, *target)?,
            Action::AdvancePhase => self.advance_phase()?,
            Action::Pass => self.pass()?,
            Action::Attack { attacker, target } => {
                self.attack(*attacker, *target, AttackFlags::NORMAL, 0)?;
            }
            Action::DigiXros {
                player,
                hand_idx,
                materials,
            } => self.digixros(*player, *hand_idx, materials)?,
            Action::Assembly {
                player,
                hand_idx,
                trash_indices,
            } => self.assembly(*player, *hand_idx, trash_indices)?,
            Action::DnaDigivolve {
                player,
                hand_idx,
                sources,
            } => self.dna_digivolve(*player, *hand_idx, *sources)?,
            Action::BurstDigivolve {
                player,
                hand_idx,
                target,
                tamer,
            } => self.burst_digivolve(*player, *hand_idx, *target, *tamer)?,
            Action::AppFusion {
                player,
                hand_idx,
                target,
                link_from,
            } => self.app_fusion(*player, *hand_idx, *target, *link_from)?,
            Action::OpenTurn => {
                // The system turn-opening step. Legitimate ONLY on a freshly
                // handed-over board (the engine chains it at `Phase::Unsuspend`); anywhere
                // else — Main, but also a crafted external submission during Draw/Breeding —
                // it must be a TOTAL no-op: falling through to the epilogue would act as a
                // free Pass, and running the opening loop mid-Breeding would skip the
                // player's hatch/move choice. The api layer never gates on legal_actions,
                // so this engine-side guard is the only defense.
                if self.game.phase != Phase::Unsuspend {
                    return Ok(());
                }
                self.open_turn_to_main()?;
            }
        }
        self.settle()?;
        // §6-1-4 / §6-6: after the action resolves, if the turn-end condition holds
        // (memory on the opponent's side), run the END-OF-TURN processing — the handover
        // included — inside this same action (§6-6-2: the ending turn's resolution belongs
        // to it). The NEW turn's opening is NOT run here: the action commits at the
        // handover and the engine chains a separate `Action::OpenTurn` step.
        self.end_turn_if_over()?;
        // Frame flush: bind any event past the last capture to the action's end state, so
        // every event of a committed run has a settled board. REDUNDANT today — `settle`
        // marks after its own drain, and the only later emitters (the end-of-turn drains)
        // are followed by the handover frame — and deleting it fails no test. Kept as the
        // cheap invariant guard for future paths, not because a path needs it now.
        self.mark_settled();
        // §17-1-3-2 / §1-2: only a decided game may commit an unplaced Option top.
        #[cfg(test)]
        assert!(
            self.game.result.is_some() || self.every_option_top_is_effect_placed(),
            "a surfaced Option top reached a live-game commit"
        );
        Ok(())
    }

    #[cfg(test)]
    fn every_option_top_is_effect_placed(&self) -> bool {
        self.game
            .players
            .iter()
            .flat_map(|p| p.battle.iter())
            .all(|i| {
                self.board(self.game.turn)
                    .is_battle_option(self.registry, i.iid)
                    || crate::FieldCard::in_battle(self.game, self.registry, i.iid)
                        .is_none_or(|c| !c.is_option())
            })
    }

    /// The top (current/face) card id of field instance `iid`, or `None` if it isn't
    /// on the board. The card shown as an on-field effect's source (a Digimon's current face,
    /// even for an inherited effect, which the prompt additionally tags with `inherited_from`).
    /// Covers the breeding area too: a breeding-area responder (the BT22-007 Mother Eater
    /// rescuer) raises decisions and effect events like any other instance — battle-only
    /// resolution left their prompts source-less, an unexplained ask.
    fn top_card(&self, iid: Iid) -> Option<FieldTop> {
        field_top_card(self.game, iid)
    }

    /// The face field instance `iid` currently shows, for DISPLAY — an event's source card, a
    /// prompt's source, an attack's frozen faces. Attribution, never a rules read: the printed
    /// definition of the same card is `top_card_def` / [`Board::live_top`], and
    /// [`FieldTop::into_face`] stays the one door out of a [`FieldTop`].
    fn top_face(&self, iid: Iid) -> Option<CardId> {
        Some(self.top_card(iid)?.into_face())
    }

    /// A log [`CardRef`] for field instance `iid`: its id (board link) + its current top card
    /// (name). The single source for "an instance → its log reference" — every event uses it.
    fn card_ref(&self, iid: Iid) -> CardRef {
        CardRef {
            iid: Some(iid),
            card: self.top_face(iid),
        }
    }

    fn resolve(&self, source: &str, idx: usize) -> Option<&'static Effect> {
        self.registry.get(source).and_then(|d| d.effects.get(idx))
    }

    /// §15-14-1 / B: has this effect reached its per-turn use cap? The single
    /// skip-check gate; [`crate::state::effect_at_cap`] is where the answer is computed.
    fn at_cap(&self, source: &str, idx: usize, eff: &Effect, origin: Option<EffectOrigin>) -> bool {
        crate::state::effect_at_cap(self.game, self.registry, source, idx, eff, origin)
    }

    /// The chain spine: log that `source`'s effect (timed by `when`, controlled by `owner`) is
    /// resolving, optionally `inherited_from` the digivolution host's top. The single
    /// [`ClientEvent::EffectActivated`] emit site, shared by the trigger resolver
    /// ([`Sim::run_effect`]), security-effect resolution, and Option use.
    #[allow(clippy::too_many_arguments)]
    fn push_effect_activated(
        &mut self,
        source: CardRef,
        owner: Pid,
        when: When,
        inherited_from: Option<CardRef>,
        granted: bool,
        link: bool,
        invoked_from: Option<CardRef>,
        effect_ref: Option<EffectRef>,
    ) {
        self.events.push(ClientEvent::EffectActivated {
            processing_label: None,
            effect_ref,
            source,
            owner,
            timing: EffectTiming::from_when(when),
            inherited_from,
            invoked_from,
            granted,
            link,
            prevent_kw: None,
        });
    }

    /// Name the immediate effect before its cost changes the board.
    fn push_poll_activated(
        &mut self,
        iid: Option<Iid>,
        source: &str,
        controller: Pid,
        eff: &'static Effect,
    ) {
        let (src, inherited_from) = self.prevent_src(iid, source, eff.active_at);
        // An `Outcome::Sequence` arm by definition did NOT prevent anything — a `When::WouldLeave`
        // OBSERVER must not surface with the Prevent tag (that label is reserved for the
        // accepted replacements, emitted by `push_prevent_activated`).
        let timing = EffectTiming::from_when(eff.when).filter(|t| *t != EffectTiming::Prevent);
        self.events.push(ClientEvent::EffectActivated {
            processing_label: None,
            effect_ref: self
                .registry
                .get(source)
                .and_then(|card| card.effect_ref_for(eff)),
            source: src,
            owner: controller,
            timing,
            inherited_from,
            granted: eff.active_at == ActiveAt::Granted,
            link: eff.active_at == ActiveAt::Link,
            invoked_from: None,
            prevent_kw: None,
        });
    }

    /// The `(source, inherited_from)` actor naming shared by the prevent emits: the
    /// responder's current field face, tagging `inherited_from` when the box is printed on
    /// an under card, else the card itself (trash / security responders).
    fn prevent_src(
        &self,
        iid: Option<Iid>,
        source: &str,
        active_at: ActiveAt,
    ) -> (CardRef, Option<CardRef>) {
        let top = iid.and_then(|i| self.top_face(i));
        let inherited = top.is_some()
            && (matches!(
                active_at,
                ActiveAt::Inherited | ActiveAt::Breeding | ActiveAt::Link | ActiveAt::Granted
            ) || top.as_deref() != Some(source));
        let src = if inherited {
            CardRef { iid, card: top }
        } else {
            CardRef {
                iid,
                card: Some(source.to_string()),
            }
        };
        (src, inherited.then(|| CardRef::named(source.to_string())))
    }

    /// Record a completed replacement using the box's source role.
    fn push_prevent_activated(
        &mut self,
        iid: Option<Iid>,
        source: &str,
        controller: Pid,
        eff: &'static Effect,
    ) {
        let active_at = eff.active_at;
        let effect_ref = self
            .registry
            .get(source)
            .and_then(|card| card.effect_ref_for(eff));
        let (source, inherited_from) = self.prevent_src(iid, source, active_at);
        self.events.push(ClientEvent::EffectActivated {
            processing_label: None,
            effect_ref,
            source,
            owner: controller,
            timing: Some(EffectTiming::Prevent),
            inherited_from,
            granted: false,
            link: active_at == ActiveAt::Link,
            invoked_from: None,
            prevent_kw: None,
        });
    }

    /// A §16 self-protect prevent KEYWORD fired (＜Evade＞/＜Barrier＞/＜Armor Purge＞/
    /// ＜Scapegoat＞/＜Fragment＞). Uses the payer captured before the cost, and tags
    /// `prevent_kw` so the UI names the keyword + shows its glossary reminder — these keywords
    /// carry no printed box text, so a bare Prevent line was unattributable (the 122.mov report).
    fn push_keyword_prevent_activated(&mut self, source: CardRef, controller: Pid, kw: &str) {
        self.events.push(ClientEvent::EffectActivated {
            processing_label: None,
            effect_ref: None,
            source,
            owner: controller,
            timing: Some(EffectTiming::Prevent),
            inherited_from: None,
            granted: false,
            link: false,
            invoked_from: None,
            prevent_kw: Some(kw.to_string()),
        });
    }

    /// How many of the supplied answers this run actually consumed — the pause-time
    /// truth the engine needs to drop a rejected trailing answer instead of keeping it
    /// (a kept-but-unconsumed answer poisons every later replay of the same action).
    pub(crate) fn answers_consumed(&self) -> usize {
        self.used
    }

    fn find_instance(&self, iid: Iid) -> Option<(Pid, usize)> {
        crate::find_instance(&*self.game, iid)
    }

    /// Field lookup including the breeding area — only digivolution targets it (§8-1).
    fn find_field_instance(&self, iid: Iid) -> Option<(Pid, FieldZone, usize)> {
        crate::find_field_instance(&*self.game, iid)
    }

    fn next_read_query(&mut self) -> usize {
        self.read_invocations += 1;
        self.read_invocations
    }

    fn query_is_armed(&self, query: Option<usize>) -> bool {
        self.probe.as_ref().is_some_and(|p| {
            p.hidden_stop
                && p.read_stop
                && (p.after_answer(self.used)
                    || query.is_some_and(|q| {
                        p.asking_read_scope.is_some_and(|(_, asking)| q == asking)
                    }))
        })
    }

    fn query_reads(&self, query: Option<usize>) -> Option<crate::state::ProbeReads> {
        self.probe
            .as_ref()
            .filter(|p| p.hidden_stop && p.read_stop)
            .map(|p| {
                crate::state::ProbeReads::new(
                    p.chooser,
                    p.answer_index,
                    self.used,
                    self.query_is_armed(query),
                )
            })
    }

    // Synthetic tapes must neither arm historical reads nor replace the real answer cursor.
    fn live_reads(&self, query: Option<usize>, selected: bool) -> Option<crate::state::ProbeReads> {
        self.probe
            .as_ref()
            .filter(|p| p.hidden_stop && p.read_stop && (selected || self.query_is_armed(query)))
            .map(|p| crate::state::ProbeReads::new(p.chooser, p.answer_index, self.used, true))
    }

    fn finish_live_reads(
        &mut self,
        reads: Option<&crate::state::ProbeReads>,
    ) -> Result<(), NeedDecision> {
        if let (Some(reads), Some(probe)) = (reads, &self.probe)
            && reads.stopped.get()
        {
            reads.before_answer.set(self.used <= probe.answer_index);
        }
        self.finish_reads(reads)
    }

    fn finish_reads(
        &mut self,
        reads: Option<&crate::state::ProbeReads>,
    ) -> Result<(), NeedDecision> {
        if let Some(reads) = reads.filter(|r| r.stopped.get())
            && let Some(probe) = &mut self.probe
        {
            probe.hidden_exit = true;
            probe.stopped_before_answer = reads.before_answer.get();
            return Err(probe.pause(&PROBE_UNKNOWN));
        }
        Ok(())
    }

    fn read_query<T>(&mut self, query: impl FnOnce(&Reader<'_>) -> T) -> Result<T, NeedDecision> {
        let reads = self.query_reads(None);
        self.read_query_with(reads.as_ref(), query)
    }

    pub(super) fn board(&self, viewer: Pid) -> Board<'_> {
        Board::full(self.game, viewer).with_read_fault(Some(&self.fault))
    }

    fn read_query_with<T>(
        &mut self,
        reads: Option<&crate::state::ProbeReads>,
        query: impl FnOnce(&Reader<'_>) -> T,
    ) -> Result<T, NeedDecision> {
        let cache = crate::state::ReadCache::new(self.game, self.registry);
        let mut board = self.board(self.game.turn);
        board = board.with_probe_reads(reads).with_read_cache(&cache);
        let value = query(&Reader::on(board, self.registry));
        self.finish_reads(reads)?;
        Ok(value)
    }

    // Capturing facts must not choose a rollback boundary for a caller with completed children.
    fn capture_card_at_event(&mut self, iid: Iid) -> Result<Option<CardAtEvent>, NeedDecision> {
        self.read_query(|reader| CardAtEvent::capture_on(reader.board, reader.registry, iid))
    }

    fn capture_effect_event(
        &mut self,
        source: EffectSource<'_>,
        controller: Pid,
    ) -> Result<EventEffect, NeedDecision> {
        self.read_query(|reader| source.event(reader.board, reader.registry, controller))
    }

    fn refresh_persistent_order(&mut self) -> Result<(), NeedDecision> {
        if self.game.result.is_some() {
            return Ok(());
        }
        let reads = self.query_reads(None);
        let sources = crate::state::persistent_source_observations(
            self.board(self.game.turn),
            self.registry,
            reads.as_ref(),
        );
        self.finish_reads(reads.as_ref())?;
        self.game.persistent_order.observe(sources);
        // §15-4-4-4/5: losing a pending keyword cancels it even if a later operation restores it.
        self.prune_lost_keyword_pending()
    }

    // A synchronous mutation phase: callers finish choices and child effects before entering.
    fn atomic_step<T>(
        &mut self,
        step: impl FnOnce(&mut Self) -> Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        let before = self.probe_reads_active().then(|| {
            (
                self.game.clone(),
                self.decisions.information.clone(),
                self.events.len(),
                self.refusals.len(),
                self.notes.len(),
                self.frames.len(),
                self.fault.get(),
                self.used,
                self.loop_births.clone(),
                self.loop_execution.checkpoint(),
            )
        });
        let result = step(self);
        if let Some(probe) = &mut self.probe
            && probe.hidden_exit
        {
            if let Some((
                game,
                information,
                events,
                refusals,
                notes,
                frames,
                fault,
                used,
                births,
                execution,
            )) = before
            {
                *self.game = game;
                self.decisions.information = information;
                self.events.truncate(events);
                self.refusals.truncate(refusals);
                self.notes.truncate(notes);
                self.frames.truncate(frames);
                self.fault.set(self.fault.get().or(fault));
                self.used = used;
                self.loop_births = births;
                self.loop_execution.rollback(execution);
                probe.hidden_rollback_frame = None;
            }
            return Err(probe.pause(&PROBE_UNKNOWN));
        }
        result
    }

    fn read_op_query<T>(
        &mut self,
        query: impl FnOnce(&Reader<'_>) -> T,
    ) -> Result<T, NeedDecision> {
        let result = self.read_query(query);
        self.finish_op_query(result)
    }

    fn finish_op_query<T>(&mut self, result: Result<T, NeedDecision>) -> Result<T, NeedDecision> {
        if result.is_err()
            && let Some(probe) = &mut self.probe
        {
            probe.hidden_rollback_frame = self.apply_frames.last().copied();
        }
        result
    }

    /// The read-only projection of this draft — every legality predicate lives on
    /// [`Reader`]; `Sim` methods delegate through this so the predicate logic exists once.
    #[cfg(test)]
    fn reader(&self) -> Reader<'_> {
        Reader::new(self.game, self.registry)
    }
}

/// The read-only half of the engine: every legality predicate (`can_*` and the
/// `*_cost`/`*_plan` queries they share) over a committed or draft [`Game`].
///
/// Exists so [`crate::legal_actions`] can evaluate the predicates directly over the
/// committed game — `Sim` requires `&mut Game` (it owns the draft), which used to force
/// a full `Game` clone per `legal_actions` call just to ask read-only questions.
/// Mirrors `Sim`'s file layout: the type lives here, the predicate `impl` blocks live in
/// the domain files (`attack` / `digivolve` / `play` / `turn` / `xros_link` / `deletion`),
/// and `Sim` delegates via [`Sim::reader`] so each rule still has exactly one home.
pub(crate) struct Reader<'a> {
    board: Board<'a>,
    pub(crate) game: &'a Game,
    pub(crate) registry: &'a Registry,
}

/// N4: the ONE instance-aware "is this battle-area instance a field Digimon?" gate
/// ([`Reader::is_field_digimon`]) as a free function — so the `Filter` legality pass (which holds no
/// `Reader`/`Sim`) routes its `card_type == Digimon` check through the SAME read that attack/§17
/// use, including the `TreatTamerAsDigimon` grant. A thin wrapper, not a second judgement.
#[cfg(test)]
pub(crate) fn reader_is_field_digimon(game: &Game, registry: &Registry, iid: Iid) -> bool {
    Reader::new(game, registry).is_field_digimon(iid)
}

/// [`reader_is_field_digimon`] at a given level of the iteration — the `Filter`
/// card-type criterion's in-fold form (see `Reader::is_field_digimon_at`).
pub(crate) fn reader_is_field_digimon_at(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    budget: crate::state::ReadBudget<'_>,
) -> bool {
    Reader::new(game, registry).is_field_digimon_at(iid, budget)
}

impl<'a> Reader<'a> {
    pub(crate) fn new(game: &'a Game, registry: &'a Registry) -> Self {
        Reader::on(Board::full(game, game.turn), registry)
    }

    /// The same reader built from an effect's board handle — the form a card file can spell,
    /// since it has no `&Game` to hand [`Reader::new`].
    /// Preserve the caller's fold budget for a nested keyword-possession query.
    pub(in crate::internals) fn at_budget(board: Board<'a>, registry: &'a Registry) -> Self {
        Reader {
            board,
            game: board.raw(),
            registry,
        }
    }

    pub(in crate::internals) fn on(board: crate::state::Board<'a>, registry: &'a Registry) -> Self {
        // Reader queries have always started at FULL with their own fold memo.
        let mut fresh = Board::full(board.raw(), board.viewer())
            .with_probe_reads(board.probe_reads())
            .with_read_fault(board.read_fault());
        if let Some(cache) = board.read_cache() {
            fresh = fresh.with_read_cache(cache);
        }
        Reader {
            board: fresh,
            game: board.raw(),
            registry,
        }
    }

    fn hand_card(&self, player: Pid, index: usize) -> Option<&'a CardInstance> {
        self.game.players.get(player)?.hand.get(index)?;
        self.board.for_viewer(player).own_hand().get(index)?;
        self.game.players.get(player)?.hand.get(index)
    }

    fn callback_ctx(&self, iid: Iid, player: Pid) -> PersistentCtx<'a> {
        PersistentCtx::on_board(self.board.for_viewer(player), self.registry, iid, player)
    }

    fn rule_lock_source(&self, pred: impl Fn(&RuleLock, Pid) -> bool) -> Option<&'static str> {
        crate::state::rule_lock_source_on(self.board, self.registry, pred)
    }

    fn rule_lock_active(&self, pred: impl Fn(&RuleLock, Pid) -> bool) -> bool {
        self.rule_lock_source(pred).is_some()
    }

    fn blocking_rule_source(
        &self,
        pred: impl Fn(&RuleLock, Pid) -> bool,
    ) -> Option<BlockingSource> {
        crate::state::rule_lock_witness_matching_on(self.board, self.registry, pred, |_| true)
            .map(crate::state::RuleLockWitness::into_source)
    }

    // Shared board-read helpers — thin delegates to the single implementations in
    // `state.rs`, mirroring `Sim`'s own wrappers.
    fn find_instance(&self, iid: Iid) -> Option<(Pid, usize)> {
        crate::find_instance(self.game, iid)
    }

    fn find_field_instance(&self, iid: Iid) -> Option<(Pid, FieldZone, usize)> {
        crate::find_field_instance(self.game, iid)
    }

    fn has_keyword(&self, iid: Iid, kw: Property) -> bool {
        self.board.has_keyword(self.registry, iid, kw)
    }

    fn keyword_abilities(&self, iid: Iid) -> Vec<crate::state::KeywordAbility> {
        crate::state::keyword_abilities(self.board, self.registry, iid)
    }

    fn collect_modifiers(&self, iid: Iid) -> Vec<Modifier> {
        self.board.modifiers(self.registry, iid)
    }

    /// The read-only twin of [`Sim::at_cap`] (§15-14-1 cap reached this turn) —
    /// literally the same call, so the projection cannot offer a box the engine will refuse.
    fn at_cap(&self, source: &str, idx: usize, eff: &Effect, origin: Option<EffectOrigin>) -> bool {
        crate::state::effect_at_cap(self.game, self.registry, source, idx, eff, origin)
    }
}

/// A3 §16-26 ＜Blast Digivolve＞ source eligibility (the single source of truth, shared by
/// `Sim::blast_digivolve` and `Ctx::blast_digivolve_sources`): `player`'s battle-area Digimon whose
/// CURRENT top card satisfies one of the hand card `into`'s printed `digivolve` requirement lines
/// (§16-26 waives only the COST, not the requirements). Empty if the card is unknown / not a
/// Digimon or no source qualifies.
pub(crate) fn blast_digivolve_sources(
    board: Board<'_>,
    registry: &Registry,
    player: Pid,
    into: &str,
) -> Vec<Iid> {
    let game = board.raw();
    let Some(into_def) = registry.get(into) else {
        return Vec::new();
    };
    if into_def.card_type != CardType::Digimon {
        return Vec::new();
    }
    let Some(pl) = game.players.get(player) else {
        return Vec::new();
    };
    pl.battle
        .iter()
        .filter(|inst| {
            // A4 (ST17-08): "can't digivolve until …" forbids this instance as a digivolution
            // source — the same gate the standard `digivolve_costs` / `dna_cost` / `burst_cost` /
            // `app_fusion_plan` apply, re-checked here so ＜Blast Digivolve＞ (§16-26) and the A9
            // security digivolve-into don't bypass it. Read via the shared `collect_modifiers`.
            // The SAME enumeration `Op::BlastDigivolve`'s handler validates with, so the source
            // list and the op cannot disagree — `LineQuery::PLAIN` withholds the printed
            // Tamer-source row, which §16-26's "One of your Digimon" does not reach (Q3056).
            !board
                .modifiers(registry, inst.iid)
                .contains(&Modifier::Restrict(Restriction::Digivolve))
                && !Reader::on(board, registry)
                    .printed_effect_digivolve_lines(
                        player,
                        into_def,
                        inst.iid,
                        digivolve::DigivolveOrigin::Hand,
                        LineQuery::PLAIN,
                    )
                    .is_empty()
        })
        .map(|i| i.iid)
        .collect()
}

/// (BT17-078 Omnimon ACE) ＜Blast DNA Digivolve＞ source eligibility: whether
/// `player` can DNA-digivolve into the hand card `into` for the §16-26 ＜Blast＞ window — i.e. there
/// exists a battle-area field source Digimon AND a hand source card that, in EITHER order, satisfy one
/// of `into`'s printed `DnaReq` lines (the standard §8-2-2 either-side rule). §16-26 waives only the
/// cost, not the requirements; a "can't digivolve" field source is excluded (A4 ST17-08). This is the
/// DNA-path sibling of [`blast_digivolve_sources`] (which only checks the regular `digivolve` lines, so
/// a DNA-only ACE has none) — the gate that admits a DNA ACE's `{Hand}[Counter]`. The card's own `run`
/// re-filters by name; the [`crate::Op::BlastDnaDigivolve`] executor re-validates fail-closed.
pub(crate) fn blast_dna_digivolve_sources(
    board: Board<'_>,
    registry: &Registry,
    player: Pid,
    into: &str,
) -> bool {
    let game = board.raw();
    let Some(into_def) = registry.get(into) else {
        return false;
    };
    if into_def.card_type != CardType::Digimon || into_def.dna.is_empty() {
        return false;
    }
    let Some(pl) = game.players.get(player) else {
        return false;
    };
    let reader = Reader::on(board, registry);
    pl.battle.iter().any(|field| {
        pl.hand.iter().enumerate().any(|(index, card)| {
            card != into
                && reader
                    .mixed_dna_requirement(
                        player,
                        into_def,
                        [DnaSource::Field(field.iid), DnaSource::Hand(index)],
                        DnaMethod::Blast,
                        None,
                    )
                    .is_some()
        })
    })
}

/// §8-1-2-1: does one digivolution requirement line accept `from` (the card being digivolved from)
/// as a source? A `None`/empty field is unconstrained; every set field must hold. Trait uses the A7
/// rule-trait view. The three ways a line can quote a bracketed word are three separate fields and
/// never each other: `name` is §2-3-1-3 「名称に「X」を含む」, `name_exact` is §2-3-1-2 「「X」」,
/// `in_text` is Q5846 「「X」の記述がある」. (Cost is paid separately; it does not gate eligibility
/// here.)
#[cfg(test)]
pub(crate) fn digivolve_line_ok(req: &DigivolveReq, from: &impl CardTraits) -> bool {
    digivolve_line_ok_for(req, from, SourceMatch::AsIs)
}

/// How the line matcher reads the SOURCE for this one digivolution — the [`RequirementMode`] axis
/// resolved to the two facts a waiver can touch. Borrowed rather than owned so it stays `Copy`
/// inside the read closures that carry it.
#[derive(Clone, Copy)]
pub(crate) enum SourceMatch<'a> {
    /// §8-1-2-1 unchanged: the source answers for itself.
    AsIs,
    /// 「Lv.を無視して」: the level clause counts as met, nothing else moves.
    LevelWaived,
    /// 「として扱い」: card type, colours and level come from here; every other half still asks the
    /// real source.
    TreatedAs(&'a SourceAs),
}

/// Everything one effect's line enumeration needs to know beyond the board: how to read the
/// SOURCE, and whether the face caps which lines are admissible at all.
#[derive(Clone, Copy)]
pub(crate) struct LineQuery<'a> {
    pub source: SourceMatch<'a>,
    /// 「進化コストN以下で進化できるデジモンカード」 — **Q3360**: 「進化コスト3以下で進化できる
    /// デジモンカード」 names cards ONE OF WHOSE digivolution requirements the source meets for a
    /// cost of 3 or less, and the digivolution then uses that requirement. So the cap is a
    /// RESTRICTION ON WHICH LINES MAY BE USED, read on the line's own cost before any reduction,
    /// not a cap on what is finally paid.
    pub cost_cap: Option<u8>,
    /// Whether the destination's printed TAMER-SOURCE row is one of the lines on offer. Only the
    /// two effect-digivolution ops ask for it, because only their faces name a Tamer source
    /// (「自分のデジモン/テイマー1体を…」). ＜Blast Digivolve＞ does not: §16-26 reads "One of your
    /// **Digimon** may digivolve…", and BT18-102 **Q3056** is explicit that a ＜Blast Digivolve＞
    /// cannot use the ten-＜Hybrid＞ Tamer requirement. Security, under-Tamer and revealed-source
    /// digivolutions are Digimon-source alike.
    pub tamer_row: bool,
}

impl LineQuery<'_> {
    /// §8-1-2-1 unchanged, no cap — every caller that is not one of these two faces.
    pub(crate) const PLAIN: LineQuery<'static> = LineQuery {
        source: SourceMatch::AsIs,
        cost_cap: None,
        tamer_row: false,
    };

    /// §8-1-2-1 unchanged, no cap, and the printed Tamer row on offer — an effect digivolution
    /// whose mode is plain `Respect`.
    pub(crate) const EFFECT: LineQuery<'static> = LineQuery {
        source: SourceMatch::AsIs,
        cost_cap: None,
        tamer_row: true,
    };

    /// Whether the cap (if any) admits a line at this cost. Asked at enumeration time, on the
    /// line's own price — before the opponent surcharge and before the declarative reductions.
    pub(crate) fn admits_cost(&self, cost: i32) -> bool {
        self.cost_cap.is_none_or(|cap| cost <= i32::from(cap))
    }
}

impl SourceMatch<'_> {
    /// Whether this reading IGNORES part of a requirement — the only thing §8-1-2-2's
    /// 「お互いは進化条件を無視できない」 lock (BT8-059) forbids. **Q1741**: "If a 'players can't
    /// ignore digivolution requirements' effect is activated, is digivolution possible using
    /// effects such as those that ignore parts of the digivolution requirements such as levels?
    /// — No, players can't ignore part of the digivolution requirements." So a level waiver is
    /// locked. **Q1743** is the other side, and it is why [`SourceMatch::TreatedAs`] is NOT:
    /// "Effects that add to card information for digivolution aren't the same as effects that
    /// ignore digivolution requirements." A 「〜として扱い」 source ADDS information and then MEETS
    /// the requirement; nothing is ignored.
    pub(crate) fn waives(self) -> bool {
        matches!(self, SourceMatch::LevelWaived)
    }

    /// Is the source a Tamer for the §3-4-7 breeding-lock exception (Q2261)? A 「として扱い」 source
    /// answers with the card type the sentence gave it, which is why Q2260 blocks the analogous
    /// treat-the-Tamer-as-a-Lv.3-Digimon spirit line under King Drasil.
    pub(crate) fn is_tamer(self, from: &impl CardFacts) -> bool {
        match self {
            SourceMatch::TreatedAs(as_) => as_.card_type == CardType::Tamer,
            _ => from.is_tamer_card(),
        }
    }
}

/// [`digivolve_line_ok`] with the source read as `source` says — the ONE matcher, so a waiver
/// cannot drift from the ordinary check.
pub(crate) fn digivolve_line_ok_for(
    req: &DigivolveReq,
    from: &impl CardTraits,
    source: SourceMatch<'_>,
) -> bool {
    // NEW-5 / : a source-colour line is satisfied by the source's EFFECTIVE
    // colours — `has_color` folds in `AddColor` grants and a §15-12-2 `OverrideColors` change
    // (Q2080), while a loose card answers with its print. The source must have ALL of
    // `req.colors`; `&[]` is unconstrained, and a printed multi-colour cost block is an OR
    // (Q2965) authored as several single-colour lines.
    let (colors_ok, level_ok) = match source {
        SourceMatch::AsIs => (
            req.colors.iter().all(|c| from.has_color(*c)),
            req.level.is_none_or(|l| from.is_level(l)),
        ),
        SourceMatch::LevelWaived => (req.colors.iter().all(|c| from.has_color(*c)), true),
        SourceMatch::TreatedAs(as_) => (
            req.colors.iter().all(|c| as_.colors.contains(c)),
            req.level.is_none_or(|l| l == as_.level),
        ),
    };
    colors_ok && level_ok && digivolve_line_rest_ok(req, from)
}

fn digivolve_line_rest_ok(req: &DigivolveReq, from: &impl CardTraits) -> bool {
    // §2-3-1-3 「名称に「X」を含む」 — a substring of the NAME and nothing else.
    req.name.is_none_or(|n| from.name_contains(n))
        // Q5846 §8-1-2-1: 「「X」の記述がある Lv.N」 — the source must carry the token anywhere in
        // its printed text, which is wider than its name (Tempomon has [Pulsemon] in its text and
        // not in its name) and sometimes disjoint from it (「三銃士」 is a trait nobody is named
        // after). The token is resolved by the closed `card_text::has_in_text` table; one it does
        // not know accepts nothing.
        && req.in_text.is_none_or(|t| crate::card_text::has_in_text(t, from))
        // N6 §2-3-1-2: a bare `[X]` line is an EXACT name (alias-aware) — `name_contains`
        // here would mint phantom lines ("Sakuyamon: Maid Mode" satisfying `[Sakuyamon]`).
        && req.name_exact.is_none_or(|n| from.name_is(n))
        && req.traits.iter().all(|t| from.has_trait(t))
        // 「特徴に「水棲」を含む」 — a trait FAMILY (Q3377), any fragment of the OR-set.
        && (req.trait_fragments.is_empty()
            || req
                .trait_fragments
                .iter()
                .any(|f| from.has_trait_containing(f)))
        // N1 (BT12) §4-23: a "from a Lv.X Digimon with ＜Save＞ in its text" line accepts
        // only a source whose PRINTED text prints ＜Save＞ (a static fact of the source's top card).
        && (!req.prints_save || from.prints_save())
        // §8-1-2-1 the source PLAY-COST bound ("play cost 10 or higher", BT20-101; "play cost 13 or
        // less", BT16-048). ADR-0012 operation 1 — a threshold on ONE card reads the cost that card
        // HAS now (Q5100), which `play_cost()` answers: the print for a hand/test carrier, the
        // print plus live `Modifier::PlayCost` deltas for a board one. A source with no play cost
        // at all satisfies no bound.
        && req
            .source_play_cost
            .is_none_or(|b| from.play_cost().raw().is_some_and(|pc| b.holds(pc)))
}

/// Does ANY printed digivolution line of `hand_card` accept `source_iid`'s current
/// top as the source to digivolve FROM (the SAME `digivolve_line_ok` the normal digivolve uses,
/// reading the source's NEW-5 added colours)? The single source of truth shared by
/// [`crate::Ctx::digivolve_line_accepts`] (the BT7-051/BT8-110 "requirements NOT ignored" pick
/// filter) and the M3 ignore-reqs gate in `Sim::digivolve_from_hand` — so a
/// `RuleLock::IgnoreDigivolveRequirements` only no-ops a digivolve whose source genuinely DOESN'T
/// meet the line. `false` for an unknown source/hand card.
#[cfg(test)]
pub(crate) fn test_digivolve_line_accepts(
    game: Board<'_>,
    registry: &Registry,
    source: Iid,
    into: &str,
) -> bool {
    digivolve_line_accepts(game, registry, source, into)
}

pub(in crate::internals) fn digivolve_line_accepts(
    board: Board<'_>,
    registry: &Registry,
    source_iid: Iid,
    hand_card: &str,
) -> bool {
    registry.get(hand_card).is_some_and(|into| {
        !accepting_printed_line_costs(board, registry, source_iid, into).is_empty()
    })
}

/// The costs of the printed digivolution lines of `into` that accept `source_iid` as it stands
/// (battle or breeding, §3-4-6): the `DigivolveReq` lines and the `[Special Digivolution
/// Condition]` lines that form cannot express (EX12-076 "Multicolor 6 from Lv.6") — both are
/// requirements the player may choose (§8-1-2-1). An effect-box alternate line is not one: it
/// ignores the requirements. Empty when nothing accepts or an id is unknown. The ONE answer
/// behind "can it digivolve normally", "for its digivolution cost" and the ＜Blast Digivolve＞
/// source list.
pub(crate) fn accepting_printed_line_costs(
    board: Board<'_>,
    registry: &Registry,
    source_iid: Iid,
    into: &CardDef,
) -> Vec<i32> {
    let game = board.raw();
    let Some(from) = board.live_field_top(registry, source_iid) else {
        return Vec::new();
    };
    let Some((owner, zone, index)) = crate::state::find_field_instance(game, source_iid) else {
        return Vec::new();
    };
    let Some(instance) = game.players.get(owner).and_then(|pl| match zone {
        FieldZone::Battle => pl.battle.get(index),
        FieldZone::Breeding => pl.breeding.get(index),
    }) else {
        return Vec::new();
    };
    // `digivolve_line_ok` reads the source's TOP; a line's "w/[X] in digivolution cards" half
    // (§8-1-2-1, BT18-071) reads the cards under it, checked here where the instance is in reach.
    let under_ok = |req: &DigivolveReq| {
        req.under_name.is_none_or(|name| {
            instance
                .stack
                .split_last()
                .map(|(_, under)| under)
                .unwrap_or(&[])
                .iter()
                .filter_map(StackCard::face_up)
                .filter_map(|card| registry.get(card))
                .any(|card| crate::card_def::name_is(card, name))
        })
    };
    let mut costs: Vec<i32> = into
        .digivolve
        .iter()
        .filter(|req| digivolve_line_ok_for(req, &from, SourceMatch::AsIs) && under_ok(req))
        .map(|req| req.cost)
        .collect();
    {
        let reader = Reader::on(board.for_viewer(owner), registry);
        costs.extend(
            into.conditional_digivolve_from
                .iter()
                .filter(|c| {
                    c.kind == DigivolveLineKind::Condition
                        && reader.conditional_line_accepts(
                            owner,
                            source_iid,
                            &from.into_card(),
                            into,
                            c,
                        )
                })
                .map(|c| c.cost),
        );
    }
    costs
}

/// The printed number on top of a field instance, as a type that is NOT a card id.
///
/// A `CardId` is a registry key; a field top is not one. What the board shows can differ from
/// what is printed on the card standing there (§15-12-2 name / colour overrides, Q2080), so
/// resolving a field top against the registry answers a question about the PRINT — the read
/// `top_card_def` / [`crate::state::Board::live_top`] exist to replace. Keeping the two
/// apart in the TYPE is what makes the wrong read fail to compile instead of merely being
/// detectable: `Registry::get` takes `&str`, and a `FieldTop` never becomes one.
///
/// Two named doors leave the type, and only two — the tuple field is private to this module:
///
/// * [`FieldTop::into_printed`] — the printed definition. Legitimate only where the PRINT is
///   genuinely the question (building the `LiveCard` that then answers live).
/// * [`FieldTop::into_face`] — the id as text for a LOG LINE or a PICK LABEL. Display, never
///   a rules read.
pub(in crate::internals) mod field_top {
    use crate::{CardDef, CardId, Registry};

    pub struct FieldTop(CardId);

    impl FieldTop {
        pub(in crate::internals) fn of(id: CardId) -> Self {
            FieldTop(id)
        }

        /// The PRINTED definition this top names — the one door to the registry, named so a
        /// reviewer can grep every use of it.
        pub(in crate::internals) fn into_printed(
            self,
            registry: &Registry,
        ) -> Option<&'static CardDef> {
            registry.get(&self.0)
        }

        /// The id as text, for DISPLAY only (a client warning's card, a pick label). It answers
        /// "what face is showing", never "what does this card do".
        pub(in crate::internals) fn into_face(self) -> CardId {
            self.0
        }
    }
}

pub(in crate::internals) use field_top::FieldTop;

/// M7: the top card of a FIELD instance (battle OR breeding) — the §3-4-6
/// digivolve-family source read. Distinct from the battle-only `Sim::top_card`/`top_def`
/// (which every non-digivolve read keeps using: effects don't reference breeding Digimon).
///
/// Sealed to the engine — every caller is inside `internals`. It returns a
/// [`FieldTop`], not a `CardId`: see that type for why the two are not interchangeable. A card
/// file wanting the top goes through `top_card_def` / `Board::live_top`.
pub(in crate::internals) fn field_top_card(game: &Game, iid: Iid) -> Option<FieldTop> {
    let (p, zone, ix) = crate::find_field_instance(game, iid)?;
    // A face-down top shows no face (§4-7-9) — there is no top to read until the rule check.
    let id = match zone {
        FieldZone::Battle => game.players.get(p)?.battle.get(ix)?.top().cloned(),
        FieldZone::Breeding => game.players.get(p)?.breeding.get(ix)?.top().cloned(),
    }?;
    Some(FieldTop::of(id))
}

/// The face a field instance currently shows, for DISPLAY — a client warning's card, a pick
/// label. [`FieldTop::into_face`] is the door; this is the one-call shorthand.
pub(in crate::internals) fn field_top_display_id(game: &Game, iid: Iid) -> Option<CardId> {
    Some(field_top_card(game, iid)?.into_face())
}

#[cfg(test)]
/// G3 (BT12-081 / BT12-109): the CHEAPEST printed digivolution line of `into_card` that
/// accepts `source_iid`'s current top — "digivolve into [it] FOR ITS DIGIVOLUTION COST" (§8-1-2-1
/// the player would choose among satisfied lines; the minimum is the affordable floor and the
/// faithful "its cost"). The same lines as [`digivolve_line_accepts`] — printed `DigivolveReq`
/// lines and `[Special Digivolution Condition]` lines — so the two never disagree. `None` when no
/// line accepts (or unknown ids).
pub(in crate::internals) fn digivolve_line_cost(
    board: Board<'_>,
    registry: &Registry,
    source_iid: Iid,
    into_card: &str,
) -> Option<i32> {
    let into_def = registry.get(into_card)?;
    accepting_printed_line_costs(board, registry, source_iid, into_def)
        .into_iter()
        .min()
}

/// L1-1 §10-1: does a `[Link Condition]` accept `target` (the top card of the Digimon being
/// linked TO)? The mirror of [`digivolve_line_ok`], down to the three bracket slots being three
/// separate questions: `name` is §2-3-1-3 「名称に「X」を含む」, `name_exact` is §2-3-1-2 the bare
/// 「X」, `in_text` is Q5846 「「X」の記述がある」. `min_level` is "Lv.X or higher", `traits` is an
/// AND over the A7 rule-trait view; a `None`/empty field is unconstrained. The ONE matching rule —
/// shared by the `Action::Link` plan, the free/marker links (`Op::LinkThisCard` /
/// `Op::LinkCard`, which waive the cost but never the condition), and the §17-1-3-2-6
/// rule-check re-validation.
pub(crate) fn link_req_ok(req: &LinkReq, target: &impl CardTraits) -> bool {
    req.min_level.is_none_or(|l| target.is_level_at_least(l))
        && req.name.is_none_or(|n| target.name_contains(n))
        && req.name_exact.is_none_or(|n| target.name_is(n))
        && req
            .in_text
            .is_none_or(|t| crate::card_text::has_in_text(t, target))
        && req.traits.iter().all(|t| target.has_trait(t))
}

/// Blast names are additional requirements of the keyword, never ordinary DNA conditions.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DnaMethod {
    Ordinary,
    Blast,
}

/// A DNA material read at its actual source coordinate. Only Reader constructs this view;
/// a loose card cannot accidentally activate a battle-area continuous effect.
struct DnaMaterial<'a> {
    card: LiveCard<'a>,
    battle: bool,
    own_turn: bool,
}

impl DnaMaterial<'_> {
    fn treatments<'a>(
        &'a self,
        into: &'a CardDef,
        origin: DigivolveOrigin,
    ) -> impl Iterator<Item = &'static DnaTreatAs> + 'a {
        self.card.dna_treat_as().into_iter().filter(move |t| {
            self.battle
                && match t.turn {
                    TurnScope::Always | TurnScope::Unmarked => true,
                    TurnScope::YourTurn => self.own_turn,
                    TurnScope::OpponentTurn => !self.own_turn,
                }
                && t.target_origin.is_none_or(|required| required == origin)
                && crate::card_def::name_is(into, t.target_name)
        })
    }

    fn named(&self, into: &CardDef, origin: DigivolveOrigin, name: &str) -> bool {
        self.card.name_is(name)
            || self
                .treatments(into, origin)
                .any(|t| t.as_name == Some(name))
    }

    fn accepts(
        &self,
        spec: &DnaSourceSpec,
        required_name: Option<DnaCardReq>,
        into: &CardDef,
        origin: DigivolveOrigin,
    ) -> bool {
        spec.color.is_none_or(|c| self.card.has_color(c))
            && spec.level.is_none_or(|level| {
                self.card.is_level(level)
                    || self.treatments(into, origin).any(|t| t.as_level == level)
            })
            && required_name.is_none_or(|required| {
                required.matches(&self.card)
                    || self
                        .treatments(into, origin)
                        .filter_map(|t| t.as_name)
                        .any(|name| match required {
                            DnaCardReq::Is(wanted) => name == wanted,
                            DnaCardReq::Contains(wanted) => name.contains(wanted),
                            DnaCardReq::InText(_) => false,
                        })
            })
    }
}

/// §8-2-2: the selected printed DNA line accepts the materials in either order.
fn dna_req_ok(
    into: &CardDef,
    origin: DigivolveOrigin,
    index: usize,
    a: &DnaMaterial<'_>,
    b: &DnaMaterial<'_>,
) -> bool {
    dna_material_constraints(into, origin, index, a, b)
        .is_some_and(|constraints| constraints.accepts(&[0, 1]))
}

/// §8-2-2-2: source ordering uses the same scoped identity as declaration and revalidation.
fn dna_material_constraints(
    into: &CardDef,
    origin: DigivolveOrigin,
    index: usize,
    a: &DnaMaterial<'_>,
    b: &DnaMaterial<'_>,
) -> Option<MaterialConstraints> {
    let req = into.dna.get(index)?;
    let names = into
        .dna_card_reqs
        .get(index)
        .copied()
        .unwrap_or([None, None]);
    let eligible = [
        [
            a.accepts(&req.left, names[0], into, origin),
            a.accepts(&req.right, names[1], into, origin),
        ],
        [
            b.accepts(&req.left, names[0], into, origin),
            b.accepts(&req.right, names[1], into, origin),
        ],
    ]
    .into_iter()
    .map(|matches| {
        matches
            .into_iter()
            .enumerate()
            .filter_map(|(slot, fits)| fits.then_some(slot))
            .collect()
    })
    .collect();
    Some(MaterialConstraints {
        eligible,
        capacities: vec![1, 1],
        wildcards: vec![],
        conflicts: vec![],
        limits: vec![],
    })
}

#[cfg(test)]
mod card_departure_events_tests;

#[cfg(test)]
mod persistent_immunity_scope_tests;

#[cfg(test)]
mod actual_operation_outcomes_tests;
#[cfg(test)]
mod conditional_whole_card_override_tests;
// An op that did nothing reports `Failed` with its reason — every guarded handler's
// silent exits, each with a blocked board and a working control.
#[cfg(test)]
mod payment_failure_processing_tests;
#[cfg(test)]
mod protection_boundary_tests;
#[cfg(test)]
mod typed_operation_result_tests;

#[cfg(test)]
mod empty_benefit_advisories_tests;

#[cfg(test)]
mod chosen_pile_trash_tests;

#[cfg(test)]
mod name_matching_and_option_color_tests;

#[cfg(test)]
mod effect_digivolution_requirements_tests;

#[cfg(test)]
mod dedigivolve_quantity_choices_tests;

// Q4563 — a ＜De-Digivolve＞ peel takes cards from ABOVE, so it raises no
// digivolution-card-trash trigger and opens no BT10-084 replacement window; the ＜Digi-Burst＞ and
// positional trashes (Q1920/Q3521) are the control group and still do both.
#[cfg(test)]
mod option_placement_tests;
#[cfg(test)]
mod peeled_source_trash_triggers_tests;
#[cfg(test)]
mod surfaced_option_cleanup_tests;

#[cfg(test)]
mod repeated_rule_checks_tests;

#[cfg(test)]
mod legal_but_inert_decision_choices_tests;

#[cfg(test)]
mod deletion_pending_and_keyword_scope_tests;

#[cfg(test)]
mod treated_host_actions_tests;

#[cfg(test)]
mod live_alias_queries_tests;

#[cfg(test)]
mod grant_recipient_identity_tests;

#[cfg(test)]
mod attack_retarget_restrictions_tests;

#[cfg(test)]
mod effect_digivolution_price_tests;

#[cfg(test)]
mod dedigivolution_level_floor_tests;

// §4-3-5 / Q5648: the `EffectActivated` attribution of every deletion-fired enqueue path — and
// the `link` flag that keeps a `[Link Effect]` from being reported as a digivolution source.
#[cfg(test)]
mod link_attribution_tests;

// §1-2-3-2: the draw-phase deck-out — judged on the deck state at the draw phase, never on an
// effect draw, never on the first player's first turn; and §1-2-2 stops the opening turn there.
#[cfg(test)]
mod deck_out_tests;

#[cfg(test)]
mod immediate_zone_effects_tests;
#[cfg(test)]
mod indeterminate_effect_reads_tests;
#[cfg(test)]
mod indeterminate_payment_and_zone_tests;

#[cfg(test)]
mod face_down_pile_selection_tests;
#[cfg(test)]
mod hidden_activation_conditions_tests;
#[cfg(test)]
mod hidden_batch_conditions_tests;
#[cfg(test)]
mod mixed_form_matching_tests;
#[cfg(test)]
mod text_matching_routes_tests;

#[cfg(test)]
mod app_fusion_host_tests;
#[cfg(test)]
mod app_fusion_payment_tests;

#[cfg(test)]
mod deferred_deletion_facts_tests;
#[cfg(test)]
mod detach_tests;
#[cfg(test)]
mod event_facts_tests;
#[cfg(test)]
mod keyword_deletion_facts_tests;

#[cfg(test)]
mod trigger_condition_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
    static WATCHER: CardDef = CardDef {
        number: "T-TRIGGER-READS",
        name: "T-TRIGGER-READS",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.game
                        .own_security_matching(ctx.registry.raw(), CardFilter::any())
                        .any(|_| {
                            IDENTITIES.fetch_add(1, Ordering::SeqCst);
                            true
                        })
                })),
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 5,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn unknown_trigger_qualification_stops_before_adopting_the_op() {
        let registry = Registry::new(vec![&WATCHER]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![WATCHER.number.into()]));
        game.players[0]
            .security
            .push(SecCard::down(WATCHER.number.into()));
        game.ensure_card_ids();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        IDENTITIES.store(0, Ordering::SeqCst);
        let outcome = sim.apply_sequence(
            vec![
                crate::OpData::GainMemory {
                    player: 0,
                    delta: 1,
                },
                crate::OpData::Suspend { iid: 1 },
                crate::OpData::GainMemory {
                    player: 0,
                    delta: 2,
                },
            ],
            None,
            0,
            0,
        );
        assert_eq!(
            outcome.unwrap_err().0.prompt.label.unwrap().en,
            PROBE_UNKNOWN.en
        );
        assert_eq!(IDENTITIES.load(Ordering::SeqCst), 0);
        assert_eq!(sim.game.memory, 1);
        assert!(!sim.game.players[0].battle[0].suspended);
        assert!(sim.game.pending.is_empty());
        assert_eq!(sim.events.len(), 1);
    }
}

#[cfg(test)]
mod battle_deletion_facts_tests;

#[cfg(test)]
mod persistent_query_tests {
    use super::*;

    thread_local! { static IDENTITIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

    static CONDITIONAL: CardDef = CardDef {
        number: "T-OBSERVED-PERSISTENT",
        name: "Holder",
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.has_keyword(&ctx.game.test_reference(1), Property::Rush)
                })),
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                let matches = ctx.game.own_hand().first().is_some_and(|card| {
                    IDENTITIES.set(IDENTITIES.get() + 1);
                    card == "MATCH"
                });
                if matches {
                    vec![
                        Modifier::Dp(2000),
                        Modifier::treated_as_digimon(3000),
                        Modifier::Keyword(Property::SecurityAttack(1)),
                        Modifier::Keyword(Property::Rush),
                        Modifier::Immune(Immunity::Deletion),
                    ]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    fn game(hidden: &str) -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 6;
        g.players[0].hand.push(hidden.into());
        let mut host = Instance::new(1, vec![CONDITIONAL.number.into()]);
        host.played_this_turn = true;
        g.players[0].battle.push(host);
        g
    }

    #[test]
    fn field_locks_and_dp_attribution_keep_the_nested_observer() {
        static TAMER: CardDef = CardDef {
            number: "T-OBSERVED-LOCK-TAMER",
            card_type: CardType::Tamer,
            play_cost: CardNumber::new(3),
            persistent: CONDITIONAL.persistent,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TAMER]);
        for hidden in ["MATCH", "MISS"] {
            for chooser in [0, 1] {
                for question in 0..4 {
                    let mut g = game(hidden);
                    g.players[0].battle[0] = Instance::new(1, vec![TAMER.number.into()]);
                    g.opp_cant_suspend_except_highest = Some((0, g.turn_count));
                    g.timed_field_restrictions.push(TimedFieldRestriction {
                        origin: None,
                        controller: 0,
                        restriction: Restriction::Attack,
                        side: AuraSide::Own,
                        recipient: crate::FieldRecipient::All,
                        provenance: None,
                        until: crate::DurationData::ThisTurn,
                    });
                    let mut sim = Sim::new(&mut g, &registry, &[]);
                    sim.used = 1;
                    sim.probe = Some(ProbeRun::new(chooser, 0));
                    IDENTITIES.set(0);
                    let result = sim.read_query(|r| match question {
                        0 => r.restricted(1, Restriction::Suspend),
                        1 => r.restricted(1, Restriction::Attack),
                        2 => !crate::state::dp_reducers(r.board, r.registry, 1).is_empty(),
                        _ => r
                            .board
                            .live_top(r.registry, 1)
                            .is_some_and(|card| card.is_digimon()),
                    });
                    if chooser == 1 {
                        assert!(result.is_err(), "question {question}, {hidden}");
                        assert_eq!(IDENTITIES.get(), 0, "question {question}, {hidden}");
                    } else {
                        assert_eq!(
                            result.unwrap(),
                            question == 1 || (question == 3 && hidden == "MATCH")
                        );
                        assert!(IDENTITIES.get() > 0);
                    }
                }
            }
        }
    }

    #[test]
    fn a_late_persistent_unknown_keeps_completed_leave_reactions() {
        static LATE: CardDef = CardDef {
            number: "T-OBSERVED-LATE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    if ctx.game.memory() > 6 {
                        let _ = ctx.game.own_hand().first().inspect(|_| {
                            IDENTITIES.set(IDENTITIES.get() + 1);
                        });
                    }
                    vec![]
                }),
            }],
            ..CardDef::EMPTY
        };
        static OBSERVER: CardDef = CardDef {
            number: "T-OBSERVED-LEAVE-REACTION",
            card_type: CardType::Digimon,
            dp: CardNumber::new(1000),
            effects: &[Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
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
        let registry = Registry::new(vec![&LATE, &OBSERVER]);
        for (hidden, parent) in [
            ("MATCH", false),
            ("MISS", false),
            ("MATCH", true),
            ("MISS", true),
        ] {
            let mut g = game(hidden);
            g.players[0].battle[0] = Instance::new(1, vec![LATE.number.into()]);
            g.players[0]
                .battle
                .push(Instance::new(2, vec![OBSERVER.number.into()]));
            let mut sim = Sim::new(&mut g, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(1, 0));
            if parent {
                sim.begin_run(&triggers::RunScope::default());
            }
            IDENTITIES.set(0);
            assert!(
                sim.apply_sequence(vec![crate::OpData::Delete { iid: 1 }], None, 1, 0)
                    .is_err()
            );
            assert_eq!(IDENTITIES.get(), 0);
            assert_eq!(sim.game.memory, 7, "completed leave reaction must survive");
            assert!(sim.game.players[0].battle.iter().any(|card| card.iid == 1));
            assert!(
                sim.events
                    .iter()
                    .any(|event| matches!(event, ClientEvent::MemoryChanged { .. }))
            );
        }
    }

    #[test]
    fn event_capture_after_a_child_keeps_the_completed_prefix() {
        let registry = Registry::new(vec![&CONDITIONAL]);
        for effect in [false, true] {
            for chooser in [0, 1] {
                let mut g = game("MATCH");
                let mut sim = Sim::new(&mut g, &registry, &[]);
                sim.used = 1;
                sim.probe = Some(ProbeRun::new(chooser, 0));
                IDENTITIES.set(0);
                let result = sim.apply_sequence_with(
                    vec![crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    }],
                    None,
                    0,
                    0,
                    |sim, op| {
                        sim.apply_sequence(vec![op], None, 0, 0)?;
                        if effect {
                            sim.capture_effect_event(
                                EffectSource::effect(CONDITIONAL.number, BoxIdx::Keyword)
                                    .on_instance(Some(1)),
                                0,
                            )?;
                        } else {
                            sim.capture_card_at_event(1)?;
                        }
                        sim.apply_sequence(
                            vec![crate::OpData::GainMemory {
                                player: 0,
                                delta: 2,
                            }],
                            None,
                            0,
                            0,
                        )?;
                        Ok(crate::OpReportData::Took)
                    },
                );
                assert_eq!(result.is_err(), chooser == 1);
                assert_eq!(IDENTITIES.get() == 0, chooser == 1);
                assert_eq!(sim.game.memory, if chooser == 1 { 7 } else { 9 });
                assert_eq!(sim.events.len(), if chooser == 1 { 1 } else { 2 });
            }
        }
    }

    #[test]
    fn would_queries_after_a_child_cannot_retract_the_parent_prefix() {
        static GRANT: CardDef = CardDef {
            number: "T-OBSERVED-WOULD-GRANT",
            effects: &[
                Effect::new(
                    When::WouldBePlayed,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Granted,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
                Effect::new(
                    When::WouldBeUsed,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Granted,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
                Effect::new(
                    When::WouldLink,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Granted,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
            ],
            granted_board_effects: &[
                BoardEffectGrant {
                    grant_effect_idx: 0,
                    ..DONOR.granted_board_effects[0]
                },
                BoardEffectGrant {
                    grant_effect_idx: 1,
                    ..DONOR.granted_board_effects[0]
                },
                BoardEffectGrant {
                    grant_effect_idx: 2,
                    ..DONOR.granted_board_effects[0]
                },
            ],
            card_type: CardType::Digimon,
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CONDITIONAL, &GRANT]);
        for chooser in [0, 1] {
            for question in 0..3 {
                let mut g = game("MATCH");
                g.players[0]
                    .battle
                    .push(Instance::new(2, vec![GRANT.number.into()]));
                let mut sim = Sim::new(&mut g, &registry, &[]);
                sim.used = 1;
                sim.probe = Some(ProbeRun::new(chooser, 0));
                sim.begin_run(&triggers::RunScope::default());
                IDENTITIES.set(0);
                let result = sim.apply_sequence_with(
                    vec![crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    }],
                    None,
                    0,
                    0,
                    |sim, op| {
                        sim.apply_sequence(vec![op], None, 0, 0)?;
                        match question {
                            0 => {
                                sim.poll_would_be_played(0, &CONDITIONAL.number.into(), 0)?;
                            }
                            1 => {
                                sim.poll_would_be_used(
                                    0,
                                    &CONDITIONAL.number.into(),
                                    CardZone::Hand,
                                    0,
                                )?;
                            }
                            _ => {
                                sim.poll_would_link(1, &CONDITIONAL.number.into(), 0)?;
                            }
                        }
                        Ok(crate::OpReportData::Took)
                    },
                );
                assert_eq!(
                    result.is_err(),
                    chooser == 1,
                    "question={question}: {result:?}"
                );
                assert_eq!(IDENTITIES.get() == 0, chooser == 1);
                assert_eq!(sim.game.memory, 7, "question={question}");
                assert_eq!(sim.events.len(), 1);
            }
        }
    }

    #[test]
    fn material_assembly_never_reads_a_half_removed_batch() {
        static MATERIAL: CardDef = CardDef {
            number: "T-OBSERVED-MATERIAL",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static LATE: CardDef = CardDef {
            number: "T-OBSERVED-LATE-MATERIAL",
            card_type: CardType::Tamer,
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    if ctx.game.instance(&ctx.game.test_reference(1)).is_none() {
                        let _ = ctx.game.own_hand().first().inspect(|_| {
                            IDENTITIES.set(IDENTITIES.get() + 1);
                        });
                    }
                    vec![Modifier::treated_as_digimon(3000)]
                }),
            }],
            ..CardDef::EMPTY
        };
        static OBSERVER: CardDef = CardDef {
            number: "T-OBSERVED-PLAY-REACTION",
            card_type: CardType::Tamer,
            effects: &[
                Effect::new(
                    When::WouldBePlayed,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 1,
                                },
                            ]))
                        },
                    },
                ),
                Effect::new(
                    When::WouldLeaveBoard,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 1,
                                },
                            ]))
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&MATERIAL, &LATE, &OBSERVER]);
        for chooser in [0, 1] {
            let mut g = game("MATCH");
            g.players[0].battle = vec![
                Instance::new(1, vec![MATERIAL.number.into(), MATERIAL.number.into()]),
                Instance::new(2, vec![LATE.number.into()]),
                Instance::new(3, vec![OBSERVER.number.into()]),
            ];
            g.players[0].trash.push(MATERIAL.number.into());
            let mut sim = Sim::new(&mut g, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(chooser, 0));
            sim.begin_run(&triggers::RunScope::default());
            IDENTITIES.set(0);
            let result = sim.apply_sequence_with(
                vec![crate::OpData::GainMemory {
                    player: 0,
                    delta: 0,
                }],
                None,
                0,
                0,
                |sim, _| {
                    let prepared = sim.prepare_material_play(
                        0,
                        xros_link::XrosCardSource::Trash(0),
                        &[
                            crate::XrosMaterialData::Battle(1),
                            crate::XrosMaterialData::Battle(2),
                        ],
                        false,
                        |_, _, _, materials| {
                            Ok(Some((
                                materials.to_vec(),
                                xros_link::MaterialPlayMode::DigiXros(0),
                            )))
                        },
                        0,
                    )?;
                    assert_eq!(prepared.unwrap().material_count(), 2);
                    Ok(crate::OpReportData::Took)
                },
            );
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(IDENTITIES.get(), 0);
            assert_eq!(
                sim.game.memory, 8,
                "one WouldPlay and one WouldLeaveBoard trigger"
            );
            assert_eq!(sim.game.players[0].battle.len(), 1);
            assert_eq!(sim.game.players[0].trash.len(), 1);
        }
    }

    #[test]
    fn play_entry_and_unfinished_link_keep_their_completion_boundaries() {
        static LANDING: CardDef = CardDef {
            number: "T-OBSERVED-LANDING",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            link: Some(LinkReq {
                min_level: None,
                traits: &[],
                name: None,
                cost: 3,
                name_exact: None,
                in_text: None,
            }),
            effects: &[
                Effect::new(
                    When::OnPlay,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: Some(EffectCondition::AtTrigger(|ctx| {
                            ctx.has_keyword(&ctx.game.test_reference(1), Property::Rush)
                        })),
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
                Effect::new(
                    When::WhenLinking,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Link,
                        uses_per_turn: 0,
                        condition: Some(EffectCondition::AtTrigger(|ctx| {
                            ctx.has_keyword(&ctx.game.test_reference(1), Property::Rush)
                        })),
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        static HOST: CardDef = CardDef {
            number: "T-OBSERVED-LANDING-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    if ctx.game.memory() < 6 {
                        let _ = ctx
                            .game
                            .own_hand()
                            .first()
                            .inspect(|_| IDENTITIES.set(IDENTITIES.get() + 1));
                    }
                    vec![]
                }),
            }],
            effects: &[
                Effect::new(
                    When::WhenSecurityRemoved,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: Some(EffectCondition::AtTrigger(|ctx| {
                            ctx.has_keyword(&ctx.game.test_reference(1), Property::Rush)
                        })),
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
                Effect::new(
                    When::WouldBePlayed,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 1,
                                },
                            ]))
                        },
                    },
                ),
                Effect::new(
                    When::WouldLink,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| {
                            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 1,
                                }],
                                replace: crate::ReplaceData::ReduceLinkCost(0),
                            }))
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&LANDING, &HOST]);
        for chooser in [0, 1] {
            for mode in 0..3 {
                let link = mode == 1;
                let inspected = mode == 2;
                let mut g = game("MATCH");
                g.players[0].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                if inspected {
                    g.players[0]
                        .security
                        .push(SecCard::up(LANDING.number.into()));
                } else {
                    g.players[0].trash.push(LANDING.number.into());
                }
                g.next_iid = 10;
                let mut sim = Sim::new(&mut g, &registry, &[]);
                let batch = if inspected {
                    Some(RevealBatch::new(sim.begin_security_inspection(0).unwrap()))
                } else {
                    None
                };
                sim.used = 1;
                sim.probe = Some(ProbeRun::new(chooser, 0));
                sim.begin_run(&triggers::RunScope::default());
                IDENTITIES.set(0);
                let result = if let Some(batch) = batch {
                    sim.play_owned_card(
                        batch,
                        0,
                        Payment::PrintedCost { discount: 0 },
                        true,
                        true,
                        false,
                        0,
                    )
                    .map(|report| report.took())
                } else if link {
                    sim.link_card_with_payment(
                        1,
                        crate::LinkCardSourceData::Trash(0),
                        Payment::PrintedCost { discount: 0 },
                        Some(0),
                        0,
                    )
                } else {
                    let source = sim
                        .reserve_effect_play_card(0, ZoneId::Trash(0), 0)
                        .unwrap();
                    sim.enter_reserved_played_card(
                        0,
                        source,
                        Some(PlayedFrom::Trash),
                        Payment::PrintedCost { discount: 0 },
                        true,
                        false,
                        0,
                    )
                    .map(|report| report.took())
                };
                assert_eq!(result.is_err(), chooser == 1, "link={link}: {result:?}");
                assert_eq!(IDENTITIES.get() == 0, chooser == 1);
                // Q6240: inspected-security removal observers run after completed entry,
                // just like other play observers. A later hidden read must not undo that entry.
                assert_eq!(sim.game.memory, if chooser == 1 && link { 7 } else { 4 });
                assert_eq!(
                    sim.game.players[0].trash.len(),
                    usize::from(chooser == 1 && link)
                );
                assert_eq!(sim.game.players[0].battle.len(), if !link { 2 } else { 1 });
                assert_eq!(
                    sim.game.players[0].battle[0].links.len(),
                    usize::from(chooser == 0 && link)
                );
                if let Some(batch) = batch {
                    assert!(sim.game.owned_reveal(batch.0).unwrap().slots[0].is_none());
                }
                if chooser == 1 {
                    assert_eq!(sim.game.next_iid, if link { 10 } else { 11 });
                    assert!(sim.game.pending.is_empty());
                }
            }
        }
    }

    #[test]
    fn token_creation_stops_atomically_without_retracting_earlier_ops() {
        static TOKEN: CardDef = CardDef {
            number: "T-OBSERVED-TOKEN",
            name: CONDITIONAL.name,
            play_cost: CONDITIONAL.play_cost,
            effects: CONDITIONAL.effects,
            card_type: CONDITIONAL.card_type,
            level: CONDITIONAL.level,
            dp: CONDITIONAL.dp,
            persistent: CONDITIONAL.persistent,
            token: true,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TOKEN]);
        for chooser in [0, 1] {
            let mut g = game("MATCH");
            g.players[0].battle.clear();
            g.next_iid = 10;
            let mut sim = Sim::new(&mut g, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(chooser, 0));
            IDENTITIES.set(0);
            let result = sim.apply_sequence(
                vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                    crate::OpData::CreateToken {
                        player: 0,
                        token: TOKEN.number.into(),
                        count: 2,
                    },
                ],
                None,
                0,
                0,
            );
            assert_eq!(result.is_err(), chooser == 1);
            assert_eq!(IDENTITIES.get() == 0, chooser == 1);
            assert_eq!(sim.game.memory, 7);
            assert_eq!(
                sim.game.players[0].battle.len(),
                if chooser == 1 { 0 } else { 2 }
            );
            assert_eq!(sim.game.next_iid, if chooser == 1 { 10 } else { 12 });
            if chooser == 1 {
                assert_eq!(sim.events.len(), 1);
                assert!(sim.game.pending.is_empty());
            }
        }
    }

    #[test]
    fn attack_legality_cannot_adopt_an_unobserved_persistent_keyword() {
        let registry = Registry::new(vec![&CONDITIONAL]);
        for hidden in ["MATCH", "MISS"] {
            for chooser in [0, 1] {
                let mut g = game(hidden);
                let mut sim = Sim::new(&mut g, &registry, &[]);
                sim.used = 1;
                sim.probe = Some(ProbeRun::new(chooser, 0));
                IDENTITIES.set(0);
                let result = sim.read_query(|r| r.can_attack(1, crate::AttackTargetData::Player));
                if chooser == 1 {
                    assert!(
                        result.is_err(),
                        "unknown Rush qualification: {hidden}: {result:?}"
                    );
                    assert_eq!(IDENTITIES.get(), 0);
                    assert!(sim.probe.as_ref().unwrap().hidden_exit);
                } else {
                    assert_eq!(result.unwrap(), hidden == "MATCH");
                    assert!(IDENTITIES.get() > 0);
                }
            }
        }
    }

    #[test]
    fn breeding_move_cannot_adopt_an_unobserved_persistent_dp() {
        static BREED: CardDef = CardDef {
            number: "T-OBSERVED-BREEDING",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::BreedingTop,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    let matches = ctx.game.own_hand().first().is_some_and(|card| {
                        IDENTITIES.set(IDENTITIES.get() + 1);
                        card == "MATCH"
                    });
                    if matches {
                        vec![Modifier::Dp(4000)]
                    } else {
                        vec![]
                    }
                }),
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BREED]);
        for hidden in ["MATCH", "MISS"] {
            for chooser in [0, 1] {
                let mut g = game(hidden);
                g.players[0].battle.clear();
                g.players[0]
                    .breeding
                    .push(Instance::new(1, vec![BREED.number.into()]));
                g.cant_move_digimon_under_dp_by_effect = Some((0, 6000));
                g.ensure_card_ids();
                let before = serde_json::to_value(&g).unwrap();
                let mut sim = Sim::new(&mut g, &registry, &[]);
                sim.used = 1;
                sim.probe = Some(ProbeRun::new(chooser, 0));
                IDENTITIES.set(0);
                let result = sim.apply_sequence(
                    vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                        crate::OpData::MoveBreedingInstanceToBattle { iid: 1 },
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 2,
                        },
                    ],
                    None,
                    0,
                    0,
                );
                if chooser == 1 {
                    assert!(result.is_err());
                    assert_eq!(IDENTITIES.get(), 0);
                    assert_eq!(sim.game.memory, 7);
                    assert_eq!(sim.events.len(), 1);
                    sim.game.memory = 6;
                    assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
                } else {
                    assert!(result.is_ok());
                    assert!(IDENTITIES.get() > 0);
                    assert_eq!(sim.game.memory, 9);
                    assert_eq!(!sim.game.players[0].battle.is_empty(), hidden == "MATCH");
                }
            }
        }
    }

    #[test]
    fn deletion_cannot_adopt_an_unobserved_persistent_immunity() {
        let registry = Registry::new(vec![&CONDITIONAL]);
        for hidden in ["MATCH", "MISS"] {
            let mut g = game(hidden);
            g.ensure_card_ids();
            let before = serde_json::to_value(&g).unwrap();
            let mut sim = Sim::new(&mut g, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(1, 0));
            IDENTITIES.set(0);
            let result = sim.apply_sequence(
                vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                    crate::OpData::Delete { iid: 1 },
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 2,
                    },
                ],
                None,
                1,
                0,
            );
            assert!(result.is_err(), "unknown immunity: {hidden}: {result:?}");
            assert_eq!(IDENTITIES.get(), 0, "identity must not reach the callback");
            assert_eq!(sim.game.memory, 7);
            assert_eq!(sim.events.len(), 1);
            assert!(sim.refusals.is_empty() && sim.notes.is_empty());
            sim.game.memory = 6;
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
        }
    }

    static DONOR: CardDef = CardDef {
        number: "T-OBSERVED-DONOR",
        card_type: CardType::Digimon,
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        granted_board_effects: &[BoardEffectGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            side: GrantSide::Both,
            recipient: |card| card.dp().raw().is_some_and(|dp| dp >= 4000),
            grant_effect_idx: 0,
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn ctx_queries_keep_the_observer_through_derived_information() {
        let registry = Registry::new(vec![&CONDITIONAL]);
        type CtxQuery = fn(&Ctx) -> bool;
        let queries: &[(&str, CtxQuery)] = &[
            ("DP", |ctx| ctx.effective_dp(1) >= 4000),
            ("DP existence", |ctx| {
                ctx.dp(&ctx.game.test_reference(1)).raw().is_some()
            }),
            ("keyword", |ctx| {
                ctx.has_keyword(&ctx.game.test_reference(1), Property::Rush)
            }),
            ("name", |ctx| ctx.name_is(1, "Holder")),
            ("name fragment", |ctx| ctx.name_contains(1, "Hold")),
            ("target filter", |ctx| {
                !ctx.all_digimons(crate::FilterData::your_digimon().min_dp(4000))
                    .is_empty()
            }),
            ("restriction", |ctx| {
                ctx.restricted(&ctx.game.test_reference(1), Restriction::Attack)
            }),
        ];
        for hidden in ["MATCH", "MISS"] {
            for &(label, query) in queries {
                for chooser in [0, 1] {
                    let mut g = game(hidden);
                    let mut sim = Sim::new(&mut g, &registry, &[]);
                    sim.used = 1;
                    sim.probe = Some(ProbeRun::new(chooser, 0));
                    IDENTITIES.set(0);
                    let result = sim.read_query(|r| {
                        let ctx = Ctx::new(
                            r.game,
                            r.registry,
                            Some(1),
                            Some(CONDITIONAL.number.into()),
                            0,
                            crate::LiveEvent::InvokedOnPlay { iid: 1 },
                            When::Main,
                            None,
                            None,
                            None,
                            &[],
                            0,
                        )
                        .with_probe_reads(r.board.probe_reads());
                        query(&ctx)
                    });
                    assert_eq!(
                        result.is_err(),
                        chooser == 1,
                        "{label}: {hidden}: {result:?}"
                    );
                    assert_eq!(
                        IDENTITIES.get() == 0,
                        chooser == 1,
                        "{label}: identity delivery"
                    );
                }
            }
        }
    }

    #[test]
    fn main_conditions_and_granted_recipients_keep_unknown_distinct_from_false() {
        let registry = Registry::new(vec![&CONDITIONAL, &DONOR]);
        for hidden in ["MATCH", "MISS"] {
            for query in 0..4 {
                for chooser in [0, 1] {
                    let mut g = game(hidden);
                    g.players[1]
                        .battle
                        .push(Instance::new(2, vec![DONOR.number.into()]));
                    let mut sim = Sim::new(&mut g, &registry, &[]);
                    sim.used = 1;
                    sim.probe = Some(ProbeRun::new(chooser, 0));
                    IDENTITIES.set(0);
                    let result = sim.read_query(|r| match query {
                        0 => r.can_activate_main(1),
                        1 => r.has_invocable_held_effect(1, When::OnDeletion),
                        2 => !r.held_effect_boxes(1, When::OnDeletion).is_empty(),
                        _ => r.security_check_count(1) > 1,
                    });
                    if chooser == 1 {
                        assert!(result.is_err(), "query {query}: {hidden}: {result:?}");
                        assert_eq!(IDENTITIES.get(), 0);
                    } else {
                        assert_eq!(result.unwrap(), hidden == "MATCH", "query {query}");
                    }
                }
            }
        }
    }

    #[test]
    fn unobserved_and_known_deletions_keep_their_actual_rule_results() {
        let registry = Registry::new(vec![&CONDITIONAL]);
        for hidden in ["MATCH", "MISS"] {
            for observe in [false, true] {
                let mut g = game(hidden);
                g.ensure_card_ids();
                let mut sim = Sim::new(&mut g, &registry, &[]);
                if observe {
                    sim.used = 1;
                    sim.probe = Some(ProbeRun::new(0, 0));
                }
                let applied = sim
                    .apply_sequence(
                        vec![
                            crate::OpData::Delete { iid: 1 },
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 2,
                            },
                        ],
                        None,
                        1,
                        0,
                    )
                    .unwrap();
                assert_eq!(applied.deleted(1), hidden == "MISS");
                assert_eq!(sim.game.players[0].battle.is_empty(), hidden == "MISS");
                assert_eq!(sim.game.memory, 8);
                assert!(!sim.probe.as_ref().is_some_and(|p| p.hidden_exit));
            }
        }
    }

    #[test]
    fn query_arming_keeps_the_original_chooser() {
        let registry = Registry::new(vec![&CONDITIONAL]);
        for (chooser, used, armed, unknown) in [
            (1, 0, false, false),
            (1, 0, true, true),
            (1, 1, false, true),
            (0, 1, false, false),
        ] {
            let mut g = game("MATCH");
            let mut sim = Sim::new(&mut g, &registry, &[]);
            sim.used = used;
            let mut probe = ProbeRun::new(chooser, 0);
            if armed {
                probe.asking_read_scope = Some((0, 1));
            }
            sim.probe = Some(probe);
            IDENTITIES.set(0);
            let reads = sim.query_reads(armed.then_some(1));
            let result = sim.read_query_with(reads.as_ref(), |r| {
                r.can_attack(1, crate::AttackTargetData::Player)
            });
            assert_eq!(
                result.is_err(),
                unknown,
                "chooser={chooser} used={used} armed={armed}"
            );
            assert_eq!(IDENTITIES.get() == 0, unknown);
        }
    }

    static ASK: PromptText = PromptText::new(
        "Apply the bonus?",
        "ボーナスを適用しますか？",
        "套用加成嗎？",
        "应用加成吗？",
    );
    static CONTROLLER: CardDef = CardDef {
        number: "T-OBSERVED-CONTROLLER",
        card_type: CardType::Digimon,
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if ctx.pick_yesno_prompt(&PromptRef::fixture((ASK).clone()))?
                        && ctx.has_keyword(&ctx.game.test_reference(1), Property::Rush)
                    {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(2),
                            },
                        ]))
                    } else {
                        Ok(crate::OutcomeData::Nothing)
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn public_warning_and_serialized_replay_do_not_disclose_persistent_conditions() {
        let registry = Registry::new(vec![&CONDITIONAL, &CONTROLLER]);
        let mut warnings = Vec::new();
        for hidden in ["MATCH", "MISS"] {
            let mut g = game(hidden);
            g.turn = 1;
            g.memory = -6;
            g.players[1]
                .battle
                .push(Instance::new(2, vec![CONTROLLER.number.into()]));
            let mut engine = Engine::new(g, &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 2 }),
                StepResult::AwaitDecision
            );
            let saved = serde_json::to_value(engine.snapshot()).unwrap();
            warnings.push(serde_json::to_value(engine.probe_choice_warnings()).unwrap());
            assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), saved);
            let continuation: Continuation = serde_json::from_value(saved).unwrap();
            let mut restored = Engine::restore(continuation, &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert_eq!(restored.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert_eq!(
                serde_json::to_value(engine.game()).unwrap(),
                serde_json::to_value(restored.game()).unwrap()
            );
            assert_eq!(
                serde_json::to_value(engine.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
            assert_eq!(
                engine.game().memory,
                if hidden == "MATCH" { -7 } else { -6 }
            );
            assert_eq!(
                engine.game().players[1].battle.is_empty(),
                hidden == "MATCH"
            );
        }
        assert_eq!(
            warnings[0], warnings[1],
            "changing an unknown hand card cannot change warnings"
        );
    }

    #[test]
    fn effect_probe_retains_an_unknown_activation_condition() {
        let registry = Registry::new(vec![&CONDITIONAL]);
        let mut g = game("MATCH");
        let sim = Sim::new(&mut g, &registry, &[]);
        let pe = PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 0,
            iid: Some(1),
            source: CONDITIONAL.number.into(),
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
        };
        IDENTITIES.set(0);
        assert_eq!(
            EffectProbe::row(&sim, 1).pending(&pe),
            ProbeVerdict::Unknown
        );
        assert_eq!(IDENTITIES.get(), 0);
        assert_eq!(EffectProbe::row(&sim, 0).pending(&pe), ProbeVerdict::Dead);
        assert!(IDENTITIES.get() > 0);
    }

    #[test]
    fn buff_provenance_cannot_classify_an_unknown_source_as_only_a_tamer() {
        static SOURCE: CardDef = CardDef {
            number: "T-OBSERVED-TAMER",
            card_type: CardType::Tamer,
            persistent: CONDITIONAL.persistent,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &CONTROLLER]);
        for hidden in ["MATCH", "MISS"] {
            for chooser in [0, 1] {
                let mut g = game(hidden);
                g.players[0].battle[0] = Instance::new(1, vec![SOURCE.number.into()]);
                g.players[0]
                    .battle
                    .push(Instance::new(2, vec![CONTROLLER.number.into()]));
                g.ensure_card_ids();
                let before = serde_json::to_value(&g).unwrap();
                let mut sim = Sim::new(&mut g, &registry, &[]);
                sim.used = 1;
                sim.probe = Some(ProbeRun::new(chooser, 0));
                IDENTITIES.set(0);
                let result = sim.apply_sequence(
                    vec![crate::OpData::GrantKeyword {
                        targets: vec![2],
                        keyword: Kw::Blocker,
                        duration: crate::DurationData::ThisTurn,
                    }],
                    Some(EffectSource::effect(SOURCE.number, BoxIdx::Keyword).on_instance(Some(1))),
                    0,
                    0,
                );
                if chooser == 1 {
                    assert!(result.is_err());
                    assert_eq!(IDENTITIES.get(), 0);
                    assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
                    assert!(sim.events.is_empty() && sim.refusals.is_empty());
                } else {
                    assert!(result.is_ok());
                    let provenance = sim.game.players[0].battle[1].buffs[0]
                        .effect_provenance()
                        .unwrap();
                    assert!(provenance.source_types.contains(EffectType::Tamer));
                    assert_eq!(
                        provenance.source_types.contains(EffectType::Digimon),
                        hidden == "MATCH"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod field_identity_tests;
#[cfg(test)]
mod link_rule_tests;

#[cfg(test)]
mod live_trait_query_tests {
    use super::*;
    #[test]
    fn a_trait_read_cannot_detach_the_hidden_information_observer() {
        static SECRET: CardDef = CardDef {
            number: "LIVE-TRAIT-SECRET",
            card_type: CardType::Digimon,
            dp: CardNumber::new(1000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    if ctx.game.own_hand().first().is_some_and(|c| c == "MATCH") {
                        vec![Modifier::AddTrait("三銃士")]
                    } else {
                        vec![]
                    }
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&SECRET]);
        for hidden in ["MATCH", "MISS"] {
            for chooser in [0, 1] {
                let mut g = Game::new();
                g.players[0]
                    .battle
                    .push(Instance::new(1, vec![SECRET.number.into()]));
                g.players[0].hand.push(hidden.into());
                let mut sim = Sim::new(&mut g, &reg, &[]);
                sim.used = 1;
                sim.probe = Some(ProbeRun::new(chooser, 0));
                let result = sim
                    .read_query(|r| r.board.live_top(r.registry, 1).unwrap().has_trait("三銃士"));
                if chooser == 1 {
                    assert!(result.is_err());
                } else {
                    assert_eq!(result.unwrap(), hidden == "MATCH");
                }
            }
        }
    }
}

#[cfg(test)]
mod battle_leave_contract_tests;

#[cfg(test)]
mod simultaneous_tests;

#[cfg(test)]
mod assembly_payment_tests;

#[cfg(test)]
mod ordered_placement_tests;
#[cfg(test)]
mod reveal_role_order_and_identity_tests;

#[cfg(test)]
mod source_host_tests;

#[cfg(test)]
mod attack_declaration_and_restore_tests;
#[cfg(test)]
mod blitz_declaration_tests;

#[cfg(test)]
mod dual_card_faces_tests;

#[cfg(test)]
mod dna_order_tests;

#[cfg(test)]
mod granted_main_and_counter_tests;

pub(in crate::internals) use digivolve::EvolutionArrival;
pub(in crate::internals) use play::{OptionArrival, PlayArrival};
pub(in crate::internals) use turn::{HatchArrival, MoveArrival};

#[cfg(test)]
mod optional_selection_tests;

#[cfg(test)]
mod treated_dna_source_scope_tests;

#[cfg(test)]
mod security_event_positions_tests;

#[cfg(test)]
mod security_placement_origins_tests;

#[cfg(test)]
mod effect_acquisition_tests;

#[cfg(test)]
mod field_movement_tests;
#[cfg(test)]
mod zone_placement_tests;

#[cfg(test)]
mod cross_area_digivolution_requirements_tests;
#[cfg(test)]
mod digivolution_rechecks_after_reactions_tests;
#[cfg(test)]
mod digivolution_reduction_attribution_tests;
#[cfg(test)]
mod effect_trash_attribution_tests;
#[cfg(test)]
mod exact_cost_evolution_conditions_tests;
#[cfg(test)]
mod exact_multi_trash_payment_tests;
#[cfg(test)]
mod face_up_security_discount_tests;
#[cfg(test)]
mod option_use_origins_tests;
#[cfg(test)]
mod shared_selection_budget_tests;
#[cfg(test)]
mod suspended_field_expiry_tests;

#[cfg(test)]
mod distinct_level_material_choices_tests;

#[cfg(test)]
mod battle_count_verdict_tests;

#[cfg(test)]
mod inline_security_effects_tests;

#[cfg(test)]
mod blocked_destinations_and_payment_tests;

#[cfg(test)]
mod live_numeric_effect_caps_tests;

#[cfg(test)]
mod dp_deletion_cap_tests;

#[cfg(test)]
mod derived_trigger_windows_tests;

#[cfg(test)]
mod allocation_limit_tests {
    use crate::*;

    static RED: CardDef = CardDef {
        number: "T-ALLOC-RED",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-ALLOC-BLUE",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-ALLOC-EGG",
        card_type: CardType::DigiEgg,
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-ALLOC-OPTION",
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };
    static DNA: CardDef = CardDef {
        number: "T-ALLOC-DNA",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(3),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static ACTOR: CardDef = CardDef {
        number: "T-ALLOC-ACTOR",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if ctx.game.memory() == 6 {
                        return Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlaceOptionFromHandInBattle {
                                player: ctx.controller,
                                hand_index: 0,
                            },
                            crate::OpData::PlaceOptionFromHandInBattle {
                                player: ctx.controller,
                                hand_index: 0,
                            },
                        ]));
                    }
                    let op = match ctx.game.memory() {
                        1 => crate::OpData::HatchDigiEgg {
                            player: ctx.controller,
                        },
                        2 => crate::OpData::PlaceOptionFromHandInBattle {
                            player: ctx.controller,
                            hand_index: 0,
                        },
                        3 => crate::OpData::DnaDigivolve {
                            hand_idx: 0,
                            sources: [ctx.game.test_reference(1), ctx.game.test_reference(2)],
                            then: None,
                        },
                        4 => crate::OpData::DnaDigivolveFromTrash {
                            trash_idx: 0,
                            sources: [ctx.game.test_reference(1), ctx.game.test_reference(2)],
                        },
                        5 => crate::OpData::DnaDigivolveMixedZone {
                            hand_index: 0,
                            sources: [
                                crate::DnaSourceData::Field(ctx.game.test_reference(1)),
                                crate::DnaSourceData::Hand(1),
                            ],
                        },
                        _ => return Ok(crate::OutcomeData::Nothing),
                    };
                    Ok(crate::OutcomeData::Sequence(vec![op]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn allocation_limit(mode: i32) {
        let registry = Registry::new(vec![&RED, &BLUE, &EGG, &OPTION, &DNA, &ACTOR]);
        let boundaries = if mode == 6 {
            vec![Iid::MAX - 2, Iid::MAX - 1, Iid::MAX]
        } else {
            vec![Iid::MAX - 1, Iid::MAX]
        };
        for next in boundaries {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 1;
            game.memory = mode;
            game.next_iid = next;
            game.players[0].battle = vec![
                Instance::new(1, vec![RED.number.into()]),
                Instance::new(2, vec![BLUE.number.into()]),
                Instance::new(10, vec![ACTOR.number.into()]),
            ];
            game.players[0].egg_deck = vec![EGG.number.into()];
            game.players[0].hand = match mode {
                0 => vec![RED.number.into()],
                2 => vec![OPTION.number.into()],
                6 => vec![OPTION.number.into(), OPTION.number.into()],
                3 => vec![DNA.number.into()],
                5 => vec![DNA.number.into(), BLUE.number.into()],
                _ => Vec::new(),
            };
            game.players[0].trash = vec![DNA.number.into()];
            for player in &mut game.players {
                player.deck = vec![RED.number.into(); 3];
                player.security = vec![SecCard::down(RED.number.into())];
            }
            let engine = Engine::new(game, &registry);
            let before = serde_json::to_value(engine.committed()).unwrap();
            let saved = serde_json::to_value(engine.snapshot()).unwrap();
            let mut engine = Engine::restore(serde_json::from_value(saved).unwrap(), &registry);
            let result = engine.act(if mode == 0 {
                Action::PlayFromHand { player: 0, idx: 0 }
            } else {
                Action::ActivateMain { iid: 10 }
            });
            if next == Iid::MAX || (mode == 6 && next == Iid::MAX - 1) {
                assert_eq!(result, StepResult::Failed(EngineFault::InvalidCardIdentity));
                assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
                assert!(engine.events().is_empty());
                assert!(engine.decision().is_none());
                let saved = engine.snapshot();
                assert!(saved.in_flight.is_none() && saved.answers.is_empty());
            } else {
                assert_eq!(result, StepResult::Idle);
                let game = engine.committed();
                assert_eq!(game.next_iid, Iid::MAX);
                assert!(
                    game.players[0]
                        .battle
                        .iter()
                        .chain(&game.players[0].breeding)
                        .any(|instance| instance.iid == next)
                );
                assert_ne!(serde_json::to_value(game).unwrap(), before);
                assert!(game.result.is_none());
                for viewer in [0, 1] {
                    assert!(player_view(game, viewer, &registry).is_ok());
                }
            }
        }
    }

    #[test]
    fn allocation_limit_play_from_hand() {
        allocation_limit(0);
    }
    #[test]
    fn allocation_limit_hatch() {
        allocation_limit(1);
    }
    #[test]
    fn allocation_limit_option() {
        allocation_limit(2);
    }
    #[test]
    fn allocation_limit_hand_dna() {
        allocation_limit(3);
    }
    #[test]
    fn allocation_limit_trash_dna() {
        allocation_limit(4);
    }
    #[test]
    fn allocation_limit_mixed_dna() {
        allocation_limit(5);
    }
    #[test]
    fn allocation_limit_later_entry_cancels_prior_success() {
        allocation_limit(6);
    }
}

#[cfg(test)]
mod interrupted_attack_payment_tests;
#[cfg(test)]
mod union_effect_timing_tests;

#[cfg(test)]
mod attack_permission_timing_tests;

#[cfg(test)]
mod alliance_and_end_turn_windows_tests;

#[cfg(test)]
mod composite_on_play_borrowing_tests;

#[cfg(test)]
mod printed_effect_possession_tests;
#[cfg(test)]
mod turn_scoped_arrival_triggers_tests;

#[cfg(test)]
mod frozen_departure_replacements_tests;

#[cfg(test)]
mod dna_material_legality_tests;

#[cfg(test)]
mod start_phase_marker_lifetimes_tests;

#[cfg(test)]
mod link_picker_context_tests;
