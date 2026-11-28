//! What a card IS while a reveal is looking at it.
//!
//! The board has had this discipline for a long time: never read a field Digimon's printed DP or
//! keywords, always fold the modifiers first (`effective_dp`, `has_keyword`). Cards in a deck were
//! the one place it never reached — a deck holds bare `CardId`s, not `Instance`s, so there is no
//! per-card state for the fold to work on, and every reveal card ended up comparing printed fields
//! itself. That is why "while this card is revealed from the deck, it is also treated as level 6"
//! (BT17-068, Q2826) and "…its name is also treated as [Omnimon]" (BT15-060, Q2543) did nothing at
//! all: nobody was asking the card, they were reading the print.
//!
//! [`RevealedCard`] is that fold, for the reveal. It deliberately does NOT hand out the printed
//! [`CardDef`]: identity questions go through methods that know about the reveal-scoped clauses,
//! and everything a reveal cannot change is forwarded explicitly. Reading the print directly is
//! then not a discipline anyone has to remember — it is a thing you cannot write.

use crate::*;
use serde::{Deserialize, Serialize};

/// A position in the DECK, `0` = the top. The numbering every reveal op consumes
/// (`Op::RouteRevealed` and its sibling owned operations) and the only one a card file ever holds.
///
/// A newtype rather than a `usize` because the reveal path runs three different numberings —
/// this, [`RevealPosition`], and the index a picker's answer carries — and they coincide often
/// enough to look like one number. Giving the two that reach further than one function their own
/// types is what turns "the author has to remember which is which" into a compile error.
///
/// `#[serde(transparent)]`: the ops are serialized, and their wire shape is a bare number both
/// before and after this type existed.
///
/// A bare index is not an offset:
///
/// ```compile_fail
/// # use engine_core::{cards::common::revealed_at, RevealedCard};
/// fn f(revealed: &[RevealedCard]) {
///     let _ = revealed_at(revealed, 0);
/// }
/// ```
///
/// The twin that MUST keep compiling. A `compile_fail` block passes on *any* compile error — a
/// renamed function, a moved module, a typo — so on its own it guarantees nothing. This one fails
/// the moment the pair stops testing what it claims to:
///
/// ```
/// # use engine_core::{cards::common::revealed_at, DeckOffset, RevealedCard};
/// fn f(revealed: &[RevealedCard], o: DeckOffset) {
///     let _ = revealed_at(revealed, o);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DeckOffset(pub usize);

/// An engine-issued handle to one live reveal. This is not an index into the source zone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub struct RevealBatchData<I: crate::IdentityFamily>(pub(in crate::internals) I::Reveal);

pub type RevealBatch = RevealBatchData<crate::RuntimeIdentities>;

impl RevealBatch {
    pub(in crate::internals) fn new(index: usize) -> Self {
        Self(index)
    }
}

/// Read only the still-held public slots; consumed slots keep their original offset.
pub(in crate::internals) fn owned_revealed_cards(
    game: &Game,
    registry: &Registry,
    batch: RevealBatch,
) -> Vec<RevealedCard> {
    game.owned_deck_reveal(batch.0)
        .into_iter()
        .flat_map(|batch| batch.slots.iter().enumerate())
        .filter_map(|(offset, card)| {
            let card = card.as_ref()?;
            Some(RevealedCard {
                offset: DeckOffset(offset),
                card: card.number().clone(),
                def: registry.get(card)?,
            })
        })
        .collect()
}

/// An index into the LIST a reveal produced — what a picker's `eligible` marks and what indexes
/// `&[RevealedCard]`. Distinct from [`DeckOffset`]: the two agree card-for-card until the registry
/// fails to resolve a revealed card, at which point the offsets keep counting the gap and the
/// positions do not.
///
/// `pub(crate)` states the intent — this numbering belongs to the engine's own plumbing and has no
/// business on the wire — but visibility is not the mechanism, since card files live in this crate
/// too, and one (BT14-064) does hold a position, for a gate's display-only "which cards were
/// tested" list. The mechanism is the type: a position that reaches a card cannot be passed off as
/// an offset, which is the mistake that mattered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct RevealPosition(pub usize);

