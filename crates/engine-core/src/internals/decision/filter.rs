use super::*;
use crate::card_def::RawCardFacts as _;
use crate::card_def::RawCardTraits as _;

/// Criteria for a card in a non-field zone (a tutor/search target). All set
/// conditions AND together. Built with `CardFilter::any()` + chained builders.
#[derive(Clone, Copy, Debug, Default)]
pub struct CardFilter {
    pub(in crate::internals) card_type: Option<CardType>,
    pub(in crate::internals) has_trait: Option<&'static crate::TraitRef>,
    /// M14 (BT24-078): an OR-set of traits — the card matches if it has ANY one of these
    /// (the trait mirror of [`XrosMaterialSpec::any_traits`]). Empty `&[]` (the default) = no
    /// constraint; lets a filter express "[Evil] OR [Fallen Angel]" which the AND-only `has_trait`
    /// can't. ANDed with `has_trait` when both are set.
    pub(in crate::internals) any_traits: &'static [&'static crate::TraitRef],
    /// Independent exact and contains name constraints.
    pub(in crate::internals) name_queries: [Option<&'static crate::NameRef>; 2],
    pub(in crate::internals) color: Option<Color>,
    /// An OR-set of colours — the card matches if it has ANY one of them (the colour mirror of
    /// [`Self::any_traits`], for the printed "a red or yellow Tamer card" phrasing the AND-only
    /// `color` can't express). Empty `&[]` (the default) = no constraint; ANDed with `color` when
    /// both are set. Printed colours, like `color`.
    pub(in crate::internals) any_colors: &'static [Color],
    pub(in crate::internals) min_colors: u8,
    pub(in crate::internals) max_level: Option<CardNumber<u8>>,
    pub(in crate::internals) min_level: Option<CardNumber<u8>>,
    /// A2: max printed play cost ("a card with a play cost of N or less").
    pub(in crate::internals) max_play_cost: Option<CardNumber<i32>>,
    /// A2: min printed play cost.
    pub(in crate::internals) min_play_cost: Option<CardNumber<i32>>,
    /// M1 (BT4): require a printed [`Form`] — "a [Hybrid] form Digimon card" (BT4-113/114
    /// `[On Deletion]` play). Matched against the zone card's `def.form`.
    pub(in crate::internals) form: Option<Form>,
    /// N1 (BT12) §4-23: require (`Some(true)`) / forbid (`Some(false)`) the candidate to
    /// have ＜Save＞ in its printed text — "a card with ＜Save＞ in its text from your trash/hand/
    /// under a Tamer/deck" (BT12-074/075/086/097/109 …). `None` = unconstrained. Reads the candidate
    /// card's `def.prints_save` via [`crate::prints_save`].
    pub(in crate::internals) in_text: Option<&'static TextRef>,
    /// The candidate must be one of these printed card NUMBERS. For "this card" in a zone where
    /// the effect holds no instance handle: a name read answers for every other card printed with
    /// that name, a number cannot. Empty `&[]` (the default) = no constraint.
    pub(in crate::internals) printed_number_is_any: &'static [&'static str],
}

impl CardFilter {
    pub fn matches_name(mut self, query: &'static crate::NameRef) -> Self {
        self.name_queries[query.filter_slot()] = Some(query);
        self
    }

