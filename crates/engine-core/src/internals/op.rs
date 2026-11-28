//! [`Op`]s — the concrete state mutations an effect's `run` returns for the
//! engine to apply, plus the small value enums they carry.

use crate::*;
use serde::{Deserialize, Serialize};

/// Destination of the single card selected from a publicly revealed security stack.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum RevealedSecurityDestination {
    Trash,
    DeckTop,
}

/// Comparison used only for the battle carrying this declaration.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum BattleComparison {
    /// §14 DP, or §16-35 digivolution cards when either battler has Iceclad.
    #[default]
    Rules,
    /// The effect explicitly compares digivolution cards instead of DP.
    DigivolutionCards,
}

/// The single current attribute needed after a successful deletion.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeletedFactKind {
    Level,
    PlayCost,
}

impl DeletedFactKind {
    pub(in crate::internals) fn read(
        self,
        board: Board<'_>,
        registry: &Registry,
        iid: Iid,
    ) -> DeletedFact {
        let top = board.live_top(registry, iid);
        match self {
            Self::Level => DeletedFact::Level(top.and_then(|card| card.effective_level().raw())),
            Self::PlayCost => DeletedFact::PlayCost(top.and_then(|card| card.play_cost().raw())),
        }
    }
}

/// The printed contract of an effect that invokes another effect (§15-15-7).
/// No card text or callback identity is inspected to recover these authoring facts.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub struct EffectInvocationData<I: crate::IdentityFamily> {
    /// "As this card's effect": explicitly name the acting instance. `None` invokes
    /// the referenced card's own effect, without borrowing the parent's identity.
    pub as_this_effect: Option<I::Instance>,
    /// Invoke every matching held box, choosing their order, rather than choosing one.
    pub all_boxes: bool,
    /// A previously selected digivolution card, by its actual stack position.
    /// Restricts borrowed printed boxes; never expands the held-effect pool.
    pub under_card: Option<SelectedUnderCardData<I>>,
    /// Permit declining the box selection before invoking any of its processing.
    pub optional: bool,
}

impl<I: crate::IdentityFamily> Default for EffectInvocationData<I> {
    fn default() -> Self {
        Self {
            as_this_effect: None,
            all_boxes: false,
            under_card: None,
            optional: false,
        }
    }
}

pub type EffectInvocation = EffectInvocationData<crate::RuntimeIdentities>;

/// M17 (BT24-087): where the [`Op::AppFusionByEffect`] into-card currently sits — the
/// controller's HAND (the original BT21-084 shape) or their TRASH. Untagged on purpose:
/// `Hand(usize)` serializes as the bare index number — the exact value the pre-M17 `hand_index`
/// field carried — so with that field's `alias = "hand_index"` every old serialized op still
/// deserializes (number = hand, map = trash; unambiguous dispatch — the `LinkSource` precedent).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum AppFuseSource {
    /// An app-fusion Digimon card in the controller's hand, by index.
    Hand(usize),
    /// M17: an app-fusion Digimon card in the controller's trash, by index. A struct variant
    /// (not a newtype) so the untagged wire shape is a map, distinct from `Hand`'s bare number.
    Trash { trash: usize },
}

/// How a play / use / digivolve **pays for itself** (ruling 57 invariant B).
///
/// Three genuinely different things used to share one `bool` + one `i32` (or one
/// `Option<i32>`), and the middle one had no representation at all:
///
/// * [`Payment::PrintedCost`] — the §7-1-3 / §9-1-9 normal payment: the card's OWN cost, minus
///   `discount` ("with the play cost reduced by N"), floored at 0. `discount: 0` is a full-price
///   play. Applicable reductions are subtracted when an amount exists (§16-10).
/// * [`Payment::Specified`] — the effect NAMES the amount: BT17-074's "play … **for a play cost
///   of 2**" (**Q2840**: 2 is charged even for a Tamer whose own cost is 4). It used to be
///   spelled as a synthesized `discount = printed - 2`, whose `printed.unwrap_or(2)` defaulted a
///   MISSING printed cost to the very number it wanted to charge — right only because 2 == 2.
/// * [`Payment::WithoutPaying`] — §16-26 / "without paying the cost". **Q779** (ST13-08) and
///   **Q1755** (BT8-071) are explicit that this is not "the cost becomes 0" but "the payment step
///   is skipped", which is why a "players can't reduce play costs" lock does not stop it — and
///   the play still opens `WouldBePlayed` (§7-1-2-2). Costs of those effects can be processed
///   even when their reduction cannot apply (§15-7-5).
///
/// Ruling 57 invariant B: a card with NO play cost is a separate matter again. It is NOT illegal
/// to play (§1-4-4-5 lets a Token be played with no play cost in its card information) and it is
/// NOT priced at 0 — under [`Payment::PrintedCost`] there is simply no amount to pay or reduce.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Payment<LiveDiscount = NoLiveDiscount> {
    /// Pay the card's own play/use/digivolution cost minus `discount`, floored at 0 (§7-1-3).
    PrintedCost { discount: i32 },
    /// Evaluate this reduction on the payment board, after immediate effects.
    PrintedCostLive { discount: LiveDiscount },
    /// Pay exactly this much, whatever the card prints (Q2840).
    Specified(i32),
    /// Skip the payment step entirely (§16-26 / "without paying the cost", Q779 / Q1755).
    WithoutPaying,
}

/// Play and Option payments cannot carry a digivolution-only computation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum NoLiveDiscount {}

pub type DigivolvePayment = DigivolvePaymentData<crate::RuntimeIdentities>;
pub type DigivolvePaymentData<I> = Payment<LiveDigivolveDiscountData<I>>;

/// A payment computation cannot ask questions, mutate the board, or retain a snapshot.
pub struct DigivolveDiscountCtx<'a> {
    pub game: CardBoard<'a>,
    pub registry: CardReader<'a>,
    pub controller: Pid,
    pub source: Option<InstanceRef>,
    pub target: InstanceRef,
}

/// Executable operations are rebuilt on replay; only their diagnostic form is serialized.
#[derive(Clone, Debug, Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub struct LiveDigivolveDiscountData<I: crate::IdentityFamily> {
    controller: Pid,
    source: Option<I::Instance>,
    #[serde(skip_serializing)]
    read: fn(&DigivolveDiscountCtx<'_>) -> u32,
}

pub type LiveDigivolveDiscount = LiveDigivolveDiscountData<crate::RuntimeIdentities>;

impl LiveDigivolveDiscount {
    pub(in crate::internals) fn new(
        ctx: &Ctx<'_>,
        read: fn(&DigivolveDiscountCtx<'_>) -> u32,
    ) -> Self {
        Self {
            controller: ctx.controller,
            source: ctx.runtime_actor(),
            read,
        }
    }
}

impl DigivolvePayment {
    pub(in crate::internals) fn resolve(
        self,
        board: Board<'_>,
        registry: &Registry,
        target: Iid,
        reduction_locked: bool,
    ) -> Payment {
        match self {
            Self::PrintedCost { discount } => Payment::PrintedCost { discount },
            Self::Specified(amount) => Payment::Specified(amount),
            Self::WithoutPaying => Payment::WithoutPaying,
            Self::PrintedCostLive { discount } => {
                let amount = if reduction_locked {
                    0
                } else {
                    let game = CardBoard::from_runtime(board.for_viewer(discount.controller));
                    (discount.read)(&DigivolveDiscountCtx {
                        game,
                        registry: registry.read_registry(),
                        controller: discount.controller,
                        source: discount.source.map(|iid| game.expose(iid)),
                        target: game.expose(target),
                    })
                };
                Payment::PrintedCost {
                    discount: i32::try_from(amount).unwrap_or(i32::MAX),
                }
            }
        }
    }
}

/// Which digivolution requirements an effect-driven digivolution has to meet — the axis
/// [`Payment`] is NOT. **Q1740** (BT8-059 Kokuwamon): a lock on ignoring the digivolution
/// requirements does not stop a digivolution without paying the cost, "Digivolving without paying
/// the cost isn't the same as ignoring the digivolution requirements."
///
/// No `Copy`: [`SourceAs`] carries a colour list. The variants are cheap to clone and are read
/// through a borrow inside the executor.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct RequirementMode(RequirementRule);

impl RequirementMode {
    pub(in crate::internals) const RESPECT: Self = Self(RequirementRule::Respect);
    pub(in crate::internals) const IGNORE_ALL: Self = Self(RequirementRule::IgnoreAll);
    pub(in crate::internals) const IGNORE_LEVEL: Self = Self(RequirementRule::IgnoreLevel);
    pub(in crate::internals) const fn source_treated_as(source: SourceAs) -> Self {
        Self(RequirementRule::SourceTreatedAs(source))
    }
    pub(in crate::internals) fn rule(&self) -> &RequirementRule {
        &self.0
    }
    pub(in crate::internals) fn waiver(&self) -> &'static str {
        match self.0 {
            RequirementRule::Respect => "Respect",
            RequirementRule::IgnoreAll => "IgnoreAll",
            RequirementRule::IgnoreLevel => "IgnoreLevel",
            RequirementRule::SourceTreatedAs(_) => "SourceTreatedAs",
        }
    }
    #[cfg(test)]
    pub fn test_respect() -> Self {
        Self::RESPECT
    }
    #[cfg(test)]
    pub fn test_ignore_all() -> Self {
        Self::IGNORE_ALL
    }
    #[cfg(test)]
    pub fn test_ignore_level() -> Self {
        Self::IGNORE_LEVEL
    }
    #[cfg(test)]
    pub fn test_source_treated_as(source: SourceAs) -> Self {
        Self::source_treated_as(source)
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(in crate::internals) enum RequirementRule {
    /// The face prints no waiver, so §8-1-2-1 applies unchanged: a line has to accept the source.
    Respect,
    /// 「進化条件を無視して」 §8-1-2-2 — "digivolves regardless of requirements". No line is asked
    /// whether it holds, so a card with no printed line at all still digivolves and the price comes
    /// from the [`Payment`] the face names.
    IgnoreAll,
    /// 「Lv.を無視して」 — the LEVEL clause of a requirement line counts as met. Colour, name,
    /// ＜Save＞ text, in-its-text token, traits, source play cost and the "w/[X] in digivolution
    /// cards" stack condition all still have to hold, and several satisfied lines are still the
    /// player's choice (§8-1-2-1).
    IgnoreLevel,
    /// 「〜を〈色〉のLv.Nのデジモンとして扱い…進化」 — for THIS digivolution's requirement check
    /// only, the line matcher reads card type, colours and level from [`SourceAs`] and everything
    /// else (name, traits, text, play cost, digivolution cards) from the real source. The card on
    /// the field is not modified.
    SourceTreatedAs(SourceAs),
}

/// The three facts a 「として扱い」 sentence replaces on the source for one digivolution. Three
/// fields because all five printings that use it replace exactly these three ("このテイマーを赤の
/// Lv.5のデジモンとして扱い"); a face that replaced a fourth would need a fourth field rather than
/// a reinterpretation of these.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct SourceAs {
    pub card_type: CardType,
    pub colors: &'static [Color],
    pub level: u8,
}

/// Which digivolution lines an effect-driven digivolution may use. Named and never defaulted: the
/// two readings differ on a real board, and "whether an effect digivolution may borrow a line
/// another effect granted" has no official ruling yet (`docs/rules-questions.md`), so each site
/// states the scope it has always queried instead of inheriting a house answer.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum LineScope {
    /// The target card's own printed requirement lines plus its `[Special Digivolution Condition]`
    /// lines — what `Ctx::digivolve_line_accepts` and `Ctx::digivolve_line_cost` ask.
    PrintedRequirements,
    /// Every line the player's own Digivolve action could use: the above, plus the spirit
    /// treat-the-Tamer-as-Lv.3 line, plus lines another card's effect grants, plus the in-hand
    /// card's own effect-box line.
    StandardActionRoutes,
}

/// Only for the `#[serde(default)]` fields that REPLACED a `discount: Option<i32>` whose absent
/// value meant "the original free behaviour" — never a meaningful default for a new call site.
impl<D> Default for Payment<D> {
    fn default() -> Self {
        Payment::WithoutPaying
    }
}

impl<D> Payment<D> {
    /// The ordinary full-price payment — `PrintedCost { discount: 0 }`.
    pub const FULL: Self = Payment::PrintedCost { discount: 0 };

    /// The bridge for the callers that still carry the old "`None` = free, `Some(n)` = reduced by
    /// n" shape in a local (never in an [`Op`] field again).
    pub fn from_optional_discount(d: Option<i32>) -> Self {
        match d {
            Some(discount) => Payment::PrintedCost { discount },
            None => Payment::WithoutPaying,
        }
    }

    /// Whether this mode requests payment — false only for [`Payment::WithoutPaying`].
    /// An absent printed amount can still make `amount` None. This does not control Would.
    pub fn pays(self) -> bool {
        !matches!(self, Payment::WithoutPaying)
    }
}

impl Payment {
    /// An absent reduction leaves the payment policy to the calling effect.
    pub fn printed_cost_reduced_by(discount: CardNumber<i32>) -> Option<Self> {
        discount
            .raw()
            .map(|discount| Self::PrintedCost { discount })
    }

    /// The amount to pay given the card's OWN cost, or `None` when nothing is paid.
    ///
    /// `own` is itself an `Option` because ruling 57 invariant A forbids inventing one: a card
    /// with no play cost has no amount to reduce or to hand over, so [`Payment::PrintedCost`]
    /// yields `None` — the play still happens (invariant B), it just pays nothing. A
    /// [`Payment::Specified`] amount does not consult `own` at all, which is the whole point of
    /// it being its own variant.
    pub fn amount(self, own: Option<i32>, reduction: i32) -> Option<i32> {
        match self {
            Payment::PrintedCost { discount } => Some((own? - discount - reduction).max(0)),
            Payment::Specified(n) => Some((n - reduction).max(0)),
            Payment::WithoutPaying => None,
        }
    }
}

/// How many link cards [`Op::TrashLinks`] takes off its host. Two spellings because they are
/// two rules, not two numbers: `Exact(n)` is a cost-shaped amount that must be met in full
/// (§15-7-3 — fewer than `n` present means nothing is trashed), `All` empties the pile
/// whatever its size and is met when the pile is empty afterwards. A sentinel ("99 means
/// all") would have hidden the second rule inside the first one's arithmetic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkTrashAmount {
    Exact(u8),
    All,
}

/// How many digivolution cards a trash DECLARES, and what "complete" means for that printing —
/// the §15-7-2 / §15-7-3 question a "by trashing …" cost is judged on, carried by the op so the
/// one gate every cost pays through (`Applied::cost_paid`) needs no per-card predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Declared {
    /// "by trashing N" / ＜Digi-Burst N＞: complete only when all N went (Q2006, Q3938, Q5142 —
    /// a short payment buys nothing).
    Fixed(u8),
    /// Ordinary up-to processing: a nonzero actual count is complete. A typed By payment
    /// fixes the selected quantity with `Fixed` before processing (§15-7-3).
    UpTo(u8),
    /// "N or more": the player declared `declared` (≥ `min`, guarded cards counted — Q1923
    /// declares 8 over one that cannot go); complete when at least `min` really went (Q3347).
    AtLeast { min: u8, declared: u8 },
    /// "all of them": no number is printed, so nothing can be short — complete when the pile it
    /// reaches for is empty afterwards. Distinct from `Fixed(u8::MAX)`, which asks for 255 and
    /// reads as short whenever fewer were there.
    All,
}

impl Declared {
    /// The number the player declared — the positions a positional window reaches for, the
    /// picks a chosen trash asks for.
    pub fn declared(self) -> u8 {
        match self {
            Declared::Fixed(n) | Declared::UpTo(n) => n,
            Declared::AtLeast { declared, .. } => declared,
            Declared::All => u8::MAX,
        }
    }

    /// Whether `removed` cards really going satisfies this declaration. `remaining` is what the
    /// pile still holds — only `All` reads it.
    pub fn complete_with(self, removed: usize, remaining: usize) -> bool {
        match self {
            // §16-14: a fixed 0 is not a payment, so it never reads as complete and never
            // broadcasts.
            Declared::Fixed(n) => n > 0 && removed == n as usize,
            Declared::UpTo(_) => removed >= 1,
            Declared::AtLeast { min, .. } => removed >= min as usize,
            Declared::All => remaining == 0,
        }
    }

    /// [`Self::complete_with`] where the caller has no pile to count. `All` is unreachable at
    /// such a site: only the digivolution-card trash ops carry it, and those pass the remainder.
    pub fn complete(self, removed: usize) -> bool {
        self.complete_with(removed, 0)
    }
}

/// Receipt for one publicly revealed card held outside selectable zones.
/// Only the engine can issue this receipt; routing also validates that its source is still held.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub struct RevealedCardReceiptData<I: crate::IdentityFamily>(pub(in crate::internals) I::Reveal);

pub type RevealedCardReceipt = RevealedCardReceiptData<crate::RuntimeIdentities>;

pub type RevealedHandCardData<I> = RevealedCardReceiptData<I>;
pub type RevealedHandCard = RevealedCardReceipt;

/// The physical top Digi-Egg seen by its owner after acknowledging an inspection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(bound(serialize = "I::Card: serde::Serialize"))]
pub struct InspectedEgg<I: crate::IdentityFamily> {
    pub(in crate::internals) owner: Pid,
    pub(in crate::internals) reference: I::Card,
}

impl InspectedEgg<crate::RuntimeIdentities> {
    pub(in crate::internals) fn current_top<'a>(
        &self,
        game: &'a Game,
        owner: Pid,
    ) -> Option<&'a crate::CardInstance> {
        if self.owner != owner {
            return None;
        }
        game.player(owner)?
            .egg_deck
            .last()
            .filter(|card| card.identity == self.reference)
    }
}

impl<I: crate::IdentityFamily> InspectedEgg<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<InspectedEgg<J>, M::Error> {
        Ok(InspectedEgg {
            owner: self.owner,
            reference: mapper.card(self.reference)?,
        })
    }
}

impl RevealedCardReceipt {
    pub(in crate::internals) fn new(handle: usize) -> Self {
        Self(handle)
    }
}

/// The exact off-field card whose Security effect is resolving.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(bound(serialize = "I::Card: serde::Serialize"))]
pub struct SecurityEffectCard<I: crate::IdentityFamily> {
    pub(in crate::internals) owner: Pid,
    pub(in crate::internals) reference: I::Card,
}

impl SecurityEffectCard<crate::RuntimeIdentities> {
    pub(in crate::internals) fn position(&self, game: &Game, controller: Pid) -> Option<usize> {
        if self.owner != controller {
            return None;
        }
        game.player(self.owner)?
            .security
            .iter()
            .position(|slot| slot.card.identity == self.reference)
    }
}

impl<I: crate::IdentityFamily> SecurityEffectCard<I> {
    fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<SecurityEffectCard<J>, M::Error> {
        Ok(SecurityEffectCard {
            owner: self.owner,
            reference: mapper.card(self.reference)?,
        })
    }
}

/// One homogeneous rules operation, with all targets chosen before it starts.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum PlaySourceData<I: crate::IdentityFamily> {
    Selected {
        card: SelectedBudgetCardData<I>,
    },
    Zone {
        player: Pid,
        zone: Zone,
        index: usize,
    },
    Under {
        card: SelectedUnderCardData<I>,
    },
    Revealed {
        batch: RevealBatchData<I>,
        offset: DeckOffset,
    },
}

pub type PlaySource = PlaySourceData<crate::RuntimeIdentities>;

/// An ordered hand/trash slot returned to the deck.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeckReturnSource {
    Hand(usize),
    /// A printed name/trait requirement makes this identity public (§3-1-3-7).
    RevealedHand(usize),
    Trash(usize),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>, I::Reveal: serde::Deserialize<'de>, I::Attack: serde::Deserialize<'de>"
))]
pub enum PlayStageSourceData<I: crate::IdentityFamily> {
    Battle(I::Instance),
    Trash(usize),
}

pub type PlayStageSource = PlayStageSourceData<crate::RuntimeIdentities>;

/// Destination of cards peeled from a stack while leaving its last card in play.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum StackTopDestination {
    Hand,
    Deck { top: bool },
    Security { top: bool },
}

/// A selected card and its position in a simultaneous under-card placement.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum UnderCardPlacementData<I: crate::IdentityFamily> {
    Under {
        card: SelectedUnderCardData<I>,
        bottom: bool,
    },
    Link {
        source: I::Instance,
        index: usize,
    },
    Field {
        iid: I::Instance,
    },
    EggDeckTop {
        player: Pid,
    },
    Hand {
        index: usize,
        bottom: bool,
    },
    Trash {
        player: Pid,
        index: usize,
        bottom: bool,
    },
}

pub type UnderCardPlacement = UnderCardPlacementData<crate::RuntimeIdentities>;

// Runtime wire can restore selected lifetimes; card-program handles cannot be deserialized.
#[derive(Deserialize)]
#[serde(remote = "UnderCardPlacement")]
enum UnderCardPlacementWire {
    Under {
        #[serde(deserialize_with = "SelectedUnderCard::deserialize_runtime")]
        card: SelectedUnderCard,
        bottom: bool,
    },
    Link {
        source: Iid,
        index: usize,
    },
    Field {
        iid: Iid,
    },
    EggDeckTop {
        player: Pid,
    },
    Hand {
        index: usize,
        bottom: bool,
    },
    Trash {
        player: Pid,
        index: usize,
        bottom: bool,
    },
}

impl<'de> Deserialize<'de> for UnderCardPlacement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        UnderCardPlacementWire::deserialize(deserializer)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum DigivolutionTrashData<I: crate::IdentityFamily> {
    Bottom {
        targets: Vec<I::Instance>,
        count: Declared,
    },
    Top {
        targets: Vec<I::Instance>,
        count: u8,
    },
    Chosen {
        cards: Vec<SelectedUnderCardData<I>>,
        count: Option<Declared>,
    },
}

pub type DigivolutionTrash = DigivolutionTrashData<crate::RuntimeIdentities>;

/// A card effect either chooses physical sources or names a rule-defined set.
#[derive(Clone, Debug, Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum UnderCardSetData<I: crate::IdentityFamily> {
    Chosen(Vec<SelectedUnderCardData<I>>),
    All,
    Bottom(u8),
    AllOfType(CardType),
}

pub type UnderCardSet = UnderCardSetData<crate::RuntimeIdentities>;

impl UnderCardSet {
    pub(in crate::internals) fn positions(
        &self,
        game: &Game,
        registry: &Registry,
        host: Iid,
    ) -> Vec<usize> {
        if let Self::Chosen(cards) = self {
            return cards
                .iter()
                .filter(|card| card.host == host)
                .filter_map(|card| card.resolve(game))
                .collect();
        }
        let Some((owner, zone, index)) = crate::state::find_field_instance(game, host) else {
            return Vec::new();
        };
        let player = &game.players[owner];
        let inst = match zone {
            crate::state::FieldZone::Battle => player.battle.get(index),
            crate::state::FieldZone::Breeding => player.breeding.get(index),
        };
        let Some(inst) = inst else {
            return Vec::new();
        };
        match self {
            Self::All => (0..inst.under_len()).collect(),
            Self::Bottom(count) => (0..inst.under_len().min(usize::from(*count))).collect(),
            Self::AllOfType(kind) => inst
                .stack
                .iter()
                .take(inst.under_len())
                .enumerate()
                .filter(|(_, slot)| {
                    slot.face_up()
                        .and_then(|id| registry.get(id))
                        .is_some_and(|card| card.card_type == *kind)
                })
                .map(|(position, _)| position)
                .collect(),
            Self::Chosen(_) => Vec::new(),
        }
    }
}

/// Placement order is top-to-bottom, independent of source removal order.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlacementOrder {
    Choose,
    Selected,
}

/// Sources supported by a simultaneous effect link; field departures use their own window.
#[derive(Clone, Debug, Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum LinkPlacementData<I: crate::IdentityFamily> {
    Hand {
        host: I::Instance,
        index: usize,
    },
    Trash {
        host: I::Instance,
        index: usize,
    },
    Digivolution {
        host: I::Instance,
        card: SelectedUnderCardData<I>,
    },
}

pub type LinkPlacement = LinkPlacementData<crate::RuntimeIdentities>;

#[derive(Clone, Debug, Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum SimultaneousData<I: crate::IdentityFamily> {
    PlaceDigivolutionCardsOnSecurity {
        order: PlacementOrder,
        host: I::Instance,
        cards: Vec<SelectedUnderCardData<I>>,
        bottom: bool,
    },
    StagePlayCardsUnder {
        order: PlacementOrder,
        player: Pid,
        cards: Vec<PlayStageSourceData<I>>,
    },
    SkipNextUnsuspend {
        targets: Vec<I::Instance>,
    },
    Restrict {
        targets: Vec<I::Instance>,
        restriction: Restriction,
        duration: DurationData<I>,
    },
    MoveStackTops {
        targets: Vec<I::Instance>,
        count: u8,
        destination: StackTopDestination,
    },
    ReturnCardsToDeckTop {
        order: PlacementOrder,
        player: Pid,
        cards: Vec<DeckReturnSource>,
    },
    /// One trash-return batch, ordered by actual destination before any card moves.
    ReturnTrashToDeck {
        order: PlacementOrder,
        selections: Vec<(Pid, Vec<usize>)>,
        bottom: bool,
    },
    TrashHands {
        selections: Vec<(Pid, Vec<usize>)>,
    },
    ModifyDp {
        targets: Vec<I::Instance>,
        delta: i32,
        duration: DurationData<I>,
    },
    LinkWithoutPaying {
        placements: Vec<LinkPlacementData<I>>,
    },
    TrashSecurity {
        targets: Vec<(Pid, u8)>,
    },
    TrashOptions {
        targets: Vec<I::Instance>,
    },
    TrashDigivolution(DigivolutionTrashData<I>),
    PlaceCardsUnder {
        order: PlacementOrder,
        host: I::Instance,
        cards: Vec<UnderCardPlacementData<I>>,
    },
    PlayWithoutPaying {
        sources: Vec<PlaySourceData<I>>,
        trigger_on_play: bool,
        enters_suspended: bool,
        then_grant: Option<(Kw, DurationData<I>)>,
    },
    DeDigivolve {
        targets: Vec<I::Instance>,
        max: u8,
    },
    Delete {
        targets: Vec<I::Instance>,
    },
    Suspend {
        targets: Vec<I::Instance>,
    },
    Unsuspend {
        targets: Vec<I::Instance>,
    },
    ReturnToHand {
        targets: Vec<I::Instance>,
    },
    FieldToSecurity {
        targets: Vec<I::Instance>,
        top: bool,
        face_up: bool,
    },
    PlaceUnder {
        targets: Vec<I::Instance>,
        host: I::Instance,
    },
    ReturnToDeck {
        targets: Vec<I::Instance>,
        top: bool,
    },
}

pub type Simultaneous = SimultaneousData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> SimultaneousData<I> {
    /// Preserve an empty effect when no targets were chosen.
    pub fn into_ops(self) -> Vec<OpData<I>> {
        let empty = match &self {
            Self::PlaceDigivolutionCardsOnSecurity { cards, .. } => cards.is_empty(),
            Self::StagePlayCardsUnder { cards, .. } => cards.is_empty(),
            Self::ReturnCardsToDeckTop { cards, .. } => cards.is_empty(),
            Self::ReturnTrashToDeck { selections, .. } | Self::TrashHands { selections } => {
                selections.is_empty()
            }
            Self::LinkWithoutPaying { placements } => placements.is_empty(),
            Self::TrashDigivolution(trash) => match trash {
                DigivolutionTrashData::<I>::Bottom { targets, .. }
                | DigivolutionTrashData::<I>::Top { targets, .. } => targets.is_empty(),
                DigivolutionTrashData::<I>::Chosen { cards, .. } => cards.is_empty(),
            },
            Self::PlaceCardsUnder { cards, .. } => cards.is_empty(),
            Self::PlayWithoutPaying { sources, .. } => sources.is_empty(),
            Self::TrashSecurity { targets } => targets.is_empty(),
            Self::SkipNextUnsuspend { targets }
            | Self::Restrict { targets, .. }
            | Self::ModifyDp { targets, .. }
            | Self::TrashOptions { targets }
            | Self::DeDigivolve { targets, .. }
            | Self::MoveStackTops { targets, .. }
            | Self::Delete { targets }
            | Self::Suspend { targets }
            | Self::Unsuspend { targets }
            | Self::FieldToSecurity { targets, .. }
            | Self::PlaceUnder { targets, .. }
            | Self::ReturnToHand { targets }
            | Self::ReturnToDeck { targets, .. } => targets.is_empty(),
        };
        if empty {
            Vec::new()
        } else {
            vec![OpData::<I>::Simultaneous(self)]
        }
    }
}

/// The destination of the cards left after the current reveal choice.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum RevealRemainder {
    DeckBottom,
    DeckTop,
    Trash,
    Hand,
}

/// A selected route within one still-held public batch.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>, I::Reveal: serde::Deserialize<'de>, I::Attack: serde::Deserialize<'de>"
))]
pub enum RevealRouteData<I: crate::IdentityFamily> {
    Hand(Vec<DeckOffset>),
    Trash(Vec<DeckOffset>),
    Security(Vec<DeckOffset>),
    Under {
        host: I::Instance,
        offsets: Vec<DeckOffset>,
        face_down: bool,
        tamer_only: bool,
    },
}

pub type RevealRoute = RevealRouteData<crate::RuntimeIdentities>;