/// One count-constrained requirement of a grouped reveal pick ("add 1 level 3 Digimon AND 1
/// non-white Tamer among these 5"), addressed by DECK OFFSET.
///
/// The card-facing twin of [`PickGroup`], which addresses OPTION INDICES and is the wire type the
/// front end reads. A card file holds offsets — that is what `revealed_offsets_where` produces and
/// what `Op::RouteRevealed` consumes — so asking it for option indices meant it wrote one numbering
/// and the dialog read another out of the same field. They agreed only because a reveal list is
/// dense. Keeping the wire type's shape and converting on both edges of one function leaves the
/// front end untouched and the card with no second numbering to confuse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevealGroup {
    /// The heading, exactly as [`PickGroup::label`] carries it: a card-authored group is
    /// four-language text quoted from the card's own faces, an engine-fixed one an i18n key.
    pub label: crate::GroupLabel<crate::HeadingRef>,
    pub eligible: Vec<DeckOffset>,
    pub min: u8,
    pub max: u8,
}

impl RevealGroup {
    pub fn selection(prompt: &PromptRef, eligible: Vec<DeckOffset>, bounds: (u8, u8)) -> Self {
        Self {
            label: crate::GroupLabel::Text(crate::HeadingRef::engine(prompt.text().clone())),
            eligible,
            min: bounds.0,
            max: bounds.1,
        }
    }
}

/// One role of a merged reveal window ([`crate::DecisionKind::ChooseRevealedRoles`]),
/// as a CARD authors it — the role-level twin of [`RevealGroup`]: the wire type
/// ([`crate::RevealRole`]) addresses option indices, a card file addresses the deck, and
/// `Ctx::pick_roles_from_revealed_prompt` converts on both edges of that one function.
#[derive(Clone, Debug)]
pub struct RevealRoleSpec {
    /// The role's own question text (4 languages, card-authored) — what this role DOES with the
    /// cards it takes ("add up to 2 … to your hand", "play 1 … without paying its memory cost").
    pub label: crate::PromptRef,
    pub groups: Vec<RevealGroup>,
}

/// One card turned face up by a reveal, with its identity resolved for the duration.
///
/// `offset` follows the engine's reveal convention everywhere else: 0 is the deck top, matching
/// the route offsets of [`Op::RouteRevealed`]. The
/// printed definition is private on purpose — see the module docs.
#[derive(Clone)]
pub struct RevealedCard {
    /// Position in this reveal: 0 = deck top.
    pub offset: DeckOffset,
    card: CardId,
    def: &'static CardDef,
}

impl RevealedCard {
    /// The card number, for the ops that consume the pick.
    pub(in crate::internals) fn card(&self) -> &CardId {
        &self.card
    }

    /// Is this card level `lv` right now? Printed level OR a reveal-scoped "also treated as
    /// level N" — both, never one instead of the other: BT17-068 prints Lv.5 and is also Lv.6
    /// while revealed, so a "add 1 level 5" and a "add 1 level 6" effect must each be able to
    /// take it.
    pub fn is_level(&self, lv: u8) -> bool {
        self.levels().any(|l| l == lv)
    }

    /// "Level N or lower" — true if ANY level it currently has qualifies. A card that is both
    /// Lv.5 and Lv.6 while revealed satisfies "level 5 or lower" on its Lv.5, because it never
    /// stopped being one: "ALSO treated as" adds an identity, it does not trade one away.
    pub fn is_level_at_most(&self, n: u8) -> bool {
        self.levels().any(|l| l <= n)
    }

    /// "Level N or higher" — the mirror of [`Self::is_level_at_most`].
    pub fn is_level_at_least(&self, n: u8) -> bool {
        self.levels().any(|l| l >= n)
    }