    pub fn any() -> Self {
        Self::default()
    }
    pub fn card_type(mut self, t: CardType) -> Self {
        self.card_type = Some(t);
        self
    }
    pub fn with_trait(mut self, t: &'static crate::TraitRef) -> Self {
        self.has_trait = Some(t);
        self
    }
    pub fn color(mut self, c: Color) -> Self {
        self.color = Some(c);
        self
    }
    /// Require ANY of `cs` (an OR-set) — "a red or yellow Tamer card", which the single
    /// [`Self::color`] can't express.
    pub fn any_colors(mut self, cs: &'static [Color]) -> Self {
        self.any_colors = cs;
        self
    }
    /// Minimum distinct printed colours, using the same face as the colour predicates.
    pub fn min_colors(mut self, count: u8) -> Self {
        self.min_colors = count;
        self
    }
    pub fn max_level(mut self, v: impl Into<CardNumber<u8>>) -> Self {
        self.max_level = Some(v.into());
        self
    }
    pub fn min_level(mut self, v: impl Into<CardNumber<u8>>) -> Self {
        self.min_level = Some(v.into());
        self
    }
    pub fn max_play_cost(mut self, v: impl Into<CardNumber<i32>>) -> Self {
        self.max_play_cost = Some(v.into());
        self
    }
    pub fn min_play_cost(mut self, v: impl Into<CardNumber<i32>>) -> Self {
        self.min_play_cost = Some(v.into());
        self
    }
    /// `Form::Absent` is not a criterion — it is the "this card has no form cell" default, and
    ///  it has no trait word, so a filter carrying it matches NOTHING. To mean "any
    /// form", leave this unset. `Form::Unknown` IS a real criterion: it selects the cards whose
    /// form cell literally prints the word (BT19-077 Calumon).
    pub fn form(mut self, f: Form) -> Self {
        self.form = Some(f);
        self
    }
    /// N1 (BT12) §4-23: require (`true`) the candidate to have ＜Save＞ in its printed text.
    pub fn in_text(mut self, query: &'static TextRef) -> Self {
        self.in_text = Some(query);
        self
    }
    /// M14 (BT24-078): require the card to have ANY of `ts` (an OR-set) — e.g. "[Evil] OR
    /// [Fallen Angel]" which the single `with_trait` can't express.
    pub fn any_traits(mut self, ts: &'static [&'static crate::TraitRef]) -> Self {
        self.any_traits = ts;
        self
    }
    /// Restrict to these printed card numbers — the "this card" read, see the field.
    #[cfg(test)]
    pub fn printed_number_is_any(mut self, ns: &'static [&'static str]) -> Self {
        self.printed_number_is_any = ns;
        self
    }

    fn unconstrained(&self) -> bool {
        self.card_type.is_none()
            && self.has_trait.is_none()
            && self.any_traits.is_empty()
            && self.name_queries.iter().all(Option::is_none)
            && self.color.is_none()
            && self.any_colors.is_empty()
            && self.min_colors == 0
            && self.max_level.is_none()
            && self.min_level.is_none()
            && self.max_play_cost.is_none()
            && self.min_play_cost.is_none()
            && self.form.is_none()
            && self.in_text.is_none()
            && self.printed_number_is_any.is_empty()
    }

    /// Whether a zone card matches. An unknown card (`def == None`) matches only when
    /// the filter is unconstrained. Trait/name use the §A7 rule-trait / name-alias views.
    pub(crate) fn matches(&self, def: Option<LiveCard<'_>>) -> bool {
        match def {
            None => self.unconstrained(),
            Some(def) => {
                let def = def.definition();
                self.card_type.is_none_or(|t| if t == CardType::Option { def.is_option_card() } else { t == def.card_type })
                    && self
                        .has_trait
                        .is_none_or(|t| t.matches(&crate::LiveCard::loose(def)))
                    && (self.any_traits.is_empty()
                        || self
                            .any_traits
                            .iter()
                            .any(|t| t.matches(&crate::LiveCard::loose(def))))
                    && self.name_queries.iter().flatten().all(|query| {
                        if self.card_type == Some(CardType::Option) { query.matches_option(def) } else { query.matches(def) }
                    })
                    && self.color.is_none_or(|c| if self.card_type == Some(CardType::Option) { def.option_has_color(c) } else { def.colors.contains(&c) })
                    && (self.any_colors.is_empty()
                        || self.any_colors.iter().any(|c| if self.card_type == Some(CardType::Option) { def.option_has_color(*c) } else { def.colors.contains(c) }))
                    && (if self.card_type == Some(CardType::Option) { def.option_color_count() } else { def.color_count() }) >= usize::from(self.min_colors)
                    // A level-LESS Digimon (no printed level — EX2 ADR-series / Mother D-Reaper /
                    // Calumon now reach the battle area) is OUTSIDE the level continuum: it is
                    // neither "level N or lower" nor "level N or higher", so a level-bounded filter
                    // never selects it (NOT treated as level 0).
                    && self.max_level.is_none_or(|cap| cap.raw().is_some_and(|cap| def.level.raw().is_some_and(|lv| lv <= cap)))
                    && self.min_level.is_none_or(|f| f.raw().is_some_and(|f| def.level.raw().is_some_and(|lv| lv >= f)))
                    // Q843 (ST18-08, the same shape as the level line above): a card with NO play
                    // cost is OUTSIDE the play-cost order — "Digi-Egg cards don't have play costs,
                    // so they can't be played" by "a card … with a play cost of 4 or less". It is
                    // neither "N or less" nor "N or more" (NOT treated as play cost 0).
                    && self.max_play_cost.is_none_or(|cap| cap.raw().is_some_and(|cap| def.is_play_cost_at_most(cap)))
                    && self.min_play_cost.is_none_or(|f| f.raw().is_some_and(|f| def.is_play_cost_at_least(f)))
                    && self.form.is_none_or(|f| {
                        // §2-3-2: the form cell IS a trait, so this reads `base_traits`
                        // rather than the raw field — a §2-3-4-2 `(Rule) Trait: Has [X]`
                        // grant counts, which a `def.form == f` compare would miss.
                        !f.as_trait().is_empty()
                            && f
                                .as_trait()
                                .iter()
                                .all(|w| crate::card_def::base_traits(def).any(|t| t == *w))
                    })
                    // N1 §4-23: the candidate's printed ＜Save＞ text must match the constraint.
                    && self.in_text.is_none_or(|query| query.matches(def))
                    && (self.printed_number_is_any.is_empty()
                        || def.printed_number_is_any(self.printed_number_is_any))
            }
        }
    }
}

/// Which battle-area instances a choice may target. A criteria bag (all conditions
/// AND together); `legal` evaluates it against the board. Built with the
/// `opponent_digimon()`/`your_digimon()`/`any_digimon()` starters + chained builder
/// methods, e.g. `Filter::opponent_digimon().max_dp(5000).with_trait(&query::DRAGON)`.
/// (`max_dp` is checked against PRINTED dp here — effective-DP filtering is applied by
/// the engine where it matters.)
#[derive(Clone, Debug)]
pub struct FilterData<I: crate::IdentityFamily> {
    pub(in crate::internals) side: Side,
    card_type: FieldCardType,
    /// `max_dp`/`min_dp` are matched against **effective** DP (§2-5: printed + active
    /// modifiers) — A2 — so "with 4000 DP or less" tracks the live board, not the print.
    pub(in crate::internals) max_dp: Option<CardNumber<i32>>,
    pub(in crate::internals) min_dp: Option<CardNumber<i32>>,
    pub(in crate::internals) max_level: Option<CardNumber<u8>>,
    pub(in crate::internals) min_level: Option<CardNumber<u8>>,
    pub(in crate::internals) has_trait: Option<&'static crate::TraitRef>,
    /// Any declared trait query may match; an empty group adds no constraint.
    pub(in crate::internals) any_traits: &'static [&'static crate::TraitRef],
    /// §2-3-1-2: 「「X」」 in bare brackets names the card exactly (alias-aware, instance-aware).
    pub(in crate::internals) name_queries: [Option<&'static crate::NameRef>; 2],
    pub(in crate::internals) color: Option<Color>,
    /// A2: max/min printed play cost ("a Digimon with a play cost of N or less").
    pub(in crate::internals) max_play_cost: Option<CardNumber<i32>>,
    pub(in crate::internals) min_play_cost: Option<CardNumber<i32>>,
    /// A2: require the target to currently have this keyword/property (printed or
    /// granted) — e.g. "delete 1 of your opponent's Digimon with `<Blocker>`".
    pub(in crate::internals) has_keyword: Option<Property>,
    /// Max digivolution cards under the top — `Some(0)` is "a Digimon with **no
    /// digivolution cards**" (a freshly-played Digimon whose stack is just its top).
    /// Counted as `stack.len() - 1`.
    pub(in crate::internals) max_digivolution_cards: Option<u8>,
    /// M-F: require the target's suspended state (§4-13) — `Some(true)` = "a **suspended**
    /// Digimon" (e.g. ST4-16 "return 1 of your opponent's suspended Digimon"), `Some(false)`
    /// = "an unsuspended Digimon". A static read of `Instance.suspended` (no recompute).
    pub(in crate::internals) suspended: Option<bool>,
    /// M1 (BT4): require a printed [`Form`] on the target's top card — "1 of your
    /// [Hybrid] form Digimon" (BT4-098 Atomic Inferno). A static read of the top `def.form`.
    pub(in crate::internals) form: Option<Form>,
    /// N1 (BT12) §4-23: require (`Some(true)`) the target's top card to have ＜Save＞ in
    /// its printed text — "your Digimon with ＜Save＞ in its text" (BT12-098). A static read of the
    /// top `def.prints_save`. `None` = unconstrained.
    /// Q5846 「「X」の記述がある」 — the candidate must carry this token anywhere in its printed
    /// text (name, traits, effects, inherited, (Rule), security, every requirement line), which is
    /// wider than its name and sometimes disjoint from it. Resolved by the closed
    /// [`crate::card_text::has_in_text`] table; a token it does not know matches nothing.
    pub(in crate::internals) in_text: Option<&'static TextRef>,
    /// NEW-5 (EX1-021 MetalGarurumon, Q3208): `Some(true)` = require the target to carry a
    /// live `[On Deletion]` effect (printed top, any digivolution card, granted, or absorbed) — "1 of
    /// your opponent's Digimon WITH an `[On Deletion]` effect". An instance-aware read (like keyword),
    /// so it is checked in `legal` via the live timing query, not `matches_static`. `None` =
    /// unconstrained.
    pub(in crate::internals) has_on_deletion: Option<bool>,
    /// Exclude one instance (for "your OTHER Digimon" — pass `ctx.self_iid`).
    pub(in crate::internals) exclude: Option<I::Instance>,
}