/// Live instructions are produced by card execution; replay stores actions and answers.
/// Serialization is only for diagnostics, never an executable input format.
#[derive(Clone, Debug, Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum OpData<I: crate::IdentityFamily> {
    /// Route held slots, then finish this batch. Each physical slot is consumed at most once.
    RouteRevealed {
        batch: RevealBatchData<I>,
        routes: Vec<RevealRouteData<I>>,
        rest: RevealRemainder,
    },
    Simultaneous(SimultaneousData<I>),
    /// Publicly reveal and hold one hand card, reporting its actual receipt.
    BeginHandReveal {
        player: Pid,
        index: usize,
    },
    /// Publicly hold only the current top Security card, without reducing its source count.
    BeginSecurityReveal {
        player: Pid,
    },
    /// Return this still-held public Security card to its owner's top, face down.
    ReturnRevealedSecurity {
        card: RevealedCardReceiptData<I>,
    },
    /// Place the held card face down on top of security; any unplaced card is trashed by rule.
    PlaceRevealedHandOnSecurity {
        card: RevealedCardReceiptData<I>,
    },
    /// Reveal now, leaving public cards in an owned batch for a Then continuation.
    BeginReveal {
        player: Pid,
        n: u8,
    },
    /// Privately inspect the controller's security, retaining its count but not zone references.
    InspectSecurity {
        player: Pid,
    },
    /// Publicly disclose and add one held Security card, leaving the rest private until finish.
    AddInspectedSecurityToHand {
        batch: RevealBatchData<I>,
        index: usize,
    },
    /// Restore the inspected remainder and shuffle, including after a declined or failed step.
    FinishSecurityInspection {
        batch: RevealBatchData<I>,
    },
    /// Digivolve from a held security slot, with the original conditions and this payment only.
    DigivolveInspectedSecurity {
        batch: RevealBatchData<I>,
        index: usize,
        target: I::Instance,
        payment: DigivolvePaymentData<I>,
    },
    /// Play a selected privately inspected Security card without paying, retaining the rest until finish.
    PlayInspectedSecurity {
        batch: RevealBatchData<I>,
        index: usize,
        trigger_on_play: bool,
        enters_suspended: bool,
    },
    /// Return remaining slots after preceding processing. Named offsets go to the top; others bottom.
    ReturnRevealed {
        batch: RevealBatchData<I>,
        to_top_offsets: Vec<DeckOffset>,
    },
    /// Return an entire remaining batch in the destination orders already chosen by the player.
    ReturnRevealedOrdered {
        batch: RevealBatchData<I>,
        to_top_offsets: Vec<DeckOffset>,
        to_bottom_offsets: Vec<DeckOffset>,
    },
    /// Trash the still-held slots, without pretending they were trashed from the deck.
    TrashRevealed {
        batch: RevealBatchData<I>,
    },
    /// Add selected public slots to hand; the caller processes the remaining slots afterwards.
    AddRevealedToHand {
        batch: RevealBatchData<I>,
        offsets: Vec<DeckOffset>,
    },
    /// Trash selected public slots, retaining all other slots for the same continuation.
    TrashSelectedRevealed {
        batch: RevealBatchData<I>,
        offsets: Vec<DeckOffset>,
    },
    /// Place selected public slots directly under their owner's host, without another-zone waypoint.
    PlaceRevealedUnder {
        batch: RevealBatchData<I>,
        offsets: Vec<DeckOffset>,
        host: I::Instance,
        below_top: bool,
    },
    /// Place selected public slots face down on security, reporting only actual placements.
    PlaceRevealedOnSecurity {
        batch: RevealBatchData<I>,
        offsets: Vec<DeckOffset>,
    },
    /// Play a held Digimon or Tamer without paying. Its Would window runs before consuming the slot.
    /// The caller routes the other public cards after this operation completes.
    PlayRevealedCard {
        batch: RevealBatchData<I>,
        offset: DeckOffset,
        trigger_on_play: bool,
        enters_suspended: bool,
    },
    /// Play a public held card using this payment, consuming its slot only after Would and payment succeed.
    PlayRevealedCardWithPayment {
        batch: RevealBatchData<I>,
        offset: DeckOffset,
        payment: Payment,
        trigger_on_play: bool,
        enters_suspended: bool,
    },
    /// Digivolve from one still-held public slot. The caller routes the remainder afterwards.
    DigivolveRevealed {
        batch: RevealBatchData<I>,
        offset: DeckOffset,
        target: I::Instance,
    },

    Draw {
        player: Pid,
        n: u8,
    },
    GainMemory {
        player: Pid,
        delta: i32,
    },
    /// A2 (ST15-14 Tai Kamiya): absolutely SET `player`'s memory to `value` ("set it to 3") —
    /// not a delta. The internal `game.memory` is p0-signed (`+` = p0's side), so this lands at
    /// `value` on `player`'s side. Distinct from [`Op::GainMemory`] (relative). Emits
    /// `ClientEvent::MemoryChanged` only when the marker actually moved.
    SetMemory {
        player: Pid,
        value: i32,
    },
    Delete {
        iid: I::Instance,
    },
    /// Delete with one requested attribute, sampled after immediate reactions.
    DeleteWithFacts {
        iid: I::Instance,
        read: DeletedFactKind,
    },
    Suspend {
        iid: I::Instance,
    },
    /// Pay Digisorption, consuming a chosen permission when the target is an opponent.
    SuspendForDigisorption {
        iid: I::Instance,
    },
    /// §4-13: rotate `iid` upright (active). No-op if it's not in a battle area.
    Unsuspend {
        iid: I::Instance,
    },
    /// F §6-2-1: mark `iid` so it does NOT unsuspend during its owner's next unsuspend phase
    /// (the marker is consumed there). Pushes a one-shot `BuffKind::SkipUnsuspend`. ST9-11.
    SkipNextUnsuspend {
        iid: I::Instance,
    },
    /// Mark one instance for its owner's next unsuspend phase, while its live DP is at most the cap.
    /// A whole-field condition uses SetNextUnsuspendPhaseLock to include later arrivals.
    SkipNextUnsuspendIfDpAtMost {
        iid: I::Instance,
        max_dp: i32,
    },
    /// BT12-106 Q2242: every battle-area card of `player` skips only that player's next
    /// unsuspend phase, including cards that enter after this effect resolves.
    SetNextUnsuspendPhaseLock {
        player: Pid,

        digimon_only: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_dp: Option<i32>,
    },
    /// A sourceless restriction for matching live field roles, including later arrivals.
    AddTimedFieldRestriction {
        controller: Pid,
        restriction: Restriction,
        side: AuraSide,
        #[serde(skip_serializing_if = "FieldRecipient::is_all")]
        recipient: FieldRecipient,
        duration: DurationData<I>,
    },
    /// V5 (ST18-14 Shoto Kazama): §11-2-7-2/3 switch the IN-FLIGHT attack's target. Valid only while
    /// a `[When Attacking]` reactor resolves; mutates `Game::current_attack.target` in place (the
    /// single source of truth shared with the engine's ＜Raid＞/block switches). `Sim::run_attack`
    /// then detects the change and announces it (`AttackDeclared` + `Event::TargetSwitched`). A no-op
    /// outside an attack.
    SwitchAttackTarget {
        target: AttackTargetData<I>,
    },
    /// M5 (BT5-111 Omnimon X Antibody box3): §11-2-7 / §11-6 "end the attack" (Q1388/89/90).
    /// Sets the IN-FLIGHT attack's `ended` flag ([`crate::AttackState::ended`]); `Sim::run_attack`
    /// then short-circuits to §11-6 end after the `[When Attacking]`/counter point — still emitting
    /// `Event::AttackEnded` + running `[End of Attack]`, but SKIPPING block/battle/security (the
    /// attack does not succeed). It does NOT target the attacker (a TIMING change, so it works vs an
    /// effect-immune attacker, Q1389). A no-op outside an attack (no `current_attack`). Returned by a
    /// `When::WhenOpponentAttacks` reactor (BT5-111 pays `Op::TrashChosenDigivolution { count: Fixed(2) }` first).
    EndTheAttack,
    /// Install an effect from THIS card onto another instance (the grant). The
    /// recipient stores a handle to the static effect; it is then scanned like a
    /// printed effect (no separate channel). (§15-13.)
    GrantEffect {
        targets: Vec<I::Instance>,
        source: CardId,
        effect_idx: usize,
        expires: DurationData<I>,
    },
    /// Trash the cards at `indices` (positions, from [`Ctx::pick_cards`]) of
    /// `player`'s hand. (§4-16.)
    TrashFromHand {
        player: Pid,
        indices: Vec<usize>,
    },
    /// §15-12: add a temporary DP modifier (`delta` may be negative) to `iid` for
    /// `duration`. Recomputed into effective DP; a §17 rule check then deletes the
    /// Digimon if this brought it to 0 DP.
    ModifyDp {
        iid: I::Instance,
        delta: i32,
        duration: DurationData<I>,
    },
    /// N2 (BT16-060 Tankdramon, Q2647/Q2648): add a temporary PLAY-COST modifier (`delta`
    /// usually negative) to the battle-area instance `iid` for `duration` ("reduce the play costs of
    /// all of your opponent's Digimon by 1 for the turn"). The PRODUCER mirror of [`Op::ModifyDp`]:
    /// pushes a [`crate::BuffKind::PlayCost`] instance buff, surfacing as [`Modifier::PlayCost`] in
    /// the single `collect_modifiers` — so `effective_play_cost` (Q2647: floored at 0) and every
    /// `Filter::max_play_cost`/`min_play_cost`/`SumAxis::PrintedPlayCost` reader observe the new cost. Q2648
    /// (only battle-area Digimon) is intrinsic: a buff can only ride a field instance. "your /
    /// opponent's next turn" durations resolve against the EFFECT CONTROLLER, like [`Op::ModifyDp`].
    /// No-op for an out-of-range / non-field `iid`.
    ModifyPlayCost {
        iid: I::Instance,
        delta: i32,
        duration: DurationData<I>,
    },
    /// §15-13 / §16: grant a keyword (e.g. `<Blocker>`) to each of `targets` for
    /// `duration` ("1 of your Digimon gains `<Blocker>` until end of turn").
    GrantKeyword {
        targets: Vec<I::Instance>,
        keyword: Kw,
        duration: DurationData<I>,
    },
    /// M1 (BT8-040 Betsumon): grant each of `targets` the "also treated as [colour]"
    /// property for `duration` ("treat this Digimon as also having the colours of the trashed card
    /// for the turn"). Each colour becomes a `BuffKind::AddColor` instance buff, surfacing as
    /// `Modifier::AddColor` in `collect_modifiers` (consumed by the single-source
    /// `effective_colors`). Mirror of [`Op::GrantKeyword`]; "your/opponent's next turn" durations
    /// resolve against the EFFECT CONTROLLER. No-op for an unknown iid.
    AddColor {
        targets: Vec<I::Instance>,
        colors: Vec<Color>,
        duration: DurationData<I>,
    },
    /// Return the field instance `iid` to its owner's hand (bounce). §4-7-8: the cards
    /// under the top (digivolution + link cards) are trashed at the same time.
    ReturnToHand {
        iid: I::Instance,
    },
    /// E: return the field instance `iid` to the **bottom of its owner's deck** (§4-7-8 like
    /// `ReturnToHand`, but the top card goes to the deck bottom instead of the hand). The
    /// cards under the top + link cards are trashed; a token leaves the game (§4-21). ST9-05.
    ///
    /// M8 (BT24-061): `top: true` routes the top card to the deck **TOP** instead
    /// ("return 1 … to the top of the deck") — the same §4-7-8 leave (immunity / would-leave
    /// prevention / observers / under-card trash all shared), only the insertion end differs.
    /// The destination-flag mirror of `ReturnTrashToDeck.bottom` / `ToSecurityFromTrash.face_up`.
    /// `#[serde(default)]` keeps every pre-field serialized op loadable (`false` = bottom).
    ReturnToDeckBottom {
        iid: I::Instance,

        top: bool,
    },
    /// `<Recovery +n>`: place the top `n` cards of `player`'s deck **face-down on top
    /// of their security stack** (§16-6).
    ToSecurityFromDeck {
        player: Pid,
        n: u8,
    },
    /// Trash the top `n` cards of `player`'s deck (deck-mill / "trash from the top").
    TrashTopDeck {
        player: Pid,
        n: u8,
    },
    /// Move the cards at `indices` (positions, from [`Ctx::pick_zone_cards`]) of
    /// `player`'s `zone` into their hand — the tutor result. (Searching the deck
    /// should shuffle afterwards; real RNG shuffle is deferred.)
    MoveToHand {
        player: Pid,
        zone: CardZone,
        indices: Vec<usize>,
    },
    /// §16-12 `<De-Digivolve max>` — ONE instance of the keyword. The effect's CONTROLLER
    /// **declares** a number from 1 up to `max` ("1枚～この効果で指定された枚数の中から、プレイヤーが
    /// 好きな枚数を宣言し"), and that many cards come off the TOP of `iid`'s stack (the most
    /// recent digivolutions), stopping once the top would be a level-3-or-lower card (can't
    /// reduce below Lv.3) or no digivolution cards remain.
    ///
    /// `max` is the printed **x**, i.e. the CEILING of the declaration — not "peel this
    /// many". There is no way to spell "peel `max` without asking": the handler always declares,
    /// and auto-resolves only when the range holds a single number (§16-12-3 makes 0 illegal, so
    /// `<De-Digivolve 1>` — and any stack that can legally give up only one card — is forced).
    /// Q5628: a card printing "`<De-Digivolve 1>` for each of your Digimon" issues N of THESE ops,
    /// never one `<De-Digivolve N>` — the instances are separate, each declares 1..1 (so nothing is
    /// asked), and a target that turns effect-immune part-way through stops the later ones.
    DeDigivolve {
        iid: I::Instance,
        max: u8,
    },
    /// A5 / ST1-14: add a temporary DP modifier to the cards currently in `player`'s
    /// **security stack** (the face-down Security Digimon). Unlike [`Op::ModifyDp`] these
    /// land on the stack (no `Iid`), recomputed in a §13-1-8-3 Security-Digimon battle.
    ModifySecurityDp {
        player: Pid,
        delta: i32,
        duration: DurationData<I>,
    },
    /// A4 / ST1-12 sec: while resolving a `[Security]` effect, play the **revealed
    /// security card itself** to its owner's field without paying its play cost (§7-1).
    /// A Digimon enters the battle area, a Tamer enters as a Tamer instance, an Option
    /// is used + trashed. Suppresses the §13-1-8-4 trash for that card.
    PlayThisSecurityCard,
    /// G-A (BT20-052 Oblivimon / BT20-055 Invisimon): play a SECURITY card to its owner's
    /// field for free, identified by its own `(player, index)` slot — UNLIKE
    /// [`Op::PlayThisSecurityCard`] (which is consumed only inside a live `[Security]`-check
    /// resolution that owns the revealed card), this works OUTSIDE a check. Used by the
    /// `{Security} [End of Opponent's Turn] Play this card` boxes: the card reads its own slot via
    /// [`crate::Ctx::security_slot`] (threaded by the EoOppT security sweep) and emits this op. The
    /// handler pops the card at `index` from `player`'s security and plays it through the shared
    /// `play_security_card_self` path (so the §13-1-8 lock checks / `[On Play]` broadcasts match a
    /// normal security play). No-op for an out-of-range player/index. The slot is read live at run
    /// time, so the index is valid when the op is applied (the EoOppT sweep applies it immediately).
    PlaySecurityCardSelf {
        player: Pid,
        index: usize,
    },
    /// O3 / ST7-06 sec: like [`Op::PlayThisSecurityCard`], but the revealed Digimon FIRST
    /// fights its §13-1-8-3 Security-Digimon battle (it is a Digimon), and only **at the end
    /// of that battle** is it played to the field for free ("[Security] At the end of the
    /// battle, play this card without paying its memory cost"). So it can delete the checker
    /// in the security battle (§14-2-3 it is itself never deleted) *and then* enter, firing
    /// its `[On Play]`. Suppresses the §13-1-8-4 trash. Distinct from `PlayThisSecurityCard`
    /// (which plays immediately, skipping the security battle).
    PlayThisSecurityCardEndOfBattle,
    /// BT23-025 sec: the rider on [`Op::PlayThisSecurityCardEndOfBattle`] — "At turn
    /// end, delete this Digimon", meaning the instance THAT deferred play creates. The play
    /// happens after the §13-1-8-3 battle, outside this effect's resolution, so there is no
    /// continuation in which the card could read the new iid; naming it as `game.next_iid` was a
    /// forecast, and a play lock (which routes the card to the trash instead, Q1774) handed that
    /// number to the next card that really entered. Emitted in the same `[Security]` batch as the
    /// play marker, which it upgrades; on its own — or when the play was blocked — it does nothing.
    DeleteThisSecurityCardAtEndOfTurn,
    /// ST3-13/14 sec: while resolving a `[Security]` effect, **add the revealed security
    /// card itself to its owner's hand** instead of trashing it ("add this card to its
    /// owner's hand"). Suppresses the §13-1-8-4 trash for that card. Same "consume the
    /// revealed card" family as [`Op::PlayThisSecurityCard`], but the destination is hand.
    ReturnThisSecurityCard,
    /// B5 / `<Fortitude>` (§16-27) etc.: play the card at `index` of `player`'s `zone`
    /// to the field (by card type), optionally `free` (no play cost). The card leaves
    /// the source zone first (§7-1-2-3 "not in any area" while resolving). When
    /// `trigger_on_play` is false, a played Digimon/Tamer enters WITHOUT firing its
    /// `[On Play]` — for "play … from your trash. Any [On Play] effects … don't activate"
    /// (ST6-16 Nail Bone). Almost every caller passes `true` (normal play).
    PlayCardFromZone {
        player: Pid,
        zone: Zone,
        index: usize,
        /// How this play pays — see [`Payment`]. Replaced the `free: bool` +
        /// `discount: i32` pair, which could spell "skip payment" and "pay printed − N" but had no
        /// way to say "pay exactly N" (BT17-074 / Q2840 had to synthesize it as a discount off a
        /// printed cost it defaulted when missing).
        payment: Payment,
        trigger_on_play: bool,
        /// M8 (ST14-09 BeelStarmon): after the card enters the field, grant the freshly-played
        /// instance this keyword for the duration ("The Digimon played by this effect gains
        /// ＜Rush＞ for the turn"). Applied by the op handler — the only place that knows the new
        /// instance's `Iid`. `None` for an ordinary play.
        then_grant: Option<(Kw, DurationData<I>)>,
        /// N5 (BT2-047 Argomon): the played Digimon/Tamer enters the battle area
        /// SUSPENDED ("play 1 … Digimon card from your hand suspended"). `false` for every
        /// ordinary play (`#[serde(default)]` — never serialized in practice since an `Op`
        /// only lives inside an in-flight effect's run-return, but kept default-safe).
        enters_suspended: bool,
    },
    /// M2 §16-21 ＜Material Save N＞ / §4-4-2: ATOMICALLY move the digivolution
    /// under-cards at `stack_indices` of the about-to-be-deleted Digimon `from` to the BOTTOM
    /// under `tamer` (§4-4-2). The single primitive ＜Material Save＞ needs — it both REMOVES the
    /// chosen under-cards from `from`'s stack (mirroring [`Op::TrashDigivolutionAt`]'s discipline:
    /// only indices strictly below the active top, dedup, high→low removal) AND inserts them under
    /// `tamer`. Removing from `from` is load-bearing: the saved
    /// cards must be GONE from the dying stack before the deletion trashes the remainder (else they
    /// would be both saved AND trashed). Used from a `When::WouldBeDeletedSelf` self-reaction (and,
    /// From a `When::WouldLeaveSelf` observer for non-deletion leaves — BT19-010/013): both
    /// fire BEFORE the instance is removed, so `from` still exists. §4-4: a card under a Tamer is public, so each placement emits a
    /// NAMED `DigivolutionAdded`. No-op for an unknown `from`/`tamer`, a non-Tamer `tamer` top, or
    /// `from == tamer`.
    SaveDigivolutionCardsUnderTamer {
        order: PlacementOrder,
        from: I::Instance,
        tamer: I::Instance,
        cards: UnderCardSetData<I>,
    },
    /// N2 (ST22-07): place the cards at `hand_indices` of the Tamer's OWNER's **hand** under
    /// `tamer` — at the BOTTOM of any existing under-Tamer stack (§4-4-2). This
    /// removes the cards FROM THE HAND itself (descending index order, out-of-range
    /// skipped). §4-4: a card under a Tamer is public information, so each placement emits a
    /// NAMED `ClientEvent::DigivolutionAdded`. No-op for an unknown `tamer`.
    PlaceUnderTamerFromHand {
        tamer: I::Instance,
        hand_indices: Vec<usize>,
    },
    /// A1 (ST23): place the card at `hand_idx` of the Tamer's OWNER's hand **face down**
    /// under `tamer` (a face-down slot at the bottom of the Tamer's pile, §4-4-2: the newest
    /// card is the lowest). §4-7-9: the stored card has no card information; the HAND is a
    /// private zone, so the placement emits `ClientEvent::DigivolutionAdded` with
    /// `CardRef::hidden()` (count-only — naming it would leak the hand card to the
    /// opponent). Contrast [`Op::PlaceUnderTamerFromHand`], the FACE-UP (public, named)
    /// sibling. No-op for an unknown/non-Tamer `tamer` or an out-of-range `hand_idx`.
    PlaceUnderTamerFacedownFromHand {
        tamer: I::Instance,
        hand_idx: usize,
    },
    /// A1 (ST23): place the top card of the Tamer's controller's DECK face down under
    /// `tamer` (§4-4-2 bottom = `Vec` tail = newest). The deck top is private, so the emit
    /// is `DigivolutionAdded` with `CardRef::hidden()` (count-only), like the hand sibling.
    /// No-op for an unknown/non-Tamer `tamer` or an empty deck.
    PlaceUnderTamerFacedownFromDeckTop {
        tamer: I::Instance,
    },
    /// A1 (ST23): move the battle-area OPTION instance `iid`'s top card face down under
    /// `tamer` (§4-4-2 bottom). The whole `iid` instance leaves the battle area: its own
    /// under-cards + link cards are trashed (§4-7-8; §4-21 tokens leave the game). The
    /// source was a face-up BATTLE card — public — so the placement emits a NAMED
    /// `DigivolutionAdded` (mirroring [`Op::PlaceUnderAsDigivolution`], which likewise
    /// emits no `LeftField`: no `Zone` models "under a card", and the named
    /// `DigivolutionAdded` already conveys both the leave and the destination). §4-19-3/4:
    /// moving TO under a card is NOT an ＜Overflow＞ trigger for the moved top. Guards
    /// (each a no-op): `iid == tamer`, unknown iids, a non-Option `iid` top, a non-Tamer
    /// `tamer` top.
    MoveThisBattleCardUnderTamerFacedown {
        iid: I::Instance,
        tamer: I::Instance,
    },
    /// A2 (ST23): trash the BOTTOM face-down card stored under `tamer` — the lowest face-down
    /// slot of its pile (the newest, §4-4-2) — the "by trashing the bottom stored card" cost.
    /// Entering the public trash ends the §4-7-9 secrecy, so the emit is a NAMED
    /// `ClientEvent::StackTrashed { card: the Tamer, cards: [the card] }`. Routes through
    /// `trash_or_remove_stack` (§4-21 token routing; §4-19-1 ＜Overflow＞ — leaving from
    /// under a card IS a trigger) and then fires [`crate::Event::UnderTamerTrashed`]
    /// (pending, §15-8-3) — the ONLY emit site of that event. No-op for an unknown `tamer`
    /// or an empty store.
    TrashUnderTamerFacedownBottom {
        tamer: I::Instance,
    },
    /// "Trash N link cards from `iid`" / "trash all of its link cards" (§4-3-5). The amount is
    /// spelled, never inferred from what the host carries: a "by trashing N" cost is an
    /// optional processing condition, and §15-7-3 forbids performing it in part — so an
    /// `Exact(N)` the host cannot supply trashes NOTHING, rather than the fewer it has.
    ///
    /// D3 (the Q6370/Q4583 ruling family): `picked: true` = "trash 1 of its link
    /// cards" — the host's OWNER picks WHICH link cards are trashed when more than `amount`
    /// exist (BT25-066/073/085/101). `picked: false` keeps the legacy oldest-first trim;
    /// `#[serde(default)]` loads every pre-field serialized op as oldest-first.
    TrashLinks {
        iid: I::Instance,
        amount: LinkTrashAmount,

        picked: bool,
    },
    /// D3 (BT25-085): trash the link card at `index` of `iid`'s `links` — the
    /// exact-index sibling of [`Op::TrashLinks`] (mirroring [`Op::TrashDigivolutionAt`]'s
    /// discipline) for a cost whose CARD-side pick already chose the specific link card
    /// ("by trashing 1 **Option** card from … link cards" — a generic owner pick could pay
    /// with a non-qualifying link). Out-of-range / unknown `iid` = no-op.
    TrashLinkAt {
        iid: I::Instance,
        index: usize,
    },
    /// NEW-3 (EX11-027 Maquinamon [Link Effect]): "by placing 1 of its link cards as its
    /// bottom digivolution card" — MOVE 1 of `iid`'s link cards to the BOTTOM (index 0) of `iid`'s
    /// digivolution stack (below its top). §4-4-2/§8-1-2-7: this is NOT a digivolution (no
    /// `[When Digivolving]`), but Q5823 confirms it DOES fire "when digivolution cards are added"
    /// (the single `emit_under_placed_typed` choke). `picked: true` = the owner chooses WHICH link
    /// card when more than 1 exists (else oldest-first). Out-of-range / unknown `iid` / no links = no-op.
    PlaceSelectedLinkUnder {
        source: I::Instance,
        index: usize,
        host: I::Instance,
    },
    PlaceLinkCardUnder {
        iid: I::Instance,

        picked: bool,
    },
    /// Trash up to `count` digivolution cards from the BOTTOM of `iid`'s stack (the
    /// oldest cards, e.g. the Digi-Egg / base Lv.3) — the POSITIONAL trash, printed
    /// 「下からN枚」/「一番下」/「すべて」. The top card is never trashed (a Digimon keeps
    /// its current top); a token among them leaves the game (§4-21). Mirror of
    /// [`Op::DeDigivolve`], which trashes from the TOP.
    ///
    /// Positional means positional — the §4-3-2 window is FIXED at the bottom
    /// `count` positions and a -guarded card in it is skipped WITHOUT substitution
    /// (Q1922/Q1923). A printing that says 「選んで」("trash N **of** this Digimon's
    /// digivolution cards") is a different op, [`Op::TrashChosenDigivolution`] — this one
    /// cannot express it, and carries no ＜Digi-Burst＞ provenance because §16-14's reminder
    /// text is a 「選んで」 printing. `count` is what the player declared and how the printing
    /// judges it: "7 or more" (EX2-055, Q1923/Q3347) declares K bottom positions and is met when
    /// 7 really go.
    TrashBottomDigivolution {
        iid: I::Instance,
        count: Declared,
    },
    /// Trash `count` of `iid`'s digivolution cards CHOSEN BY THE PLAYER — the
    /// 「進化元を、**選んで**N枚破棄」 printing. Two card families print it: every §16-14
    /// ＜Digi-Burst x＞ payer (whose JA/zh reminder text spells out 「選んで」/「選擇並廢除」;
    /// the EN face drops the word) and the ten cards that print the same wording outside the
    /// keyword (BT10-070/076/077, BT11-081/087/088, BT12-111, EX10-055/056/058).
    ///
    /// With `selected: None`, ordinary effects and replacement responders choose from every
    /// source, including protected cards (§15-15-5). Cost declarations select payable slots
    /// beforehand (§15-7-4); the handler still checks actual payment after replacement.
    /// Face-down sources are masked from non-owners (§4-7-9/10). Q2005 gives a redirected
    /// trash its own selection, and Q2007 permits a replacement onto an empty pile.
    ///
    /// CHOOSER = the resolving effect's CONTROLLER (§15-10 / Q2005 — "the activating player").
    /// The host may be the opponent's Digimon ("trash any N digivolution cards of 1 of your
    /// opponent's Digimon"): the chooser stays the controller, and only the host's owner is
    /// shown the identity of a face-down card. A host holding nothing simply yields nothing
    /// (Q2007).
    TrashChosenDigivolution {
        iid: I::Instance,
        /// Typed ＜Digi-Burst＞ payment fixes the chosen quantity with [`Declared::Fixed`]
        /// (Q1569, §15-7-3), including a printed up-to maximum. The op's report is
        /// `complete` by that rule, and only a complete ＜Digi-Burst＞ broadcasts its activation
        /// (rulings 85 / 88).
        count: Declared,
        /// M4 (BT4-008/021/052/064/077): provenance — `true` when this trash is paid as a
        /// ＜Digi-Burst x＞ COST (§16-14). A ＜Digi-Burst＞-cost trash scans the just-trashed cards
        /// for an inherited `When::TrashedAsDigiBurstCost` reactor (e.g. Agumon "[Inherited] when
        /// trashed by ＜Digi-Burst＞, return this card to the hand") and enqueues it as PENDING
        /// (§15-8-3, so the Digi-Burst effect resolves first, Q1155). `false` for the ten
        /// non-keyword 「選んで」 printings, which never open the return window. the flag
        /// lives ONLY here — ＜Digi-Burst＞ is by definition a chosen trash, so a positional op can
        /// no longer claim to be one. No `#[serde(default)]`: this variant is new, so no serialized
        /// op predates the field, and an `Op` never enters a [`crate::Continuation`] anyway (the
        /// tape stores `Action`/`Answer`) — a missing flag would be a silently lost provenance, and
        /// a hard deserialize error is the better failure.
        digiburst: bool,
        /// Preselected stack slots; None asks in the executor after an existing activation gate.
        selected: Option<Vec<SelectedUnderCardData<I>>>,
    },
    /// N3 (BT22-049) + M1 (EX9): place `player`'s card(s) — from the DECK TOP,
    /// the HAND, or the TRASH ([`FacedownSource`]) — FACE DOWN as the BOTTOM §4-3-2 digivolution
    /// card(s) of `host` ("place your deck's top card / 1 card in your hand / N cards from your trash
    /// face down as this Digimon's bottom digivolution card(s)"). The cards leave their source zone
    /// and become face-down slots at the bottom of the host's pile (§4-7-9: no card info).
    /// §8-1-2-7: a placement is NOT a digivolution, so no `[When Digivolving]` fires. Emits the
    /// count-only [`ClientEvent::DigivolutionAdded`] with a HIDDEN card ref (identity stays face-down,
    /// like a face-down security). `host` is resolved with `find_field_instance` so ＜Training＞ can
    /// place under a BREEDING-area Digimon too. No-op for an unknown host / empty source / out-of-range
    /// index. (The ONE face-down placement op — deck-top + hand + trash share the single hidden-place
    /// tail; do not add a per-source near-duplicate.)
    PlaceFacedownAsDigivolution {
        player: Pid,
        host: I::Instance,
        source: FacedownSource,
    },
    /// N3 (BT22-038/061/076 — ＜Armor Purge＞ variants): trash the BOTTOM FACE-DOWN §4-3-2
    /// digivolution card of `iid` as a cost ("by trashing this Digimon's bottom face-down digivolution
    /// card, …"). Takes the lowest face-down slot of the pile — face first, then position, so a
    /// face-up card lying below it is skipped (Q4785) — to the owner's trash (a token leaves the
    /// game, §4-21). No-op if `iid` is unknown or has no
    /// face-down digivolution card (the cost is then unpayable — the card gates on the count first).
    TrashBottomFacedownDigivolution {
        iid: I::Instance,
    },
    /// N6 (BT22-075 Fakemon): "[All Turns] when this Digimon would leave the battle area,
    /// you may play 1 of this Digimon's LINK cards without paying the cost." Plays the card at
    /// `link_index` of `host`'s [`Instance::links`] as a Digimon (free), removing it from `links` and
    /// entering it through the shared [`Sim::enter_played_card`] play machinery. No-op for an unknown
    /// host, an out-of-range `link_index`, or a non-Digimon link card.
    PlayLinkCardAsDigimon {
        host: I::Instance,
        link_index: usize,
    },
    /// Apply a "can't attack / can't block" restriction to `iid` for `duration`
    /// (§11-1-2 / §12-1). Stored as an instance buff, aged like [`Op::ModifyDp`].
    Restrict {
        iid: I::Instance,
        restriction: Restriction,
        duration: DurationData<I>,
    },
    /// "Play a digivolution card placed under one of your Digimon as another Digimon."
    /// Play the player-selected digivolution card as a Digimon through the shared entry path.
    /// `trigger_on_play = false` suppresses its on-play effects; `then_grant` applies to the
    /// instance actually played. This operation does not carry Decode provenance.
    PlayUnderCardAsDigimon {
        card: SelectedUnderCardData<I>,
        /// How the un-linked card pays — [`Payment::WithoutPaying`] for the waived
        /// plays, [`Payment::FULL`] for the paid ones. No card in this family names a discount
        /// or a fixed amount, but the payment concept is the SAME one the other play ops carry,
        /// so it is spelled with the same type instead of a second `bool` encoding of it.
        payment: Payment,

        trigger_on_play: bool,

        then_grant: Option<(Kw, DurationData<I>)>,
    },
    /// §16-28 / Q2459: play the selected digivolution card as a Tamer.
    /// The selected host is retained and the shared play-entry path rechecks legality.
    PlayUnderCardAsTamer {
        card: SelectedUnderCardData<I>,
        /// How the un-linked Tamer pays — see [`Op::PlayUnderCardAsDigimon::payment`].
        payment: Payment,
    },

    /// M-B: trash the top `n` cards of `player`'s **security stack** (top = `Vec` tail, the
    /// next card a check would reveal — same end `security_check` pops). Effect-driven
    /// "trash the top card of your opponent's security stack" (ST4-11). N9c: a trashed card
    /// flagged `security_effects_on_effect_trash` activates its `[Security]` effects.
    TrashSecurityTop {
        player: Pid,
        n: u8,
    },
    /// N9b (ST22-10): trash the security card at `index` (0 = stack bottom) of `player`'s
    /// security stack — the "by trashing THIS face-up security card" cost of a security-zone
    /// `When::WouldLeave` prevent responder. The card's `run` learns its own
    /// `(player, index)` via [`crate::Ctx::security_slot`]. Moves the card to the trash
    /// (named in the `Moved` fact iff it lay face up — §3-7), fires the §13-1-6
    /// `WhenSecurityRemoved` trigger, and — N9c — a card flagged
    /// `security_effects_on_effect_trash` then activates its `[Security]` effects.
    /// Out-of-range `player`/`index` = no-op (never a panic).
    TrashThisSecurityCardAt {
        player: Pid,
        index: usize,
    },
    /// B5 (BT25-039 Sirenmon): place the security card at `index` (0 = stack bottom) of
    /// `player`'s security stack under the field Digimon `host` as its BOTTOM digivolution card —
    /// the security-slot-keyed self-op sibling of [`Op::TrashThisSecurityCardAt`] ("place this card
    /// as the played Digimon's bottom digivolution card"; the card's `run` learns its own
    /// `(player, index)` via [`crate::Ctx::security_slot`] and predicts the just-played host's iid).
    /// Removing the slot is a §13-1-6 security-count decrease → fires the `WhenSecurityRemoved`
    /// trigger; the insert is a §4-4-2 under-placement, NOT a digivolution (§8-1-2-7 — no
    /// `[When Digivolving]`), landing at the host's stack bottom (index 0) and firing the single
    /// under-add choke (`Event::UnderPlaced` + a named `ClientEvent::DigivolutionAdded`).
    /// Fail-closed: an out-of-range `player`/`index`, or a `host` that is not a field Digimon
    /// (unknown iid / a Tamer / a facedown top) = no-op — the security card stays put.
    PlaceThisSecurityCardUnder {
        card: SecurityEffectCard<I>,
        host: I::Instance,
    },
    /// C §8-2: perform a DNA digivolution as an effect (a GRANTED DNA digivolve, e.g. ST9-08
    /// "[End of Your Turn] you may DNA digivolve …"). Stacks the hand card at `hand_idx` onto
    /// the two `sources` (left on top, §8-2-2-2) and pays the matching `DnaReq` cost — the same
    /// executor as `Action::DnaDigivolve`. No-op if the req no longer matches.
    ///
    /// NEW-6 (EX12-001/017): `then` — an optional follow-up bound to the DNA RESULT.
    /// A DNA digivolution mints a NEW iid inside the executor, so a pure effect cannot name the
    /// result in a subsequent op; the rider runs inside `do_dna_digivolve` where the new iid is
    /// known. `#[serde(default)]` keeps every legacy serialized op loadable.
    DnaDigivolve {
        hand_idx: usize,
        sources: [I::Instance; 2],

        then: Option<DnaThen>,
    },
    /// N1-family ext (BT17-101 Fenriloogamon: Takemikazuchi `[Trash][Your Turn]`): DNA
    /// digivolve FROM THE TRASH — "2 of your Digimon may DNA digivolve into THIS card (in the trash)".
    /// The trash-zone mirror of [`Op::DnaDigivolve`] (which sources the DNA card only from hand), the
    /// same way [`Op::EffectDigivolveFromTrash`] mirrors [`Op::EffectDigivolveFromHand`]. Stacks `trash_idx` of
    /// `controller`'s trash onto the two `sources` and pays the matching `DnaReq` cost (re-validated
    /// from the controller's POV — no-op if the req no longer matches), sharing the one
    /// `Sim::do_dna_digivolve_from_trash` executor (§8-2 stack-merge + draw + emit
    /// `Event::Digivolved{dna:true}`). No-op if `trash_idx` is out of range, the card is not a Digimon,
    /// or the `DnaReq` doesn't match the two sources.
    DnaDigivolveFromTrash {
        trash_idx: usize,
        sources: [I::Instance; 2],
    },
    /// Normal DNA into a hand card, using two distinct field, hand or trash materials.
    /// Discloses hand materials, completes Would, then pays the original selected line.
    /// The left material's stack goes above the right material's stack (§8-2-2).
    DnaDigivolveMixedZone {
        hand_index: usize,
        sources: [DnaSourceData<I>; 2],
    },
    /// ST10-06: move the card at `index` of `player`'s **trash** to their **security stack**,
    /// face down (§3-1-3-5) — `top` = the §13 check side (`Vec` tail), else the bottom (index
    /// 0). "Place 1 … card from your trash on top of your security stack face down." No-op if
    /// the index is out of range.
    ///
    /// N2 (BT19 face-up bottom security): `face_up` (`#[serde(default)]` — `false` = the
    /// original §3-1-3-5 face-down placement, keeps every pre-field serialized op loadable). When
    /// `true`, the card is placed FACE UP (§3-1-3-5 "place … face up as the bottom security card") —
    /// its `{Security}` effects are live (§15-14-5) and it is NAMED in the public `Moved` fact. The
    /// smallest extension of this op (a destination-state flag), mirroring
    /// `Op::PlaceHandCardOnSecurityTopFacedown { face_up }` precedent — not a parallel near-duplicate
    /// op. The face-up-BOTTOM consumer passes `top: false, face_up: true`.
    ToSecurityFromTrash {
        player: Pid,
        index: usize,
        top: bool,

        face_up: bool,
    },
    /// ST10-06: shuffle `player`'s **security stack** with the game RNG (a public search of a
    /// private zone shuffles it afterwards so the remaining order stays hidden, like the
    /// deck-tutor reshuffle). Deterministic under the replay model (advances `game.rng`, which
    /// only commits when the whole action returns `Ok`).
    ShuffleSecurity {
        player: Pid,
    },
    /// Privately look at the controller's top deck, Digi-Egg deck, or security card without moving it.
    /// A nonempty look waits for an inspection acknowledgement before continuing.
    InspectOwnTop {
        zone: CardZone,
        prompt: PromptRef,
    },
    /// Publicly reveal one hand position without moving it or exposing unselected cards.
    RevealHandCard {
        player: Pid,
        index: usize,
    },
    /// Publicly reveal this security position without checking, flipping, or moving it.
    RevealSecurityCard {
        player: Pid,
        index: usize,
    },
    /// M5 (BT11-042 Angewomon): a PRIVATE security tutor — "search your security stack for
    /// 1 card with [trait], reveal it, and add it to your hand. Then shuffle your security" (§3-1-3 /
    /// Q2077: the owner looks at their OWN security WITHOUT revealing it; ONLY the chosen card is
    /// revealed when added). The `controller` (= `player`, "YOUR security") privately picks ≤1 card
    /// matching `any_traits` from `player`'s security; the chosen card is publicly REVEALED then ADDED
    /// to the hand (reusing the `When::CardAddedToHand` choke + a `Moved{Security→Hand}` naming the
    /// revealed card), the rest stay hidden (/205: the unrevealed security is count-only to the
    /// opponent). The caller performs the independent shuffle with [`Op::ShuffleSecurity`]. `any_traits` is
    /// the §A7 trait predicate (a card matches if its `base_traits` contains ANY of these, e.g.
    /// [Angel]/[Archangel]/[Fallen Angel]); an EMPTY list matches every security card ("search your
    /// security for 1 card"). The pick carries a
    /// per-card [`PromptText`] supplied by the card (this op is generic). No matching card /
    /// empty security = the add is skipped (the caller still handles "Then shuffle"). No-op for an
    /// out-of-range `player`.
    SearchSecurityToHand {
        player: Pid,
        any_traits: Vec<String>,
        /// 「デジモンカード」 (BT5-037): only cards of this type match; `None` = any type.
        card_type: Option<CardType>,
        prompt: PromptRef,
    },
    /// ST10-14: place the field instance `iid`'s **top card** face down onto its OWNER's
    /// security stack — `top` = the §13 check side (`Vec` tail), else the bottom (index 0).
    /// §4-7-8: the cards under the top (digivolution + link cards) are trashed at the same time
    /// (§4-21: a token among them leaves the game). Mirror of [`Op::ReturnToDeckBottom`], but
    /// the destination is the security stack. No-op for an unknown iid.
    ///
    /// N2 (BT19 face-up bottom security): `face_up` (`#[serde(default)]` — `false` = the
    /// original §3-1-3-5 face-down placement, keeps every pre-field serialized op loadable). When
    /// `true`, the moved top lands FACE UP (§3-1-3-5) — its `{Security}` effects are live (§15-14-5)
    /// and it is NAMED in the `LeftField` fact (already named). The §4-7-8 under-card trash and the
    /// §15-1-3 leave-by-effect immunity / prevent polls are unchanged. Mirrors the
    /// `Op::ToSecurityFromTrash { face_up }` extension above; the face-up-BOTTOM consumer passes
    /// `top: false, face_up: true`.
    FieldToSecurity {
        iid: I::Instance,
        top: bool,

        face_up: bool,
    },
    /// N5 (BT20-050/052/055/086; Q4370): flip `player`'s TOPMOST face-DOWN security
    /// card FACE UP ("flip your opponent's top face-down security card face up"). The reveal
    /// makes a hidden card public (§3-7 / §15-14-5: its `{Security}` effects become live). The
    /// revealed identity flows to BOTH seats through the view's `security_faceup` list (the M8
    /// face-up-security channel) — like every other face-up-security placement op, no dedicated
    /// reveal `ClientEvent` is emitted. Q4370: if the TOP card is ALREADY face up, the next
    /// face-DOWN card down the stack is flipped instead (the op flips the topmost card that is
    /// still face DOWN). No-op for an out-of-range `player` or an all-face-up / empty stack.
    FlipSecurityFaceUp {
        player: Pid,
    },
    /// N1 (BT23-043/045): flip `player`'s TOPMOST face-UP security card FACE DOWN —
    /// the mirror of [`Op::FlipSecurityFaceUp`]. A public card becomes hidden again (§3-7 /
    /// §15-14-5: its `{Security}` effects go dormant); the view's `security_faceup` list reflects
    /// the flip automatically (the per-card face state is the single source). The stack tail is
    /// the top, so the op flips the topmost card that is still face UP (an already-face-down top
    /// is skipped, the Q4370 mirror). No-op for an out-of-range `player` or an all-face-down /
    /// empty stack.
    ///
    /// COST USAGE: the op itself can never fail (a no-op is silent), so "by turning 1 of your
    /// face-up security cards face down" payability CANNOT be signalled here — the card's `run`
    /// must gate on a face-up card existing (`security.iter().any(|s| s.faceup)`) and return
    /// `Outcome::Nothing` when unpayable, mirroring the `Op::PlaceTopOfThisOnSecurityFacedown`
    /// prevent-cost convention.
    FlipSecurityFaceDown {
        player: Pid,
    },
    /// A3 §11-2-7 (ST12-08 SaviorHuckmon): grant `iid` the "may also attack the opponent's
    /// unsuspended Digimon" permission for `duration` (a `BuffKind::AttackUnsuspended` instance
    /// buff; "your/opponent's next turn" durations resolve against the effect controller, like
    /// `Op::ModifyDp`). M7: `scope` narrows it — `Any` (ST12-08/BT4-090/BT6-093) or
    /// `NoDigivolutionCards` (BT7-095 Blue Hawaii Death). No-op for an unknown iid.
    AllowAttackUnsuspended {
        iid: I::Instance,
        scope: AttackUnsuspendedScope,
        duration: DurationData<I>,
    },
    /// A8 ＜Delay＞ (ST12-15): a marker op emitted by an Option's on-use `[Main]` / `[Security]`
    /// box meaning "place THIS card in your Battle Area" (§16-17) instead of trashing it. Handled
    /// specially by `Sim::use_option` / `Sim::security_check` (which own the in-flight card); it
    /// never reaches `apply_op` with a card to place, so `apply_op` treats it as a no-op.
    PlaceThisOptionInBattle,
    /// M9 (BT9-109 X Antibody `[Main]`): a marker op emitted by an Option's on-use
    /// `[Main]` box meaning "place THIS card under `host` as its BOTTOM digivolution card" (§4-4-2)
    /// instead of trashing it (§9-1-5). The twin of [`Op::PlaceThisOptionInBattle`], but the
    /// destination is under a Digimon — so the used card becomes a digivolution card and is NOT
    /// trashed. Handled specially by `Sim::use_option_card` (which owns the in-flight card); it
    /// emits [`Event::UnderPlaced`] (M2) so `host`'s "when a digivolution card is placed under this
    /// Digimon" trigger fires. Reaching `apply_op` means there was no such context → no-op (the host
    /// is re-validated in `use_option_card`; a vanished / non-Digimon host falls through to the
    /// §9-1-5 trash, never a panic).
    PlaceThisOptionUnderDigimon {
        host: I::Instance,
    },
    /// A8 ＜Delay＞ (ST12-15): trash the Option instance `iid` from the battle area — the §16-17
    /// "trash that card" activation cost of a Delay. Removes the whole instance to the trash
    /// (§4-7-8, tokens leave the game) WITHOUT firing any deletion trigger (it is an Option, not
    /// a deleted Digimon). No-op for an unknown iid.
    TrashOptionInBattle {
        iid: I::Instance,
    },
    /// A8 ＜Delay＞ payload (ST12-15): add `delta` to the game's one-shot `next_digivolve_discount`
    /// ("the next time one of your Digimon would digivolve this turn, reduce the digivolution cost
    /// by N"). Applied in `Reader::digivolve_costs` (floored at 0), consumed by the next standard
    /// digivolve, and reset at turn end.
    AddNextDigivolveDiscount {
        delta: i32,
    },
    /// M-A (ST13 Legend-Arms self-attach): place the **top card of the `source` instance** under
    /// `host` as a digivolution card — at the BOTTOM of `host`'s stack (below its top). §4-4-2
    /// (place under → bottom unless specified) + §8-1-2-7 (placement is NOT a digivolution, so it
    /// does NOT fire `[When Digivolving]`). The `source` instance is removed from the field; its
    /// remaining under-cards + link cards are trashed (§4-7-8; §4-21 tokens leave the game). After
    /// placement, emits [`Event::UnderPlaced`] so `host`'s §15-8-3 "when a digivolution card is
    /// placed under this Digimon by your effect" trigger fires. No-op if either iid is unknown.
    PlaceUnderAsDigivolution {
        source: I::Instance,
        host: I::Instance,
    },
    /// A1 §16-28 ＜Mind Link＞ placement (BT14-086 Satsuki / BT14-087 Eiji): place the
    /// controller's battle-area Tamer `tamer` (its top card = the Tamer) as `host` Digimon's BOTTOM
    /// digivolution card (§4-4-2). DELEGATES the actual move/trash/insert + the `WhenUnderPlaced`
    /// trigger to the existing [`Sim::place_under_as_digivolution`] helper (source = `tamer`, host =
    /// `host`) — NO duplicated stack logic. The ONLY thing this op adds over a bare
    /// [`Op::PlaceUnderAsDigivolution`] is the §16-28 PRECONDITION (re-checked fail-closed): `host`
    /// must be a BATTLE Digimon owned by the controller whose digivolution cards contain NO
    /// `CardType::Tamer` card (`crate::state::host_has_tamer_under`). Two ＜Mind Link＞ Tamers can't
    /// both link the same host. The card's `run` already candidate-filters its own Digimon by the
    /// name/trait predicate AND the no-Tamer-under precondition; this op re-validates the no-Tamer
    /// precondition so an index-driven op never trusts a stale pick. Reuses
    /// [`ClientEvent::DigivolutionAdded`] (emitted by the delegate). No-op if `host` already has a
    /// Tamer under it, is not a battle Digimon, or either iid is unknown.
    MindLink {
        tamer: I::Instance,
        host: I::Instance,
    },

    /// M-E (ST13-14 BryweLudramon box1): grant each of `targets` the protection `immunity` for
    /// `duration` as a `BuffKind::Immune` instance buff ("your opponent's effects can't delete
    /// this Digimon or return it … until the end of their turn" → grant
    /// `DeletionByOpponentEffects` + `ReturnByOpponentEffects` for [`Duration::UntilNextTurn`],
    /// ). "your/opponent's next turn" durations resolve against the EFFECT CONTROLLER
    /// (like `Op::GrantKeyword`). The buff surfaces as a `Modifier::Immune` in
    /// `collect_modifiers`, so every existing immunity check (`protected_from_deletion` /
    /// `immune_to_return`) reads it with no new branch. No-op for an unknown iid.
    GrantImmunity {
        targets: Vec<I::Instance>,
        immunity: Immunity,
        duration: DurationData<I>,
    },
    /// A granted immunity whose turn condition remains live independently of its expiry (§15-8-2).
    /// The turn is relative to each recipient; next-turn expiry uses the effect controller.
    GrantImmunityDuring {
        targets: Vec<I::Instance>,
        immunity: Immunity,
        turn: TurnScope,
        duration: DurationData<I>,
    },
    /// NEW-1 (BT3-097 A Delicate Plan): grant each of `targets` the "doesn't activate
    /// the [Security] effects of any Option cards it checks" marker (§13-1-8-2) for `duration` as a
    /// `BuffKind::SuppressCheckedOptionSecurity` instance buff. Mirrors [`Op::GrantImmunity`] (a
    /// narrow grant op, not a general buff op) — the buff surfaces as
    /// `Modifier::SuppressCheckedOptionSecurity`, which the existing
    /// `suppresses_checked_option_security` reader already consumes. No-op for an unknown iid.
    GrantSuppressCheckedOptionSecurity {
        targets: Vec<I::Instance>,
        duration: DurationData<I>,
    },
    /// M6 (ST14-11 Ai & Mako): return `player`'s hand card at `index` to the **top** of their deck
    /// ("return 1 card from your hand on top of your deck"). Mirror of [`Op::ReturnToDeckBottom`]
    /// (which inserts at the bottom, index 0); this pushes onto the top (`Vec` tail = next draw).
    /// No-op if `index` is out of range.
    ReturnHandToDeckTop {
        player: Pid,
        index: usize,
    },

    /// Return one declared batch of the issuer's Digi-Egg cards from trash and face-up
    /// battle Digimon digivolution slots, with an explicit placement order.
    /// Invalid or short selections move nothing; `All` requires a pile and is not supported.
    ReturnDigiEggsToBottom {
        order: PlacementOrder,
        player: Pid,
        sources: Vec<DigiEggReturnSourceData<I>>,
        count: Declared,
    },
    /// Reveal and return selected hand/trash slots to the deck bottom (Q1691).
    /// Indices refer to the state before this operation; selected order is top-to-bottom.
    PlaceCardsOnDeckBottom {
        order: PlacementOrder,
        player: Pid,
        cards: Vec<(Zone, usize)>,
    },
    /// M9 (ST14-12 Rivals' Barrage): place `player`'s trash card at `index` into their Battle Area
    /// as a placed Option ("When this card is trashed from your deck, you may place it in the battle
    /// area" — §16-17 ＜Delay＞ home). Reuses the same battle-placement that an in-hand ＜Delay＞ use
    /// (`Op::PlaceThisOptionInBattle`) lands in, but sourced from the trash; the placed Option's
    /// existing `[Main]＜Delay＞` box then activates the next turn (trash it to fire). No-op if
    /// `index` is out of range or the card is not an Option.
    PlaceOptionFromTrashInBattle {
        player: Pid,
        index: usize,
    },
    /// N3 (BT19): place `player`'s HAND card at `hand_index` into their Battle Area as a
    /// placed Option (§16-17) — the HAND-source sibling of [`Op::PlaceOptionFromTrashInBattle`]
    /// (which sources from the trash). Routes through the SAME single `Sim::enter_option_in_battle`
    /// choke (so the `OptionPlacedInBattle` broadcast + `entered_turn` lock are one path), only the
    /// source zone differs. No-op if `hand_index` is out of range or the card is not an Option.
    PlaceOptionFromHandInBattle {
        player: Pid,
        hand_index: usize,
    },
    /// (BT17-100 Doomsday Clock, inherited `[End of Opponent's Turn]`, Q2899): take the
    /// OPTION card at `dvc_index` of `host`'s digivolution cards (strictly BELOW its top) and place
    /// it into the host controller's Battle Area as a placed Option (§16-17) — the
    /// DIGIVOLUTION-CARD-source sibling of [`Op::PlaceOptionFromTrashInBattle`] /
    /// [`Op::PlaceOptionFromHandInBattle`], landing through the SAME single
    /// `Sim::enter_option_in_battle` choke (one `OptionPlacedInBattle` broadcast + one `entered_turn`
    /// lock for every Option that becomes a battle instance). It is the Option-typed counterpart of
    /// [`Op::PlayUnderCardAsDigimon`] — but a PLACEMENT, not a play: no cost, no `[On Play]`, no
    /// `Event::AnyPlayed` (§16-17 placement ≠ §7-1 play). `host` is resolved battle-area first, then
    /// breeding; the placed Option always lands in the battle area. No-op if `host` is unknown,
    /// `dvc_index` is not strictly below the top, or the card there is not an Option.
    PlaceUnderOptionInBattle {
        card: SelectedUnderCardData<I>,
    },
    /// "This Digimon attacks": declare a mandatory effect attack on a legal target.
    /// All effect attacks may cross the ordinary Action memory boundary (Q1240); sickness,
    /// turn ownership and attack prohibitions still apply. No legal target means no declaration.
    /// `end_of_turn` is retained for saved-op compatibility, not a distinct memory waiver.
    /// `suspend: false` permits declaration without suspending, including while already suspended
    /// (Q5342). `digimon_only` excludes player targets without adding a decline choice (Q5641).
    ForceAttack {
        attacker: I::Instance,

        end_of_turn: bool,

        suspend: bool,

        digimon_only: bool,
    },
    /// N11b (ST22-08 `[Link Effect]` "[End of Your Turn] This Digimon may attack"): an
    /// OPTIONAL end-of-turn attack. The `attacker`'s controller picks a legal §11-2-7-1
    /// target — the **player** or a **suspended** opponent Digimon are both legal (unlike
    /// ＜Vortex＞'s Digimon-only window) — or declines (mode 0). Legality uses
    /// `AttackFlags::END_OF_TURN`: ONLY the §16-16 turn-end gate is waived (the effect IS
    /// the end-of-turn window); §7-1-2-1 summoning sickness still applies (no "can attack
    /// the turn it was played" text — unlike ＜Vortex＞, which waives both). No legal target /
    /// can't attack ⇒ no-op. Sibling of [`Op::ForceAttack`] (which is mandatory).
    ///
    /// G4 (BT12-083 Arresterdramon:SM Q4998): `suspend: false` makes this the "may attack
    /// WITHOUT suspending" flavour — `AttackFlags::END_OF_TURN_NO_SUSPEND`: the attacker does NOT
    /// suspend on declare AND may attack EVEN WHILE already suspended. The default `suspend: true`
    /// (`#[serde(default = "default_true")]`) keeps the original ST22-08 N11b behaviour (suspends on
    /// declare, requires unsuspended) and loads every paused save predating the field.
    EndOfTurnAttack {
        attacker: I::Instance,

        suspend: bool,
    },
    /// Execute §16-16 now, with its own optional target choice and memory condition.
    Blitz {
        attacker: I::Instance,
    },
    /// An effect-granted attack within `scope`, using actual targets and effect-attack legality.
    /// Digimon/Any scopes offer a decline choice; Player is used after a card-side optional gate.
    /// Q1240 waives the ordinary memory boundary; Q1241 keeps summoning sickness.
    /// `DigimonIncludingUnsuspended` allows active targets only for THIS declaration (Q1243).
    /// The existing `end_of_turn` field remains readable in saved ops; all effect attacks now
    /// share the same memory waiver. The default scope remains Digimon for saved-op compatibility.
    OptionalDigimonAttack {
        attacker: I::Instance,

        scope: OptionalAttackScope,

        end_of_turn: bool,
    },
    /// An effect-initiated §14 battle using the declared comparison, without an attack
    /// declaration or counter/block/security window. Battle deletion, Retaliation and win
    /// events apply; a deletion by an in-flight attacker can feed that attack's Piercing.
    /// No-op unless both participants are distinct field Digimon at resolution.
    BattleByEffect {
        attacker: I::Instance,
        target: I::Instance,
        comparison: BattleComparison,
    },
    /// Digivolve from the selected hand slot, honoring printed requirements and payment.
    BlastDigivolve {
        target: I::Instance,
        hand_index: usize,
        payment: DigivolvePaymentData<I>,
    },
    /// (BT17-078 Omnimon ACE `{Hand}[Counter]` ＜Blast DNA Digivolve＞): the DNA
    /// counterpart of [`Op::BlastDigivolve`] — DNA-digivolve into the ACE card `into` in `controller`'s
    /// hand, using ONE battle-area `field_source` Digimon PLUS ONE `hand_source` card from the hand as
    /// the two §8-2 DNA sources ("1 of your specified Digimon AND 1 specified card in the hand may DNA
    /// digivolve into this card"). Like ＜Blast Digivolve＞ this is a §16-26-style FREE digivolve that
    /// fires in a COUNTER window (the opponent's turn) — so it BYPASSES the standard `dna_cost`
    /// turn/Main gate, but still re-validates that the ACE's `DnaReq` accepts the two sources
    /// (`field_source`'s top + `hand_source`'s def). The merged stack is `field_source`'s stack under
    /// the `hand_source` card under the ACE, emitting `Event::Digivolved { dna: true }`. The card's
    /// `run` filters its own candidates; the handler re-validates fail-closed (a non-matching req / an
    /// unknown source = no-op). No-op for an unknown `field_source`, a missing `into`/`hand_source` in
    /// hand, or a DnaReq that doesn't accept the two sources.
    BlastDnaDigivolve {
        hand_index: usize,
        field_source: I::Instance,
        hand_source: usize,
    },
    /// N3 (ST22-04/05/06/07): USE the Option card at `source` **without paying its use cost** and
    /// without the Main-phase/turn gate (the granting effect fires inside `[When Attacking]` /
    /// counter windows). Runs the full §9-1-4/-5 use core (`Sim::use_option_card`): the card
    /// leaves its source zone, its `[Main]` boxes run, the marker family / Arts Digivolve apply,
    /// then the §9-1-5 trash — and the single `Event::OptionUsed` emit fires. "Without paying the
    /// cost" waives ONLY the cost: the §4-22 colour requirement must still be met (or waived by
    /// the card's own `color_waiver`) — the handler re-validates it fail-closed. The CARD side
    /// filters its candidates; an out-of-range / vanished / non-Option / colour-failing source is
    /// a no-op, never a panic.
    ///
    /// Payment discounts affect the amount paid, not the used card's information.
    /// §1-3-11 / §9-1-8: payment must be achievable; failed declarations return their source.
    UseOptionFree {
        player: Pid,
        source: OptionUseSourceData<I>,

        payment: Payment,
        /// M14 (BT10-041 Sakuyamon: Maid Mode): "place the Option card used with this
        /// effect on top of your security stack face down INSTEAD of placing it in your trash." A
        /// per-use destination OVERRIDE threaded through the SINGLE use-option path
        /// (`Sim::use_option_card`): when `true`, the §9-1-5 used-Option that WOULD go to the trash
        /// instead lands FACE DOWN on top of the controller's security stack (§3-1-3-5). Q1960/Q5451:
        /// the redirect applies ONLY to the trash-bound case — if the Option's OWN effect consumed it
        /// elsewhere (placed in battle / linked / a `[Security]`/Arts-Digivolve placement), that
        /// landing supersedes the redirect (the card never reached the trash branch). `#[serde(default)]`
        /// keeps every pre-field serialized op loadable (resume as `false` = the original §9-1-5 trash).
        used_to_security: bool,
        /// M13 (BT10-039 Taomon): "use 1 Option … WITHOUT MEETING ITS COLOR REQUIREMENTS".
        /// When `true`, the §4-22 colour gate is WAIVED for THIS use — the effect grants colour, not
        /// the Option's own `color_waiver`. The card-side candidate filter applies the same waiver so
        /// the two can't drift (a colour-failing Option is still offered). `#[serde(default)]` keeps
        /// every pre-field serialized op loadable (resume as `false` = the §4-22 colour gate enforced).
        waive_color: bool,
    },
    /// D7 (BT25-104 ShineGreymon: Burst Mode, Q6496/Q6497/Q6498): "Activate 1 [Main]
    /// effect on this card's Option side" — run the DUAL `card`'s [`DualSide::option_effect`]
    /// `[Main]` box(es) directly. Per Q6497 this is **NOT a "use"**: no use cost, no §4-22
    /// colour gate, no `Event::OptionUsed`, no `WouldBeUsed` window, no §9-1-5 trash (the card
    /// stays wherever it is — for BT25-104, on the field as a Digimon). Per Q6496/Q6498 the
    /// activated effect **IS an Option-card effect**: its ops are applied with the Option-side
    /// source typing (`Sim::apply_option_side_ops`), so an opposing
    /// `Immunity::OpponentDigimonEffects` does NOT block them (and `OpponentOptionEffects`
    /// does). Pausable / replay-safe (the `[Main]` runs through the standard `run_at` path).
    /// No-op for an unknown / non-DUAL `card`.
    ActivateOptionSideMain {
        card: CardId,
    },
    /// A6 (ST17-13 Magnamon): trash up to `count` digivolution cards from the **TOP of the buried
    /// pile** of `iid` — the cards directly below the active top (the most recently placed), which
    /// "the top digivolution card" refers to. Mirror of [`Op::TrashBottomDigivolution`] (which
    /// trashes from the oldest end); the active top card is always kept (a Digimon keeps its current
    /// form). Each trashed card leaves the field to the trash (§4-7-8; §4-21 token → out of game;
    /// §4-19 ＜Overflow＞ for an ACE among them). No-op for an unknown iid / a stack with no
    /// digivolution cards.
    TrashTopDigivolution {
        iid: I::Instance,
        count: u8,
    },
    /// BT8-110 (Armor Texture!): trash the ACTIVE TOP card of `iid`'s stack — JA「重ねられている
    /// カードを上から1枚破棄」("trash 1 card from the top of the stacked cards"), which trashes the
    /// topmost card (the current form itself), NOT a §4-3-2 digivolution card. Contrast
    /// [`Op::TrashTopDigivolution`] (removes `stack[len-2]`, keeping the form) and [`Op::DeDigivolve`]
    /// (peels the top but stops at a Lv.3 floor); this op has NO Lv.3 floor (it is not ＜De-Digivolve＞).
    /// With ≥2 cards the Digimon DE-FORMS (the card below becomes the new active top); with exactly 1
    /// card the whole Digimon is deleted (the top IS the Digimon). The trashed top is itself a card
    /// (not a digivolution card), so the §4-19 ＜Overflow＞ / §4-21 token routing applies but no
    /// digivolution-card-trashed count is noted. No-op for an unknown iid / empty stack.
    /// Shared shape for ≪Armor Purge≫ (BT10-074) and Burst-form end-of-turn shedding (BT13-020/033).
    TrashTopOfStack {
        iid: I::Instance,
    },
    /// M5 (BT9-044 Magnamon X): place the ACTIVE TOP card of `iid` FACE DOWN onto the top
    /// of its OWNER's security stack, and the Digimon DE-FORMS to the card beneath (which becomes the
    /// new active top) and SURVIVES — the §15-8-5 "place the top card … face down to prevent the
    /// deletion" prevent COST. The exact twin of [`Op::TrashTopOfStack`] (peel the active top, de-form)
    /// but the destination is security-face-down, not the trash. Q1840: UNPAYABLE with < 2 cards in the
    /// stack (no top to shed while keeping the Digimon) — the card's `run` gates on `stack.len() >= 2`
    /// and only offers the prevent when payable, so the handler simply no-ops a < 2 stack (defensive).
    /// A face-down security card is private, so the display fact is the count-only `Moved { BattleArea
    /// → Security, cards: [None] }` (mirror the deck-bottom under-card route). The just-added card fires
    /// the §16-6 `When::CardAddedToSecurity` trigger for the owner (a card entered their security).
    /// No-op for an unknown iid / a stack with < 2 cards.
    PlaceTopOfThisOnSecurityFacedown {
        iid: I::Instance,
    },
    /// N6 (BT17-098 Hacker Pride ＜Delay＞): peel the ACTIVE TOP card of a FRIENDLY field
    /// `iid` FACE DOWN onto the TOP of its OWNER's security stack — "place the top card of 1 of your
    /// … Digimon on top of your security stack". The under-cards (digivolution + link cards) REMAIN
    /// on the field as a Digimon (Q2893): the exact twin of [`Op::TrashTopOfStack`] (peel active top /
    /// de-form / `delete` when the stack is a lone card) but routed to security-face-down instead of
    /// the trash. With ≥2 cards the Digimon de-forms (the card below becomes the new top, SURVIVES);
    /// with exactly 1 card the top IS the Digimon, so it leaves the field (routed through `delete`).
    /// A §4-21 token leaves the GAME rather than entering security. A face-down security card is
    /// private → the display fact is the count-only `Moved { BattleArea → Security }`. The just-added
    /// card fires the §16-6 `When::CardAddedToSecurity` add trigger. No immunity guard on the de-form
    /// path (only ever used on the controller's OWN Digimon — Q2892 requires under-cards anyway, and
    /// the `len == 1` path routes through `delete`, which honours immunity). No-op for an unknown iid.
    TopCardToSecurity {
        iid: I::Instance,
    },
    /// G2 (BT22-006/043/044/054/069): the ＜CS-cycle＞ cost — move `iid`'s ACTIVE TOP stacked
    /// card to the BOTTOM (index 0) of ITS OWN stack. "By placing this Digimon's top stacked card as
    /// its bottom digivolution card" (§4-4-2). The card below the old top becomes the new active top
    /// (the Digimon changes face but stays the SAME instance — under-cards / links / buffs intact);
    /// the moved card becomes the bottom digivolution card. It IS "an effect places a Digimon card in
    /// this Digimon's digivolution cards", so it fires [`Event::UnderPlaced`] with `placed = [the
    /// moved card]` AND `self_cycle = true` (Q4895/4896/4907: the reactor on the NEW top — BT22-043/
    /// 044/054 — retriggers if the moved card matches; BT22-006's self-cycle reactor fires). No-op for
    /// an unknown `iid` or a stack with < 2 cards (no card beneath to become the new top).
    PlaceOwnTopStackAsBottomDigivolution {
        iid: I::Instance,
    },
    /// G2 (ST21-04): trash the digivolution cards at `stack_indices` (stack positions, bottom =
    /// 0) of the single target `iid` — the player chose WHICH under-cards go ("trash 1 of its
    /// digivolution cards" per the JA reading: one target Digimon, specific picked cards).
    /// Only indices strictly below the top (`< stack.len() - 1`) are digivolution cards; the
    /// top index / out-of-range / duplicates are silently skipped (no-panic), and removal runs
    /// from the highest index down so the chosen positions stay valid. Each trashed card takes
    /// the same path as [`Op::TrashTopDigivolution`] (§4-7-8 trash; §4-21 token → out of game;
    /// §4-19 ＜Overflow＞ for an ACE among them), and one `ClientEvent::StackTrashed` names the
    /// actually-trashed cards. No-op for an unknown iid.
    TrashDigivolutionAt {
        iid: I::Instance,
        stack_indices: Vec<SelectedUnderCardData<I>>,
        /// Ordinary processing may use an up-to completion rule. A By payment uses
        /// `Fixed` for every selected position (§15-7-3).
        /// `None`: the op names exactly the cards that must go, so every one of them has to
        /// (Q2006).
        count: Option<Declared>,
    },
    /// Digivolve into the selected card under your Tamer, respecting its printed requirements.
    /// The original copy stays there until Would and payment preparation finish.
    DigivolveFromUnderTamer {
        target: I::Instance,
        card: SelectedUnderCardData<I>,
        payment: DigivolvePaymentData<I>,
    },
    /// An effect digivolving `controller`'s field instance `target` into their HAND card at
    /// `hand_index`, on three axes the face states separately: what the requirements are
    /// ([`RequirementMode`]), what is paid ([`Payment`]) and which lines may be used
    /// ([`LineScope`]). **Q1740** (BT8-059) is why payment is not one of the other two:
    /// "Digivolving without paying the cost isn't the same as ignoring the digivolution
    /// requirements."
    ///
    /// One flow for every combination: enumerate the lines `lines` allows, let the player choose
    /// among the satisfied ones (§8-1-2-1), open the §15-8-5 `WouldDigivolve` window, RE-VALIDATE
    /// the chosen line on the board the window left behind (§8-1-2-6), pay, stack, draw (§8-1-3)
    /// and run `[When Digivolving]`. [`RequirementMode::IGNORE_ALL`] skips only the line-satisfaction
    /// check (§8-1-2-2 — a card with no printed line at all still digivolves) and takes its price
    /// from `payment`, which is why [`Payment::PrintedCost`] is refused there: there is no line to
    /// read a printed cost from.
    ///
    /// No `#[serde(default)]` on any field: an `Op` never enters a [`crate::Continuation`] (the
    /// tape stores `Action`/`Answer`), so nothing serialized predates them, and a hard deserialize
    /// error beats silently defaulting one of the three axes.
    ///
    /// No-op for an out-of-range index, a non-Digimon card, a `target` that is not `controller`'s
    /// field instance, an unmet chosen line, a live breeding or `Restriction::Digivolve` lock, or
    /// a price the controller cannot pay.
    EffectDigivolveFromHand {
        controller: Pid,
        target: I::Instance,
        hand_index: usize,
        payment: DigivolvePaymentData<I>,
        requirements: RequirementMode,
        lines: LineScope,
        /// 「進化コストN以下で進化できるデジモンカード」 — see the field on
        /// [`Op::EffectDigivolveFromTrash`]; `None` for every face that does not print it.
        line_cost_cap: Option<u8>,
    },
    /// The trash-source twin of [`Op::EffectDigivolveFromHand`] — same three axes, same flow,
    /// `trash_index` naming a card in `controller`'s trash.
    ///
    /// [`LineScope::StandardActionRoutes`] is REFUSED here: a player's own digivolve action never
    /// reaches the trash, so there is no "routes a player could use" for this source to mirror, and
    /// inventing one would be inventing a rule. A trash-source effect uses
    /// [`LineScope::PrintedRequirements`].
    EffectDigivolveFromTrash {
        controller: Pid,
        target: I::Instance,
        trash_index: usize,
        payment: DigivolvePaymentData<I>,
        requirements: RequirementMode,
        lines: LineScope,
        /// 「進化コストN以下で進化できるデジモンカード」 (EX2-070, the corpus's only printing).
        /// **Q3360** answers what that names, verbatim: 「『進化コスト3以下で進化できるデジモン
        /// カード』とは、進化元にするデジモンが、進化条件を満たしてコスト3以下で進化できる
        /// デジモンカードのことです。」 — so it restricts WHICH satisfied line may be used, read on
        /// that line's own cost before any reduction, and the digivolution then uses that line. It
        /// is NOT a cap on the amount finally paid. `None` for every face that does not print it.
        line_cost_cap: Option<u8>,
    },
    /// Digivolve a field Digimon into a card at `sec_index` of its owner's Security stack.
    /// The selected incoming card is held through the common requirement/Would/payment
    /// preparation. Failure restores its original facing and position; success consumes it,
    /// emits SecurityRemoved, stacks it and draws. Pending When Digivolving effects wait for
    /// the complete parent effect. Full-stack searches use InspectSecurity and
    /// DigivolveInspectedSecurity instead, then explicitly finish their inspection and shuffle.
    ///
    /// `payment` is the digivolution cost required by §2-3-5-2.
    /// Payment bypass and printed/specified amounts share the play axis's [`Payment`]:
    ///
    /// * [`Payment::WithoutPaying`] = the card says "without paying the digivolution cost"
    ///   (BT14-033 / BT14-093). It is a PAYMENT BYPASS, and the rulings pin down what it is not:
    ///   **NOT a cost reduction** — ST20-07 Tentomon **Q4452**: a Digimon under "digivolution costs
    ///   can't be reduced" can still digivolve without paying, because "without paying" is not
    ///   "reducing" (**Q4451** is the other half: that lock stops REDUCING a cost that is being
    ///   paid). **NOT ignoring the requirements** — BT8-059 Kokuwamon **Q1740**: a lock on ignoring
    ///   digivolution requirements does not stop it. Which is why the line is re-validated below
    ///   whichever payment mode this carries.
    /// * [`Payment::PrintedCost`] = the card does NOT say "without paying", so the cost is paid
    ///   (BT16-024 MagnaAngemon, BT19-084) — BT14-006 Bowmon **Q2372**: an effect that only says
    ///   "digivolve" charges the digivolution cost. `discount` is the ordinary reduction knob;
    ///   [`Payment::Specified`] pays a flat amount instead ([`Op::BlastDigivolve`]'s N11 shape),
    ///   unused by today's callers but expressible for the same reason it is there.
    ///
    /// The REQUIREMENTS are never waived by this op: it re-validates
    /// `digivolve_line_accepts(target → sec card)` fail-closed (a no-line pick is a no-op, the card
    /// stays in security), unlike the ignore-reqs `EffectDigivolveFromHand`/`Trash` ops. No-op for an
    /// unknown/non-battle `target`, an out-of-range `sec_index`, a non-Digimon security card, an
    /// unmet line, or a `Restriction::Digivolve` lock on `target`.
    ///
    /// No `#[serde(default)]` on `payment`: an `Op` never enters a [`crate::Continuation`] (the tape
    /// stores `Action`/`Answer`), so nothing serialized predates the field, and a hard deserialize
    /// error beats silently defaulting a paying digivolve into a free one.
    DigivolveFromSecurity {
        target: I::Instance,
        sec_index: usize,
        payment: DigivolvePaymentData<I>,
    },
    /// S1 (BT21-084 Haru Shinkai): an EFFECT-driven §8-4 APP FUSION — "1 of your Digimon
    /// may app fuse into a Digimon card in the hand". The effect-driven sibling of the player
    /// `Action::AppFusion` (which only runs in the Main-phase action window): `target` is the
    /// controller's battle Digimon being app-fused (its top must equal the in-hand app-fusion card's
    /// matched `AppFusionReq.from_name`), `hand_index` is that app-fusion Digimon card, and
    /// `link_from` must equal `target`, the host carrying the matched `link_card`. Routes through
    /// the SAME `Sim::do_app_fusion` mutation as the action (consume the link card §8-4-3, pay the
    /// `AppFusionReq` cost, stack the app-fusion card, draw §8-4-3-3) via the un-gated
    /// `Reader::app_fusion_match` (the effect's own timing already gated it). The cost is NOT waived
    /// (Haru doesn't say "without paying the cost"). No-op if the §8-4 requirement is unmet — the
    /// card's `run` pre-filters candidates (`Ctx::app_fusion_match`), the op re-validates fail-closed.
    ///
    /// M17 (BT24-087 Rei Katsura): `source` generalises the into-card's zone — "1 of
    /// your Digimon may app fuse into a … Digimon card **in the trash**". SERDE-COMPAT: the field
    /// carries `alias = "hand_index"` and [`AppFuseSource`] is untagged with `Hand(usize)` as a
    /// bare number — so a pre-M17 serialized op (`{"hand_index": N, …}`) still deserializes as
    /// `Hand(N)` (the ST22 `LinkSource` alias trick). Cost still NOT waived (BT21-084 precedent).
    AppFusionByEffect {
        player: Pid,
        target: I::Instance,

        source: AppFuseSource,
        link_from: I::Instance,
    },
    /// S2 (BT21-091 Spirit Evolution!): an EFFECT-driven, COST-WAIVED Spirit Evolution —
    /// "1 of your Tamers may digivolve into a [Hybrid] Digimon card in the hand without paying the
    /// cost". `target` is the controller's battle Tamer that BECOMES the Hybrid Digimon (the M2 BT4
    /// `digivolve_onto_tamer` direction), `hand_index` is the in-hand Hybrid Digimon card. Unlike the
    /// Main-phase-gated player `Action::Digivolve` (which already reaches the spirit line for a Tamer
    /// source — see BT21-082 Takuya; the effect-driven `Op::EffectDigivolveFromHand` is likewise
    /// ungated, resolving in its emitter's trigger window), this op is FREE and runs
    /// OUTSIDE the Main-phase window (091's ＜Delay＞ resolves at end of turn). Re-validates the spirit
    /// gate (`Reader::spirit_evolve_target_ok`: the Tamer's name/colour + under-card precondition) +
    /// the A3 breeding lock + a `Restriction::Digivolve` lock, then shares the ONE
    /// `Sim::do_digivolve_stack` (§4-7 new top + §8-1-3 draw + the `[When Digivolving]` chain). No-op
    /// if `target` is not the controller's field Tamer or the hand card isn't a spirit (`hand_index`
    /// out of range / not a Digimon with `digivolve_onto_tamer`).
    SpiritEvolveByEffect {
        controller: Pid,
        target: I::Instance,
        hand_index: usize,
    },
    /// A8 (ST17-10 Henry Wong): place `player`'s trash cards at `indices` UNDER `host` as
    /// digivolution cards — at the BOTTOM by default (§4-4-2 — below the top), or directly below the
    /// active top when `below_top` is set (M3, see the field). §8-1-2-7: a placement is NOT a
    /// digivolution, so no `[When Digivolving]` fires. Emits [`ClientEvent::DigivolutionAdded`] per
    /// placed card. The Henry-self part of the combo reuses [`Op::PlaceUnderAsDigivolution`] (a field
    /// source); this op adds the loose trash cards. No-op for an unknown host / out-of-range indices.
    PlaceTrashCardsUnder {
        order: PlacementOrder,
        player: Pid,
        host: I::Instance,
        indices: Vec<usize>,
        /// M3 (BT6-086 Eosmon Lv.6): WHERE in the stack the placed cards land. NOTE the
        /// polarity is the MIRROR of [`Op::PlaceHandCardUnderAsDigivolution::bottom`] (whose original
        /// NEW-3 behaviour was below-top) because THIS op's original behaviour was the BOTTOM: `false`
        /// (existing — preserves ST17-10 / ST19-13 / BT5-047, which all place "at the bottom") = at the
        /// BOTTOM of the stack (index 0, §4-4-2); `true` (BT6-086) = directly BELOW the active top
        /// ("at the top of this card's digivolution cards", index `stack.len()-1`). Same §8-1-2-7
        /// placement semantics either way (no `[When Digivolving]`). `#[serde(default)]` keeps every
        /// pre-field serialized op loadable (`false` = the original bottom behaviour).
        below_top: bool,
    },
    /// NEW-3 (BT3-019 RagnaLoardmon): place the card at `hand_index` of `host`'s
    /// OWNER's hand under `host` as a digivolution card.
    /// §8-1-2-7: a placement is NOT a digivolution, so no `[When Digivolving]` fires. The hand card
    /// is named by the run, so the placement emits a NAMED [`ClientEvent::DigivolutionAdded`].
    /// No-op for an unknown host or an out-of-range `hand_index`.
    PlaceHandCardUnderAsDigivolution {
        host: I::Instance,
        hand_index: usize,
        /// M10 (BT5-094 Rowdy Rocker): WHERE in the stack the card lands. `false` (NEW-3,
        /// BT3-019) = directly BELOW the active top (`stack.len()-1`, "on top of this card's
        /// digivolution cards"); `true` = at the BOTTOM of the stack (index 0, §4-4-2 default — "to
        /// the bottom digivolution cards"). Same §8-1-2-7 placement semantics either way (no
        /// `[When Digivolving]`). `#[serde(default)]` keeps every pre-field serialized op loadable
        /// (`false` = the original below-top behaviour).
        bottom: bool,
    },
    /// A9 (ST17-13 Magnamon `[Security]`): a marker op emitted by a revealed security card's
    /// `[Security]` effect meaning "at the end of the §13-1-8-3 battle, 1 of your Digimon may
    /// digivolve into THIS revealed security card without paying the cost" (§16-26-style: the cost
    /// is waived, the requirements are not). Handled specially by `Sim::security_check` (which owns
    /// the in-flight revealed card); it never reaches `apply_op` with a card to digivolve, so
    /// `apply_op` treats it as a no-op. Parallels [`Op::PlayThisSecurityCardEndOfBattle`].
    DigivolveThisSecurityCard,
    /// M8 (ST20-15 Island of Adventure): a marker op emitted by an Option's on-use `[Main]` box
    /// meaning "place THIS card face up as the top security card" — the used card itself goes on
    /// TOP of its user's security stack FACE UP (§15-14-5: its `{Security}` effects go live;
    /// §3-7: a face-up security card is public information), suppressing the §9-1-5 used-Option
    /// trash. Handled specially by `Sim::use_option` (which owns the in-flight card), mirroring
    /// [`Op::PlaceThisOptionInBattle`]; reaching `apply_op` means there was no such context, so it
    /// is a no-op there (out-of-context = no-op, never a panic).
    PlaceThisCardFaceUpOnSecurity,
    /// G3 (ST21-15): like [`Op::PlaceThisCardFaceUpOnSecurity`], but the used card lands at the
    /// BOTTOM of its user's security stack (index 0 — the LAST card a §13 check would reveal):
    /// "place this card face up as the bottom security card". Same marker contract — handled by
    /// `Sim::use_option` (which owns the in-flight card), suppresses the §9-1-5 used-Option
    /// trash, face-up = public (§3-7) so the shared `Moved { to: Security }` names it, and its
    /// `{Security}` effects are live from anywhere in the stack (§15-14-5). A card sets at most
    /// one placement marker. Out of context (`apply_op`) it is a no-op, never a panic.
    PlaceThisCardFaceUpOnSecurityBottom,
    /// (BT15-092 Revelation of Light): like [`Op::PlaceThisCardFaceUpOnSecurity`], but the
    /// used Option lands FACE DOWN on the TOP of its user's security stack ("place this card on top of
    /// your security stack" — §3-1-3-5: an effect placement into security is face down). Same marker
    /// contract — handled by `Sim::use_option_card` (which owns the in-flight card), suppresses the
    /// §9-1-5 used-Option trash. Face DOWN = private, so the shared `Moved { → Security }` is count-only
    /// (`[None]`, never names the card). Reuses the M14 face-down landing path; the §15-13 "can't add to
    /// security by effect" lock drops it (the card then falls to the §9-1-5 trash). Out of context
    /// (`apply_op`) it is a no-op, never a panic.
    PlaceThisCardFaceDownOnSecurity,
    /// Like the face-down top marker, but inserts at security index 0 (checked last).
    /// Uses the same in-flight ownership, insertion restrictions and single-consumption report.
    PlaceThisCardFaceDownOnSecurityBottom,
    /// Link the in-flight used Option or checked security card immediately, without paying.
    /// The current link requirement still binds. Success consumes the card once and suppresses
    /// its normal trash; out of an owning resolution this marker is a no-op.
    LinkThisCard {
        target: I::Instance,
    },
    /// L1-7b (ST22-12 "[When Attacking] you may link 1 … from your hand or this Digimon's
    /// digivolution cards, reducing the link cost by 2"): link a card from `source` onto
    /// `host`, paying its `[Link]` cost minus `discount` (floored at 0, §1-3-9). Only the
    /// COST is discounted — the §10-1 `[Link Condition]` is still validated against
    /// `host`'s current top (fail-closed no-op otherwise). An `OwnStack` source removes a
    /// digivolution card from UNDER `host`'s own top (§4-19-3/4: moving from under a card
    /// to the link position is not an ＜Overflow＞ trigger). Out-of-range / vanished
    /// source = no-op.
    LinkCard {
        host: I::Instance,
        source: LinkCardSourceData<I>,
        discount: i32,
    },
    /// Link from the host owner's current source, with an explicit payment mode.
    /// The current link requirement still binds, including for an effect's breeding host.
    /// WithoutPaying skips payment, not the WouldLink window (§10-1-2-3).
    LinkCardWithPayment {
        host: I::Instance,
        source: LinkCardSourceData<I>,
        payment: Payment,
    },
    /// W2 §4-21 (ST19-12 Cendrillmon): create `count` copies of the token card `token` on `player`'s
    /// field ("play 2 [Familiar] Tokens"). Each enters as a fresh single-card instance
    /// (`played_this_turn = true`, §7-1-2-1 summoning sickness), emits `ClientEvent::Played`, fires
    /// its own `[On Play]` (`Event::Played`), and — because it is an effect-driven play — the
    /// broadcast `Event::PlayedByEffect` + `Event::AnyPlayed` (so ST19-14 Arisa's "when effects play
    /// your Tokens" reacts). A token leaves the GAME (not the trash) when it leaves the field (§4-21,
    /// the existing `CardDef::token` paths). No-op for `player >= 2`, an unknown token card or a
    /// `count` of 0.
    ///
    /// Q2381 / Q1831: playing a token IS playing a Digimon by an effect, so the effect-play
    /// prohibitions bar it — read against the player whose effect is executing the play, not
    /// against `player` (Q3652: a locked opponent's field may still receive one).
    CreateToken {
        player: Pid,
        token: CardId,
        count: u8,
    },
    /// Schedule a signed memory change at each end timing of the current turn.
    /// Retained through postponed ends and cleared at actual handover.
    /// Q5524/Q5525 by analogy; a direct ruling for memory changes is pending.
    GainMemoryAtEndOfTurn {
        player: Pid,
        delta: i32,
    },
    /// M1 (BT6-087 Tai Kamiya / BT6-088 Matt Ishida): "at the END OF THE TURN, delete
    /// `iid`." THIS op only SCHEDULES the deletion — its handler pushes `iid` onto
    /// [`crate::Game::pending_eot_deletes`] with NO immediate delete (and no event yet). The card's
    /// `run` is responsible for the §15-3/Q1474 CONDITION snapshot (it emits this op only when "you
    /// had ≥1 security card" held at resolution); the op itself pushes unconditionally. The queued
    /// iid is deleted at the genuine turn handover (`Sim::apply_pending_eot_deletes`) through the
    /// normal delete path, so it co-orders with the other end-of-turn pendings (§15-4 / Q5525) and
    /// the deletion emits `ClientEvent::Deleted` + fires `[On Deletion]` / `When::OnAnyDeletion`. An
    /// out-of-range / already-gone iid is a harmless no-op at drain time. The direct sibling of
    /// [`Op::GainMemoryAtEndOfTurn`] (memory) and the `pending_eot_returns` return-at-handover.
    DeleteAtEndOfTurn {
        iid: I::Instance,
        duration: EndOfTurnDuration,
    },
    /// A2 (BT13-089 Ravemon): "at the NEXT end of your opponent's turn, you may play 1
    /// `card` from your trash without paying the cost." Ravemon's `[End of Your Turn]` pays "by
    /// deleting THIS Digimon" as the cost (a separate `Op::Delete` in the same batch), so the
    /// schedule must OUTLIVE the gone instance → this op pushes a [`crate::FuturePlay`] onto the
    /// game-level [`crate::Game::pending_future_play`] with `when_turn_count = turn_count + 1` (the
    /// controller's next opponent turn-end) and `controller` = the effect controller. Drained at the
    /// `When::EndOfOpponentTurn` dispatch (`Sim::drain_future_plays`) as an OPTIONAL ("you may")
    /// free play of the named card from `from_zones`. The card's `run` owns the §15-7 "by deleting"
    /// cost + the [Bird]/[Avian]-under condition (this op pushes unconditionally, like
    /// [`Op::DeleteAtEndOfTurn`]). `from_zones` should list only Hand/Trash (others are ignored).
    ScheduleFuturePlay {
        card: CardId,
        from_zones: Vec<Zone>,
        /// 「登場させる」 (EX4-058/071) vs 「登場できる」 (BT13-089): a mandatory schedule is played
        /// without the "you may" question when it comes due (§15-1-2).
        mandatory: bool,
    },
    /// Reserve a played instance's departure at the next eligible turn-end timing (§18-1).
    /// `when_turn_count` is an earliest turn, and `at` selects the original controller's side.
    /// First-only processing is consumed even if prevented (Q5534); `repeat` retains each
    /// matching timing's processing (Q5561/Q5744). ReturnTopToHand returns only the top card
    /// and trashes the digivolution cards (Q2675/Q2770).
    ScheduleFutureLeave {
        iid: I::Instance,
        repeat: bool,
        when_turn_count: u32,
        kind: FutureLeaveKind,

        at: FutureLeaveAt,
    },
    /// (BT1-105 Blast Fire): "change the ORIGINAL DP of `iid` to `value`" for
    /// `duration` — pushes a `BuffKind::SetBaseDp(value)` instance buff (surfacing
    /// `Modifier::BaseDp`, the LAST of which becomes the base in `effective_dp_from`). "your /
    /// opponent's next turn" durations resolve against the effect controller, like `Op::ModifyDp`.
    /// Emits `ClientEvent::DpChanged`. No-op for an unknown iid.
    SetBaseDp {
        iid: I::Instance,
        value: i32,
        duration: DurationData<I>,
    },
    /// N4 (BT12-092 Marcus Damon): make the TAMER `iid` "also treated as a `dp`-DP Digimon
    /// that can't digivolve" for `duration` ("for the turn", `Duration::ThisTurn`). Pushes TWO buffs
    /// on `iid`: a [`crate::BuffKind::TreatTamerAsDigimon`] (surfacing [`Modifier::TreatedAsDigimon`],
    /// the single-source attack/§17/`effective_dp` read) AND a [`crate::BuffKind::Restrict`]
    /// ([`Restriction::Digivolve`]) for the "can't digivolve" rider. Q2227 summoning-sickness (a Tamer
    /// PLAYED this turn still can't attack) is honoured for free by the instance's existing
    /// `played_this_turn` / `entered_turn` gates — this op confers no attack permission, only Digimon
    /// status. Emits `ClientEvent::DpChanged` (the Tamer now has DP). No-op for a non-Tamer / unknown
    /// `iid` (a real Digimon never needs treating-as, and the marker must not leak DP onto one).
    TreatTamerAsDigimon {
        iid: I::Instance,
        dp: i32,
        duration: DurationData<I>,
    },
    /// M1 (BT11-043 KingSukamon): OVERRIDE the §2 ORIGINAL card info of EACH `target` for
    /// `duration` — "change 1 of your opponent's Digimon into a white Digimon with 3000 DP and an
    /// original name of [Sukamon]" (Q2080). Pushes ONE [`crate::BuffKind::OverrideCardInfo`] per
    /// target carrying the present fields: `name` REPLACES the original name (for all §2-3 / A7 name
    /// matching), `colors` REPLACES the original colour set (Q2080 white), `base_dp` REPLACES the
    /// printed base DP (Q2083: +DP buffs still stack on top). An absent field (`None` / empty
    /// `colors`) leaves that property untouched. Q2083: the override is instance-keyed, so it
    /// survives digivolve / top-card trash. Q2084: a DP override on a card with NO DP grants none
    /// where none exists — the `base_dp` half is dropped at push time for such a target (`name` and
    /// `colors` still apply), so no dormant override is left to wake up if the card gains DP later.
    /// "Has DP" is [`crate::has_dp`], NOT the printed field: a card whose DP comes from a treat-as
    /// grant HAS DP (§15-12-1) and its override does take effect. "your/opponent's next
    /// turn" durations resolve against the EFFECT CONTROLLER (like `Op::ModifyDp`). §15-1-3: an
    /// opponent-Digimon-effect can't override an immune target — that target is skipped. Emits ONE
    /// rich [`crate::ClientEvent::CardInfoChanged`] per target actually changed. No-op for an unknown
    /// iid. The `name`/`colors` are OWNED (serde-safe — they ride into the serialized buff).
    OverrideCardInfo {
        targets: Vec<I::Instance>,
        name: Option<crate::NameOverride>,
        colors: Vec<Color>,
        base_dp: Option<i32>,
        duration: DurationData<I>,
    },
    /// (BT1-084 Omnimon): return the digivolution card at `stack_index` (which must be
    /// strictly BELOW the top) of `host`'s stack to its OWNER's hand. The under-card is FACE UP
    /// (public, §4-4), so it is NAMED in a reused `ClientEvent::Moved { BattleArea → Hand }`.
    /// Mirror of [`Op::PlayUnderCardAsDigimon`] (destination = hand). No-op for an unknown host,
    /// a stack with no digivolution cards, or an out-of-range / top `stack_index`.
    ///
    /// M8 (BT8-112 Imperialdramon Paladin Mode): `to_deck_bottom: true` routes the
    /// under-card to the **bottom of its owner's deck** (`Vec` head, index 0) instead of the hand —
    /// "return 1 … from this Digimon's digivolution cards to the bottom of its owner's deck" (paid as
    /// a cost). A deck destination is HIDDEN, so the `Moved { BattleArea → DeckBottom }` is count-only
    /// (not named), unlike the public hand return. The hand-add `When::CardAddedToHand` fires only on
    /// the hand route. `#[serde(default)]` keeps every pre-field serialized op loadable (`false` = the
    /// original hand return).
    ReturnDigivolutionCardToHand {
        card: SelectedUnderCardData<I>,

        to_deck_bottom: bool,
    },

    /// M6 (BT9-111 Alphamon: Ouryuken): return the digivolution cards at `stack_indices`
    /// (stack positions, bottom = 0; only those strictly BELOW the top are digivolution cards) of
    /// `host` to the BOTTOM of their owner's deck, in one go ("return up to 7 … from this Digimon's
    /// digivolution cards to the bottom of your deck"). The multi-index deck-bottom sibling of
    /// [`Op::ReturnDigivolutionCardToHand`] `{ to_deck_bottom: true }` — looping the single op would
    /// invalidate indices and the card gains memory ONCE for the whole batch, so a dedicated multi op
    /// is cleaner. Mirrors [`Op::TrashDigivolutionAt`]'s removal discipline: top index / out-of-range
    /// silently skipped, deduped, removed HIGH→LOW so the surviving positions stay valid. A deck
    /// destination is HIDDEN (the cards were public under-cards, but go face-down into the deck), so
    /// the display fact is count-only `Moved { BattleArea → DeckBottom }`. The card's `run` emits an
    /// `Op::GainMemory { delta: count }` afterward (1 memory per card returned). No-op for an unknown
    /// host or an empty index list.
    ReturnDigivolutionCardsToDeckBottom {
        order: PlacementOrder,
        host: I::Instance,
        cards: UnderCardSetData<I>,
    },

    /// F (BT1-089 Mimi): effect-driven §6-4 HATCH — hatch the top Digi-Egg into `player`'s
    /// breeding area (only when it is empty and the egg deck is non-empty). Reuses the same
    /// `Sim::try_hatch` the breeding phase uses (emit `Moved{EggDeck→Breeding}`). No-op for
    /// `player >= 2` or when ineligible.
    HatchDigiEgg {
        player: Pid,
    },
    /// Move the player's first eligible breeding Digimon to the battle area.
    MoveBreedingToBattle {
        player: Pid,
    },
    /// Move this exact breeding Digimon; never substitute another eligible instance.
    MoveBreedingInstanceToBattle {
        iid: I::Instance,
    },
    /// Move this battle-area Digimon intact to its owner's empty breeding area.
    MoveBattleInstanceToBreeding {
        iid: I::Instance,
    },
    /// §1-2-6 / Q2897: declares the effect controller the winner; the first verdict ends play.
    WinGame {
        player: Pid,
    },
    /// Play into an empty breeding area. No On Play/played triggers (Q2530/Q2531).
    PlayHandCardToBreeding {
        player: Pid,
        hand_index: usize,

        payment: Payment,
    },
    /// Trash-source breeding play; source-zone effect locks still apply (Q2533).
    PlayTrashCardToBreeding {
        player: Pid,
        trash_index: usize,

        payment: Payment,
    },
    /// G (BT1-109 Smashed Potatoes): set `player`'s one-shot CONDITIONAL digivolve-cost
    /// discount ("the next time you would digivolve a green Digimon from level 5 to level 6,
    /// decrease the cost by 4") — stores `cond` in [`crate::Game::next_digivolve_discount_cond`].
    /// Applied in `Reader::digivolve_costs` only when the in-flight digivolve matches the
    /// condition; consumed by the matching standard digivolve; reset at turn end. No-op for
    /// `player >= 2`.
    SetNextDigivolveDiscountConditional {
        player: Pid,
        cond: DigivolveDiscountCond,
    },
    /// NEW-8 (BT3-099 We Have to Stop Fighting!): set the turn-level "Neither player's
    /// Digimon can be deleted in battle for the turn" flag ([`crate::Game::no_battle_deletion_this_turn`]).
    /// Consulted at the single `Sim::delete` choke for `Cause::Battle`; reset at turn end.
    SetNoBattleDeletionThisTurn,
    /// M5 (BT8-097 Crimson Blaze): set the turn-level "`player` can't play Digimon by
    /// effects until the end of their turn" flag ([`crate::Game::cant_play_digimon_by_effect`]) —
    /// `player` is the EFFECT CONTROLLER's OPPONENT ("your opponent can't…"; the card computes
    /// `1 - controller`). Consulted at every effect-driven Digimon-play choke
    /// (`Reader::cant_play_digimon_by_effect`); the normal play-from-hand / digivolve are NOT plays "by
    /// an effect" and stay legal. Reset at the locked player's turn handover (so a lock set on the
    /// opponent's turn — BT8-097's `[Main]` — lapses at the genuine end of that turn, Q1776). No-op
    /// for `player >= 2`.
    SetOpponentCantPlayDigimonByEffect {
        player: Pid,
    },
    /// M4 (EX3-012 Volcanicdramon, Q6508): set the turn-level "`player` can't play Digimon
    /// with ≤`dp` DP until the end of their turn" flag
    /// ([`crate::Game::cant_play_digimon_under_dp_by_effect`]) — the DP-thresholded ONE-SHOT twin of
    /// [`Op::SetOpponentCantPlayDigimonByEffect`]. `player` is the EFFECT CONTROLLER's OPPONENT (the
    /// card computes `1 - controller`). Folded into `Reader::cant_play_digimon_under_dp`, so it gates
    /// the same hard-play + effect-play + breeding chokes (Q6508). Reset at the locked player's turn
    /// handover. No-op for `player >= 2`.
    SetOpponentCantPlayDigimonUnderDpByEffect {
        player: Pid,
        dp: i32,
    },
    /// GAP-14move (EX7-014 Volcanicdramon): set the turn-level "`player` can't MOVE Digimon
    /// with ≤`dp` DP (the §6-4-1-2 breeding→battle promotion) until the end of their turn" flag
    /// ([`crate::Game::cant_move_digimon_under_dp_by_effect`]). The MOVE half of "can't play or move";
    /// EX7-014 emits this ALONGSIDE [`Op::SetOpponentCantPlayDigimonUnderDpByEffect`] (the play half).
    /// Kept a SEPARATE flag because EX3-012 / BT14-017 lock only PLAYS — reusing the play reader here
    /// would wrongly bar their ≤DP breeding Digimon from graduating. `player` = the effect controller's
    /// OPPONENT (`1 - controller`). Consulted only at `Sim::breeding_move_candidate`. Reset at the
    /// locked player's turn handover. No-op for `player >= 2`.
    SetOpponentCantMoveDigimonUnderDpByEffect {
        player: Pid,
        dp: i32,
    },
    /// G-B (BT20-020 Imperialdramon: Fighter Mode, Q6245): set the turn-level "`player`
    /// can't play TAMERS by effects until the end of their turn" flag
    /// ([`crate::Game::cant_play_tamer_by_effect`]) — the Tamer twin of
    /// [`Op::SetOpponentCantPlayDigimonByEffect`] (`player` = the effect controller's OPPONENT,
    /// computed `1 - controller`). Consulted at the card-aware effect-play choke
    /// (`Reader::cant_effect_play_card`, Tamer branch); Q6245 covers effect-plays into breeding too.
    /// Reset at the locked player's turn handover. No-op for `player >= 2`.
    SetOpponentCantPlayTamerByEffect {
        player: Pid,
    },
    /// P2-1 (BT20-037 Chaosmon: Valdur Arm, Q4348): set the turn-level "`player` can't
    /// activate [On Play] effects until the end of their turn" flag
    /// ([`crate::Game::cant_on_play_effects_by`]) — the player-scoped twin of the per-instance
    /// `Restriction::OnPlayEffects`. The per-instance grant only catches cards present when the box
    /// resolved; this also bars a card the locked player PLAYS LATER that turn (Q4348). `player` is the
    /// effect controller's OPPONENT (the card computes `1 - controller`). Consulted at the single
    /// `Sim::emit_trigger` `Event::Played` choke; reset at the locked player's turn handover. No-op for
    /// `player >= 2`.
    SetOpponentCantActivateOnPlay {
        player: Pid,
    },
    /// M4 (BT9-103 Kongou): set the turn-level "`player` can't add cards to security stacks
    /// by their effects until the end of their turn" flag ([`crate::Game::no_effect_security_adds_for`])
    /// — `player` is the EFFECT CONTROLLER's OPPONENT (Kongou computes `1 - controller`). The
    /// structural twin of [`Op::SetOpponentCantPlayDigimonByEffect`]: consulted at every effect-driven
    /// security-add choke (Q1908 — the effect still RUNS, the add is no-op'd; a §13 check is never
    /// locked); RESET at the locked player's turn handover. No-op for `player >= 2`.
    SetOpponentCantAddSecurityByEffect {
        player: Pid,
    },
    /// M5 (EX3-073 Imperialdramon: Fighter Mode): set the turn-level "none of `player`'s
    /// OPPONENT's [Security] effects can activate for the turn" flag
    /// ([`crate::Game::security_effects_suppressed_by`]) — `player` is the EFFECT CONTROLLER itself
    /// (the SUPPRESSOR; the card passes `controller`). Broadens the option-only
    /// `Modifier::SuppressCheckedOptionSecurity` to every security card type, read in
    /// `Sim::security_check`. RESET at the SUPPRESSOR's own turn handover ("for the turn"). No-op for
    /// `player >= 2`.
    SuppressOpponentSecurityEffects {
        player: Pid,
    },
    /// NEW-4 (BT3-103 Hidden Potential Discovered!): register the one-shot INTERACTIVE
    /// ＜Digisorption＞ window ([`crate::Game::next_digisorption_window`]) — "the next time one of
    /// your green Digimon digivolves this turn, you may suspend 1 of your Digimon to reduce the
    /// digivolution cost by 5". Offered (pool-4) in `Sim::poll_would_digivolve`, consumed on the
    /// first matching digivolve, reset at turn end.
    SetNextDigisorptionWindow {
        window: PendingDigisorptionWindow,
    },
    /// M13 (BT4-098 Atomic Inferno `[Security]`) + M8 (BT5-103 A Blazing Storm):
    /// push a SOURCELESS timed aura ([`crate::TimedAura`]) — "all of your Digimon [WITH ＜req＞] get
    /// +`dp` DP and/or gain `keyword` until the end of your next turn" (incl. later-entering Digimon,
    /// Q1255). The `duration`'s "next turn" authoring value is resolved at apply time against
    /// `controller` (like `Op::GrantKeyword`), then stored on [`crate::Game::timed_auras`]; the single
    /// `collect_modifiers` lands the DP/keyword on every gated one of `controller`'s battle Digimon
    /// while it lives, and it ages at turn-end. BT4-098 = `{dp: 0, keyword: Some(SecAtk+1),
    /// requires_keyword: None}`; BT5-103 = `{dp: 1000, keyword: Some(Blocker), requires_keyword:
    /// Some(Reboot)}`. No-op for an out-of-range `controller`.
    ///
    /// (§15-15-5): the apply site records the RESOLVING effect's
    /// [`crate::EffectProvenance`] on the stored aura (never a field of this op — card files
    /// cannot mis-thread it), so the read-time dormancy gate silences the aura's continuous
    /// payloads for a recipient the effect does not affect, exactly as it silences a
    /// per-instance buff.
    AddTimedAura {
        suspended: Option<bool>,

        recipient: Option<AuraRecipient>,
        controller: Pid,
        /// The DP bonus (`0` = none).
        dp: i32,
        /// The keyword granted (`None` = none).
        keyword: Option<Kw>,
        /// If `Some`, the aura lands ONLY on a recipient that already has this keyword (BT5-103
        /// ＜Reboot＞). `None` = unconditional (BT4-098).
        requires_keyword: Option<Kw>,
        /// M12 (BT10-016): if `Some`, the aura ALSO grants the "may attack unsuspended
        /// Digimon" permission (`Modifier::AttackUnsuspended(scope)`) to every gated recipient for the
        /// window. `None` = no permission (BT4-098/BT5-103). `#[serde(default)]` keeps pre-M12 saves
        /// loadable (resume as `None`).
        attack_unsuspended_scope: Option<AttackUnsuspendedScope>,
        /// (BT25-028 Dianamon, Q6294/Q6295): if `Some(r)`, the aura ALSO bars every gated
        /// recipient DIGIMON from `r` while it lives ("none of your opponent's Digimon with 1 or
        /// fewer digivolution cards can suspend until their turn ends") — surfaced as the same
        /// `Modifier::Restrict(r)` a per-instance buff contributes, so the single
        /// `restriction_active` choke picks it up at every gate, incl. later entrants (Q6294).
        /// `#[serde(default)]` keeps legacy serialized ops loadable (resume as `None`).
        restriction: Option<Restriction>,
        /// NEW-3' (EX12-059 Machinedramon ACE, Q6859): if `Some(i)`, the aura ALSO
        /// grants every gated recipient the protection `i` while it lives ("your opponent's
        /// effects can't trash any of your Digimon's stacked cards until their turn ends" —
        /// board-wide-yours incl. later entrants, the Q6294 discipline) — surfaced as the SAME
        /// `Modifier::Immune(i)` a per-instance `BuffKind::Immune` contributes, so every
        /// existing immunity choke picks it up. `#[serde(default)]` keeps legacy
        /// serialized ops loadable (resume as `None`).
        immunity: Option<Immunity>,
        /// (BT25-028): if `Some(n)`, the aura lands ONLY on recipients with `n` or fewer
        /// §4-3-2 digivolution cards — re-evaluated live at every read, so a recipient stacking
        /// past `n` mid-window is freed (Q6295). `#[serde(default)]` keeps legacy serialized
        /// ops loadable (resume as `None` = unconditional).
        max_digivolution_cards: Option<usize>,
        /// (BT9-102, Q1907): if `Some(n)`, the aura lands ONLY on recipients whose top card
        /// is level `n` or higher ("all of your LEVEL 6 Digimon …"). `#[serde(default)]` keeps
        /// legacy serialized ops loadable (resume as `None` = unconditional).
        min_level: Option<u8>,
        /// (BT9-102, Q1907): the upper half of the level criterion (`Some(n)` = level `n` or
        /// lower). With `min_level` it pins an EXACT level — "all of your level 6 Digimon" needs both
        /// bounds, since Lv.7 Digimon exist. `#[serde(default)]` keeps legacy ops loadable.
        max_level: Option<u8>,
        /// (BT9-102, Q1907): if `Some(t)`, the aura lands ONLY on recipients whose top card
        /// has trait `t` ("… with [Machine] in their traits"), read through `base_traits` (§A7
        /// rule-traits count). `#[serde(default)]` keeps legacy serialized ops loadable.
        required_trait: Option<String>,
        /// NEW-2 (EX1-068 Ice Wall!, Q3255/Q3256): if `Some((source, idx))`, the aura ALSO
        /// grants that (card, effect-index) TRIGGERED effect to every gated recipient for the window
        /// ("all of your opponent's Digimon gain '[When Attacking] Lose 2 memory'") — surfaced by
        /// `collect_responders` (the trigger sweep), covering later entrants (Q3256). `None` = no
        /// granted effect (every pre-NEW-2 aura). `#[serde(default)]` keeps pre-NEW-2 serialized ops
        /// loadable (resume as `None`).
        effect: Option<(CardId, usize)>,
        /// (BT23-035 Dynasmon, Q5293): which side the aura lands on relative to
        /// `controller` — `AuraSide::Opponent` = "all of your OPPONENT's Digimon get … for the
        /// turn" (covering opponent Digimon that enter LATER in the window). `#[serde(default)]`
        /// keeps every legacy serialized op loadable (resume as `Own`, the original scope).
        side: AuraSide,
        duration: DurationData<I>,
    },
    /// A period modifier whose recipients are live battle Digimon, including later entrants.
    /// Shares the timed aura's provenance, budgeted recipient gates and expiry.
    AddTimedDigimonAura {
        max_level: Option<u8>,

        suspended: Option<bool>,
        controller: Pid,
        dp: i32,
        restriction: Option<Restriction>,
        max_digivolution_cards: Option<usize>,
        side: AuraSide,
        duration: DurationData<I>,
    },
    /// Adjust the play costs of battle Digimon for a period, including later entrants.
    /// Uses the same timed aura and effect provenance as other period modifiers.
    AddTimedPlayCost {
        controller: Pid,
        delta: i32,
        side: AuraSide,
        duration: DurationData<I>,
    },
    /// Apply a period restriction to all recipients whose current play cost meets the threshold.
    /// Uses the same timed aura, provenance, duration and modifier fold as AddTimedAura.
    AddTimedPlayCostRestriction {
        controller: Pid,
        max_play_cost: i32,
        restriction: Restriction,
        side: AuraSide,
        duration: DurationData<I>,
    },
    /// NEW-1 (EX1-072 Emergency Program Shutdown!, Q3265/Q3266): push a sourceless timed
    /// "`player` can't use Option cards" lock onto [`crate::Game::timed_option_locks`] — the
    /// duration-bounded, Game-level sibling of `RuleLock::OpponentUseOption` (an Option can't hold a
    /// field-source lock, §9-1-5). `player` is the LOCKED player (the effect controller's opponent,
    /// computed `1 - controller`); `duration`'s "next turn" value is resolved at apply time relative
    /// to `player`. Consulted by the ONE `option_use_locked` reader (so both `Action::UseOption` and
    /// the effect-driven `Op::UseOptionFree` are gated); an Option's own `[Security]` effect and a
    /// ＜Blast Digivolve＞ counter are NOT "using an Option" and stay legal. No-op for `player >= 2`.
    LockOpponentOption {
        player: Pid,
        duration: DurationData<I>,
    },
    /// Resolve a matching held box, or a referenced card's printed Top box, inline
    /// before the parent continues (§15-15-7). `invocation` supplies the acting instance
    /// and whether all matching boxes must resolve; optional By conditions remain optional.
    /// Multiple candidates are chosen in order; no eligible box reports no activation.
    ActivateEffectBox {
        target_iid: I::Instance,

        invocation: EffectInvocationData<I>,
        /// Which timing the invoked box must declare — always [`crate::When::WhenDigivolving`] for the
        /// BT10 cards, but threaded so the op stays a generic "invoke a box of this kind" primitive.
        when: When,
        /// Scan printed Top boxes on under-cards when borrowing their text. With no
        /// positional restriction and `false`, use the instance's actually held boxes,
        /// including inherited, installed and absorbed effects.
        include_under: bool,
        /// M2 (BT15-102 Apocalymon): when `true`, the ONLY candidate is the stack's BOTTOM
        /// card (index 0) — "activate 1 [On Play] effect on THAT card" where "that card" is the card
        /// the run just placed as `target_iid`'s bottom digivolution card via
        /// [`Op::PlaceTrashCardsUnder { below_top: false }`]. Without this, `include_under` would also
        /// offer the other under-cards' `[On Play]` boxes (Apocalymon buries Dark Masters on play).
        /// Takes precedence over `include_under` (which it implies). `#[serde(default)]` keeps every
        /// pre-field serialized op loadable (`false` = the original top/all-under behaviour).
        only_bottom: bool,
        /// M4 (EX9-073 Machinedramon): when `true`, the ONLY candidate is the TOP-UNDER card
        /// (`stack[len-2]`, directly below the active top) — "activate 1 [On Play] effect on the placed
        /// card" where the card was just placed as `target_iid`'s TOP digivolution card via
        /// [`Op::PlaceTrashCardsUnder { below_top: true }`] / a hand top-place. The top-position mirror
        /// of `only_bottom`; likewise takes precedence over `include_under`. No candidate when the stack
        /// has fewer than 2 cards. `#[serde(default)]` keeps pre-field ops loadable (`false` = original).
        only_top_under: bool,
    },
    /// Invoke one Security box printed on this battle instance's face, inline.
    /// The physical face owns the allowance; this does not check a security card.
    ActivateOwnSecurityEffectBox {
        iid: I::Instance,
    },
    /// Resolve a printed Top box of a face-up security card inline (§15-15-7).
    /// `invocation.as_this_effect` names the actor; the security card supplies the text.
    /// Missing, face-down or ineligible cards report no activation.
    ActivateSecurityEffectBox {
        invocation: EffectInvocationData<I>,
        player: Pid,
        sec_index: usize,
        when: When,
    },
    /// Reveal all security, let the activating player choose one for its owner's destination,
    /// then return the rest face down and shuffle (§15-15-3; Q2009/2010).
    RevealAllSecurityChoose {
        player: Pid,
        destination: RevealedSecurityDestination,
    },
    /// Q2040: grant this Digimon permission to replace one DigiXros material this turn.
    /// Each permitted physical copy fills one slot. No-op for an unknown iid.
    GrantXrosWildcard {
        iid: I::Instance,
    },
    /// Grant `count` additional Alliance copies to each target for `duration`.
    /// The old buff representation remains readable; every copy triggers independently.
    GrantAllianceExtra {
        targets: Vec<I::Instance>,
        count: u8,
        duration: DurationData<I>,
    },
    /// M9a (BT10-104 Immortal Ruler): an EFFECT-driven DigiXros — play the DigiXros card
    /// at `trash_idx` of `player`'s TRASH, placing `materials` under it (TRASH materials allowed,
    /// §7-2). Routes through the SAME `Sim::digixros_core` as the player `Action::DigiXros`
    /// (`trash_allowed = true`), so material matching / cost reduction / placement / `[On Play]` are
    /// one path. No-op if the trash card declares no `[DigiXros]` or the materials don't fit.
    DigiXrosFromTrash {
        player: Pid,
        trash_idx: usize,
        materials: Vec<XrosMaterialData<I>>,
    },
    /// M9c (BT10-089 Akari / BT10-090 Zenjiro): FREE-play a FACE-UP card stored under
    /// `tamer` (at `stack_idx`, which must sit BELOW the Tamer top) onto the field as a Digimon.
    /// Mirrors [`Op::PlayUnderCardAsDigimon`] (`free = true`), reusing [`Sim::enter_played_card`].
    /// No-op for an unknown/non-owned `tamer`, an out-of-range / at-or-above-top `stack_idx`.
    PlayUnderTamerCardAsDigimon {
        card: SelectedUnderCardData<I>,
    },
    /// M9d (BT10-012/015/026): move a FACE-UP card stored under `src_tamer` (at `src_idx`,
    /// below the Tamer top) to under the Digimon `dest_host` as a digivolution card (§4-4-2; not a
    /// digivolution, §8-1-2-7 — no `[When Digivolving]`). `bottom` = at the stack bottom (index 0)
    /// vs directly below the active top. Fires [`crate::Event::UnderPlaced`] on the host (so a host
    /// `When::WhenUnderPlaced` reacts, mirroring [`Op::PlaceHandCardUnderAsDigivolution`]). No-op for
    /// an unknown `src_tamer`/`dest_host`, an out-of-range / at-or-above-top `src_idx`, or
    /// `src_tamer == dest_host`.
    PlaceUnderTamerStackCardUnderDigimon {
        card: SelectedUnderCardData<I>,
        dest_host: I::Instance,
        bottom: bool,
    },
    /// M9e (BT10-093 Yuu Amano): STAGE the cards at `sources` (face-up cards stored under
    /// the player's Tamers) to become the BOTTOM digivolution cards of the card currently being
    /// played from hand. The cost-op of BT10-093 box1's `When::WouldBePlayed` reduction ("place any
    /// number of purple cards from under your Tamers under this card; reduce the play cost by 2 for
    /// each"): it REMOVES the chosen cards from under their Tamers and pushes them into
    /// [`crate::Game::pending_play_under_cards`], which `Sim::play_from_hand` drains into the new
    /// instance after paying the (reduced) cost. The matching `Replace::ReducePlayCost(2 * count)`
    /// is returned alongside by the card's `run`. Each source is `(tamer_iid, stack_idx)` (below the
    /// Tamer top); an out-of-range / vanished source is skipped (so the staged count matches what was
    /// actually removed). No-op outside a `play_from_hand` (nothing drains the buffer).
    StagePlayUnderTamerCards {
        order: PlacementOrder,
        player: Pid,
        sources: Vec<SelectedUnderCardData<I>>,
    },
    /// G7 (BT12-112 Shoutmon X7:SM Q2249/2250): STAGE the TOP card of a BATTLE-area instance
    /// `source` to become a BOTTOM digivolution card of the card currently being played from hand. The
    /// cost-op of X7:SM's `When::WouldBePlayed` reduction ("by placing 1 [Shoutmon] FROM PLAY as a
    /// digivolution card of this Digimon, reduce the play cost by 1"): it REMOVES the whole `source`
    /// instance from the field (Q2250: its OWN digivolution cards + links are trashed, §4-7-8) and
    /// pushes its TOP card into [`crate::Game::pending_play_under_cards`], which `Sim::play_from_hand`
    /// drains into the new instance after paying the (reduced) cost. The matching
    /// `Replace::ReducePlayCost(1)` is returned alongside by the card's `run`. The battle-source mirror
    /// of [`Op::StagePlayUnderTamerCards`]. No-op for an unknown / non-field `source`, or outside a
    /// `play_from_hand` (nothing drains the buffer).
    StagePlayBattleCardUnder {
        source: I::Instance,
    },
    /// M2 (BT15-102 Apocalymon): STAGE the cards at `indices` of `player`'s TRASH to become
    /// BOTTOM digivolution cards of the card currently being played from hand. The trash-source mirror
    /// of [`Op::StagePlayBattleCardUnder`] / [`Op::StagePlayUnderTamerCards`]: it REMOVES the chosen
    /// trash cards (high→low so earlier removals don't shift later ones) and pushes them into
    /// [`crate::Game::pending_play_under_cards`], which `Sim::play_from_hand` drains after paying the
    /// (reduced) cost. The matching `Replace::ReducePlayCost(4 * count)` is returned alongside by the
    /// card's `run` over the same count it staged. An out-of-range index is skipped (so the staged
    /// count matches what was removed). No-op for an out-of-range `player` or outside a
    /// `play_from_hand` (nothing drains the buffer).
    StagePlayTrashCardsUnder {
        player: Pid,
        indices: Vec<usize>,
    },
    /// NEW-4 (EX10-061 Apocalymon): the SECURITY-source mirror of
    /// [`Op::StagePlayTrashCardsUnder`] — STAGE the cards at `indices` of `player`'s SECURITY stack to
    /// become BOTTOM digivolution cards of the card currently being played from hand ("by placing 1 of
    /// each face-up [Dark Masters] card with different names from your security stack under this card,
    /// reduce the play cost by 4 for each"). REMOVES the chosen security cards (high→low so earlier
    /// removals don't shift later ones) and pushes their ids into
    /// [`crate::Game::pending_play_under_cards`], which `Sim::play_from_hand` drains after paying the
    /// (reduced) cost. The matching `Replace::ReducePlayCost(4 * count)` is returned alongside by the
    /// card's `run` over the same count it staged. Apocalymon places FACE-UP cards, so the staged ids
    /// are public. An out-of-range index is skipped. No-op for an out-of-range `player` or outside a
    /// `play_from_hand` (nothing drains the buffer).
    StagePlaySecurityCardsUnder {
        order: PlacementOrder,
        player: Pid,
        indices: Vec<usize>,
    },
    /// B2 (review, BT10-107 Buzzing Fist `[Main]`): MOVE the card at `trash_index` of
    /// `player`'s trash to FACE UP under `tamer` — into its `Instance::stack` BELOW the top (§4-4-2
    /// bottom), as a public DigiXros material ("place 1 [Bagra Army] Digimon from your trash under one
    /// of your Tamers"). The single primitive for a TRASH→under-Tamer FACE-UP placement (contrast
    /// [`Op::PlaceUnderTamerFromHand`], hand-sourced). It REMOVES from the trash itself (so the card
    /// can't be both in the trash and under the Tamer), then inserts it; §4-4 a card under a Tamer is
    /// public, so the placement emits a NAMED `DigivolutionAdded` and fires the M10 `PlacedUnderTamer`
    /// self-trigger. No-op for an out-of-range `player`/`trash_index` or an unknown / non-Tamer
    /// `tamer` top (the card stays in the trash) — never a panic.
    PlaceTrashCardUnderTamer {
        player: Pid,
        trash_index: usize,
        tamer: I::Instance,
    },
    /// GG1 (BT13-007 King Drasil_7D6 box3): reveal the TOP card of the controller's
    /// Digi-Egg deck and place it as the BOTTOM digivolution card of `host` (§4-4-2 index 0). Q2263
    /// mandatory-as-possible; Q2265 a placed-under card is NOT "processed" (a card placed from the
    /// egg deck under a host never leaves play → no ＜Overflow＞ / `[On Play]`). The host is resolved
    /// via `find_field_instance` (BATTLE first, then BREEDING) so a breeding-area King Drasil can be
    /// the host. The reveal is public — the placement emits a NAMED `ClientEvent::DigivolutionAdded`
    /// and fires the host's `When::WhenUnderPlaced` self-trigger (the single under-add choke, like
    /// every other place-under op). No-op for an unknown host or an empty Digi-Egg deck.
    RevealEggDeckTopUnderHost {
        host: I::Instance,
    },
    /// (BT22-007 Mother Eater `{Breeding}[Start of Your Main Phase]`): place the TOP card of
    /// the controller's Digi-Egg deck as the TOP digivolution card of `host` (§4-4-2: the position
    /// just under the host's own top card). The card's `run` already LOOKED at the egg-deck top
    /// (Q4856: a private look, not a public reveal) and gated it to a [Mother Eater] the player CHOSE
    /// to place — so this op unconditionally moves that top egg. Placement is public (Q4856: "you must
    /// reveal the card to be placed"), so it emits a NAMED `ClientEvent::DigivolutionAdded` and fires
    /// the host's under-placed self-trigger (the single under-add choke). Distinct from
    /// [`Self::RevealEggDeckTopUnderHost`] (King Drasil): that reveals-then-places at the BOTTOM
    /// unconditionally; this places at the TOP after a card-side name/optional gate. Host resolved via
    /// `find_field_instance` (breeding-area Mother Eater). No-op for an unknown host / empty egg deck.
    PlaceEggDeckTopAsTopDigivolution {
        host: I::Instance,
        egg: InspectedEgg<I>,
    },
    /// (BT22-007 Mother Eater `{Breeding}[Start of Your Main Phase]`): play up to `count`
    /// digivolution cards of `host` whose name is `name`, from `host`'s digivolution cards, as
    /// battle-area Digimon WITHOUT paying the cost (Q4859/4860: "3 or as many as possible" —
    /// mandatory count once opted in). Each play triggers `[On Play]` (§7-1 — the played [Mother
    /// Eater]s' delete effects fire, unlike a §6-4 hatch). The op RE-SCANS the stack each iteration
    /// (playing one removes it, so indices never go stale) — safe over the `host` whether it sits in
    /// the battle or breeding area (reuses `play_under_card_as_digimon`, host via
    /// `find_field_instance`). The ≥N-digivolution precondition is the CARD's gate. No-op for an
    /// unknown host / no matching under-card.
    PlayUpToNNamedFromDigivolution {
        host: I::Instance,
        /// The card name to play (owned — `Op` is serialized in a paused `Continuation`, so no
        /// `&'static str`; a card emits `name: "マザー・イーター".into()`).
        name: CardId,
        count: u8,
        optional: bool,
        /// §15-10 makes WHICH of the cards answering to `name` go a chosen one, and a card that
        /// emits one op per name raises one window per name. The label therefore belongs to the
        /// CARD (it knows the name in four languages, which the engine — storing Japanese names
        /// only — does not); owned for the same serde reason as `name`.
        pick: PromptRef,
    },
    /// BT22-080 Eater (Human Form) `[When Digivolving]`: move 1 digivolution card of `from_host`
    /// named `name` — the controller's choice, §15-10 — to the BOTTOM (§4-4-2 index 0) of
    /// `to_host`'s digivolution cards.
    /// "place 1 [Eater (Species Form)] from THIS Digimon's digivolution cards as the bottom
    /// digivolution card of your [Mother Eater] in the breeding area" — the source card is an
    /// under-card of a battle Digimon; the destination is a breeding-area [Mother Eater]. Both hosts
    /// resolve via `find_field_instance`; the moved card can't be `from_host`'s own top (only its
    /// digivolution cards are eligible). Public placement → emits `DigivolutionAdded` + the
    /// `to_host`'s under-placed self-trigger. No-op for an unknown host, no matching under-card, or
    /// `from_host == to_host`.
    MoveNamedDigivolutionCardToHostBottom {
        from_host: I::Instance,
        name: CardId,
        to_host: I::Instance,
        /// The card-authored label for the §15-10 choice of WHICH card answering to `name` moves.
        pick: PromptRef,
    },
    /// GG2 (BT13-033 MirageGaogamon:BM `[When Attacking]`): return cards from the OPPONENT
    /// of `chooser` to the BOTTOM of their deck WITHOUT looking, until that opponent has `keep` cards
    /// left in hand (Q2285/2286). The CHOOSER (`chooser`) picks positionally without seeing identities
    /// — the engine removes from the FRONT of the opponent's hand `Vec` (the chooser's pick is over
    /// blind slots, so any deterministic positional choice is faithful; the faces never reach the
    /// chooser). The owner MAY look before they hit the deck bottom (Q2286), but the engine has no
    /// per-seat reveal here, so the move is silent (count-only `Moved`). No-op if the opponent already
    /// has ≤ `keep` cards, or for an out-of-range `chooser`.
    BlindReturnOpponentHandToDeckBottom {
        chooser: Pid,
        keep: usize,
    },
    /// NEW-3 (EX10-059 DarknessBagramon `[On Play]`/`[When Digivolving]`): "Choose 1 card in
    /// your opponent's hand WITHOUT LOOKING and place it as any of THEIR Digimon's bottom digivolution
    /// card or under any of THEIR Tamers." `host` is an OPPONENT battle Digimon/Tamer the controller
    /// chose in the card's `run` (over its effect-affectable Digimon + Tamers, Q5163). The card is a
    /// BLIND positional pick — index 0 of the host OWNER's hand (the `BlindReturnOpponentHandToDeckBottom`
    /// convention), placed FACE UP as the §4-4-2 BOTTOM (index 0 — Q5162: below any existing under-cards)
    /// via [`Sim::place_hand_card_under_as_digivolution`]. Re-checks §15-1-3 immunity fail-closed
    /// (Q5163: an unaffected-by-effects sole host ⇒ nothing placed — a no-op, the card stays in hand).
    /// A Tamer host fires `PlacedUnderTamer` and does NOT grant the inherited effect (Q5164); a Digimon
    /// host fires the `WhenUnderPlaced` + opponent-observer sweeps (Q5166/Q5167: an OTHER Bagramon's
    /// `[All Turns]` `WhenOpponentDigivolvesOrStackAdded` observer fires from this placement). No-op for
    /// an unknown/immune host or an empty opponent hand.
    BlindPlaceOpponentHandCardUnder {
        host: I::Instance,
    },
    /// GG4 (BT13-046 Kentaurosmon `[On Play]`/`[When Digivolving]`): place the card at
    /// `index` of `player`'s hand into `player`'s own security stack FACE DOWN (§3-1-3-5). The
    /// card's `run` already revealed it (a public reveal) and checked it is yellow (Q2293 — a 2-colour
    /// card whose colours INCLUDE yellow qualifies); a non-yellow reveal returns it to the hand (a
    /// no-op for this op — the card simply isn't emitted).
    /// `bottom` (`#[serde(default)]` — `false` = TOP, the original GG4 behaviour, keeps every
    /// pre-field serialized op loadable): TOP = the `Vec` tail (the §13 check side); BOTTOM = index 0
    /// (the deck-end side, e.g. BT14-033/084/102 "place … at the bottom of your security stack").
    /// Fires the §16-6 `When::CardAddedToSecurity` trigger for `player`. The BT9-103 Kongou M4 lock
    /// (`no_effect_security_adds_for`) applies (this is an effect-driven security add). No-op for an
    /// out-of-range `player`/`index`.
    ///
    /// §3 (BT18-004 Puroromon / BT18-044 FunBeemon): `face_up` (`#[serde(default)]` — `false`
    /// = the original §3-1-3-5 face-down placement, keeps every pre-field serialized op loadable). When
    /// `true`, the card is placed FACE UP ("place 1 [Royal Base] card from your hand FACE UP as the
    /// bottom security card") — its `{Security}` effects are live and it is NAMED in the public `Moved`
    /// fact (§15-14-5). The smallest extension of this op (a destination-state flag) rather than a
    /// parallel near-duplicate op; both BT18 consumers pass `bottom: true, face_up: true`.
    PlaceHandCardOnSecurityTopFacedown {
        player: Pid,
        index: usize,

        bottom: bool,

        face_up: bool,
    },
    /// Delete a breeding Digimon with an explicitly breeding-scoped effect.
    DeleteBreedingDigimon {
        iid: I::Instance,
    },
    /// Trash a breeding Digimon with an explicitly breeding-scoped effect.
    TrashBreedingDigimon {
        iid: I::Instance,
    },
    /// GG6 (BT13-107 Vulcan Crusher): return the ACTIVE TOP card of `iid` to its owner's
    /// HAND, and the Digimon DE-FORMS to the card beneath (which becomes the new active top) and
    /// SURVIVES — the hand-destination mirror of [`Op::TrashTopOfStack`] (and the [`Op::
    /// PlaceTopOfThisOnSecurityFacedown`] de-form shape). Q2359: only payable with ≥ 2 cards (a top to
    /// shed + a card to keep) — the card's `run` gates on `stack.len() >= 2`, so a < 2 stack here is a
    /// defensive no-op. §4-19 ＜Overflow＞ fires for the de-forming top leaving the field; §4-21 a token
    /// top leaves the GAME rather than reaching the hand. The remaining stack (Q2360: an egg-only
    /// remnant with no DP) is left for the §17 rule check to trash. No-op for an unknown iid / a stack
    /// with < 2 cards.
    MoveStackTop {
        iid: I::Instance,
        count: u8,
        destination: StackTopDestination,
    },
    /// Move a blind security card without inspecting or revealing it.
    SecurityTopToDeckBottom {
        player: Pid,
    },
    ReturnTopOfStackToHand {
        iid: I::Instance,
    },
    /// GG8 (BT13-075 Alphamon Q2312): bar `player`'s play-cost-10-or-higher Digimon from
    /// attacking players until the §15-12 end of turn `until` (`turn_count`). Sets [`crate::Game::
    /// opp_cost10plus_cant_attack_players`] = `Some((player, until))` — a turn-level RETROACTIVE bar
    /// re-evaluated at attack-legality time (a Digimon that climbs to cost ≥10 LATER is barred too,
    /// Q2312), NOT a per-iid snapshot. `player` = the restricted side (Alphamon's controller's
    /// opponent); `until` should be the `Duration::UntilEndOfOpponentsNextTurn`-resolved count. No-op
    /// for an out-of-range `player`.
    SetOpponentCost10PlusCantAttackPlayers {
        player: Pid,
        until: TurnEnd,
    },
    /// N5 (BT23-024 Poseidomon, Q5247–Q5252/Q6025): "other than their highest play cost
    /// Digimon, none of `player`'s Digimon can suspend until the §15-12 end of turn `until`". Sets
    /// [`crate::Game::opp_cant_suspend_except_highest`] = `Some((player, until))` — a turn-level
    /// LIVE bar re-evaluated at every `Restriction::Suspend` read
    /// ([`crate::state::suspend_locked_by_highest_cost`]): the exemption follows whoever is the
    /// highest-play-cost Digimon NOW (Q5250/Q5251), ties all stay exempt (Q5249), and with no
    /// play-cost Digimon at all every one is locked (Q6025). `player` = the restricted side (the
    /// card computes `1 - controller`); `until` should be the `Duration::UntilNextTurn`-resolved
    /// count ("until their turn ends"). No-op for an out-of-range `player`. Structural twin of
    /// [`Op::SetOpponentCost10PlusCantAttackPlayers`].
    SetOpponentCantSuspendExceptHighestCost {
        player: Pid,
        until: TurnEnd,
    },
    /// N6 (BT23-014 Gallantmon, Q5226/Q6249): "until your opponent's turn ends, their
    /// effects can't play Digimon or Tamers FROM THE TRASH". Sets the turn-level
    /// [`crate::Game::cant_play_from_trash_by_effect`] flag — the from-trash-scoped sibling of
    /// [`Op::SetOpponentCantPlayDigimonByEffect`] / [`Op::SetOpponentCantPlayTamerByEffect`] (one
    /// flag covers BOTH card types; the card names both). Consulted at the single card-aware
    /// effect-play choke (`Reader::cant_effect_play_card`), which now receives the play's SOURCE ZONE
    /// from every caller — only a `Zone::Trash` play is barred (Q6249: including an effect-play
    /// into the breeding area); plays from hand/deck/security/under-cards stay legal. `player` =
    /// the locked side (the card computes `1 - controller`); RESET at the locked player's turn
    /// handover. No-op for `player >= 2`.
    SetOpponentCantPlayFromTrashByEffect {
        player: Pid,
    },
}