    /// Every level this card counts as right now: the printed one plus any reveal-scoped extra.
    pub(in crate::internals) fn levels(&self) -> impl Iterator<Item = u8> + '_ {
        self.def
            .level
            .raw()
            .into_iter()
            .chain(self.def.revealed_also_level)
    }

    /// The reveal-scoped extra level on its own, for the dialog to explain why a Lv.5 card is
    /// being offered for a Lv.6 slot. Rules code wants [`Self::is_level`] and friends —
    /// this is the raw clause, not a question about it.
    ///
    /// Named for the FIELD it reads, not shortened to `also_level`: `CardDef` has a separate
    /// `also_named` that applies in every zone, and confusing the two is exactly the bug this
    /// module exists to make impossible.
    pub(in crate::internals) fn revealed_also_level(&self) -> Option<u8> {
        self.def.revealed_also_level
    }

    /// The reveal-scoped extra names, for the same reason as [`Self::revealed_also_level`].
    pub(in crate::internals) fn revealed_also_named(&self) -> &'static [&'static str] {
        self.def.revealed_also_named
    }

    /// The printed level, for the effects that read it as a NUMBER rather than testing it (a cost
    /// or a comparison). A reveal-scoped extra level has no meaning for those — "also level 6"
    /// does not make the card's level *become* 6 — so this deliberately does not fold it in.
    pub fn printed_level(&self) -> crate::CardNumber<u8> {
        self.def.level
    }

    /// §2-3-4-3 exact-name read, plus any reveal-scoped alias (BT15-060 answers to [Omnimon]
    /// here, but only here — on the field it is Omekamon and an opponent's "delete 1 [Omnimon]"
    /// must not reach it).
    pub(in crate::internals) fn name_is(&self, name: &str) -> bool {
        crate::card_def::name_is(self.def, name) || self.def.revealed_also_named.contains(&name)
    }

    /// §2-3-1-3 substring read (`also_having` counts here, §2-3-4-4), plus reveal-scoped aliases.
    pub(in crate::internals) fn name_contains(&self, needle: &str) -> bool {
        crate::card_def::name_contains(self.def, needle)
            || self
                .def
                .revealed_also_named
                .iter()
                .any(|n| n.contains(needle))
    }

    pub fn card_type(&self) -> CardType {
        self.def.card_type
    }
    pub fn printed_colors(&self) -> &'static [Color] {
        self.def.colors
    }
    pub fn has_color(&self, c: Color) -> bool {
        self.def.colors.contains(&c)
    }

    #[cfg(test)]
    /// §2 trait read — through `base_traits`, so rule-traits and the ＜Hybrid＞ form count,
    /// exactly as they do everywhere else. Never `def.traits` raw.
    pub(in crate::internals) fn has_trait(&self, t: &str) -> bool {
        crate::card_def::base_traits(self.def).any(|x| x == t)
    }
    /// §2 every trait it counts as — rule-traits and the ＜Hybrid＞ form included.
    pub(in crate::internals) fn effective_traits(
        &self,
    ) -> impl Iterator<Item = &'static str> + use<> {
        crate::card_def::base_traits(self.def)
    }
    pub fn attribute(&self) -> Attribute {
        self.def.attribute
    }
    pub fn play_cost(&self) -> crate::CardNumber<i32> {
        self.def.play_cost
    }
    pub fn dp(&self) -> crate::CardNumber<i32> {
        self.def.dp
    }
    pub fn digivolve(&self) -> &'static [DigivolveReq] {
        self.def.digivolve
    }
    pub fn properties(&self) -> &'static [Property] {
        self.def.properties
    }
    pub fn effects(&self) -> &'static [Effect] {
        self.def.effects
    }
    pub fn dna(&self) -> &'static [DnaReq] {
        self.def.dna
    }

    // Printed-structure predicates a reveal cannot change, forwarded so a candidate filter never
    // needs the definition itself. Each is the crate's single implementation — this only routes.
    pub fn has_digiburst(&self) -> bool {
        crate::has_digiburst(self.def)
    }
    pub fn has_digisorption(&self) -> bool {
        crate::has_digisorption(self.def)
    }
    pub fn is_token(&self) -> bool {
        self.def.token
    }
}