#[derive(Clone, Copy, Debug)]
enum FieldCardType {
    Any,
    Single(CardType),
    DigimonOrTamer,
}

pub type Filter = FilterData<crate::RuntimeIdentities>;
pub type InstanceFilter = FilterData<crate::CardIdentities>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Yours,
    Opponent,
    Either,
}

#[allow(private_bounds)]
impl<I: crate::IdentityFamily> FilterData<I> {
    /// Select a printed card type, or all battle-area card types with `None`.
    pub fn card_type(mut self, card_type: impl Into<Option<CardType>>) -> Self {
        self.card_type = card_type
            .into()
            .map_or(FieldCardType::Any, FieldCardType::Single);
        self
    }

    /// Match either live Digimon or Tamer membership, excluding battle Options.
    pub fn digimon_or_tamer(mut self) -> Self {
        self.card_type = FieldCardType::DigimonOrTamer;
        self
    }

    pub fn matches_name(mut self, query: &'static crate::NameRef) -> Self {
        self.name_queries[query.filter_slot()] = Some(query);
        self
    }

    /// Base filter: a Digimon on `side` with no other criteria.
    fn digimon(side: Side) -> Self {
        Self {
            side,
            card_type: FieldCardType::Single(CardType::Digimon),
            max_dp: None,
            min_dp: None,
            max_level: None,
            min_level: None,
            has_trait: None,
            any_traits: &[],
            name_queries: [None; 2],
            color: None,
            max_play_cost: None,
            min_play_cost: None,
            has_keyword: None,
            max_digivolution_cards: None,
            suspended: None,
            form: None,
            in_text: None,
            has_on_deletion: None,
            exclude: None,
        }
    }
    pub fn opponent_digimon() -> Self {
        Self::digimon(Side::Opponent)
    }
    pub fn your_digimon() -> Self {
        Self::digimon(Side::Yours)
    }
    pub fn any_digimon() -> Self {
        Self::digimon(Side::Either)
    }

    // ── chained criteria (Filter is Copy, so these consume + return) ──
    pub fn max_dp(mut self, v: impl Into<CardNumber<i32>>) -> Self {
        self.max_dp = Some(v.into());
        self
    }
    pub fn min_dp(mut self, v: impl Into<CardNumber<i32>>) -> Self {
        self.min_dp = Some(v.into());
        self
    }
    pub fn max_level(mut self, v: impl Into<CardNumber<u8>>) -> Self {
        self.max_level = Some(v.into());
        self
    }
    pub fn min_level(mut self, v: impl Into<CardNumber<u8>>) -> Self {
        self.min_level = Some(v.into());
        self
    }
    pub fn with_trait(mut self, t: &'static crate::TraitRef) -> Self {
        self.has_trait = Some(t);
        self
    }
    /// Require at least one declared trait query to match.
    pub fn any_traits(mut self, fragments: &'static [&'static crate::TraitRef]) -> Self {
        self.any_traits = fragments;
        self
    }
    pub fn color(mut self, c: Color) -> Self {
        self.color = Some(c);
        self
    }
    pub fn max_play_cost(mut self, v: impl Into<CardNumber<i32>>) -> Self {
        self.max_play_cost = Some(v.into());
        self
    }
    pub fn min_play_cost(mut self, v: impl Into<CardNumber<i32>>) -> Self {
        self.min_play_cost = Some(v.into());
        self
    }
    pub fn has_keyword(mut self, kw: Property) -> Self {
        self.has_keyword = Some(kw);
        self
    }
    pub fn max_digivolution_cards(mut self, v: u8) -> Self {
        self.max_digivolution_cards = Some(v);
        self
    }
    pub fn suspended(mut self, v: bool) -> Self {
        self.suspended = Some(v);
        self
    }
    /// `Form::Absent` is not a criterion — it is the "this card has no form cell" default, and
    ///  it has no trait word, so a filter carrying it matches NOTHING. To mean "any
    /// form", leave this unset. `Form::Unknown` IS a real criterion: it selects the cards whose
    /// form cell literally prints the word (BT19-077 Calumon).
    pub fn form(mut self, f: Form) -> Self {
        self.form = Some(f);
        self
    }

    /// Q5846: the target has `token` in its printed text — not in its name.
    pub fn in_text(mut self, token: &'static TextRef) -> Self {
        self.in_text = Some(token);
        self
    }
    /// NEW-5 (EX1-021): require (`true`) the target to carry a live `[On Deletion]` effect.
    pub fn has_on_deletion(mut self, v: bool) -> Self {
        self.has_on_deletion = Some(v);
        self
    }
    pub fn exclude(mut self, iid: Option<I::Instance>) -> Self {
        self.exclude = iid;
        self
    }
}

impl Filter {
    /// The instance ids that match this filter, from `chooser`'s point of view. DP and
    /// keyword criteria read the **effective** board (A2) via the shared helpers, so the
    /// same filter is correct mid-effect (after buffs) and at choice time. NEW-5: the
    /// COLOUR criterion also reads EFFECTIVE colours (printed ∪ "also treated as [colour]") — at
    /// genuine pick sites. A persistent-recompute caller uses [`Self::legal_printed_color`] (see
    /// `PersistentCtx::matching`), which reads PRINTED colours to avoid the colour→collect_modifiers
    /// recursion (exactly as that path already forbids dp/keyword filters).
    #[cfg(test)]
    pub(crate) fn legal(&self, game: &Game, registry: &Registry, chooser: Pid) -> Vec<Iid> {
        self.legal_inner(
            game,
            registry,
            chooser,
            true,
            crate::state::ReadBudget::FULL,
        )
    }