pub type Op = OpData<crate::RuntimeIdentities>;

impl Op {
    pub(in crate::internals) fn attack_duration(&self) -> Option<u64> {
        match self {
            Self::AddTimedFieldRestriction {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::GrantEffect {
                expires: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::ModifyDp {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::ModifyPlayCost {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::GrantKeyword {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::AddColor {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::ModifySecurityDp {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::Restrict {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::AllowAttackUnsuspended {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::GrantImmunity {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::GrantImmunityDuring {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::GrantSuppressCheckedOptionSecurity {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::SetBaseDp {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::TreatTamerAsDigimon {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::OverrideCardInfo {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::AddTimedAura {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::AddTimedDigimonAura {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::AddTimedPlayCost {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::AddTimedPlayCostRestriction {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::LockOpponentOption {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::GrantAllianceExtra {
                duration: Duration::UntilEndOfAttack(id),
                ..
            }
            | Self::PlayCardFromZone {
                then_grant: Some((_, Duration::UntilEndOfAttack(id))),
                ..
            }
            | Self::PlayUnderCardAsDigimon {
                then_grant: Some((_, Duration::UntilEndOfAttack(id))),
                ..
            }
            | Self::Simultaneous(
                Simultaneous::Restrict {
                    duration: Duration::UntilEndOfAttack(id),
                    ..
                }
                | Simultaneous::ModifyDp {
                    duration: Duration::UntilEndOfAttack(id),
                    ..
                }
                | Simultaneous::PlayWithoutPaying {
                    then_grant: Some((_, Duration::UntilEndOfAttack(id))),
                    ..
                },
            ) => Some(*id),
            _ => None,
        }
    }
}

/// L1-7b: where the card an [`Op::LinkCard`] links from currently sits. The op handler
/// re-resolves it at apply time (replay-safe) and no-ops if the source is gone.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum LinkCardSourceData<I: crate::IdentityFamily> {
    /// The card at this index of the HOST OWNER's hand ("link 1 … from your hand to this
    /// Digimon" — the host is the effect's own Digimon, so owner = controller).
    Hand(usize),
    /// ST22-12: one of the HOST's own digivolution cards — `stack_idx` indexes the host's
    /// `stack` and must sit BELOW the top (the host's current face never unstacks itself).
    OwnStack(SelectedUnderCardData<I>),
    /// (BT21-073 Charismon): the card at this index of the HOST OWNER's TRASH ("link 1 …
    /// from your trash to this Digimon"). Like the other sources, the §10-1 `[Link Condition]` is
    /// still re-validated against the host (Q4581: only a card that HAS ＜Link＞ can be linked).
    Trash(usize),
    /// M19 (BT24-077 / 079): one of a SPECIFIED Digimon's digivolution cards — "link 1 …
    /// from THIS Digimon's digivolution cards to 1 of your Digimon". Unlike `OwnStack` (which reads
    /// the TARGET host's stack), `src` is the acting Digimon supplying the card, and the target
    /// `host` on the [`Op::LinkCard`] may be a DIFFERENT one of the controller's Digimon. Shares
    /// `OwnStack`'s below-the-top rule + host-side `[Link Condition]` re-validation.
    SourceStack { card: SelectedUnderCardData<I> },
    /// NEW-1 (EX11-027 Maquinamon): "link THIS Digimon … to 1 of your other Digimon" —
    /// the whole battle-area instance `iid` leaves the field (§10-1-1 / §4-7-8: under-cards + its
    /// own link cards are trashed, its TOP card becomes the link card on `host`), mirroring the
    /// player action's `LinkSource::Battle`. `iid` must be the host owner's battle Digimon and
    /// distinct from `host`; otherwise a no-op.
    Battle { iid: I::Instance },
}

pub type LinkCardSource = LinkCardSourceData<crate::RuntimeIdentities>;

/// NEW-6: the follow-up an [`Op::DnaDigivolve`] applies to its RESULT instance (the
/// freshly-minted iid only the executor knows). Applied after the §8-2-3 draw + `Digivolved`
/// emit, while the [When Digivolving] pendings are still queued (Q6722: they and a subsequent
/// [When Attacking] are simultaneous — the pending machinery orders them).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DnaThen {
    /// EX12-001 "Then, that DNA digivolved Digimon may attack." — an optional unrestricted
    /// attack by the result (`Sim::optional_granted_attack`, scope `Any`, end-of-turn flags:
    /// the sole consumer is an `[End of Your Turn]` trigger; carry flags on a new variant if a
    /// mid-turn consumer ever appears).
    MayAttack,
    /// EX12-017 [Counter] "Then, you may change the attack target to 1 of your Digimon." — an
    /// optional in-flight retarget pick over the controller's field Digimon INCLUDING the DNA
    /// result (Q6746: allowed even when the DNA half was declined — the card side handles that
    /// by also offering the plain retarget; Q6744: if the attacked Digimon left, the target is
    /// already gone). No-op outside an attack.
    MaySwitchAttackTargetToYours,
}

/// N3: where the Option card an [`Op::UseOptionFree`] consumes currently sits. The op handler
/// re-resolves it at apply time (replay-safe — the indices were picked over the same draft) and
/// no-ops if the source is gone.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum OptionUseSourceData<I: crate::IdentityFamily> {
    /// The card at this index of the user's hand.
    Hand(usize),
    /// An Option selected from the user's trash.
    Trash(usize),
    /// One still-held slot of a public reveal, consumed directly without a hand waypoint.
    Revealed {
        batch: RevealBatchData<I>,
        offset: DeckOffset,
    },
    /// A card below the top of the user's own battle instance.
    UnderInstance { card: SelectedUnderCardData<I> },
}

pub type OptionUseSource = OptionUseSourceData<crate::RuntimeIdentities>;

/// The legal-target scope of an optional granted attack ([`Op::OptionalDigimonAttack`]). Renders a
/// card's wording faithfully: "may attack an opponent's Digimon" (`Digimon`) vs "may attack a
/// player" (`Player`). The §11-2 `attack_legal` still binds within the scope (sickness, can't-attack
/// restrictions, etc.). `#[default]` = `Digimon` so the field is serde-additive (pre-field saves and
/// every existing Digimon-only caller resolve to the original behaviour).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum OptionalAttackScope {
    /// "may attack an opponent's Digimon" (BT4-090 Q1243) — never the player.
    #[default]
    Digimon,
    /// Opponent Digimon, including unsuspended ones, for THIS effect attack only (Q1243).
    DigimonIncludingUnsuspended,
    /// "may attack a player" (BT11-107 Q2137) — never a Digimon.
    Player,
    /// C2 (BT25-057 "Then, it may attack." — no target wording): an UNRESTRICTED
    /// optional attack — the player AND opponent Digimon pools combined, each side gated
    /// exactly like the two narrow scopes through the one `attack_legal` (§11-2-7-1
    /// suspended-only Digimon targets, sickness, can't-attack restrictions). Decline allowed.
    /// Serde-additive: a new variant on a `#[serde(default)]` field — every existing save /
    /// card resolves to the original variants unchanged.
    Any,
}

/// A public source slot for a mixed Digi-Egg return; never a card-id lookup.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub enum DigiEggReturnSourceData<I: crate::IdentityFamily> {
    Trash(usize),
    Digivolution { card: SelectedUnderCardData<I> },
}

pub type DigiEggReturnSource = DigiEggReturnSourceData<crate::RuntimeIdentities>;

/// One material of a mixed-source DNA. Loose positions belong to the controller's zone.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>, I::Reveal: serde::Deserialize<'de>, I::Attack: serde::Deserialize<'de>"
))]
pub enum DnaSourceData<I: crate::IdentityFamily> {
    /// A battle-area Digimon source (§4-3-1 field Digimon), by instance id.
    Field(I::Instance),
    /// A trash-card source, by index into the controller's trash.
    Trash(usize),
    /// A publicly declared hand material; distinct from the incoming hand card.
    Hand(usize),
}

pub type DnaSource = DnaSourceData<crate::RuntimeIdentities>;

/// M1 (EX9): where the card(s) placed FACE DOWN as digivolution cards by
/// [`Op::PlaceFacedownAsDigivolution`] come from. One enum so deck-top / hand / trash share the
/// single hidden-placement tail instead of three near-duplicate ops. serde-safe (no `&'static`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum FacedownSource {
    /// The source player's top security card, without public disclosure.
    SecurityTop,
    /// The controller's DECK top card (＜Training＞ + [When Attacking] "place your deck's top card…").
    DeckTop,
    /// The controller's HAND card at `index` ("by placing 1 card in your hand face down…").
    Hand { index: usize },
    /// The controller's TRASH cards at `indices` ("place N cards from your trash face down…"). High→low
    /// removal is handled by the op so surviving lower indices stay valid (BT22-038/049/060/076).
    Trash {
        indices: Vec<usize>,
        order: PlacementOrder,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Zone {
    Hand,
    Trash,
    DeckTop,
    DeckBottom,
    Security,
    /// The face-down Digi-Egg deck (source of a hatch).
    EggDeck,
    /// The breeding area (public once hatched).
    Breeding,
    /// The battle area — used by `Moved` for the §6-4 breeding→battle promotion (the only
    /// zone→field move that isn't a "play"; plays emit `Played` instead).
    BattleArea,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Cause {
    Battle,
    Effect,
    /// §17-1-3-1: a rule-check deletion of a Digimon whose DP **dropped to 0** (the
    /// "deleted by dropping to 0 DP" route — distinct from a battle loss or a direct
    /// `[Delete]` effect). Used only to LABEL the deletion so a worded trigger can react
    /// specifically to it (M1); for immunity/replacement it behaves like
    /// [`Cause::Effect`] (see `Sim::protected_from_deletion`).
    DpZero,
    /// NEW-10 (EX11-060 Arisa Kinosaki): the §16-34 ＜Overclock＞ attack COST — "by deleting 1
    /// of your Tokens or other matching-trait Digimon". Used ONLY to LABEL the deletion so Arisa can
    /// react "if deleted by ＜Overclock＞ …" (Q5914); for immunity / replacement / decoy / retaliation it
    /// behaves EXACTLY like [`Cause::Effect`] (the site emitted `Cause::Effect` before this label split,
    /// so every `Cause::Effect` gate groups `Overclock` in to preserve behaviour). Rides the already-
    /// threaded `cause` field — no new `delete` parameter.
    Overclock,
}

impl Cause {
    /// Q85 / §16-34: DP-zero is a rule deletion; Overclock's sacrifice is an effect.
    pub fn is_effect(self) -> bool {
        matches!(self, Self::Effect | Self::Overclock)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>, I::Reveal: serde::Deserialize<'de>, I::Attack: serde::Deserialize<'de>"
))]
pub enum DurationData<I: crate::IdentityFamily> {
    /// Expires at the end of the CURRENT turn.
    ThisTurn,
    /// "Until the end of your opponent's turn" — survives the *next* turn transition
    /// (downgrading to [`Duration::ThisTurn`]) so it expires at the following one. This
    /// is the common "until end of opponent's turn" granted during your own turn.
    UntilNextTurn,
    /// A3: "until the end of your NEXT turn" — relative to the buff holder's controller.
    /// An **authoring-facing** value: the engine RESOLVES it at apply-time into a concrete
    /// [`Duration::UntilEndOfTurnCount`] (the holder's next turn-end), so the ambiguity of
    /// "which turn it was applied on" is settled once, deterministically.
    UntilEndOfYourNextTurn,
    /// A3: "until the end of your opponent's NEXT turn" — likewise resolved at apply-time
    /// into a concrete [`Duration::UntilEndOfTurnCount`] (the opponent's next turn-end).
    UntilEndOfOpponentsNextTurn,
    /// Internal (A3): expires at the END of the turn whose `turn_count` is this value. The
    /// resolved form of the two "next turn" durations; not normally authored directly.
    UntilEndOfTurnCount(u32),
    /// Expires after this attack and its end-of-attack processing complete.
    UntilEndOfAttack(I::Attack),
    Permanent,
}

pub type Duration = DurationData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily + Copy> Copy for EffectInvocationData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> EffectInvocationData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<EffectInvocationData<J>, M::Error> {
        let Self {
            as_this_effect,
            all_boxes,
            under_card,
            optional,
        } = self;
        Ok(EffectInvocationData::<J> {
            as_this_effect: (as_this_effect)
                .map(|value| mapper.instance(value))
                .transpose()?,
            all_boxes,
            under_card: (under_card)
                .map(|value| value.map_references(mapper))
                .transpose()?,
            optional,
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for LiveDigivolveDiscountData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> LiveDigivolveDiscountData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<LiveDigivolveDiscountData<J>, M::Error> {
        let Self {
            controller,
            source,
            read,
        } = self;
        mapper.executable()?;
        Ok(LiveDigivolveDiscountData::<J> {
            controller,
            source: (source).map(|value| mapper.instance(value)).transpose()?,
            read,
        })
    }
}

impl<I: crate::IdentityFamily> PlaySourceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<PlaySourceData<J>, M::Error> {
        Ok(match self {
            Self::Selected { card } => PlaySourceData::Selected {
                card: (card).map_references(mapper)?,
            },
            Self::Zone {
                player,
                zone,
                index,
            } => PlaySourceData::Zone {
                index: mapper.zone_position(Some(player), zone, index)?,
                player,
                zone,
            },
            Self::Under { card } => PlaySourceData::Under {
                card: (card).map_references(mapper)?,
            },
            Self::Revealed { batch, offset } => PlaySourceData::Revealed {
                offset: DeckOffset(mapper.reveal_position(&batch.0, offset.0)?),
                batch: (batch).map_references(mapper)?,
            },
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for PlayStageSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> PlayStageSourceData<I> {
    pub(in crate::internals) fn map_positions<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        player: Option<Pid>,
    ) -> Result<PlayStageSourceData<J>, M::Error> {
        Ok(match self {
            Self::Battle(field0) => PlayStageSourceData::Battle(mapper.instance(field0)?),
            Self::Trash(field0) => {
                PlayStageSourceData::Trash(mapper.zone_position(player, Zone::Trash, field0)?)
            }
        })
    }
}

impl<I: crate::IdentityFamily> UnderCardPlacementData<I> {
    pub(in crate::internals) fn map_positions<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        host: Option<&I::Instance>,
    ) -> Result<UnderCardPlacementData<J>, M::Error> {
        Ok(match self {
            Self::Under { card, bottom } => UnderCardPlacementData::Under {
                card: card.map_references(mapper)?,
                bottom,
            },
            Self::Link { source, index } => UnderCardPlacementData::Link {
                index: mapper.under_position(&source, crate::state::UnderPile::Links, index)?,
                source: mapper.instance(source)?,
            },
            Self::Field { iid } => UnderCardPlacementData::Field {
                iid: mapper.instance(iid)?,
            },
            Self::EggDeckTop { player } => UnderCardPlacementData::EggDeckTop { player },
            Self::Hand { index, bottom } => UnderCardPlacementData::Hand {
                index: match host {
                    Some(host) => mapper.host_zone_position(host, Zone::Hand, index)?,
                    None => mapper.unproven_position(index)?,
                },
                bottom,
            },
            Self::Trash {
                player,
                index,
                bottom,
            } => UnderCardPlacementData::Trash {
                index: mapper.zone_position(Some(player), Zone::Trash, index)?,
                player,

                bottom,
            },
        })
    }
}

impl<I: crate::IdentityFamily> DigivolutionTrashData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DigivolutionTrashData<J>, M::Error> {
        Ok(match self {
            Self::Bottom { targets, count } => DigivolutionTrashData::Bottom {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                count,
            },
            Self::Top { targets, count } => DigivolutionTrashData::Top {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                count,
            },
            Self::Chosen { cards, count } => DigivolutionTrashData::Chosen {
                cards: (cards)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                count,
            },
        })
    }
}

impl<I: crate::IdentityFamily> UnderCardSetData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<UnderCardSetData<J>, M::Error> {
        Ok(match self {
            Self::Chosen(field0) => UnderCardSetData::Chosen(
                (field0)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            ),
            Self::All => UnderCardSetData::All,
            Self::Bottom(field0) => UnderCardSetData::Bottom(field0),
            Self::AllOfType(field0) => UnderCardSetData::AllOfType(field0),
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for LinkPlacementData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> LinkPlacementData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<LinkPlacementData<J>, M::Error> {
        Ok(match self {
            Self::Hand { host, index } => LinkPlacementData::Hand {
                index: mapper.host_zone_position(&host, Zone::Hand, index)?,
                host: mapper.instance(host)?,
            },
            Self::Trash { host, index } => LinkPlacementData::Trash {
                index: mapper.host_zone_position(&host, Zone::Trash, index)?,
                host: mapper.instance(host)?,
            },
            Self::Digivolution { host, card } => LinkPlacementData::Digivolution {
                host: mapper.instance(host)?,
                card: (card).map_references(mapper)?,
            },
        })
    }
}

impl<I: crate::IdentityFamily> SimultaneousData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<SimultaneousData<J>, M::Error> {
        Ok(match self {
            Self::PlaceDigivolutionCardsOnSecurity {
                order,
                host,
                cards,
                bottom,
            } => SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                order,
                host: mapper.instance(host)?,
                cards: (cards)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                bottom,
            },
            Self::StagePlayCardsUnder {
                order,
                player,
                cards,
            } => SimultaneousData::StagePlayCardsUnder {
                order,
                player,
                cards: (cards)
                    .into_iter()
                    .map(|value| value.map_positions(mapper, Some(player)))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::SkipNextUnsuspend { targets } => SimultaneousData::SkipNextUnsuspend {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::Restrict {
                targets,
                restriction,
                duration,
            } => SimultaneousData::Restrict {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                restriction,
                duration: (duration).map_references(mapper)?,
            },
            Self::MoveStackTops {
                targets,
                count,
                destination,
            } => SimultaneousData::MoveStackTops {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                count,
                destination,
            },
            Self::ReturnCardsToDeckTop {
                order,
                player,
                cards,
            } => SimultaneousData::ReturnCardsToDeckTop {
                order,
                player,
                cards: cards
                    .into_iter()
                    .map(|card| {
                        Ok(match card {
                            DeckReturnSource::Hand(index) => DeckReturnSource::Hand(
                                mapper.zone_position(Some(player), Zone::Hand, index)?,
                            ),
                            DeckReturnSource::RevealedHand(index) => {
                                DeckReturnSource::RevealedHand(mapper.zone_position(
                                    Some(player),
                                    Zone::Hand,
                                    index,
                                )?)
                            }
                            DeckReturnSource::Trash(index) => DeckReturnSource::Trash(
                                mapper.zone_position(Some(player), Zone::Trash, index)?,
                            ),
                        })
                    })
                    .collect::<Result<_, M::Error>>()?,
            },
            Self::ReturnTrashToDeck {
                order,
                selections,
                bottom,
            } => SimultaneousData::ReturnTrashToDeck {
                order,
                selections: selections
                    .into_iter()
                    .map(|(player, indices)| {
                        Ok((
                            player,
                            mapper.zone_positions(Some(player), Zone::Trash, indices)?,
                        ))
                    })
                    .collect::<Result<_, M::Error>>()?,
                bottom,
            },
            Self::TrashHands { selections } => SimultaneousData::TrashHands {
                selections: selections
                    .into_iter()
                    .map(|(player, indices)| {
                        Ok((
                            player,
                            mapper.zone_positions(Some(player), Zone::Hand, indices)?,
                        ))
                    })
                    .collect::<Result<_, M::Error>>()?,
            },
            Self::ModifyDp {
                targets,
                delta,
                duration,
            } => SimultaneousData::ModifyDp {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                delta,
                duration: (duration).map_references(mapper)?,
            },
            Self::LinkWithoutPaying { placements } => SimultaneousData::LinkWithoutPaying {
                placements: (placements)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::TrashSecurity { targets } => SimultaneousData::TrashSecurity { targets },
            Self::TrashOptions { targets } => SimultaneousData::TrashOptions {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::TrashDigivolution(field0) => {
                SimultaneousData::TrashDigivolution((field0).map_references(mapper)?)
            }
            Self::PlaceCardsUnder { order, host, cards } => SimultaneousData::PlaceCardsUnder {
                order,

                cards: (cards)
                    .into_iter()
                    .map(|value| value.map_positions(mapper, Some(&host)))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                host: mapper.instance(host)?,
            },
            Self::PlayWithoutPaying {
                sources,
                trigger_on_play,
                enters_suspended,
                then_grant,
            } => SimultaneousData::PlayWithoutPaying {
                sources: (sources)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                trigger_on_play,
                enters_suspended,
                then_grant: (then_grant)
                    .map(|value| {
                        Ok({
                            let (part0, part1) = value;
                            (part0, (part1).map_references(mapper)?)
                        })
                    })
                    .transpose()?,
            },
            Self::DeDigivolve { targets, max } => SimultaneousData::DeDigivolve {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                max,
            },
            Self::Delete { targets } => SimultaneousData::Delete {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::Suspend { targets } => SimultaneousData::Suspend {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::Unsuspend { targets } => SimultaneousData::Unsuspend {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::ReturnToHand { targets } => SimultaneousData::ReturnToHand {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::FieldToSecurity {
                targets,
                top,
                face_up,
            } => SimultaneousData::FieldToSecurity {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                top,
                face_up,
            },
            Self::PlaceUnder { targets, host } => SimultaneousData::PlaceUnder {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                host: mapper.instance(host)?,
            },
            Self::ReturnToDeck { targets, top } => SimultaneousData::ReturnToDeck {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                top,
            },
        })
    }
}

impl<I: crate::IdentityFamily> RevealRouteData<I> {
    pub(in crate::internals) fn map_positions<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        batch: Option<&I::Reveal>,
    ) -> Result<RevealRouteData<J>, M::Error> {
        Ok(match self {
            Self::Hand(field0) => RevealRouteData::Hand(match batch {
                Some(batch) => mapper.reveal_offsets(batch, field0)?,
                None => field0
                    .into_iter()
                    .map(|offset| Ok(DeckOffset(mapper.unproven_position(offset.0)?)))
                    .collect::<Result<_, M::Error>>()?,
            }),
            Self::Trash(field0) => RevealRouteData::Trash(match batch {
                Some(batch) => mapper.reveal_offsets(batch, field0)?,
                None => field0
                    .into_iter()
                    .map(|offset| Ok(DeckOffset(mapper.unproven_position(offset.0)?)))
                    .collect::<Result<_, M::Error>>()?,
            }),
            Self::Security(field0) => RevealRouteData::Security(match batch {
                Some(batch) => mapper.reveal_offsets(batch, field0)?,
                None => field0
                    .into_iter()
                    .map(|offset| Ok(DeckOffset(mapper.unproven_position(offset.0)?)))
                    .collect::<Result<_, M::Error>>()?,
            }),
            Self::Under {
                host,
                offsets,
                face_down,
                tamer_only,
            } => RevealRouteData::Under {
                host: mapper.instance(host)?,
                offsets: match batch {
                    Some(batch) => mapper.reveal_offsets(batch, offsets)?,
                    None => offsets
                        .into_iter()
                        .map(|offset| Ok(DeckOffset(mapper.unproven_position(offset.0)?)))
                        .collect::<Result<_, M::Error>>()?,
                },
                face_down,
                tamer_only,
            },
        })
    }
}

impl<I: crate::IdentityFamily> OpData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<OpData<J>, M::Error> {
        Ok(match self {
            Self::RouteRevealed {
                batch,
                routes,
                rest,
            } => OpData::RouteRevealed {
                routes: (routes)
                    .into_iter()
                    .map(|value| value.map_positions(mapper, Some(&batch.0)))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                batch: (batch).map_references(mapper)?,
                rest,
            },
            Self::Simultaneous(field0) => OpData::Simultaneous((field0).map_references(mapper)?),
            Self::BeginHandReveal { player, index } => OpData::BeginHandReveal {
                player,
                index: mapper.zone_position(Some(player), Zone::Hand, index)?,
            },
            Self::BeginSecurityReveal { player } => OpData::BeginSecurityReveal { player },
            Self::ReturnRevealedSecurity { card } => OpData::ReturnRevealedSecurity {
                card: card.map_references(mapper)?,
            },
            Self::PlaceRevealedHandOnSecurity { card } => OpData::PlaceRevealedHandOnSecurity {
                card: (card).map_references(mapper)?,
            },
            Self::BeginReveal { player, n } => OpData::BeginReveal { player, n },
            Self::InspectSecurity { player } => OpData::InspectSecurity { player },
            Self::AddInspectedSecurityToHand { batch, index } => {
                OpData::AddInspectedSecurityToHand {
                    index: mapper.reveal_position(&batch.0, index)?,
                    batch: (batch).map_references(mapper)?,
                }
            }
            Self::FinishSecurityInspection { batch } => OpData::FinishSecurityInspection {
                batch: (batch).map_references(mapper)?,
            },
            Self::DigivolveInspectedSecurity {
                batch,
                index,
                target,
                payment,
            } => OpData::DigivolveInspectedSecurity {
                index: mapper.reveal_position(&batch.0, index)?,
                batch: (batch).map_references(mapper)?,
                target: mapper.instance(target)?,
                payment: (payment).map_references(mapper)?,
            },
            Self::PlayInspectedSecurity {
                batch,
                index,
                trigger_on_play,
                enters_suspended,
            } => OpData::PlayInspectedSecurity {
                index: mapper.reveal_position(&batch.0, index)?,
                batch: (batch).map_references(mapper)?,
                trigger_on_play,
                enters_suspended,
            },
            Self::ReturnRevealed {
                batch,
                to_top_offsets,
            } => OpData::ReturnRevealed {
                to_top_offsets: mapper.reveal_offsets(&batch.0, to_top_offsets)?,
                batch: (batch).map_references(mapper)?,
            },
            Self::ReturnRevealedOrdered {
                batch,
                to_top_offsets,
                to_bottom_offsets,
            } => OpData::ReturnRevealedOrdered {
                to_top_offsets: mapper.reveal_offsets(&batch.0, to_top_offsets)?,
                to_bottom_offsets: mapper.reveal_offsets(&batch.0, to_bottom_offsets)?,
                batch: (batch).map_references(mapper)?,
            },
            Self::TrashRevealed { batch } => OpData::TrashRevealed {
                batch: (batch).map_references(mapper)?,
            },
            Self::AddRevealedToHand { batch, offsets } => OpData::AddRevealedToHand {
                offsets: mapper.reveal_offsets(&batch.0, offsets)?,
                batch: (batch).map_references(mapper)?,
            },
            Self::TrashSelectedRevealed { batch, offsets } => OpData::TrashSelectedRevealed {
                offsets: mapper.reveal_offsets(&batch.0, offsets)?,
                batch: (batch).map_references(mapper)?,
            },
            Self::PlaceRevealedUnder {
                batch,
                offsets,
                host,
                below_top,
            } => OpData::PlaceRevealedUnder {
                offsets: mapper.reveal_offsets(&batch.0, offsets)?,
                host: mapper.instance(host)?,
                below_top,

                batch: (batch).map_references(mapper)?,
            },
            Self::PlaceRevealedOnSecurity { batch, offsets } => OpData::PlaceRevealedOnSecurity {
                offsets: mapper.reveal_offsets(&batch.0, offsets)?,
                batch: (batch).map_references(mapper)?,
            },
            Self::PlayRevealedCard {
                batch,
                offset,
                trigger_on_play,
                enters_suspended,
            } => OpData::PlayRevealedCard {
                batch: (batch).map_references(mapper)?,
                offset,
                trigger_on_play,
                enters_suspended,
            },
            Self::PlayRevealedCardWithPayment {
                batch,
                offset,
                payment,
                trigger_on_play,
                enters_suspended,
            } => OpData::PlayRevealedCardWithPayment {
                batch: (batch).map_references(mapper)?,
                offset,
                payment,
                trigger_on_play,
                enters_suspended,
            },
            Self::DigivolveRevealed {
                batch,
                offset,
                target,
            } => OpData::DigivolveRevealed {
                batch: (batch).map_references(mapper)?,
                offset,
                target: mapper.instance(target)?,
            },
            Self::Draw { player, n } => OpData::Draw { player, n },
            Self::GainMemory { player, delta } => OpData::GainMemory { player, delta },
            Self::SetMemory { player, value } => OpData::SetMemory { player, value },
            Self::Delete { iid } => OpData::Delete {
                iid: mapper.instance(iid)?,
            },
            Self::DeleteWithFacts { iid, read } => OpData::DeleteWithFacts {
                iid: mapper.instance(iid)?,
                read,
            },
            Self::Suspend { iid } => OpData::Suspend {
                iid: mapper.instance(iid)?,
            },
            Self::SuspendForDigisorption { iid } => OpData::SuspendForDigisorption {
                iid: mapper.instance(iid)?,
            },
            Self::Unsuspend { iid } => OpData::Unsuspend {
                iid: mapper.instance(iid)?,
            },
            Self::SkipNextUnsuspend { iid } => OpData::SkipNextUnsuspend {
                iid: mapper.instance(iid)?,
            },
            Self::SkipNextUnsuspendIfDpAtMost { iid, max_dp } => {
                OpData::SkipNextUnsuspendIfDpAtMost {
                    iid: mapper.instance(iid)?,
                    max_dp,
                }
            }
            Self::SetNextUnsuspendPhaseLock {
                player,
                digimon_only,
                max_dp,
            } => OpData::SetNextUnsuspendPhaseLock {
                player,
                digimon_only,
                max_dp,
            },
            Self::AddTimedFieldRestriction {
                controller,
                restriction,
                side,
                recipient,
                duration,
            } => OpData::AddTimedFieldRestriction {
                controller,
                restriction,
                side,
                recipient,
                duration: (duration).map_references(mapper)?,
            },
            Self::SwitchAttackTarget { target } => OpData::SwitchAttackTarget {
                target: (target).map_references(mapper)?,
            },
            Self::EndTheAttack => OpData::EndTheAttack,
            Self::GrantEffect {
                targets,
                source,
                effect_idx,
                expires,
            } => OpData::GrantEffect {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                source,
                effect_idx,
                expires: (expires).map_references(mapper)?,
            },
            Self::TrashFromHand { player, indices } => OpData::TrashFromHand {
                player,
                indices: mapper.zone_positions(Some(player), Zone::Hand, indices)?,
            },
            Self::ModifyDp {
                iid,
                delta,
                duration,
            } => OpData::ModifyDp {
                iid: mapper.instance(iid)?,
                delta,
                duration: (duration).map_references(mapper)?,
            },
            Self::ModifyPlayCost {
                iid,
                delta,
                duration,
            } => OpData::ModifyPlayCost {
                iid: mapper.instance(iid)?,
                delta,
                duration: (duration).map_references(mapper)?,
            },
            Self::GrantKeyword {
                targets,
                keyword,
                duration,
            } => OpData::GrantKeyword {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                keyword,
                duration: (duration).map_references(mapper)?,
            },
            Self::AddColor {
                targets,
                colors,
                duration,
            } => OpData::AddColor {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                colors,
                duration: (duration).map_references(mapper)?,
            },
            Self::ReturnToHand { iid } => OpData::ReturnToHand {
                iid: mapper.instance(iid)?,
            },
            Self::ReturnToDeckBottom { iid, top } => OpData::ReturnToDeckBottom {
                iid: mapper.instance(iid)?,
                top,
            },
            Self::ToSecurityFromDeck { player, n } => OpData::ToSecurityFromDeck { player, n },
            Self::TrashTopDeck { player, n } => OpData::TrashTopDeck { player, n },
            Self::MoveToHand {
                player,
                zone,
                indices,
            } => OpData::MoveToHand {
                player,
                zone,
                indices: mapper.card_zone_positions(player, zone, indices)?,
            },
            Self::DeDigivolve { iid, max } => OpData::DeDigivolve {
                iid: mapper.instance(iid)?,
                max,
            },
            Self::ModifySecurityDp {
                player,
                delta,
                duration,
            } => OpData::ModifySecurityDp {
                player,
                delta,
                duration: (duration).map_references(mapper)?,
            },
            Self::PlayThisSecurityCard => OpData::PlayThisSecurityCard,
            Self::PlaySecurityCardSelf { player, index } => OpData::PlaySecurityCardSelf {
                player,
                index: mapper.zone_position(Some(player), Zone::Security, index)?,
            },
            Self::PlayThisSecurityCardEndOfBattle => OpData::PlayThisSecurityCardEndOfBattle,
            Self::DeleteThisSecurityCardAtEndOfTurn => OpData::DeleteThisSecurityCardAtEndOfTurn,
            Self::ReturnThisSecurityCard => OpData::ReturnThisSecurityCard,
            Self::PlayCardFromZone {
                player,
                zone,
                index,
                payment,
                trigger_on_play,
                then_grant,
                enters_suspended,
            } => OpData::PlayCardFromZone {
                player,
                zone,
                index: mapper.zone_position(Some(player), zone, index)?,
                payment,
                trigger_on_play,
                then_grant: (then_grant)
                    .map(|value| {
                        Ok({
                            let (part0, part1) = value;
                            (part0, (part1).map_references(mapper)?)
                        })
                    })
                    .transpose()?,
                enters_suspended,
            },
            Self::SaveDigivolutionCardsUnderTamer {
                order,
                from,
                tamer,
                cards,
            } => OpData::SaveDigivolutionCardsUnderTamer {
                order,
                from: mapper.instance(from)?,
                tamer: mapper.instance(tamer)?,
                cards: (cards).map_references(mapper)?,
            },
            Self::PlaceUnderTamerFromHand {
                tamer,
                hand_indices,
            } => OpData::PlaceUnderTamerFromHand {
                hand_indices: mapper.host_zone_positions(&tamer, Zone::Hand, hand_indices)?,
                tamer: mapper.instance(tamer)?,
            },
            Self::PlaceUnderTamerFacedownFromHand { tamer, hand_idx } => {
                OpData::PlaceUnderTamerFacedownFromHand {
                    hand_idx: mapper.host_zone_position(&tamer, Zone::Hand, hand_idx)?,
                    tamer: mapper.instance(tamer)?,
                }
            }
            Self::PlaceUnderTamerFacedownFromDeckTop { tamer } => {
                OpData::PlaceUnderTamerFacedownFromDeckTop {
                    tamer: mapper.instance(tamer)?,
                }
            }
            Self::MoveThisBattleCardUnderTamerFacedown { iid, tamer } => {
                OpData::MoveThisBattleCardUnderTamerFacedown {
                    iid: mapper.instance(iid)?,
                    tamer: mapper.instance(tamer)?,
                }
            }
            Self::TrashUnderTamerFacedownBottom { tamer } => {
                OpData::TrashUnderTamerFacedownBottom {
                    tamer: mapper.instance(tamer)?,
                }
            }
            Self::TrashLinks {
                iid,
                amount,
                picked,
            } => OpData::TrashLinks {
                iid: mapper.instance(iid)?,
                amount,
                picked,
            },
            Self::TrashLinkAt { iid, index } => OpData::TrashLinkAt {
                index: mapper.under_position(&iid, crate::state::UnderPile::Links, index)?,
                iid: mapper.instance(iid)?,
            },
            Self::PlaceSelectedLinkUnder {
                source,
                index,
                host,
            } => OpData::PlaceSelectedLinkUnder {
                index: mapper.under_position(&source, crate::state::UnderPile::Links, index)?,
                source: mapper.instance(source)?,
                host: mapper.instance(host)?,
            },
            Self::PlaceLinkCardUnder { iid, picked } => OpData::PlaceLinkCardUnder {
                iid: mapper.instance(iid)?,
                picked,
            },
            Self::TrashBottomDigivolution { iid, count } => OpData::TrashBottomDigivolution {
                iid: mapper.instance(iid)?,
                count,
            },
            Self::TrashChosenDigivolution {
                iid,
                count,
                digiburst,
                selected,
            } => OpData::TrashChosenDigivolution {
                iid: mapper.instance(iid)?,
                count,
                digiburst,
                selected: selected
                    .map(|value| {
                        value
                            .into_iter()
                            .map(|value| value.map_references(mapper))
                            .collect::<Result<Vec<_>, M::Error>>()
                    })
                    .transpose()?,
            },
            Self::PlaceFacedownAsDigivolution {
                player,
                host,
                source,
            } => OpData::PlaceFacedownAsDigivolution {
                player,
                host: mapper.instance(host)?,
                source: match source {
                    FacedownSource::Hand { index } => FacedownSource::Hand {
                        index: mapper.zone_position(Some(player), Zone::Hand, index)?,
                    },
                    FacedownSource::Trash { indices, order } => FacedownSource::Trash {
                        indices: mapper.zone_positions(Some(player), Zone::Trash, indices)?,
                        order,
                    },
                    FacedownSource::SecurityTop => FacedownSource::SecurityTop,
                    FacedownSource::DeckTop => FacedownSource::DeckTop,
                },
            },
            Self::TrashBottomFacedownDigivolution { iid } => {
                OpData::TrashBottomFacedownDigivolution {
                    iid: mapper.instance(iid)?,
                }
            }
            Self::PlayLinkCardAsDigimon { host, link_index } => OpData::PlayLinkCardAsDigimon {
                link_index: mapper.under_position(
                    &host,
                    crate::state::UnderPile::Links,
                    link_index,
                )?,
                host: mapper.instance(host)?,
            },
            Self::Restrict {
                iid,
                restriction,
                duration,
            } => OpData::Restrict {
                iid: mapper.instance(iid)?,
                restriction,
                duration: (duration).map_references(mapper)?,
            },
            Self::PlayUnderCardAsDigimon {
                card,
                payment,
                trigger_on_play,
                then_grant,
            } => OpData::PlayUnderCardAsDigimon {
                card: (card).map_references(mapper)?,
                payment,
                trigger_on_play,
                then_grant: (then_grant)
                    .map(|value| {
                        Ok({
                            let (part0, part1) = value;
                            (part0, (part1).map_references(mapper)?)
                        })
                    })
                    .transpose()?,
            },
            Self::PlayUnderCardAsTamer { card, payment } => OpData::PlayUnderCardAsTamer {
                card: (card).map_references(mapper)?,
                payment,
            },
            Self::TrashSecurityTop { player, n } => OpData::TrashSecurityTop { player, n },
            Self::TrashThisSecurityCardAt { player, index } => OpData::TrashThisSecurityCardAt {
                player,
                index: mapper.zone_position(Some(player), Zone::Security, index)?,
            },
            Self::PlaceThisSecurityCardUnder { card, host } => OpData::PlaceThisSecurityCardUnder {
                card: card.map_references(mapper)?,
                host: mapper.instance(host)?,
            },
            Self::DnaDigivolve {
                hand_idx,
                sources,
                then,
            } => OpData::DnaDigivolve {
                hand_idx: mapper.zone_position(None, Zone::Hand, hand_idx)?,
                sources: {
                    let [part0, part1] = sources;
                    [mapper.instance(part0)?, mapper.instance(part1)?]
                },
                then,
            },
            Self::DnaDigivolveFromTrash { trash_idx, sources } => OpData::DnaDigivolveFromTrash {
                trash_idx: mapper.zone_position(None, Zone::Trash, trash_idx)?,
                sources: {
                    let [part0, part1] = sources;
                    [mapper.instance(part0)?, mapper.instance(part1)?]
                },
            },
            Self::DnaDigivolveMixedZone {
                hand_index,
                sources,
            } => OpData::DnaDigivolveMixedZone {
                hand_index: mapper.zone_position(None, Zone::Hand, hand_index)?,
                sources: {
                    let [part0, part1] = sources;
                    [
                        (part0).map_references(mapper)?,
                        (part1).map_references(mapper)?,
                    ]
                },
            },
            Self::ToSecurityFromTrash {
                player,
                index,
                top,
                face_up,
            } => OpData::ToSecurityFromTrash {
                player,
                index: mapper.zone_position(Some(player), Zone::Trash, index)?,
                top,
                face_up,
            },
            Self::ShuffleSecurity { player } => OpData::ShuffleSecurity { player },
            Self::InspectOwnTop { zone, prompt } => OpData::InspectOwnTop { zone, prompt },
            Self::RevealHandCard { player, index } => OpData::RevealHandCard {
                player,
                index: mapper.zone_position(Some(player), Zone::Hand, index)?,
            },
            Self::RevealSecurityCard { player, index } => OpData::RevealSecurityCard {
                player,
                index: mapper.zone_position(Some(player), Zone::Security, index)?,
            },
            Self::SearchSecurityToHand {
                player,
                any_traits,
                card_type,
                prompt,
            } => OpData::SearchSecurityToHand {
                player,
                any_traits,
                card_type,
                prompt,
            },
            Self::FieldToSecurity { iid, top, face_up } => OpData::FieldToSecurity {
                iid: mapper.instance(iid)?,
                top,
                face_up,
            },
            Self::FlipSecurityFaceUp { player } => OpData::FlipSecurityFaceUp { player },
            Self::FlipSecurityFaceDown { player } => OpData::FlipSecurityFaceDown { player },
            Self::AllowAttackUnsuspended {
                iid,
                scope,
                duration,
            } => OpData::AllowAttackUnsuspended {
                iid: mapper.instance(iid)?,
                scope,
                duration: (duration).map_references(mapper)?,
            },
            Self::PlaceThisOptionInBattle => OpData::PlaceThisOptionInBattle,
            Self::PlaceThisOptionUnderDigimon { host } => OpData::PlaceThisOptionUnderDigimon {
                host: mapper.instance(host)?,
            },
            Self::TrashOptionInBattle { iid } => OpData::TrashOptionInBattle {
                iid: mapper.instance(iid)?,
            },
            Self::AddNextDigivolveDiscount { delta } => OpData::AddNextDigivolveDiscount { delta },
            Self::PlaceUnderAsDigivolution { source, host } => OpData::PlaceUnderAsDigivolution {
                source: mapper.instance(source)?,
                host: mapper.instance(host)?,
            },
            Self::MindLink { tamer, host } => OpData::MindLink {
                tamer: mapper.instance(tamer)?,
                host: mapper.instance(host)?,
            },
            Self::GrantImmunity {
                targets,
                immunity,
                duration,
            } => OpData::GrantImmunity {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                immunity,
                duration: (duration).map_references(mapper)?,
            },
            Self::GrantImmunityDuring {
                targets,
                immunity,
                turn,
                duration,
            } => OpData::GrantImmunityDuring {
                targets: targets
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                immunity,
                turn,
                duration: duration.map_references(mapper)?,
            },
            Self::GrantSuppressCheckedOptionSecurity { targets, duration } => {
                OpData::GrantSuppressCheckedOptionSecurity {
                    targets: (targets)
                        .into_iter()
                        .map(|value| mapper.instance(value))
                        .collect::<Result<Vec<_>, M::Error>>()?,
                    duration: (duration).map_references(mapper)?,
                }
            }
            Self::ReturnHandToDeckTop { player, index } => OpData::ReturnHandToDeckTop {
                player,
                index: mapper.zone_position(Some(player), Zone::Hand, index)?,
            },
            Self::ReturnDigiEggsToBottom {
                order,
                player,
                sources,
                count,
            } => OpData::ReturnDigiEggsToBottom {
                order,
                player,
                sources: (sources)
                    .into_iter()
                    .map(|value| value.map_positions(mapper, Some(player)))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                count,
            },
            Self::PlaceCardsOnDeckBottom {
                order,
                player,
                cards,
            } => OpData::PlaceCardsOnDeckBottom {
                order,
                player,
                cards: cards
                    .into_iter()
                    .map(|(zone, index)| {
                        Ok((zone, mapper.zone_position(Some(player), zone, index)?))
                    })
                    .collect::<Result<_, M::Error>>()?,
            },
            Self::PlaceOptionFromTrashInBattle { player, index } => {
                OpData::PlaceOptionFromTrashInBattle {
                    player,
                    index: mapper.zone_position(Some(player), Zone::Trash, index)?,
                }
            }
            Self::PlaceOptionFromHandInBattle { player, hand_index } => {
                OpData::PlaceOptionFromHandInBattle {
                    player,
                    hand_index: mapper.zone_position(Some(player), Zone::Hand, hand_index)?,
                }
            }
            Self::PlaceUnderOptionInBattle { card } => OpData::PlaceUnderOptionInBattle {
                card: (card).map_references(mapper)?,
            },
            Self::ForceAttack {
                attacker,
                end_of_turn,
                suspend,
                digimon_only,
            } => OpData::ForceAttack {
                attacker: mapper.instance(attacker)?,
                end_of_turn,
                suspend,
                digimon_only,
            },
            Self::EndOfTurnAttack { attacker, suspend } => OpData::EndOfTurnAttack {
                attacker: mapper.instance(attacker)?,
                suspend,
            },
            Self::Blitz { attacker } => OpData::Blitz {
                attacker: mapper.instance(attacker)?,
            },
            Self::OptionalDigimonAttack {
                attacker,
                scope,
                end_of_turn,
            } => OpData::OptionalDigimonAttack {
                attacker: mapper.instance(attacker)?,
                scope,
                end_of_turn,
            },
            Self::BattleByEffect {
                attacker,
                target,
                comparison,
            } => OpData::BattleByEffect {
                attacker: mapper.instance(attacker)?,
                target: mapper.instance(target)?,
                comparison,
            },
            Self::BlastDigivolve {
                target,
                hand_index,
                payment,
            } => OpData::BlastDigivolve {
                hand_index: mapper.zone_position(None, Zone::Hand, hand_index)?,
                target: mapper.instance(target)?,
                payment: (payment).map_references(mapper)?,
            },
            Self::BlastDnaDigivolve {
                hand_index,
                field_source,
                hand_source,
            } => OpData::BlastDnaDigivolve {
                hand_source: mapper.zone_position(None, Zone::Hand, hand_source)?,
                hand_index: mapper.zone_position(None, Zone::Hand, hand_index)?,
                field_source: mapper.instance(field_source)?,
            },
            Self::UseOptionFree {
                player,
                source,
                payment,
                used_to_security,
                waive_color,
            } => OpData::UseOptionFree {
                player,
                source: (source).map_positions(mapper, Some(player))?,
                payment,
                used_to_security,
                waive_color,
            },
            Self::ActivateOptionSideMain { card } => OpData::ActivateOptionSideMain { card },
            Self::TrashTopDigivolution { iid, count } => OpData::TrashTopDigivolution {
                iid: mapper.instance(iid)?,
                count,
            },
            Self::TrashTopOfStack { iid } => OpData::TrashTopOfStack {
                iid: mapper.instance(iid)?,
            },
            Self::PlaceTopOfThisOnSecurityFacedown { iid } => {
                OpData::PlaceTopOfThisOnSecurityFacedown {
                    iid: mapper.instance(iid)?,
                }
            }
            Self::TopCardToSecurity { iid } => OpData::TopCardToSecurity {
                iid: mapper.instance(iid)?,
            },
            Self::PlaceOwnTopStackAsBottomDigivolution { iid } => {
                OpData::PlaceOwnTopStackAsBottomDigivolution {
                    iid: mapper.instance(iid)?,
                }
            }
            Self::TrashDigivolutionAt {
                iid,
                stack_indices,
                count,
            } => OpData::TrashDigivolutionAt {
                iid: mapper.instance(iid)?,
                stack_indices: (stack_indices)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                count,
            },
            Self::DigivolveFromUnderTamer {
                target,
                card,
                payment,
            } => OpData::DigivolveFromUnderTamer {
                target: mapper.instance(target)?,
                card: (card).map_references(mapper)?,
                payment: (payment).map_references(mapper)?,
            },
            Self::EffectDigivolveFromHand {
                controller,
                target,
                hand_index,
                payment,
                requirements,
                lines,
                line_cost_cap,
            } => OpData::EffectDigivolveFromHand {
                controller,
                target: mapper.instance(target)?,
                hand_index: mapper.zone_position(Some(controller), Zone::Hand, hand_index)?,
                payment: (payment).map_references(mapper)?,
                requirements,
                lines,
                line_cost_cap,
            },
            Self::EffectDigivolveFromTrash {
                controller,
                target,
                trash_index,
                payment,
                requirements,
                lines,
                line_cost_cap,
            } => OpData::EffectDigivolveFromTrash {
                controller,
                target: mapper.instance(target)?,
                trash_index: mapper.zone_position(Some(controller), Zone::Trash, trash_index)?,
                payment: (payment).map_references(mapper)?,
                requirements,
                lines,
                line_cost_cap,
            },
            Self::DigivolveFromSecurity {
                target,
                sec_index,
                payment,
            } => OpData::DigivolveFromSecurity {
                sec_index: mapper.host_zone_position(&target, Zone::Security, sec_index)?,
                target: mapper.instance(target)?,
                payment: (payment).map_references(mapper)?,
            },
            Self::AppFusionByEffect {
                player,
                target,
                source,
                link_from,
            } => OpData::AppFusionByEffect {
                player,
                target: mapper.instance(target)?,
                source: match source {
                    AppFuseSource::Hand(index) => AppFuseSource::Hand(mapper.zone_position(
                        Some(player),
                        Zone::Hand,
                        index,
                    )?),
                    AppFuseSource::Trash { trash } => AppFuseSource::Trash {
                        trash: mapper.zone_position(Some(player), Zone::Trash, trash)?,
                    },
                },
                link_from: mapper.instance(link_from)?,
            },
            Self::SpiritEvolveByEffect {
                controller,
                target,
                hand_index,
            } => OpData::SpiritEvolveByEffect {
                controller,
                target: mapper.instance(target)?,
                hand_index: mapper.zone_position(Some(controller), Zone::Hand, hand_index)?,
            },
            Self::PlaceTrashCardsUnder {
                order,
                player,
                host,
                indices,
                below_top,
            } => OpData::PlaceTrashCardsUnder {
                order,
                player,
                host: mapper.instance(host)?,
                indices: mapper.zone_positions(Some(player), Zone::Trash, indices)?,
                below_top,
            },
            Self::PlaceHandCardUnderAsDigivolution {
                host,
                hand_index,
                bottom,
            } => OpData::PlaceHandCardUnderAsDigivolution {
                hand_index: mapper.host_zone_position(&host, Zone::Hand, hand_index)?,
                host: mapper.instance(host)?,
                bottom,
            },
            Self::DigivolveThisSecurityCard => OpData::DigivolveThisSecurityCard,
            Self::PlaceThisCardFaceUpOnSecurity => OpData::PlaceThisCardFaceUpOnSecurity,
            Self::PlaceThisCardFaceUpOnSecurityBottom => {
                OpData::PlaceThisCardFaceUpOnSecurityBottom
            }
            Self::PlaceThisCardFaceDownOnSecurity => OpData::PlaceThisCardFaceDownOnSecurity,
            Self::PlaceThisCardFaceDownOnSecurityBottom => {
                OpData::PlaceThisCardFaceDownOnSecurityBottom
            }
            Self::LinkThisCard { target } => OpData::LinkThisCard {
                target: mapper.instance(target)?,
            },
            Self::LinkCard {
                host,
                source,
                discount,
            } => OpData::LinkCard {
                source: (source).map_positions(mapper, Some(&host))?,
                host: mapper.instance(host)?,
                discount,
            },
            Self::LinkCardWithPayment {
                host,
                source,
                payment,
            } => OpData::LinkCardWithPayment {
                source: (source).map_positions(mapper, Some(&host))?,
                host: mapper.instance(host)?,
                payment,
            },
            Self::CreateToken {
                player,
                token,
                count,
            } => OpData::CreateToken {
                player,
                token,
                count,
            },
            Self::GainMemoryAtEndOfTurn { player, delta } => {
                OpData::GainMemoryAtEndOfTurn { player, delta }
            }
            Self::DeleteAtEndOfTurn { iid, duration } => OpData::DeleteAtEndOfTurn {
                iid: mapper.instance(iid)?,
                duration,
            },
            Self::ScheduleFuturePlay {
                card,
                from_zones,
                mandatory,
            } => OpData::ScheduleFuturePlay {
                card,
                from_zones,
                mandatory,
            },
            Self::ScheduleFutureLeave {
                iid,
                repeat,
                when_turn_count,
                kind,
                at,
            } => OpData::ScheduleFutureLeave {
                iid: mapper.instance(iid)?,
                repeat,
                when_turn_count,
                kind,
                at,
            },
            Self::SetBaseDp {
                iid,
                value,
                duration,
            } => OpData::SetBaseDp {
                iid: mapper.instance(iid)?,
                value,
                duration: (duration).map_references(mapper)?,
            },
            Self::TreatTamerAsDigimon { iid, dp, duration } => OpData::TreatTamerAsDigimon {
                iid: mapper.instance(iid)?,
                dp,
                duration: (duration).map_references(mapper)?,
            },
            Self::OverrideCardInfo {
                targets,
                name,
                colors,
                base_dp,
                duration,
            } => OpData::OverrideCardInfo {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                name,
                colors,
                base_dp,
                duration: (duration).map_references(mapper)?,
            },
            Self::ReturnDigivolutionCardToHand {
                card,
                to_deck_bottom,
            } => OpData::ReturnDigivolutionCardToHand {
                card: (card).map_references(mapper)?,
                to_deck_bottom,
            },
            Self::ReturnDigivolutionCardsToDeckBottom { order, host, cards } => {
                OpData::ReturnDigivolutionCardsToDeckBottom {
                    order,
                    host: mapper.instance(host)?,
                    cards: (cards).map_references(mapper)?,
                }
            }
            Self::HatchDigiEgg { player } => OpData::HatchDigiEgg { player },
            Self::MoveBreedingToBattle { player } => OpData::MoveBreedingToBattle { player },
            Self::MoveBreedingInstanceToBattle { iid } => OpData::MoveBreedingInstanceToBattle {
                iid: mapper.instance(iid)?,
            },
            Self::MoveBattleInstanceToBreeding { iid } => OpData::MoveBattleInstanceToBreeding {
                iid: mapper.instance(iid)?,
            },
            Self::WinGame { player } => OpData::WinGame { player },
            Self::PlayHandCardToBreeding {
                player,
                hand_index,
                payment,
            } => OpData::PlayHandCardToBreeding {
                player,
                hand_index: mapper.zone_position(Some(player), Zone::Hand, hand_index)?,
                payment,
            },
            Self::PlayTrashCardToBreeding {
                player,
                trash_index,
                payment,
            } => OpData::PlayTrashCardToBreeding {
                player,
                trash_index: mapper.zone_position(Some(player), Zone::Trash, trash_index)?,
                payment,
            },
            Self::SetNextDigivolveDiscountConditional { player, cond } => {
                OpData::SetNextDigivolveDiscountConditional { player, cond }
            }
            Self::SetNoBattleDeletionThisTurn => OpData::SetNoBattleDeletionThisTurn,
            Self::SetOpponentCantPlayDigimonByEffect { player } => {
                OpData::SetOpponentCantPlayDigimonByEffect { player }
            }
            Self::SetOpponentCantPlayDigimonUnderDpByEffect { player, dp } => {
                OpData::SetOpponentCantPlayDigimonUnderDpByEffect { player, dp }
            }
            Self::SetOpponentCantMoveDigimonUnderDpByEffect { player, dp } => {
                OpData::SetOpponentCantMoveDigimonUnderDpByEffect { player, dp }
            }
            Self::SetOpponentCantPlayTamerByEffect { player } => {
                OpData::SetOpponentCantPlayTamerByEffect { player }
            }
            Self::SetOpponentCantActivateOnPlay { player } => {
                OpData::SetOpponentCantActivateOnPlay { player }
            }
            Self::SetOpponentCantAddSecurityByEffect { player } => {
                OpData::SetOpponentCantAddSecurityByEffect { player }
            }
            Self::SuppressOpponentSecurityEffects { player } => {
                OpData::SuppressOpponentSecurityEffects { player }
            }
            Self::SetNextDigisorptionWindow { window } => {
                OpData::SetNextDigisorptionWindow { window }
            }
            Self::AddTimedAura {
                suspended,
                recipient,
                controller,
                dp,
                keyword,
                requires_keyword,
                attack_unsuspended_scope,
                restriction,
                immunity,
                max_digivolution_cards,
                min_level,
                max_level,
                required_trait,
                effect,
                side,
                duration,
            } => OpData::AddTimedAura {
                suspended,
                recipient,
                controller,
                dp,
                keyword,
                requires_keyword,
                attack_unsuspended_scope,
                restriction,
                immunity,
                max_digivolution_cards,
                min_level,
                max_level,
                required_trait,
                effect,
                side,
                duration: (duration).map_references(mapper)?,
            },
            Self::AddTimedDigimonAura {
                max_level,
                suspended,
                controller,
                dp,
                restriction,
                max_digivolution_cards,
                side,
                duration,
            } => OpData::AddTimedDigimonAura {
                max_level,
                suspended,
                controller,
                dp,
                restriction,
                max_digivolution_cards,
                side,
                duration: (duration).map_references(mapper)?,
            },
            Self::AddTimedPlayCost {
                controller,
                delta,
                side,
                duration,
            } => OpData::AddTimedPlayCost {
                controller,
                delta,
                side,
                duration: (duration).map_references(mapper)?,
            },
            Self::AddTimedPlayCostRestriction {
                controller,
                max_play_cost,
                restriction,
                side,
                duration,
            } => OpData::AddTimedPlayCostRestriction {
                controller,
                max_play_cost,
                restriction,
                side,
                duration: (duration).map_references(mapper)?,
            },
            Self::LockOpponentOption { player, duration } => OpData::LockOpponentOption {
                player,
                duration: (duration).map_references(mapper)?,
            },
            Self::ActivateEffectBox {
                target_iid,
                invocation,
                when,
                include_under,
                only_bottom,
                only_top_under,
            } => OpData::ActivateEffectBox {
                target_iid: mapper.instance(target_iid)?,
                invocation: (invocation).map_references(mapper)?,
                when,
                include_under,
                only_bottom,
                only_top_under,
            },
            Self::ActivateOwnSecurityEffectBox { iid } => OpData::ActivateOwnSecurityEffectBox {
                iid: mapper.instance(iid)?,
            },
            Self::ActivateSecurityEffectBox {
                invocation,
                player,
                sec_index,
                when,
            } => OpData::ActivateSecurityEffectBox {
                invocation: (invocation).map_references(mapper)?,
                player,
                sec_index: mapper.zone_position(Some(player), Zone::Security, sec_index)?,
                when,
            },
            Self::RevealAllSecurityChoose {
                player,
                destination,
            } => OpData::RevealAllSecurityChoose {
                player,
                destination,
            },
            Self::GrantXrosWildcard { iid } => OpData::GrantXrosWildcard {
                iid: mapper.instance(iid)?,
            },
            Self::GrantAllianceExtra {
                targets,
                count,
                duration,
            } => OpData::GrantAllianceExtra {
                targets: (targets)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                count,
                duration: (duration).map_references(mapper)?,
            },
            Self::DigiXrosFromTrash {
                player,
                trash_idx,
                materials,
            } => OpData::DigiXrosFromTrash {
                player,
                trash_idx: mapper.zone_position(Some(player), Zone::Trash, trash_idx)?,
                materials: materials
                    .into_iter()
                    .map(|material| material.map_positions(mapper, Some(player)))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::PlayUnderTamerCardAsDigimon { card } => OpData::PlayUnderTamerCardAsDigimon {
                card: (card).map_references(mapper)?,
            },
            Self::PlaceUnderTamerStackCardUnderDigimon {
                card,
                dest_host,
                bottom,
            } => OpData::PlaceUnderTamerStackCardUnderDigimon {
                card: (card).map_references(mapper)?,
                dest_host: mapper.instance(dest_host)?,
                bottom,
            },
            Self::StagePlayUnderTamerCards {
                order,
                player,
                sources,
            } => OpData::StagePlayUnderTamerCards {
                order,
                player,
                sources: (sources)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            },
            Self::StagePlayBattleCardUnder { source } => OpData::StagePlayBattleCardUnder {
                source: mapper.instance(source)?,
            },
            Self::StagePlayTrashCardsUnder { player, indices } => {
                OpData::StagePlayTrashCardsUnder {
                    player,
                    indices: mapper.zone_positions(Some(player), Zone::Trash, indices)?,
                }
            }
            Self::StagePlaySecurityCardsUnder {
                order,
                player,
                indices,
            } => OpData::StagePlaySecurityCardsUnder {
                order,
                player,
                indices: mapper.zone_positions(Some(player), Zone::Security, indices)?,
            },
            Self::PlaceTrashCardUnderTamer {
                player,
                trash_index,
                tamer,
            } => OpData::PlaceTrashCardUnderTamer {
                player,
                trash_index: mapper.zone_position(Some(player), Zone::Trash, trash_index)?,
                tamer: mapper.instance(tamer)?,
            },
            Self::RevealEggDeckTopUnderHost { host } => OpData::RevealEggDeckTopUnderHost {
                host: mapper.instance(host)?,
            },
            Self::PlaceEggDeckTopAsTopDigivolution { host, egg } => {
                OpData::PlaceEggDeckTopAsTopDigivolution {
                    host: mapper.instance(host)?,
                    egg: egg.map_references(mapper)?,
                }
            }
            Self::PlayUpToNNamedFromDigivolution {
                host,
                name,
                count,
                optional,
                pick,
            } => OpData::PlayUpToNNamedFromDigivolution {
                host: mapper.instance(host)?,
                name,
                count,
                optional,
                pick,
            },
            Self::MoveNamedDigivolutionCardToHostBottom {
                from_host,
                name,
                to_host,
                pick,
            } => OpData::MoveNamedDigivolutionCardToHostBottom {
                from_host: mapper.instance(from_host)?,
                name,
                to_host: mapper.instance(to_host)?,
                pick,
            },
            Self::BlindReturnOpponentHandToDeckBottom { chooser, keep } => {
                OpData::BlindReturnOpponentHandToDeckBottom { chooser, keep }
            }
            Self::BlindPlaceOpponentHandCardUnder { host } => {
                OpData::BlindPlaceOpponentHandCardUnder {
                    host: mapper.instance(host)?,
                }
            }
            Self::PlaceHandCardOnSecurityTopFacedown {
                player,
                index,
                bottom,
                face_up,
            } => OpData::PlaceHandCardOnSecurityTopFacedown {
                player,
                index: mapper.zone_position(Some(player), Zone::Hand, index)?,
                bottom,
                face_up,
            },
            Self::DeleteBreedingDigimon { iid } => OpData::DeleteBreedingDigimon {
                iid: mapper.instance(iid)?,
            },
            Self::TrashBreedingDigimon { iid } => OpData::TrashBreedingDigimon {
                iid: mapper.instance(iid)?,
            },
            Self::MoveStackTop {
                iid,
                count,
                destination,
            } => OpData::MoveStackTop {
                iid: mapper.instance(iid)?,
                count,
                destination,
            },
            Self::SecurityTopToDeckBottom { player } => OpData::SecurityTopToDeckBottom { player },
            Self::ReturnTopOfStackToHand { iid } => OpData::ReturnTopOfStackToHand {
                iid: mapper.instance(iid)?,
            },
            Self::SetOpponentCost10PlusCantAttackPlayers { player, until } => {
                OpData::SetOpponentCost10PlusCantAttackPlayers { player, until }
            }
            Self::SetOpponentCantSuspendExceptHighestCost { player, until } => {
                OpData::SetOpponentCantSuspendExceptHighestCost { player, until }
            }
            Self::SetOpponentCantPlayFromTrashByEffect { player } => {
                OpData::SetOpponentCantPlayFromTrashByEffect { player }
            }
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for LinkCardSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> LinkCardSourceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<LinkCardSourceData<J>, M::Error> {
        self.map_positions(mapper, None)
    }

    pub(in crate::internals) fn map_positions<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        host: Option<&I::Instance>,
    ) -> Result<LinkCardSourceData<J>, M::Error> {
        Ok(match self {
            Self::Hand(field0) => LinkCardSourceData::Hand(match host {
                Some(host) => mapper.host_zone_position(host, Zone::Hand, field0)?,
                None => mapper.unproven_position(field0)?,
            }),
            Self::OwnStack(field0) => {
                LinkCardSourceData::OwnStack((field0).map_references(mapper)?)
            }
            Self::Trash(field0) => LinkCardSourceData::Trash(match host {
                Some(host) => mapper.host_zone_position(host, Zone::Trash, field0)?,
                None => mapper.unproven_position(field0)?,
            }),
            Self::SourceStack { card } => LinkCardSourceData::SourceStack {
                card: (card).map_references(mapper)?,
            },
            Self::Battle { iid } => LinkCardSourceData::Battle {
                iid: mapper.instance(iid)?,
            },
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for OptionUseSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> OptionUseSourceData<I> {
    pub(in crate::internals) fn map_positions<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        player: Option<Pid>,
    ) -> Result<OptionUseSourceData<J>, M::Error> {
        Ok(match self {
            Self::Hand(field0) => {
                OptionUseSourceData::Hand(mapper.zone_position(player, Zone::Hand, field0)?)
            }
            Self::Trash(field0) => {
                OptionUseSourceData::Trash(mapper.zone_position(player, Zone::Trash, field0)?)
            }
            Self::Revealed { batch, offset } => OptionUseSourceData::Revealed {
                offset: DeckOffset(mapper.reveal_position(&batch.0, offset.0)?),
                batch: (batch).map_references(mapper)?,
            },
            Self::UnderInstance { card } => OptionUseSourceData::UnderInstance {
                card: (card).map_references(mapper)?,
            },
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for DigiEggReturnSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> DigiEggReturnSourceData<I> {
    pub(in crate::internals) fn map_positions<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        player: Option<Pid>,
    ) -> Result<DigiEggReturnSourceData<J>, M::Error> {
        Ok(match self {
            Self::Trash(field0) => {
                DigiEggReturnSourceData::Trash(mapper.zone_position(player, Zone::Trash, field0)?)
            }
            Self::Digivolution { card } => DigiEggReturnSourceData::Digivolution {
                card: (card).map_references(mapper)?,
            },
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for DnaSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> DnaSourceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DnaSourceData<J>, M::Error> {
        Ok(match self {
            Self::Field(field0) => DnaSourceData::Field(mapper.instance(field0)?),
            Self::Trash(field0) => {
                DnaSourceData::Trash(mapper.zone_position(None, Zone::Trash, field0)?)
            }
            Self::Hand(field0) => {
                DnaSourceData::Hand(mapper.zone_position(None, Zone::Hand, field0)?)
            }
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for DurationData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> DurationData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DurationData<J>, M::Error> {
        Ok(match self {
            Self::ThisTurn => DurationData::ThisTurn,
            Self::UntilNextTurn => DurationData::UntilNextTurn,
            Self::UntilEndOfYourNextTurn => DurationData::UntilEndOfYourNextTurn,
            Self::UntilEndOfOpponentsNextTurn => DurationData::UntilEndOfOpponentsNextTurn,
            Self::UntilEndOfTurnCount(field0) => DurationData::UntilEndOfTurnCount(field0),
            Self::UntilEndOfAttack(field0) => {
                DurationData::UntilEndOfAttack(mapper.attack(field0)?)
            }
            Self::Permanent => DurationData::Permanent,
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for RevealedCardReceiptData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> RevealedCardReceiptData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<RevealedCardReceiptData<J>, M::Error> {
        let Self(field0) = self;
        Ok(RevealedCardReceiptData::<J>(mapper.reveal(field0)?))
    }
}

#[cfg(test)]
mod deletion_wire_tests {
    use super::*;

    #[test]
    fn deletion_trace_keeps_the_requested_fact() {
        for (op, wire) in [
            (
                crate::Op::Delete { iid: 7 },
                serde_json::json!({"Delete": {"iid": 7}}),
            ),
            (
                crate::Op::DeleteWithFacts {
                    iid: 7,
                    read: DeletedFactKind::Level,
                },
                serde_json::json!({"DeleteWithFacts": {"iid": 7, "read": "Level"}}),
            ),
            (
                crate::Op::DeleteWithFacts {
                    iid: 7,
                    read: DeletedFactKind::PlayCost,
                },
                serde_json::json!({"DeleteWithFacts": {"iid": 7, "read": "PlayCost"}}),
            ),
        ] {
            assert_eq!(serde_json::to_value(op).unwrap(), wire);
        }
    }
}

/// The end of one numbered turn, distinct from an instance identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct TurnEnd(u32);

impl TurnEnd {
    pub const fn at(turn: u32) -> Self {
        Self(turn)
    }
    pub(in crate::internals) const fn count(self) -> u32 {
        self.0
    }
}

impl<I: crate::IdentityFamily> Payment<LiveDigivolveDiscountData<I>> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<Payment<LiveDigivolveDiscountData<J>>, M::Error> {
        Ok(match self {
            Self::PrintedCost { discount } => Payment::PrintedCost { discount },
            Self::PrintedCostLive { discount } => Payment::PrintedCostLive {
                discount: discount.map_references(mapper)?,
            },
            Self::Specified(amount) => Payment::Specified(amount),
            Self::WithoutPaying => Payment::WithoutPaying,
        })
    }
}

impl PartialOrd for DigiEggReturnSource {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DigiEggReturnSource {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Self::Trash(left), Self::Trash(right)) => left.cmp(right),
            (Self::Digivolution { card: left }, Self::Digivolution { card: right }) => {
                left.cmp(right)
            }
            (Self::Trash(_), Self::Digivolution { .. }) => std::cmp::Ordering::Less,
            (Self::Digivolution { .. }, Self::Trash(_)) => std::cmp::Ordering::Greater,
        }
    }
}

#[cfg(test)]
mod payment_tests {
    use super::*;

    #[test]
    fn printed_cost_reduction_retains_present_values() {
        for (discount, amount) in [(4, 7), (0, 11), (-2, 13), (20, 0)] {
            let payment = Payment::printed_cost_reduced_by(CardNumber::new(discount));
            assert_eq!(payment, Some(Payment::PrintedCost { discount }));
            assert_eq!(
                payment.and_then(|payment| payment.amount(Some(11), 0)),
                Some(amount)
            );
        }
    }

    #[test]
    fn printed_cost_reduction_preserves_absence() {
        assert_eq!(Payment::printed_cost_reduced_by(CardNumber::ABSENT), None);
    }
}

#[cfg(test)]
mod operation_projection_tests {
    use super::*;
    use crate::internals::reference::{ExposeReferences, ForeignReference, LowerReferences};

    fn game() -> Game {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(50, vec!["T-UNDER".into(), "T-TOP".into()]));
        game.ensure_card_ids();
        game
    }

    fn roundtrip(game: &Game, op: Op) -> OpData<CardIdentities> {
        let wire = serde_json::to_value(&op).unwrap();
        let projected: OpData<CardIdentities> =
            op.map_references(&mut ExposeReferences::new(game)).unwrap();
        let lowered: Op = projected
            .clone()
            .map_references(&mut LowerReferences::new(game))
            .unwrap();
        assert_eq!(wire, serde_json::to_value(lowered).unwrap());
        projected
    }

    #[test]
    fn reveal_routes_preserve_wire_and_reject_foreign_references() {
        let game = game();
        let op = crate::OpData::RouteRevealed {
            batch: RevealBatch::new(3),
            routes: vec![crate::RevealRouteData::Under {
                host: 50,
                offsets: vec![DeckOffset(0)],
                face_down: false,
                tamer_only: false,
            }],
            rest: RevealRemainder::DeckBottom,
        };
        assert_eq!(
            serde_json::to_value(&op).unwrap(),
            serde_json::json!({"RouteRevealed":{"batch":3,"routes":[{"Under":{"host":50,"offsets":[0],"face_down":false,"tamer_only":false}}],"rest":"DeckBottom"}})
        );
        let projected = roundtrip(&game, op);
        let debug = format!("{projected:?}");
        assert!(debug.contains("RevealRef(..)"));
        assert!(!debug.contains("host: 50"));
        assert!(matches!(
            projected.map_references(&mut LowerReferences::new(&Game::new())),
            Err(ForeignReference)
        ));
    }

    #[test]
    fn simultaneous_selected_sources_keep_physical_lifetimes() {
        let game = game();
        let op = crate::OpData::Simultaneous(
            crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                order: PlacementOrder::Selected,
                host: 50,
                cards: vec![SelectedUnderCard::at(&game, 50, 0)],
                bottom: true,
            },
        );
        let projected = roundtrip(&game, op);
        let debug = format!("{projected:?}");
        assert!(debug.contains("InstanceRef(..)"));
        assert!(debug.contains("CardLifetimeRef(..)"));
        assert!(!debug.contains("host: 50"));
        assert!(!debug.contains("generation:"));
    }

    #[test]
    fn digixros_materials_project_each_field_identity_and_reject_another_game() {
        let game = game();
        let op = crate::OpData::DigiXrosFromTrash {
            player: 0,
            trash_idx: 2,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Battle(50),
                crate::XrosMaterialData::UnderTamer(50, 0),
                crate::XrosMaterialData::Trash(3),
                crate::XrosMaterialData::Wildcard(50),
            ],
        };
        let projected = roundtrip(&game, op);
        let debug = format!("{projected:?}");
        assert_eq!(debug.matches("InstanceRef(..)").count(), 3);
        assert!(matches!(
            projected.map_references(&mut LowerReferences::new(&Game::new())),
            Err(ForeignReference)
        ));
    }

    #[test]
    fn live_payment_projection_retains_its_callback_and_source() {
        let game = game();
        let op = crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 50,
            hand_index: 0,
            payment: Payment::PrintedCostLive {
                discount: LiveDigivolveDiscount {
                    controller: 0,
                    source: Some(50),
                    read: |_| 3,
                },
            },
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        };
        let projected = roundtrip(&game, op);
        assert!(!format!("{projected:?}").contains("Some(50)"));
        let lowered: Op = projected
            .map_references(&mut LowerReferences::new(&game))
            .unwrap();
        let crate::OpData::EffectDigivolveFromHand { payment, .. } = lowered else {
            panic!("unexpected op");
        };
        let resolved = payment.resolve(
            crate::Board::full(&game, 0),
            &Registry::new(vec![]),
            50,
            false,
        );
        assert_eq!(resolved, Payment::PrintedCost { discount: 3 });
    }
}

#[cfg(test)]
mod under_placement_wire_tests {
    use super::*;

    #[test]
    fn runtime_under_placement_preserves_old_source_wire() {
        for json in [
            r#"{"Link":{"source":2,"index":1}}"#,
            r#"{"Field":{"iid":2}}"#,
            r#"{"EggDeckTop":{"player":0}}"#,
            r#"{"Hand":{"index":1,"bottom":true}}"#,
            r#"{"Trash":{"player":0,"index":1,"bottom":false}}"#,
        ] {
            let source: UnderCardPlacement = serde_json::from_str(json).unwrap();
            assert_eq!(serde_json::to_string(&source).unwrap(), json);
        }
    }

    #[test]
    fn runtime_under_placement_restores_exact_lifetime_without_fixture_authority() {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["ST1-03".into(), "BT12-087".into()]));
        game.ensure_card_ids();
        let selected = SelectedUnderCard::at(&game, 2, 0);
        let source = UnderCardPlacement::Under {
            card: selected,
            bottom: true,
        };
        let encoded = serde_json::to_vec(&source).unwrap();
        let restored: UnderCardPlacement = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(source, restored);
        let UnderCardPlacement::Under { card, bottom } = restored else {
            panic!("under source")
        };
        assert!(bottom);
        assert_eq!(card.resolve(&game), Some(0));

        let mut forged: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        forged["Under"]["card"]["reference"] = serde_json::Value::Null;
        forged["Under"]["card"]["fixture"] = serde_json::Value::Bool(true);
        let restored: UnderCardPlacement = serde_json::from_value(forged).unwrap();
        let UnderCardPlacement::Under { card, .. } = restored else {
            panic!("under source")
        };
        assert_eq!(
            card.resolve(&game),
            None,
            "wire cannot make an unproven slot selectable"
        );

        let mut stale: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        stale["Under"]["card"]["reference"]["generation"] = serde_json::Value::from(u64::MAX);
        let restored: UnderCardPlacement = serde_json::from_value(stale).unwrap();
        let UnderCardPlacement::Under { card, .. } = restored else {
            panic!("under source")
        };
        assert_eq!(
            card.resolve(&game),
            None,
            "a different lifetime is not this selected card"
        );
    }
}