/// The top `n` cards of `player`'s deck as a reveal sees them — the ONE walk that both the
/// candidate filter and the player-facing list come from.
///
/// Two independent walks is what left behind, and it is why that code needed a guard
/// checking the two agreed; with one walk they cannot disagree. Truncates at the deck size (a
/// "reveal 3" on a 2-card deck reveals 2), so the `len - 1 - offset` arithmetic every reveal card
/// used to write for itself lives here, once, instead of being a per-card underflow risk.
///
/// A card the `Registry` has never heard of is not revealed at all — the engine can say nothing
/// about it, and every candidate filter would have rejected it anyway. `offset` is the position in
/// the DECK, not in this list, so the gap such a card leaves cannot shift anyone else's routing.
/// A real deck cannot hold one (the registry is built from the whole card pool and deck codes are
/// validated against it); a test fixture can, and will find its cards simply absent.
#[cfg(test)]
pub(crate) fn reveal_fixture(
    game: &Game,
    registry: &Registry,
    player: Pid,
    n: usize,
) -> Vec<RevealedCard> {
    let Some(deck) = game.players.get(player).map(|p| &p.deck) else {
        return Vec::new();
    };
    let len = deck.len();
    (0..n.min(len))
        .filter_map(|offset| {
            let card = deck.get(len - 1 - offset)?;
            Some(RevealedCard {
                offset: DeckOffset(offset),
                card: card.number().clone(),
                def: registry.get(card)?,
            })
        })
        .collect()
}

impl crate::card_def::identity::CardIdentity for RevealedCard {
    fn number(&self) -> &'static str {
        self.def.number
    }
}

/// The reveal's answers to the shared filter questions: identity folds in the reveal-scoped
/// clauses, everything else is the print. Lets one predicate serve both carriers — see
/// [`CardFacts`].
impl crate::CardTraits for RevealedCard {
    fn trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (self.effective_traits()).map(crate::TraitIdentity::new)
    }
}

impl CardFacts for RevealedCard {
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
        self.def.dual.as_ref().map(crate::OptionRead::new)
    }
    fn printed_dp(&self) -> crate::CardNumber<i32> {
        self.def.dp
    }
    fn printed_level(&self) -> crate::CardNumber<u8> {
        self.def.level
    }
    fn is_level(&self, lv: u8) -> bool {
        RevealedCard::is_level(self, lv)
    }
    fn is_level_at_most(&self, n: u8) -> bool {
        RevealedCard::is_level_at_most(self, n)
    }
    fn is_level_at_least(&self, n: u8) -> bool {
        RevealedCard::is_level_at_least(self, n)
    }
    fn answer_name(&self, question: crate::NameQuestion<'_>) -> bool {
        question.answer(
            |name| RevealedCard::name_is(self, name),
            |needle| RevealedCard::name_contains(self, needle),
        )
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
        CardFacts::has_inherited_box(self.def)
    }
    fn answer_save_text(&self, _question: SaveTextQuestion) -> bool {
        self.def.prints_save
    }
    fn has_digiburst(&self) -> bool {
        crate::has_digiburst(self.def)
    }
    fn has_digisorption(&self) -> bool {
        crate::has_digisorption(self.def)
    }
    fn has_digixros(&self) -> bool {
        !self.def.digixros.is_empty()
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
            |name| self.def.xros_also_named.contains(&name),
            |text| {
                self.def
                    .xros_also_named
                    .iter()
                    .any(|name| name.contains(text))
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
        self.def.gains_low_level_stack_names.is_some()
    }
    fn cant_be_attacked_by_security_attacker(&self) -> bool {
        self.def.cant_be_attacked_by_security_attacker.is_some()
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
        self.def.dna_treat_as.iter().collect()
    }
    fn is_token(&self) -> bool {
        self.def.token
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for RevealBatchData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> RevealBatchData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<RevealBatchData<J>, M::Error> {
        let Self(field0) = self;
        Ok(RevealBatchData::<J>(mapper.reveal(field0)?))
    }
}