    /// [`Filter::legal`] at an explicit budget — the form a [`crate::Board`] spends its own
    /// remaining budget through.
    pub(crate) fn legal_effective_color_at(
        &self,
        game: &Game,
        registry: &Registry,
        chooser: Pid,
        budget: crate::state::ReadBudget<'_>,
    ) -> Vec<Iid> {
        self.legal_inner(game, registry, chooser, true, budget)
    }

    /// NEW-5: [`Self::legal`] with the colour criterion read from PRINTED colours only,
    /// and every DERIVED criterion evaluated at `depth` instead of restarting the fold. The form
    /// behind `PersistentCtx::matching` (mid-collect).
    ///
    /// (review triage): `depth` is what makes this safe, and it is not optional. Four of
    /// this filter's criteria fold `collect_modifiers` — `max_dp`/`min_dp`, `has_keyword`,
    /// `max_play_cost`/`min_play_cost` (via `effective_play_cost`) and `card_type ==
    /// Digimon` (via the `TreatedAsDigimon` marker scan in `reader_is_field_digimon`). The last
    /// two were reached UNCONDITIONALLY by every `matching` call and restarted at
    /// `ReadDepth::FULL`; a `matching(Filter::…play_cost…)` on a Tamer-topped instance was a live
    /// re-entry waiting for the first card to spell it. All four now spend the caller's budget.
    /// The colour criterion stays PRINTED (not merely budgeted): a treated-as-colour grant is
    /// produced by the very pass invoking the persistent, so a lower level would answer with a
    /// different board rather than a smaller one.
    pub(crate) fn legal_printed_color_at(
        &self,
        game: &Game,
        registry: &Registry,
        chooser: Pid,
        budget: crate::state::ReadBudget<'_>,
    ) -> Vec<Iid> {
        self.legal_inner(game, registry, chooser, false, budget)
    }

    fn legal_inner(
        &self,
        game: &Game,
        registry: &Registry,
        chooser: Pid,
        color_effective: bool,
        budget: crate::state::ReadBudget<'_>,
    ) -> Vec<Iid> {
        let mut out = Vec::new();
        for p in 0..2 {
            let mine = p == chooser;
            let ok = match self.side {
                Side::Yours => mine,
                Side::Opponent => !mine,
                Side::Either => true,
            };
            if !ok {
                continue;
            }
            for inst in &game.players[p].battle {
                if self.exclude == Some(inst.iid) {
                    continue;
                }
                // The field candidate AS A CARD. Every criterion below asks it a
                // question; which ones are live and which are printed is the question's own name.
                let Some(card) = crate::FieldCard::at_budget(game, registry, inst.iid, budget)
                else {
                    continue;
                };
                // §2-5 effective DP + §16 keyword are live reads on the instance.
                // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a Digimon with NO DP is OUTSIDE
                // the DP order — neither "DP N or less" nor "DP N or more" — exactly as a
                // level-less card is outside the level continuum and a cost-less card outside the
                // play-cost order. `effective_dp_at`'s display 0 would put BT18-086 Lucemon: Larva
                // (the one DP-less Digimon card in the pool) inside every "DP N or less" filter.
                let dp_ok = self.max_dp.is_none_or(|cap| {
                    cap.raw().is_some_and(|cap| {
                        crate::state::dp_at(game, registry, inst.iid, budget)
                            .is_some_and(|d| d <= cap)
                    })
                }) && self.min_dp.is_none_or(|f| {
                    f.raw().is_some_and(|f| {
                        crate::state::dp_at(game, registry, inst.iid, budget)
                            .is_some_and(|d| d >= f)
                    })
                });
                // ADR-0012 operation 1 (`Threshold`): "a Digimon with a play cost of N or less"
                // is a threshold on ONE card, so it reads what that card's play cost IS now —
                // EX10-028 Q5100 answers exactly this shape (a −2 debuff put a 6-cost Digimon in
                // range of "play cost 4 or less"). The off-field `CardFilter` keeps the printed
                // cost, because an off-field card has no instance to modify (Q2648).
                // Q843's existence half applies on the field too: a cost-less top card (a token)
                // reads `None` and satisfies neither bound.
                let cost_ok = self.max_play_cost.is_none_or(|cap| {
                    cap.raw().is_some_and(|cap| {
                        crate::state::PlayCostQuestion::Threshold
                            .read_at(game, registry, inst.iid, budget)
                            .is_some_and(|c| c <= cap)
                    })
                }) && self.min_play_cost.is_none_or(|f| {
                    f.raw().is_some_and(|f| {
                        crate::state::PlayCostQuestion::Threshold
                            .read_at(game, registry, inst.iid, budget)
                            .is_some_and(|c| c >= f)
                    })
                });
                let kw_ok = self.has_keyword.is_none_or(|kw| {
                    crate::state::has_keyword_at(game, registry, inst.iid, kw, budget)
                });
                // NEW-5 (EX1-021, Q3208): instance-aware "[On Deletion] effect" read,
                // covering every currently owned source through the shared inventory.
                let on_del_ok = self.has_on_deletion.is_none_or(|want| {
                    crate::state::has_effect_timing_at(
                        game,
                        registry,
                        inst.iid,
                        When::OnDeletion,
                        budget,
                    ) == want
                });
                // "no/at most N digivolution cards" = cards under the top, face-down ones
                // included (§4-3-2).
                let digi_ok = self
                    .max_digivolution_cards
                    .is_none_or(|cap| inst.under_len() <= cap as usize);
                // M-F: suspended-state criterion (§4-13) — a static instance read.
                let susp_ok = self.suspended.is_none_or(|want| inst.suspended == want);
                // NEW-5: a FIELD colour filter reads EFFECTIVE colours (printed ∪
                // "[Your Turn] also treated as [colour]") at genuine pick sites, so a
                // treated-as-colour Digimon is targetable/countable by colour. A persistent
                // recompute (`color_effective = false`) reads PRINTED colours to avoid recursion.
                // (Off-field zone reads keep printed colours — `CardFilter::matches` is unchanged.)
                let color_ok = self.color.is_none_or(|c| {
                    if color_effective {
                        crate::state::effective_colors_at(game, registry, inst.iid, budget)
                            .contains(&c)
                    } else {
                        // The persistent RECOMPUTE path deliberately asks the PRINT: it runs
                        // inside the fold, where the live colour read would re-enter it.
                        card.printed_colors().contains(&c)
                    }
                });
                // M1 (BT11-043 KingSukamon): the NAME criterion reads the EFFECTIVE name —
                // a `BuffKind::OverrideCardInfo` REPLACES the printed name ([Sukamon], Q2080) — via
                // the single instance-aware `name_matches_contains_at`, budgeted like `dp_ok`/
                // `kw_ok`/`cost_ok`/`type_ok` above (a name read now folds too, since a
                // dormant override must fall back to the printed name). (The printed-name fold left
                // `matches_static`; off-field zone reads keep the printed `CardFilter::matches`.)
                let name_ok = self.name_queries.iter().flatten().all(|query| {
                    crate::FieldCard::at_budget(game, registry, inst.iid, budget)
                        .is_some_and(|card| query.matches(&card))
                });
                // N4 (BT12-092 Marcus): the `card_type == Digimon` criterion is checked
                // INSTANCE-aware here (like colour/name above) so a Tamer carrying a
                // `TreatTamerAsDigimon` grant matches "your/opponent's Digimon" — routed through the
                // ONE `is_field_digimon(game, registry, iid)` Reader gate (no second "is this a
                // Digimon?" judgement). A real Digimon top takes the cheap card-level path inside it.
                let type_ok = match self.card_type {
                    FieldCardType::Any => true,
                    FieldCardType::DigimonOrTamer => {
                        card.is_tamer()
                            || crate::sim::reader_is_field_digimon_at(
                                game, registry, inst.iid, budget,
                            )
                    }
                    FieldCardType::Single(CardType::Digimon) => {
                        crate::sim::reader_is_field_digimon_at(game, registry, inst.iid, budget)
                    }
                    // The other three card types are membership QUESTIONS too, so
                    // no criterion here spells `printed_card_type()` — a future "is also a Tamer"
                    // effect lands in `CardFacts`, not in a re-audit of this match.
                    FieldCardType::Single(CardType::Tamer) => card.is_tamer(),
                    FieldCardType::Single(CardType::Option) => card.is_option(),
                    FieldCardType::Single(CardType::DigiEgg) => card.is_digi_egg_card(),
                };
                if type_ok
                    && dp_ok
                    && cost_ok
                    && kw_ok
                    && on_del_ok
                    && digi_ok
                    && susp_ok
                    && color_ok
                    && name_ok
                    && self.matches_card(&card)
                {
                    out.push(inst.iid);
                }
            }
        }
        out
    }

    /// The non-DP, non-PLAY-COST, non-keyword, non-COLOUR, non-NAME, non-TYPE criteria (level, trait,
    /// form, ＜Save＞-text). NEW-5: the COLOUR criterion is checked in `legal` instead
    /// (through `effective_colors`, the field single source — a treated-as-colour Digimon matches).
    /// M1: the NAME criterion is likewise checked in `legal` (through the instance-aware
    /// `name_matches_contains`). N4: the `card_type == Digimon` criterion is ALSO checked
    /// in `legal` (instance-aware, through `reader_is_field_digimon`). N2: the PLAY-COST
    /// criterion is ALSO checked in `legal` (instance-aware, through `effective_play_cost` — so a
    /// `Modifier::PlayCost` board debuff is seen), so neither colour, name, type, nor play cost is
    /// folded here.
    fn matches_card(&self, def: &impl CardTraits) -> bool {
        // Level-LESS Digimon are outside the level continuum (see `matches` — not level 0).
        self.max_level.is_none_or(|cap| cap.raw().is_some_and(|cap| def.is_level_at_most(cap)))
            && self.min_level.is_none_or(|f| f.raw().is_some_and(|f| def.is_level_at_least(f)))
            && self.has_trait.is_none_or(|t| t.matches(def))
            && (self.any_traits.is_empty()
                || self
                    .any_traits
                    .iter()
                    .any(|f| f.matches(def)))
            && self.form.is_none_or(|f| {
                // §2-3-2: the form cell IS a trait, so this reads `base_traits`
                // rather than the raw field — a §2-3-4-2 `(Rule) Trait: Has [X]`
                // grant counts, which a `def.form == f` compare would miss.
                !f.as_trait().is_empty() && f.as_trait().iter().all(|w| def.has_trait(w))
            })
            // N1 §4-23: a static printed-text fact of the top card (like `form`), so it folds here.
            // Q5846: the same shape — what the card PRINTS, so it folds here too.
            && self.in_text.is_none_or(|token| token.matches(def))
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for FilterData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> FilterData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<FilterData<J>, M::Error> {
        let Self {
            side,
            card_type,
            max_dp,
            min_dp,
            max_level,
            min_level,
            has_trait,
            any_traits,
            name_queries,
            color,
            max_play_cost,
            min_play_cost,
            has_keyword,
            max_digivolution_cards,
            suspended,
            form,
            in_text,
            has_on_deletion,
            exclude,
        } = self;
        Ok(FilterData::<J> {
            side,
            card_type,
            max_dp,
            min_dp,
            max_level,
            min_level,
            has_trait,
            any_traits,
            name_queries,
            color,
            max_play_cost,
            min_play_cost,
            has_keyword,
            max_digivolution_cards,
            suspended,
            form,
            in_text,
            has_on_deletion,
            exclude: (exclude).map(|value| mapper.instance(value)).transpose()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card_def::identity::CardIdentity;

    #[test]
    fn digimon_or_tamer_keeps_side_state_and_explicit_all_type_overrides() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.players[0].battle = vec![Instance::new(1, vec!["EX13-018".into()])];
        game.players[1].battle = vec![
            Instance::new(20, vec!["EX13-018".into()]),
            Instance::new(21, vec!["BT12-089".into()]).with_suspended(true),
            Instance::new(22, vec!["BT13-110".into()]),
        ];
        let filter = Filter::opponent_digimon().digimon_or_tamer();
        assert_eq!(filter.legal(&game, &registry, 0), [20, 21]);
        assert_eq!(filter.suspended(true).legal(&game, &registry, 0), [21]);
        assert_eq!(
            filter.card_type(None).legal(&game, &registry, 0),
            [20, 21, 22]
        );
        assert_eq!(
            filter
                .card_type(CardType::Option)
                .legal(&game, &registry, 0),
            [22]
        );
        assert_eq!(filter.legal(&game, &registry, 1), [1]);
    }

    // ── review triage regression (item 2): `type_ok`/`cost_ok` budget threading ──
    //
    // Bug D (fixed alongside the rest of review triage): `legal_inner`'s `type_ok`
    // (`reader_is_field_digimon_at`) and `cost_ok` (`effective_play_cost_at`) used to restart
    // the fold at `ReadDepth::FULL` UNCONDITIONALLY, even when `legal_inner` was reached one
    // level INSIDE a fold through `PersistentCtx::matching` (ambient depth = `FULL.nested()`,
    // i.e. one less than `FULL`). Both now spend the caller's `depth` instead (see the two
    // `crate::state::effective_play_cost_at(..., depth)` calls above and the
    // `reader_is_field_digimon_at(..., depth)` one). No shipped card reaches this path — see the
    // doc on `PersistentCtx::matching` — so nothing else in the suite would catch a revert here.
    //
    // The board: a target `Y` prints `Reboot` and carries a `Scope::This` closure converting
    // "I have `Retaliation`" into either a -2 play-cost grant or a `TreatedAsDigimon` grant.
    // Five chained `KeywordGate`s (`G1`..`G5`, `Scope::YourMatching` narrowed to `Y`'s own card
    // number — see the note on `relay` below for why `Scope::YourAll` is NOT safe here) relay
    // `Y`'s own `Reboot` through Jamming -> Rush -> Blocker -> Piercing -> Retaliation, ONE LEVEL
    // EACH — the same law `state::tests::read_depth_full_clears_the_deepest_chain_we_can_build`
    // measures for the other two grant families. So the fold recomputing `Y`'s own modifiers
    // needs depth >= 6 to see the conversion fire (5 relay levels + `Y`'s own read of the 5th). A
    // checker card `X` sits `Scope::This` one level inside a top-level `effective_dp` fold
    // (FULL = 6, so ambient depth inside `X`'s closure = 5) and asks `pctx.matching(...)`
    // (explicitly excluding `X` itself — see the note on `X_COST`/`X_TYPE` below) whether `Y`
    // qualifies.
    // - FIXED (spends ambient depth 5): 5 < 6, `Y`'s conversion has not fired, `Y` does not
    //   qualify, `X` gets no bonus.
    // - BUGGY (restarts at `ReadDepth::FULL` = 6 regardless of ambient depth): 6 >= 6, `Y`
    //   qualifies, `X` gets the bonus.
    // A different `effective_dp(X)`, not a crash — exactly the class of mistake a stack-overflow
    // check cannot catch.

    fn inst(iid: Iid, card: &str) -> Instance {
        Instance {
            iid,
            stack: vec![StackCard::up((card.to_string()).into())],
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

    const fn relay(number: &'static str, ps: &'static [Persistent]) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(1000),
            persistent: ps,
            ..CardDef::EMPTY
        }
    }

    fn is_ycost(d: &FieldCard<'_>) -> bool {
        d.number() == "T-PICK-FILTER-YCOST"
    }
    fn is_ytype(d: &FieldCard<'_>) -> bool {
        d.number() == "T-PICK-FILTER-YTYPE"
    }

    // Reboot -> Jamming -> Rush -> Blocker -> Piercing -> Retaliation, one `KeywordGate` hop
    // each, `Scope::YourMatching` NARROWED to `Y_COST`'s own card number (NOT `Scope::YourAll`).
    // `Scope::YourAll` would also apply these gates to `X_COST` as a recipient in its own right
    // (`X_COST` has none of the relayed keywords either), and checking "does X_COST have
    // Reboot/Jamming/…" recurses into `collect_modifiers_at(X_COST, …)` — which re-invokes
    // `X_COST`'s own `pctx.matching` closure. With the PRE-FIX bug (restart at `ReadDepth::FULL`
    // unconditionally) that recursion never shrinks, and four of the five gates independently
    // fall through to a fresh recursive check (only `G1`'s printed-icon read is free), so the
    // branching compounds into exponential, not-in-practice-terminating work — this was verified
    // empirically (a revert attempt using `Scope::YourAll` here ran for minutes without
    // completing). Narrowing the scope to `Y_COST`'s number keeps `X_COST` out of this chain
    // entirely (`scope_ok` is false for it, no recursion at all), isolating the test to the
    // single ambient-vs-FULL discrepancy on `Y_COST` it is meant to pin.
    static G1_COST: CardDef = relay(
        "T-PICK-FILTER-G1COST",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ycost),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Reboot,
                grants: &[Property::Jamming],
            },
        }],
    );
    static G2_COST: CardDef = relay(
        "T-PICK-FILTER-G2COST",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ycost),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Jamming,
                grants: &[Property::Rush],
            },
        }],
    );
    static G3_COST: CardDef = relay(
        "T-PICK-FILTER-G3COST",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ycost),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Rush,
                grants: &[Property::Blocker],
            },
        }],
    );
    static G4_COST: CardDef = relay(
        "T-PICK-FILTER-G4COST",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ycost),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Blocker,
                grants: &[Property::Piercing],
            },
        }],
    );
    static G5_COST: CardDef = relay(
        "T-PICK-FILTER-G5COST",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ycost),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Piercing,
                grants: &[Property::Retaliation],
            },
        }],
    );

    const Y_COST_IID: Iid = 10;
    const X_COST_IID: Iid = 11;

    static Y_COST: CardDef = CardDef {
        number: "T-PICK-FILTER-YCOST",
        name: "T-PICK-FILTER-YCOST",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Reboot],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                if pctx.has_keyword(pctx.self_iid.as_ref().unwrap(), Property::Retaliation) {
                    vec![Modifier::PlayCost(-2)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    static X_COST: CardDef = CardDef {
        number: "T-PICK-FILTER-XCOST",
        name: "T-PICK-FILTER-XCOST",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(9),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                // `exclude(X_COST_IID)`: X itself is a `your_digimon()` candidate too, and
                // (pre-fix) `cost_ok` restarting at `ReadDepth::FULL` on X's OWN play cost would
                // re-enter `collect_modifiers_at(X, FULL)` — which runs X's own closure again,
                // which calls `pctx.matching(...)` again at the SAME unreduced depth, forever.
                // That is real (whole point is closing exactly that shape), but it is
                // a DIFFERENT failure from the one this test pins — excluding X isolates the
                // single-level ambient-vs-FULL discrepancy on Y from X's own self-reference.
                if pctx
                    .matching(
                        InstanceFilter::your_digimon()
                            .max_play_cost(4)
                            .exclude(Some(pctx.game.test_reference(X_COST_IID))),
                    )
                    .contains(&pctx.game.test_reference(Y_COST_IID))
                {
                    vec![Modifier::Dp(9000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn cost_ok_reads_the_ambient_depth_not_full() {
        let reg = Registry::new(vec![
            &G1_COST, &G2_COST, &G3_COST, &G4_COST, &G5_COST, &Y_COST, &X_COST,
        ]);
        let mut g = Game::new();
        for (iid, card) in [
            (1, "T-PICK-FILTER-G1COST"),
            (2, "T-PICK-FILTER-G2COST"),
            (3, "T-PICK-FILTER-G3COST"),
            (4, "T-PICK-FILTER-G4COST"),
            (5, "T-PICK-FILTER-G5COST"),
            (Y_COST_IID, "T-PICK-FILTER-YCOST"),
            (X_COST_IID, "T-PICK-FILTER-XCOST"),
        ] {
            g.players[0].battle.push(inst(iid, card));
        }
        assert_eq!(
            crate::state::effective_dp_at(
                &g,
                &reg,
                X_COST_IID,
                crate::state::ReadBudget::at(crate::ReadDepth::FULL),
            ),
            1000,
            "the explicit bounded read must retain its lower-depth dependency"
        );
        assert_eq!(
            effective_dp(&g, &reg, X_COST_IID),
            10000,
            "live filters settle the finite chain while explicit bounded reads keep their depth"
        );
    }

    // The `Y_TYPE` mirror of `G1_COST`..`G5_COST` above — narrowed to `Y_TYPE`'s card number for
    // the same reason (keeps `X_TYPE` out of the relay chain, no exponential recursion risk).
    static G1_TYPE: CardDef = relay(
        "T-PICK-FILTER-G1TYPE",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ytype),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Reboot,
                grants: &[Property::Jamming],
            },
        }],
    );
    static G2_TYPE: CardDef = relay(
        "T-PICK-FILTER-G2TYPE",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ytype),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Jamming,
                grants: &[Property::Rush],
            },
        }],
    );
    static G3_TYPE: CardDef = relay(
        "T-PICK-FILTER-G3TYPE",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ytype),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Rush,
                grants: &[Property::Blocker],
            },
        }],
    );
    static G4_TYPE: CardDef = relay(
        "T-PICK-FILTER-G4TYPE",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ytype),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Blocker,
                grants: &[Property::Piercing],
            },
        }],
    );
    static G5_TYPE: CardDef = relay(
        "T-PICK-FILTER-G5TYPE",
        &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_ytype),
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Piercing,
                grants: &[Property::Retaliation],
            },
        }],
    );

    const Y_TYPE_IID: Iid = 12;
    const X_TYPE_IID: Iid = 13;

    static Y_TYPE: CardDef = CardDef {
        number: "T-PICK-FILTER-YTYPE",
        name: "T-PICK-FILTER-YTYPE",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        properties: &[Property::Reboot],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                if pctx.has_keyword(pctx.self_iid.as_ref().unwrap(), Property::Retaliation) {
                    vec![Modifier::treated_as_digimon(1000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    static X_TYPE: CardDef = CardDef {
        number: "T-PICK-FILTER-XTYPE",
        name: "T-PICK-FILTER-XTYPE",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|pctx| {
                // Excluded for the same reason as `X_COST` above (see its comment) — X is itself
                // a `your_digimon()` candidate and a real Digimon short-circuits `type_ok`
                // cheaply, but excluding it keeps this test isolated to Y's ambient-vs-FULL
                // discrepancy regardless.
                if pctx
                    .matching(
                        InstanceFilter::your_digimon()
                            .exclude(Some(pctx.game.test_reference(X_TYPE_IID))),
                    )
                    .contains(&pctx.game.test_reference(Y_TYPE_IID))
                {
                    vec![Modifier::Dp(9000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn type_ok_reads_the_ambient_depth_not_full() {
        let reg = Registry::new(vec![
            &G1_TYPE, &G2_TYPE, &G3_TYPE, &G4_TYPE, &G5_TYPE, &Y_TYPE, &X_TYPE,
        ]);
        let mut g = Game::new();
        for (iid, card) in [
            (1, "T-PICK-FILTER-G1TYPE"),
            (2, "T-PICK-FILTER-G2TYPE"),
            (3, "T-PICK-FILTER-G3TYPE"),
            (4, "T-PICK-FILTER-G4TYPE"),
            (5, "T-PICK-FILTER-G5TYPE"),
            (Y_TYPE_IID, "T-PICK-FILTER-YTYPE"),
            (X_TYPE_IID, "T-PICK-FILTER-XTYPE"),
        ] {
            g.players[0].battle.push(inst(iid, card));
        }
        assert_eq!(
            crate::state::effective_dp_at(
                &g,
                &reg,
                X_TYPE_IID,
                crate::state::ReadBudget::at(crate::ReadDepth::FULL),
            ),
            1000,
            "the explicit bounded read must retain its lower-depth dependency"
        );
        assert_eq!(
            effective_dp(&g, &reg, X_TYPE_IID),
            10000,
            "live filters settle the finite chain while explicit bounded reads keep their depth"
        );
    }

    /// A `CardFilter` asks about the print, and the NUMBER is the one question a same-named card
    /// answers differently. An unknown card (no `CardDef`) is only a match when the filter asks
    /// for nothing at all — a number constraint is a constraint.
    #[test]
    fn a_number_filter_tells_two_cards_with_one_name_apart() {
        static MINE: CardDef = CardDef {
            number: "T-FILT-1",
            name: "Samemon",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static THEIRS: CardDef = CardDef {
            number: "T-FILT-2",
            name: "Samemon",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let by_number = CardFilter::any().printed_number_is_any(&["T-FILT-1"]);
        assert!(by_number.matches(Some(LiveCard::loose(&MINE))));
        assert!(
            !by_number.matches(Some(LiveCard::loose(&THEIRS))),
            "the same name is not the same card"
        );
        assert!(
            CardFilter::any()
                .matches_name(const { &crate::NameRef::test_exact("Samemon") })
                .matches(Some(LiveCard::loose(&THEIRS))),
            "a name read cannot tell them apart — that is why the number read exists"
        );
        assert!(
            !by_number.matches(None),
            "an unknown card matches only an unconstrained filter"
        );
        assert!(
            CardFilter::any().matches(None),
            "and an unconstrained filter still matches it"
        );
        assert!(
            CardFilter::any()
                .printed_number_is_any(&["T-FILT-1", "T-FILT-2"])
                .matches(Some(LiveCard::loose(&THEIRS))),
            "an OR-set of numbers matches any of them"
        );
    }
    #[test]
    fn zone_card_minimum_colours_intersects_colour_and_category() {
        let registry = Registry::new(crate::cards::all_cards());
        let filter = CardFilter::any()
            .any_colors(&[Color::Yellow, Color::Black])
            .min_colors(2);
        for (number, expected) in [
            ("EX5-027", true),
            ("ST23-09", true),
            ("AD1-019", true),
            ("ST1-03", false),
            ("ST3-04", false),
            ("P-001", false),
            ("P-012", false),
        ] {
            assert_eq!(
                filter.matches(registry.get(number).map(LiveCard::loose)),
                expected,
                "{number}"
            );
        }
        assert!(
            !filter
                .card_type(CardType::Digimon)
                .matches(registry.get("AD1-019").map(LiveCard::loose))
        );
        assert!(
            !CardFilter::any()
                .min_colors(3)
                .matches(registry.get("EX5-027").map(LiveCard::loose))
        );
        assert!(!CardFilter::any().min_colors(2).matches(None));
        assert!(CardFilter::any().min_colors(0).matches(None));
        assert!(CardFilter::any().matches(registry.get("ST3-04").map(LiveCard::loose)));
    }

    #[test]
    fn option_colour_count_uses_the_option_face_and_counts_distinct_colours() {
        let duplicate = CardDef {
            number: "T-COLOURS",
            colors: &[Color::Yellow, Color::Yellow],
            ..CardDef::EMPTY
        };
        assert!(
            !CardFilter::any()
                .min_colors(2)
                .matches(Some(LiveCard::loose(&duplicate)))
        );
        let registry = Registry::new(crate::cards::all_cards());
        let dual = registry.get("ST23-09").expect("formal DUAL card");
        let option = CardFilter::any().card_type(CardType::Option);
        assert!(option.min_colors(1).matches(Some(LiveCard::loose(dual))));
        assert!(!option.min_colors(2).matches(Some(LiveCard::loose(dual))));
        assert!(
            CardFilter::any()
                .min_colors(2)
                .matches(Some(LiveCard::loose(dual)))
        );
    }
    fn inspect_multicoloured(
        ctx: &crate::cards::prelude::ActivationCtx,
    ) -> crate::cards::prelude::RunResult {
        use crate::cards::prelude::{Op, Outcome};
        let player = ctx.controller;
        Ok(Outcome::then_sequence(
            vec![Op::InspectSecurity { player }],
            move |ctx, applied| {
                let Some(batch) = applied.reveal_batch(0) else {
                    return Ok(Outcome::Nothing);
                };
                static PICK: crate::PromptRef = crate::PromptRef::new(
                    "Add a yellow or black card with two or more colours to your hand?",
                    "黄か黒を含む2色以上のカードを手札に加えますか？",
                    "將含黃或黑且至少兩種顏色的卡片加入手牌？",
                    "将含黄或黑且至少两种颜色的卡牌加入手牌？",
                );
                let filter = CardFilter::any()
                    .any_colors(&[Color::Yellow, Color::Black])
                    .min_colors(2);
                if let Some(index) =
                    ctx.pick_inspected_security_card_gated(batch.clone(), filter, &PICK, &PICK)?
                {
                    Ok(Outcome::then_sequence(
                        vec![Op::AddInspectedSecurityToHand {
                            batch: batch.clone(),
                            index,
                        }],
                        move |_, _| {
                            Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                                batch,
                            }]))
                        },
                    ))
                } else {
                    Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                        batch,
                    }]))
                }
            },
        ))
    }

    // Synthetic handler exercises the shared private-zone contract with formal candidate cards.
    static INSPECTOR: CardDef = CardDef {
        number: "T-ZONE-COLOUR-INSPECTOR",
        name: "Colour inspector",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(1),
        effects: &[crate::Effect::new(
            crate::When::OnPlay,
            crate::EffectBox {
                turn: crate::TurnScope::Unmarked,
                active_at: crate::EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: inspect_multicoloured,
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn private_security_colour_candidates_preserve_roles_decline_and_restoration() {
        use crate::state_selection_test_support::{answer, input};
        use crate::{Action, Answer, DecisionKind, Engine, Game, Phase, SecCard, StepResult};
        let mut cards = crate::cards::all_cards();
        cards.push(&INSPECTOR);
        let registry = Registry::new(cards);
        for security in [
            vec!["ST3-04", "EX5-027", "AD1-019", "ST1-03"],
            vec!["ST3-04", "ST1-03"],
        ] {
            for decline in [false, true] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 10;
                game.turn_count = 2;
                game.players[0].hand = vec![INSPECTOR.number.into()];
                game.players[0].deck = vec!["ST1-03".into(); 3];
                game.players[1].deck = vec!["ST1-03".into(); 3];
                game.players[0].security = security
                    .iter()
                    .map(|number| SecCard::down((*number).into()))
                    .collect();
                let mut engine = Engine::new(game, &registry);
                let mut result = input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 }),
                );
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(engine.decision().expect("private inspection").chooser, 0);
                let other = serde_json::to_string(
                    &crate::player_view(engine.game(), 1, &registry).expect("other seat"),
                )
                .unwrap();
                assert!(!other.contains("EX5-027") && !other.contains("AD1-019"));
                if security.len() == 4 {
                    result = answer(&mut engine, &registry, Answer::Bool(!decline));
                    if !decline {
                        assert_eq!(result, StepResult::AwaitDecision);
                        let DecisionKind::ChooseCards { options, .. } = engine
                            .decision()
                            .expect("eligible cards")
                            .kind
                            .selection_kind()
                        else {
                            panic!("card selection");
                        };
                        assert_eq!(options.as_slice(), ["EX5-027", "AD1-019"]);
                        result = answer(&mut engine, &registry, Answer::Indices(vec![1]));
                    }
                } else {
                    let DecisionKind::ChooseCards {
                        options, min, max, ..
                    } = engine
                        .decision()
                        .expect("acknowledge inspection")
                        .kind
                        .selection_kind()
                    else {
                        panic!("inspection acknowledgement");
                    };
                    assert!(options.is_empty());
                    assert_eq!((*min, *max), (0, 0));
                    result = answer(&mut engine, &registry, Answer::Indices(Vec::new()));
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    engine.committed().players[0].hand,
                    if security.len() == 4 && !decline {
                        vec!["AD1-019".to_string()]
                    } else {
                        vec![]
                    }
                );
                assert_eq!(
                    engine.committed().players[0].security.len(),
                    security.len() - usize::from(security.len() == 4 && !decline)
                );
                assert!(
                    engine.committed().players[0]
                        .security
                        .iter()
                        .all(|card| !card.faceup)
                );
            }
        }
    }
}
