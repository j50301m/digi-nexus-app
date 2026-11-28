//! Static card-authoring types: a [`CardDef`] = stats + effects + persistent
//! modifiers + printed [`Property`] icons, all `&'static`. Plus the effect model
//! ([`Effect`]/[`When`]/[`Outcome`]) and the card [`Registry`].

use crate::*;
use serde::{Deserialize, Serialize};

mod name_override;
mod number;
mod option;
pub use name_override::{NameOverride, RenameRef, rename, rename_declarations};
pub use option::{OptionCost, OptionCostQuery, OptionUseFacts};
mod type_trait;
pub use number::*;
pub use type_trait::TypeTrait;
mod acquisition;
mod applied;
mod cost;
mod digisorption;
mod effect;
mod effect_text;
mod persistent;
mod play_stage;
mod query_read;
mod registry;
mod rule;
mod text_source;
pub use acquisition::*;
pub use applied::*;
pub use cost::*;
pub use digisorption::*;
pub use effect::*;
pub use effect_text::*;
pub use persistent::*;
pub use play_stage::*;
pub use query_read::{
    CardNumberIdentity, NameQuestion, NumberQuestion, OptionRead, SaveTextQuestion, TraitIdentity,
};
pub(in crate::internals) use query_read::{RawCardFacts, RawCardTraits};
pub use registry::*;
pub use rule::*;
pub use text_source::*;

/// `Serialize`/`Deserialize` because a [`crate::Buff`]'s §15-15-5 provenance records the type of
/// the effect source that applied it, and buffs ride in the serializable [`crate::Game`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CardType {
    Digimon,
    DigiEgg,
    Tamer,
    Option,
}

/// A continuous source effect: this Digimon can only evolve into a matching card.
/// The shared destination gate applies its turn window and battle-area scope.
#[derive(Clone, Copy)]
pub struct DigivolveIntoRestriction {
    pub turn: TurnScope,
    pub accept: fn(LiveCard<'_>) -> bool,
}

/// Every trait a card is treated as having — THE §2-3-2 implementation, in one place.
///
/// > **2-3-2. Traits:** Includes **form, attribute, type**; multiple traits separated by slashes.
///
/// So the row under a card's name (`Ultimate ｜ Virus ｜ Vegetation`) is not three different kinds
/// of fact — it is three TRAITS, and "with the [XX] trait" (§2-3-2-3) reads all of them. The engine
/// stores them in three fields for typed access, and this is the one place that puts them back
/// together:
///
/// * `traits` — the type cell, exactly as the Japanese face prints it;
/// * `rule_traits` — the §2-3-4-2 `(Rule) Trait: Has [XX]` grant, which is not printed in the row;
/// * `form` / `attribute` — the other two cells of that same row.
///
/// This used to chain only `Form::Hybrid`, and the rest of §2-3-2 was carried per-card instead: 22
/// cards wrote their own form into `traits` (`"Eater"`, `"D-Reaper"`, `"Armor Form"`) and ~20 card
/// files spelled the attribute half as `d.attribute == Attribute::X || base_traits(…)`. Both
/// were the same missing line, paid for 42 times.
///
/// This is the baseline; contextual requirements use `CardTraits` instead.
pub(in crate::internals) fn base_traits(
    def: &CardDef,
) -> impl Iterator<Item = &'static str> + use<> {
    def.traits
        .iter()
        .map(|trait_| trait_.as_str())
        .chain(def.rule_traits.iter().copied())
        .chain(def.form.as_trait().iter().copied())
        .chain(def.attribute.as_trait().iter().copied())
}

#[cfg(test)]
/// N1 (BT12) §4-23 "card with ＜Save＞ in its text": whether `def`'s PRINTED text
/// shows the §16-20 ＜Save＞ icon anywhere — a requirement line, a condition sentence, an effect, or
/// its own inherited box (§4-23-1; §4-23-3 does not ask the effect to be usable).
/// THE §4-23 reference predicate — distinct from the runtime [`has_keyword`] (§4-23-2: gaining an
/// effect does NOT mean gaining its text, so a GRANTED ＜Save＞ never satisfies this) and from
/// ＜Material Save N＞ (§4-23-4: a different icon — those cards stay `false`); §4-23-5 drops a
/// keyword's parenthetical annotation. A static printed-text FACT, modelled as the
/// [`CardDef::prints_save`] boolean (like [`has_digiburst`]), NOT a parsed-text scan
/// (engine-core has no parsed card text). It is TEXT, never an ability. Read on a bare `&CardDef`
/// from any zone (hand/trash/under-Tamer/deck/field), since the fact is the same wherever the card
/// sits.
pub(in crate::internals) fn prints_save(def: &impl CardFacts) -> bool {
    def.prints_save()
}

/// M3 (BT4): whether `def` carries the ＜Digi-Burst＞ icon (any burst count). The single
/// predicate behind every "a Digimon with ＜Digi-Burst＞" detection read — used directly on a bare
/// `&CardDef` (reveal-add: BT4-051/107; digivolve-window: BT4-095) and indirectly via `has_keyword`
/// (a `Filter`/persistent must match a SPECIFIC `Property`, so those query the printed list through
/// this helper). Detection only — it confers no behaviour (see [`Property::DigiBurst`]).
pub fn has_digiburst(def: &impl CardFacts) -> bool {
    def.has_digiburst()
}

/// M4 (BT5): whether `def` carries the §16-10 ＜Digisorption＞ icon (any reduction value).
/// The single predicate behind every "a Digimon card with ＜Digisorption＞" detection read (BT5-049
/// Kiwimon / BT5-100 Royal Nuts reveal-add). Mirror of [`has_digiburst`]: detection only — it
/// confers no behaviour (the cost-reduction window lives in the card's own `When::WouldDigivolve`
/// effect; see [`Property::Digisorption`]). The value is ignored — presence is the question.
pub fn has_digisorption(def: &impl CardFacts) -> bool {
    def.has_digisorption()
}

/// The swatch every language shows for one colour — the half of a colour label that does not need
/// translating.
pub(crate) fn color_swatch(color: Color) -> &'static str {
    match color {
        Color::Red => "🔴",
        Color::Blue => "🔵",
        Color::Yellow => "🟡",
        Color::Green => "🟢",
        Color::Black => "⚫",
        Color::Purple => "🟣",
        Color::White => "⚪",
    }
}

/// One colour as the four official faces write it in a requirement line, `language` indexed
/// en / ja / zh-Hant / zh-Hans: the zh faces carry the 色 there (BT18-026 「藍色/紅色Lv.4」,
/// zh-Hant 紅色 191× / zh-Hans 红色). The single table: a second copy drifts one language at a time.
pub(crate) fn color_word(color: Color, language: usize) -> &'static str {
    let words = match color {
        Color::Red => ["Red", "赤", "紅色", "红色"],
        Color::Blue => ["Blue", "青", "藍色", "蓝色"],
        Color::Yellow => ["Yellow", "黄", "黃色", "黄色"],
        Color::Green => ["Green", "緑", "綠色", "绿色"],
        Color::Black => ["Black", "黒", "黑色", "黑色"],
        Color::Purple => ["Purple", "紫", "紫色", "紫色"],
        Color::White => ["White", "白", "白色", "白色"],
    };
    words.get(language).copied().unwrap_or(words[0])
}

/// The same colour as a DNA line or a ＜Partition＞ icon writes it: zh-Hant drops the 色 there
/// (BT16-012 「紅Lv.4＆黃Lv.4」), the other three languages write what [`color_word`] writes.
/// Derived from the one table rather than copied, so the two forms cannot drift apart.
pub(crate) fn color_word_short(color: Color, language: usize) -> &'static str {
    let word = color_word(color, language);
    if language == 2 {
        word.strip_suffix('色').unwrap_or(word)
    } else {
        word
    }
}

/// ＜Save＞ as the four official faces print it, `language` indexed en / ja / zh-Hant / zh-Hans.
/// The bracket glyph is part of the wording — the en face writes ＜＞ and the other three ≪≫ or
/// 《》 — so a label cannot build this out of a shared bracket plus a translated word.
pub(crate) fn save_keyword(language: usize) -> &'static str {
    let words = ["＜Save＞", "≪セーブ≫", "《儲存》", "《保存》"];
    words.get(language).copied().unwrap_or(words[0])
}

/// §2-3-1-4 / Q3824: an ACE card's name is the name WITHOUT the ACE — 「ワーガルルモンACE」 and
/// 「ワーガルルモン」 are one name, so a "with different names" requirement counts them once.
/// The Japanese face prints the suffix flush, the English one spaces it; both are stripped here,
/// and this is the only place that does it.
pub fn base_name(name: &str) -> &str {
    name.strip_suffix("ACE").map_or(name, str::trim_end)
}

/// 言語統一ルール（完全同一名称一覧）, PDF `lang-standardization-02.pdf` on
/// <https://digimoncard.com/rule/lang-standardization-rules/> (2026/05/29): the names two DIFFERENT
/// cards print identically in Japanese. Evidence grade A.
///
/// 「策士兽」 and 「타임몬」 are on that PDF too and are NOT here: those collide only in Chinese and
/// Korean (the Japanese names are タクティモン／サクシモン and クロックモン／タイムモン), and this
/// engine compares Japanese.
pub const OFFICIAL_COLLISION_NAMES: &[&str] = &["ハックモン", "カリスモン"];

/// The trait that tells the two halves of a collision name apart. The page names it directly:
/// 「特徴「アプモン」を持たない「ハックモン」と、特徴「アプモン」を持つ「ハックモン」は、異なる
/// 名称のカードとして扱います。」
const COLLISION_FAMILY_TRAIT: &str = "アプモン";

/// What a card's name IS for rules purposes: the printed Japanese name, plus — ONLY for the
/// official collision names — which family carries it. Every other name's identity is the name,
/// exactly as before; there is no pool-wide name id.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct NameIdentity<'a> {
    name: &'a str,
    /// `Some(carries [Appmon])` for a collision name, `None` for every other name.
    family: Option<bool>,
}

/// The identity of `name` as carried by a card in `family` ([Appmon] or not).
pub(in crate::internals) fn name_identity(name: &str, family: bool) -> NameIdentity<'_> {
    NameIdentity {
        name,
        family: OFFICIAL_COLLISION_NAMES.contains(&name).then_some(family),
    }
}

/// Whether `def` sits in the [Appmon] family — the half of a collision name it carries.
pub fn in_collision_family(def: &impl CardFacts) -> bool {
    def.has_base_trait(COLLISION_FAMILY_TRAIT)
}

/// §2-3-1-2 for a card REFERRING to a name: whether `candidate` is the 「name」 that `referrer`
/// names. `referrer` is the card whose printed text carries the reference — the owner of a
/// digivolve / DNA / Link / App-Fusion / DigiXros / Assembly line, the source card of an effect,
/// the digivolution card that prints an inherited box, the granting card of a granted one. It is
/// never "the card standing here now", and it has no default: the official rule is symmetric, so
/// a missing referrer cannot be guessed.
///
/// For every name except the official collision names this is exactly [`name_is`].
pub(in crate::internals) fn name_is_for(
    referrer: &impl CardFacts,
    candidate: &impl CardFacts,
    name: &str,
) -> bool {
    candidate.name_is(name)
        && (!OFFICIAL_COLLISION_NAMES.contains(&name)
            || in_collision_family(candidate) == in_collision_family(referrer))
}

/// "Are these two cards the same name?" — compared as IDENTITIES, and deliberately without any
/// third card's family: BT1-084 choosing a non-[Appmon] ハックモン must not delete the [Appmon]
/// one, whoever is asking. §2-3-1-4 is applied here too, so an ACE copy is its base name.
pub fn same_name_identity(a: (&str, bool), b: (&str, bool)) -> bool {
    name_identity(base_name(a.0), a.1) == name_identity(base_name(b.0), b.1)
}

/// One card's name identity as a COMPARABLE KEY — for the places that deduplicate by name
/// instead of comparing two cards (the Assembly pick's per-option key, the "different names"
/// counters). Same rule as [`same_name_identity`], spelled as a string so a `Vec` can hold it.
pub(in crate::internals) fn name_identity_key(name: &str, family: bool) -> String {
    let base = base_name(name);
    match OFFICIAL_COLLISION_NAMES.contains(&base) {
        true if family => format!("{base}/Appmon"),
        true => format!("{base}/-"),
        false => base.to_string(),
    }
}

/// A7 name-alias: whether `def`'s name (printed OR an alias from `also_named`) equals
/// `name`. Used by digivolve `name` requirements / name-referencing filters.
/// §2-3-4-4 / Q1848: `also_having` entries deliberately do NOT count here — "(Rule) Name:
/// Also treated as having [X]" never makes the card a card WITH THE NAME [X].
pub(in crate::internals) fn name_is(def: &CardDef, name: &str) -> bool {
    def.name == name || def.also_named.contains(&name)
}

/// 言語統一ルール, the rows where the JAPANESE name itself is overridden: a name that holds the
/// token as a substring is nevertheless treated as NOT containing it. Official and explicit —
/// <https://digimoncard.com/rule/lang-standardization-rules/> (2026/05/29) and its
/// `lang-standardization-01.pdf` 「XXを含む」の参照一覧. Evidence grade A.
///
/// Almost every row of that table exists to make ANOTHER language agree with the Japanese
/// substring; these four are the ones that make a Japanese substring read answer wrongly, so a
/// `contains` on the printed name is not the whole rule. The whole table is transcribed in
/// `cards_tests::OFFICIAL_NAME_CONTAINS_TABLE`, and a guard holds the engine to every row.
const OFFICIAL_NOT_NAME_CONTAINING: &[(&str, &str)] = &[
    // 該当例 BT5-098 メテオスコール
    ("スターモン", "ベルスターモン"),
    ("スターモン", "ベルスターモンX抗体"),
    // 該当例 BT11-040 スカモン
    ("チューモン", "シーチューモン"),
    // 該当例 ST19-10 エクスティラノモン
    ("レアモン", "フレアモン"),
];

/// §2-3-1-3 read of ONE printed name — the primitive every "name contains" question goes through,
/// whether the name is the print or a §15-12-2 rename (Q2080: a rewritten name IS the card's
/// name, so the same table applies to it).
///
/// The exclusion is on the PRINTED name alone, because the page says so: 「ただし、カードに書かれ
/// ている〈ルール〉によって『名称に「XX」を含むものとして扱う』場合は、そちらが優先されます。」 —
/// an `also_named` / `also_having` grant is checked separately by [`name_contains`] and still
/// counts (BT9-051 パンジャモンX抗体 answers to [Leomon] by its Rule line even though the table
/// says the printed name does not hold it).
pub fn printed_name_contains(name: &str, needle: &str) -> bool {
    // §2-3-1-4: the ACE suffix is not part of the name, so an ACE printing of an excluded card
    // carries the excluded name — the table spells 「ベルスターモン」, the card is
    // 「ベルスターモンACE」, and they are one name.
    let base = base_name(name);
    name.contains(needle)
        && !OFFICIAL_NOT_NAME_CONTAINING
            .iter()
            .any(|(token, excluded)| *token == needle && (*excluded == name || *excluded == base))
}

/// A7 name-alias: whether `def`'s printed name, any `also_named` alias, or any `also_having`
/// in-name grant contains `needle` (§2-3-1-3 / §2-3-4-3 / §2-3-4-4).
pub(in crate::internals) fn name_contains(def: &CardDef, needle: &str) -> bool {
    // A §2-3-4-3 `also_named` alias is a NAME the card answers to, and the 言語統一ルール table
    // is about names — so it applies to an alias exactly as it does to the print. (§2-3-1-4's ACE
    // base name is the print by another spelling and was always read this way.)
    //
    // The page's precedence sentence — 「カードに書かれている〈ルール〉によって『名称に「XX」を
    // 含むものとして扱う』場合は、そちらが優先されます」 — is about the grant that hands a card a
    // FRAGMENT to be treated as holding, which is `also_having` (§2-3-4-4). That one, and only
    // that one, is a raw substring: it names no card, so the table has nothing to say about it.
    printed_name_contains(def.name, needle)
        || def
            .also_named
            .iter()
            .any(|alias| printed_name_contains(alias, needle))
        || def.also_having.iter().any(|n| n.contains(needle))
}

/// The card NUMBER, sealed to the engine.
///
/// A number is the one identity question the board can never change, which is exactly why it is
/// the wrong one for a card file to ask: from a number a card file reaches the PRINTED
/// [`CardDef`] of a Digimon whose name, colour or DP an effect may have rewritten under it
/// (§15-12-2 / Q2080) — the read `top_card_def` and the `Instance::stack` seal already close.
///
/// The engine still needs it: `[X] in its text` (Q4519) has no field to read, so
/// [`crate::card_text`] answers it from a hand-maintained number allowlist (ADR-0003). Those
/// predicates take a [`CardFacts`] carrier and keep working from a card file — only the raw
/// number is out of reach.
///
/// Deliberately NOT a supertrait of [`CardFacts`]: a supertrait rides along on every
/// `T: CardFacts` bound, so `fn f(d: &impl CardFacts) { d.number() }` would still compile — a
/// two-line helper straight past the seal. Standing alone, the method resolves only where the
/// trait is in scope or named in a bound, and `crate::cards` can do neither (the module is
/// `pub(in crate::internals)`, so a card file's `use` is `error[E0603]`).
///
/// What a card file gets instead is the declared name/trait/text queries — a MATCHER, the same
/// shape as `printed_name_is`: the number never leaves its carrier, so it cannot become a
/// registry key.
pub(in crate::internals) mod identity {
    pub trait CardIdentity {
        /// The printed card number, e.g. `"BT1-009"`.
        fn number(&self) -> &'static str;
    }
}

/// Trait questions about a card in its read context, never a bare definition.
///
/// ```compile_fail
/// use engine_core::{CardDef, CardFacts, CardTraits};
/// fn invalid(card: &CardDef) -> bool { card.has_trait("三銃士") }
/// ```
/// ```
/// use engine_core::{CardFacts, CardTraits, FieldCard, RevealedCard, TraitRef};
/// fn valid(field: &FieldCard<'_>, reveal: &RevealedCard, query: &TraitRef) -> [bool; 2] {
///     [query.matches(field), query.matches(reveal)]
/// }
/// ```
pub trait CardTraits: CardFacts {
    fn matches_trait(&self, query: &crate::TraitRef) -> bool
    where
        Self: Sized,
    {
        query.matches(self)
    }

    fn trait_identities(&self) -> impl Iterator<Item = TraitIdentity>;
}

impl<T: CardTraits + ?Sized> CardTraits for &T {
    fn trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (**self).trait_identities()
    }
}

/// The facts a card-filter predicate asks, answerable by a printed definition OR by a card a
/// reveal is currently looking at.
///
/// It exists for the handful of predicates asked of BOTH — "an [ADVENTURE] Digimon or Tamer" is
/// one question whether it is put to the board or to a revealed card, and writing it twice would
/// be two implementations of one rule, drifting apart the first time one is edited. Implemented
/// once per carrier, so identity answers correctly for each: a [`CardDef`] reports its printed
/// level and names, a [`crate::RevealedCard`] folds in the "while revealed, also treated as …"
/// clauses that only hold there, and a [`crate::state::LiveCard`] answers the two
/// questions the board can change — NAME (§15-12-2 / Q2080) and COLOUR — against the instance it
/// is looking at, so a requirement matcher written once is right for a card in hand AND for the
/// Digimon standing on the field.
pub trait CardFacts {
    fn matches_option_name(&self, query: &crate::NameRef) -> bool
    where
        Self: Sized,
    {
        query.matches_option(self)
    }

    fn matches_name(&self, query: &crate::NameRef) -> bool
    where
        Self: Sized,
    {
        query.matches(self)
    }

    /// The card type PRINTED on the card (named for what it reads, like
    /// [`Self::printed_colors`]). NOT the answer to "is this a Digimon" for a board carrier — the
    /// N4 `TreatTamerAsDigimon` marker makes a Tamer ALSO a Digimon (§4-3, BT12-092), and one
    /// `CardType` value cannot say "both". The current-state card-type questions are the
    /// membership predicates on [`crate::FieldCard`], never on this common trait.
    fn printed_card_type(&self) -> CardType;
    /// The colours PRINTED on the card. named for what it reads, because for a carrier
    /// that IS on the board it is not the answer to "is this a white Digimon" — an `AddColor` grant
    /// or a §15-12-2 `OverrideColors` change (Q2080: "its original color is white") is invisible
    /// here. [`Self::has_color`] is the colour question; this is the print, for the reads that
    /// genuinely want it (display, and the printed-colour half of a card's own text). Q1728
    /// (BT8-040): gained and original colours are DISTINCT concepts — "the Digimon is now treated
    /// as having two colors" — so the print never absorbs a grant and a grant never rewrites the
    /// print.
    fn printed_colors(&self) -> &'static [Color];
    /// The play cost PRINTED on the card — Q6025's "has a play cost at all" existence
    /// read, and the §7-1-3 hand-play base. [`Self::play_cost`] is the current-cost question.
    fn printed_play_cost(&self) -> crate::CardNumber<i32>;
    /// The Option side's printed use cost; absent on cards without an Option side.
    fn printed_use_cost(&self) -> crate::CardNumber<i32>;
    /// Current use cost in the explicitly supplied area and owner context.
    fn answer_option_cost(&self, query: OptionCostQuery<'_>) -> CardNumber<i32>;
    /// The Option face is available off the field (§4-6-3).
    fn dual(&self) -> Option<crate::OptionRead<'_>>;
    /// The DP PRINTED on the card. [`Self::dp`] is the current-DP question.
    fn printed_dp(&self) -> crate::CardNumber<i32>;
    /// The printed level as a NUMBER — for costs and comparisons, never for "is it level N".
    fn printed_level(&self) -> crate::CardNumber<u8>;
    /// Is it level `lv`? The carrier decides whether a reveal-scoped extra level counts.
    fn is_level(&self, lv: u8) -> bool;
    /// "Level N or lower" / "level N or higher" — separate from [`Self::is_level`] because a card
    /// can hold TWO levels at once while revealed, and either may satisfy the comparison.
    fn is_level_at_most(&self, n: u8) -> bool;
    fn is_level_at_least(&self, n: u8) -> bool;
    /// "Play cost N or less" / "play cost N or more" — the play-cost mirror of
    /// [`Self::is_level_at_most`] / [`Self::is_level_at_least`], and the ONE place the existence
    /// rule is written: a card with NO play cost satisfies NEITHER bound (ruling 56 / **Q843**,
    /// ST18-08 — "Digi-Egg cards don't have play costs, so they can't be played" by an effect that
    /// names "a play cost of 4 or less"). Absence is outside the play-cost order, exactly as a
    /// level-less card is outside the level continuum (§2-9 / Q2807) — NOT the value 0.
    ///
    /// Defaulted on [`Self::play_cost`], so a board carrier compares its CURRENT cost (Q5100) and a
    /// loose card its print, with one existence rule for both. Never hand-roll the comparison:
    /// `play_cost().unwrap_or(0) <= n` reads a Digi-Egg as a legal target, and
    /// `unwrap_or(i32::MAX) <= n` happens to be right only for the `at_most` direction.
    fn is_play_cost_at_most(&self, n: impl Into<CardNumber<i32>>) -> bool {
        self.play_cost().at_most(n)
    }
    fn is_play_cost_at_least(&self, n: impl Into<CardNumber<i32>>) -> bool {
        self.play_cost().at_least(n)
    }
    /// "DP N or less" / "DP N or more" — the DP mirror of [`Self::is_play_cost_at_most`] /
    /// [`Self::is_level_at_most`], and the ONE place the DP existence rule is written for a
    /// CARD-shaped read. Ruling 57 invariant A: a card with NO DP satisfies NEITHER bound —
    /// §2-5-3 (a DP-less card's DP cannot be changed at all), **Q6480** (Link DP does not give a
    /// DP-less Digimon a DP), **Q6267** (a DP genuinely reduced to 0 is a DIFFERENT state, one the
    /// §17-1-3-1 rule check deletes). `NoDP != DP(0)`.
    ///
    /// Defaulted on [`Self::dp`], so a board carrier compares its CURRENT DP and a loose card its
    /// print, with one existence rule for both. Never hand-roll it: `dp().unwrap_or(0) <= n` reads
    /// a DP-less Digimon as a legal "DP N or less" target, and `unwrap_or(i32::MAX) <= n` happens
    /// to be right only for the `at_most` direction.
    fn is_dp_at_most(&self, n: impl Into<CardNumber<i32>>) -> bool {
        self.dp().at_most(n)
    }
    fn is_dp_at_least(&self, n: impl Into<CardNumber<i32>>) -> bool {
        self.dp().at_least(n)
    }
    fn answer_name(&self, question: NameQuestion<'_>) -> bool;
    /// Intrinsic traits include rule traits, form and attribute, without field grants.
    fn intrinsic_trait_identities(&self) -> impl Iterator<Item = TraitIdentity>;

    // ---- Printed structure. A reveal cannot change any of these; they are here so a predicate
    // that reads them still works for whichever carrier asks it. ----
    fn attribute(&self) -> Attribute;
    /// Printed trait identities exclude rule traits and field grants.
    fn printed_trait_identities(&self) -> impl Iterator<Item = TraitIdentity>;
    /// The printed `[DigiXros]` requirement lines (promoted from a def-field read so
    /// ＜Material Save＞ can ask its live host; a reveal/board effect cannot change them).
    fn digixros(&self) -> &'static [XrosReq];
    /// The printed `[Link]` box (§10-1). Printed STRUCTURE like [`Self::digixros`]: nothing on the
    /// board adds, removes or edits a `[Link]` box, so this IS the print by nature rather than by
    /// anyone's choice. Promoted round 3 so `Reader::link_plan` can ask a BATTLE link
    /// source's live top instead of hand-resolving its top card id against the registry.
    fn link(&self) -> Option<&LinkReq>;
    /// The printed [`CardDef::xros_also_named`] table — §7-2-scoped "the name of this card is ALSO
    /// treated as [X]" aliases (stage B: promoted so [`XrosMaterialSpec::matches`] can ask
    /// ONE carrier). A field carrier also includes acquired aliases; other name questions stay separate.
    fn answer_xros_alias(&self, question: NameQuestion<'_>) -> bool;
    /// Printed declaration tables. Field effect readers use the shared stack effect-set
    /// walk to include acquired declarations; these borrowed tables never materialize gains.
    fn rules(&self) -> &'static [RuleEffect];
    fn effect_acquisitions(&self) -> &'static [EffectAcquisition];
    fn digivolve_onto_tamer(&self) -> &'static [SpiritEvolution];
    fn digivolve_grants(&self) -> &'static [DigivolveGrant];
    fn digivolve_into(&self) -> Option<DigivolveIntoRestriction>;
    fn granted_board_effects(&self) -> &'static [BoardEffectGrant];
    /// §3-4-7: does this card's `[Main]` stay live in the BREEDING area (＜Training＞ / Negamon)?
    fn main_in_breeding(&self) -> bool;
    /// (BT17-102): does the top card gain the names of its Lv.3-or-lower digivolution cards?
    /// Printed structure; the NAMES it then answers to come out of [`Self::name_is`].
    fn gains_low_level_stack_names(&self) -> bool;
    /// M11: the printed "can't be attacked by a Digimon with ＜Security Attack＞" flag.
    fn cant_be_attacked_by_security_attacker(&self) -> bool;
    fn answer_printed_name(&self, question: NameQuestion<'_>) -> bool;
    /// Is the PRINTED card number one of `numbers`? The `[X] in its text` family's other half
    /// (Q4519): the engine has no card-text field, so [`crate::card_text`] pairs a name check with
    /// a hand-maintained allowlist of the numbers whose text names the token (ADR-0003).
    ///
    /// A MATCHER, never a getter — the same discipline as [`Self::printed_name_is`]: the number
    /// never leaves its carrier, so this cannot be turned into a registry key. The getter form
    /// lives on the engine-only `identity::CardIdentity`.
    fn answer_printed_number(&self, question: NumberQuestion<'_>) -> bool;
    /// §2-3-4-5: compare rule card numbers without exposing a registry key.
    fn number_identity(&self) -> CardNumberIdentity;
    fn same_number_as(&self, other: &impl CardFacts) -> bool {
        self.number_identity().overlaps(other.number_identity())
    }
    fn effects(&self) -> &'static [Effect];
    /// Does this card print an INHERITED box at all — a printed `[Inherited]` effect OR an
    /// inherited-scoped persistent / security / digivolve-cost grant? Q2717's "a Tamer card with
    /// inherited effects"; a `[Security]`-only Tamer is excluded.
    fn has_inherited_box(&self) -> bool;
    fn answer_save_text(&self, question: SaveTextQuestion) -> bool;
    fn has_digiburst(&self) -> bool;
    fn has_digisorption(&self) -> bool;
    /// Does it print DigiXros requirements at all?
    fn has_digixros(&self) -> bool;
    fn dna(&self) -> &'static [DnaReq];
    /// The keyword/rule icons PRINTED on the card — the §4-23-style detection reads
    /// ([`has_digiburst`] and friends). [`Self::has_keyword`] is the possession question.
    fn printed_properties(&self) -> &'static [Property];
    /// The card's scoped DNA "treated-as" declarations — read by the §8-2 source match,
    /// which is now written against this trait so it can be asked of a live board card.
    fn dna_treat_as(&self) -> Vec<&'static DnaTreatAs>;
    /// Is this a TOKEN? (on the trait because a `Scope` recipient predicate asks it —
    /// EX9-033 / BT22-088 "your Digimon tokens and [Puppet] Digimon".)
    fn is_token(&self) -> bool;

    /// The printed category, unaffected by the card's current field identity.
    fn is_digimon_card(&self) -> bool {
        self.printed_card_type() == CardType::Digimon
    }
    fn is_tamer_card(&self) -> bool {
        self.printed_card_type() == CardType::Tamer
    }
    fn is_option_card(&self) -> bool {
        self.printed_card_type() == CardType::Option || self.dual().is_some()
    }
    fn option_has_color(&self, color: Color) -> bool {
        self.is_option_card()
            && self
                .dual()
                .map_or_else(|| self.has_color(color), |d| d.colors().contains(&color))
    }
    fn option_color_count(&self) -> usize {
        if !self.is_option_card() {
            return 0;
        }
        self.dual()
            .map_or_else(|| self.color_count(), |d| d.colors().len())
    }
    fn is_digi_egg_card(&self) -> bool {
        self.printed_card_type() == CardType::DigiEgg
    }
    /// §2-2 "is this card colour `c`" — THE colour question. Defaults to the print; a carrier that
    /// can be recoloured on the board overrides it ([`crate::state::LiveCard`]).
    fn has_color(&self, c: Color) -> bool {
        self.printed_colors().contains(&c)
    }
    /// §2-2 "HOW MANY colours does it have right now" — the "2-color" / "w/o 3 colors" family
    /// (EX12-076 "Multicolor 6", BT25-084 "3色以外"). Counted by asking [`Self::has_color`] once
    /// per colour, so the count can never disagree with the question: `printed_colors().len()` is
    /// blind to a colour an effect ADDED, and Q1728/Q1729 say a Digimon given a second colour "is
    /// now treated as having two colors". Never overridden — the count follows the question.
    fn color_count(&self) -> usize {
        const ALL: [Color; 7] = [
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ];
        ALL.into_iter().filter(|&c| self.has_color(c)).count()
    }
    /// §2-5 "what is its DP right now" — `None` = no DP at all (§2-5-3). Defaults to the print (a
    /// loose card's DP cannot be buffed); the board carrier folds the one DP fold.
    fn dp(&self) -> crate::CardNumber<i32> {
        self.printed_dp()
    }
    /// N2 "what is its play cost right now". Defaults to the print; the board carrier folds
    /// `Modifier::PlayCost` — always `Some` there, `None`⇒0 like every board cost read.
    fn play_cost(&self) -> crate::CardNumber<i32> {
        self.printed_play_cost()
    }
    /// §16 "does it HAVE keyword `kw`" (持つ) — for a loose card that is exactly its printed
    /// icons (a card off the field can't be granted anything); the board carrier answers through
    /// `has_keyword_at`, printed icon OR active grant.
    fn has_keyword(&self, kw: Property) -> bool {
        self.printed_properties().contains(&kw)
    }
}

impl<T: identity::CardIdentity + ?Sized> identity::CardIdentity for &T {
    fn number(&self) -> &'static str {
        (**self).number()
    }
}

/// So a predicate written `|d| pred(d)` inside a `filter` — where `d` is a `&&CardDef` — still
/// compiles without the caller reaching for `*d`.
impl<T: CardFacts + ?Sized> CardFacts for &T {
    fn printed_card_type(&self) -> CardType {
        (**self).printed_card_type()
    }
    fn printed_colors(&self) -> &'static [Color] {
        (**self).printed_colors()
    }
    fn printed_play_cost(&self) -> crate::CardNumber<i32> {
        (**self).printed_play_cost()
    }
    fn printed_use_cost(&self) -> crate::CardNumber<i32> {
        (**self).printed_use_cost()
    }
    fn answer_option_cost(&self, query: OptionCostQuery<'_>) -> CardNumber<i32> {
        (**self).answer_option_cost(query)
    }
    fn dual(&self) -> Option<crate::OptionRead<'_>> {
        (**self).dual()
    }
    fn printed_dp(&self) -> crate::CardNumber<i32> {
        (**self).printed_dp()
    }
    // The defaulted current-state questions are forwarded too — a default body running on `&T`
    // would re-derive from the PRINT and silently drop a `LiveCard` carrier's board answer.
    fn has_color(&self, c: Color) -> bool {
        (**self).has_color(c)
    }
    fn color_count(&self) -> usize {
        (**self).color_count()
    }
    fn dp(&self) -> crate::CardNumber<i32> {
        (**self).dp()
    }
    fn play_cost(&self) -> crate::CardNumber<i32> {
        (**self).play_cost()
    }
    fn has_keyword(&self, kw: Property) -> bool {
        (**self).has_keyword(kw)
    }
    fn printed_level(&self) -> crate::CardNumber<u8> {
        (**self).printed_level()
    }
    fn is_level(&self, lv: u8) -> bool {
        (**self).is_level(lv)
    }
    fn is_level_at_most(&self, n: u8) -> bool {
        (**self).is_level_at_most(n)
    }
    fn is_level_at_least(&self, n: u8) -> bool {
        (**self).is_level_at_least(n)
    }
    fn answer_name(&self, question: crate::NameQuestion<'_>) -> bool {
        (**self).answer_name(question)
    }

    fn intrinsic_trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (**self).intrinsic_trait_identities()
    }
    fn attribute(&self) -> Attribute {
        (**self).attribute()
    }
    fn printed_trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (**self).printed_trait_identities()
    }
    fn effects(&self) -> &'static [Effect] {
        (**self).effects()
    }
    fn has_inherited_box(&self) -> bool {
        (**self).has_inherited_box()
    }
    fn answer_save_text(&self, question: SaveTextQuestion) -> bool {
        (**self).answer_save_text(question)
    }
    fn has_digiburst(&self) -> bool {
        (**self).has_digiburst()
    }
    fn has_digisorption(&self) -> bool {
        (**self).has_digisorption()
    }
    fn has_digixros(&self) -> bool {
        (**self).has_digixros()
    }
    fn dna(&self) -> &'static [DnaReq] {
        (**self).dna()
    }
    fn printed_properties(&self) -> &'static [Property] {
        (**self).printed_properties()
    }
    fn digixros(&self) -> &'static [XrosReq] {
        (**self).digixros()
    }
    fn link(&self) -> Option<&LinkReq> {
        (**self).link()
    }
    fn answer_xros_alias(&self, question: NameQuestion<'_>) -> bool {
        (**self).answer_xros_alias(question)
    }
    fn rules(&self) -> &'static [RuleEffect] {
        (**self).rules()
    }
    fn effect_acquisitions(&self) -> &'static [EffectAcquisition] {
        (**self).effect_acquisitions()
    }
    fn digivolve_onto_tamer(&self) -> &'static [SpiritEvolution] {
        (**self).digivolve_onto_tamer()
    }
    fn digivolve_grants(&self) -> &'static [DigivolveGrant] {
        (**self).digivolve_grants()
    }
    fn digivolve_into(&self) -> Option<DigivolveIntoRestriction> {
        (**self).digivolve_into()
    }
    fn granted_board_effects(&self) -> &'static [BoardEffectGrant] {
        (**self).granted_board_effects()
    }
    fn main_in_breeding(&self) -> bool {
        (**self).main_in_breeding()
    }
    fn gains_low_level_stack_names(&self) -> bool {
        (**self).gains_low_level_stack_names()
    }
    fn cant_be_attacked_by_security_attacker(&self) -> bool {
        (**self).cant_be_attacked_by_security_attacker()
    }
    fn answer_printed_name(&self, question: crate::NameQuestion<'_>) -> bool {
        (**self).answer_printed_name(question)
    }

    fn answer_printed_number(&self, question: NumberQuestion<'_>) -> bool {
        (**self).answer_printed_number(question)
    }
    fn number_identity(&self) -> CardNumberIdentity {
        (**self).number_identity()
    }
    fn dna_treat_as(&self) -> Vec<&'static DnaTreatAs> {
        (**self).dna_treat_as()
    }
    fn is_token(&self) -> bool {
        (**self).is_token()
    }
}

impl identity::CardIdentity for CardDef {
    fn number(&self) -> &'static str {
        self.number
    }
}

impl CardFacts for CardDef {
    fn printed_card_type(&self) -> CardType {
        self.card_type
    }
    fn printed_colors(&self) -> &'static [Color] {
        self.colors
    }
    fn printed_play_cost(&self) -> crate::CardNumber<i32> {
        self.play_cost
    }
    fn printed_use_cost(&self) -> crate::CardNumber<i32> {
        CardDef::printed_use_cost(self)
    }
    fn answer_option_cost(&self, query: OptionCostQuery<'_>) -> CardNumber<i32> {
        query.answer(self)
    }
    fn dual(&self) -> Option<crate::OptionRead<'_>> {
        self.dual.as_ref().map(crate::OptionRead::new)
    }
    fn printed_dp(&self) -> crate::CardNumber<i32> {
        self.dp
    }
    fn printed_level(&self) -> crate::CardNumber<u8> {
        self.level
    }
    /// Outside a reveal a card is only the level it prints — the "also treated as level N while
    /// revealed" clause does not reach here, which is the whole point of it being scoped.
    fn is_level(&self, lv: u8) -> bool {
        self.level.equal_to(lv)
    }
    fn is_level_at_most(&self, n: u8) -> bool {
        self.level.at_most(n)
    }
    fn is_level_at_least(&self, n: u8) -> bool {
        self.level.at_least(n)
    }
    fn answer_name(&self, question: crate::NameQuestion<'_>) -> bool {
        question.answer(
            |name| name_is(self, name),
            |needle| name_contains(self, needle),
        )
    }

    fn intrinsic_trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (base_traits(self)).map(crate::TraitIdentity::new)
    }
    fn attribute(&self) -> Attribute {
        self.attribute
    }
    fn printed_trait_identities(&self) -> impl Iterator<Item = crate::TraitIdentity> {
        (self.traits)
            .iter()
            .map(|trait_| crate::TraitIdentity::new(trait_.as_str()))
    }
    fn effects(&self) -> &'static [Effect] {
        self.effects
    }
    fn has_inherited_box(&self) -> bool {
        self.effects
            .iter()
            .any(|e| e.active_at == ActiveAt::Inherited)
            || self
                .persistent
                .iter()
                .any(|p| p.active_at == ActiveAt::Inherited)
            || self
                .security_mods
                .iter()
                .any(|m| m.active_at == ActiveAt::Inherited)
            || self
                .digivolve_cost_mods
                .iter()
                .any(|m| m.active_at == ActiveAt::Inherited)
            || !self.inherited_decode.is_empty()
            || self.opponent_digivolve_surcharge > 0
    }
    fn answer_save_text(&self, _question: SaveTextQuestion) -> bool {
        self.prints_save
    }
    fn has_digiburst(&self) -> bool {
        self.properties
            .iter()
            .any(|p| matches!(p, Property::DigiBurst(_)))
    }
    fn has_digisorption(&self) -> bool {
        self.properties
            .iter()
            .any(|p| matches!(p, Property::Digisorption(_)))
    }
    fn has_digixros(&self) -> bool {
        !self.digixros.is_empty()
    }
    fn dna(&self) -> &'static [DnaReq] {
        self.dna
    }
    fn printed_properties(&self) -> &'static [Property] {
        self.properties
    }
    fn digixros(&self) -> &'static [XrosReq] {
        self.digixros
    }
    fn link(&self) -> Option<&LinkReq> {
        self.link.as_ref()
    }
    fn answer_xros_alias(&self, question: NameQuestion<'_>) -> bool {
        question.answer(
            |name| self.xros_also_named.contains(&name),
            |text| self.xros_also_named.iter().any(|name| name.contains(text)),
        )
    }
    fn rules(&self) -> &'static [RuleEffect] {
        self.rules
    }
    fn effect_acquisitions(&self) -> &'static [EffectAcquisition] {
        self.effect_acquisitions
    }
    fn digivolve_onto_tamer(&self) -> &'static [SpiritEvolution] {
        self.digivolve_onto_tamer
    }
    fn digivolve_grants(&self) -> &'static [DigivolveGrant] {
        self.digivolve_grants
    }
    fn digivolve_into(&self) -> Option<DigivolveIntoRestriction> {
        self.digivolve_into
    }
    fn granted_board_effects(&self) -> &'static [BoardEffectGrant] {
        self.granted_board_effects
    }
    fn main_in_breeding(&self) -> bool {
        self.main_in_breeding
    }
    fn gains_low_level_stack_names(&self) -> bool {
        self.gains_low_level_stack_names.is_some()
    }
    fn cant_be_attacked_by_security_attacker(&self) -> bool {
        self.cant_be_attacked_by_security_attacker.is_some()
    }
    fn answer_printed_name(&self, question: crate::NameQuestion<'_>) -> bool {
        question.answer(
            |name| name_is(self, name),
            |needle| name_contains(self, needle),
        )
    }

    fn answer_printed_number(&self, question: NumberQuestion<'_>) -> bool {
        question.matches(self.number)
    }
    fn number_identity(&self) -> CardNumberIdentity {
        CardNumberIdentity::new(self.number, self.also_card_numbers)
    }
    fn dna_treat_as(&self) -> Vec<&'static DnaTreatAs> {
        self.dna_treat_as.iter().collect()
    }
    fn is_token(&self) -> bool {
        self.token
    }
}

/// A card's colour (§2-2). Lives on the `&'static CardDef` flyweight (never serialized), so it
/// would need no serde — EXCEPT G's [`crate::DigivolveDiscountCond`] stores a `Color` in
/// the serializable [`Game`], so `Serialize`/`Deserialize` are derived for that one use.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Color {
    Red,
    Blue,
    Yellow,
    Green,
    Black,
    Purple,
    White,
}

// §2-3-2: printed form and attribute contribute traits; they are not comparable rule tags.
macro_rules! printed_trait_cell {
    ($name:ident { $($value:ident => $traits:expr,)* }) => {
        #[derive(Clone, Copy, Debug)]
        pub struct $name(&'static [&'static str]);

        #[allow(non_upper_case_globals)]
        impl $name {
            $(pub const $value: Self = Self($traits);)*
            #[cfg(test)]
            pub(crate) const ALL: &'static [Self] = &[$(Self::$value,)*];

            pub const fn as_trait(self) -> &'static [&'static str] {
                self.0
            }
        }
    };
}

printed_trait_cell! {
    Attribute {
        Vaccine => &["ワクチン種"],
        Virus => &["ウィルス種"],
        Data => &["データ種"],
        Free => &["フリー"],
        Unknown => &["不明"],
        Variable => &["ヴァリアブル種"],
        Social => &["ソーシャル"],
        Tool => &["ツール"],
        System => &["システム"],
        Game => &["ゲーム"],
        Entertainment => &["エンタメ"],
        Navi => &["ナビ"],
        Life => &["ライフ"],
        God => &["ゴッド"],
        Unidentified => &["種族不明"],
        NoData => &["NODATA"],
        Absent => &[],
    }
}

printed_trait_cell! {
    Form {
        InTraining => &["幼年期"],
        Rookie => &["成長期"],
        Champion => &["成熟期"],
        Ultimate => &["完全体"],
        Mega => &["究極体"],
        Hybrid => &["ハイブリッド体"],
        Armor => &["アーマー体"],
        DReaper => &["デ・リーパー"],
        Eater => &["イーター"],
        Unknown => &["不明"],
        AppStandard => &["並", "アプモン"],
        AppSuper => &["超", "アプモン"],
        AppUltimate => &["極", "アプモン"],
        AppGod => &["神", "アプモン"],
        AppUnknown => &["不明", "アプモン"],
        Appmon => &["アプモン"],
        Absent => &[],
    }
}

/// §8-1-2-1: one printed source play-cost condition on a digivolution line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayCostBound {
    /// An exact play-cost requirement.
    Exactly(i32),
    /// "play cost N or less" (BT16-048).
    AtMost(i32),
    /// "play cost N or higher" (BT20-101).
    AtLeast(i32),
}

impl PlayCostBound {
    /// Does `cost` satisfy this bound?
    pub fn holds(self, cost: i32) -> bool {
        match self {
            PlayCostBound::Exactly(n) => cost == n,
            PlayCostBound::AtMost(n) => cost <= n,
            PlayCostBound::AtLeast(n) => cost >= n,
        }
    }
}

/// One digivolution requirement **line** (§8-1-2-1). A card's `digivolve` is a
/// **list** of these — each an alternative with its OWN cost, and the player
/// picks one they satisfy (§8-1-2-1). So the digivolve cost is NOT a scalar: a
/// cheaper line gated by color / level / trait / card-name is just another entry
/// (e.g. base `Lv.5 cost 4`, plus `Lv.5 w/[ADVENTURE] trait: cost 3`). Standard
/// lines come from the DB; `[Special Digivolution Condition]` lines are parsed
/// from effect text. All-`&'static`, so the whole card is a `static` literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigivolveReq {
    /// The colour requirement: the source's EFFECTIVE colours (printed ∪ AddColor, §NEW-5) must
    /// contain ALL of these. `&[Color::Green]` = "from a green source" (the common single-colour
    /// case); `&[]` = no colour requirement. A PRINTED multi-colour cost-area block (e.g. "Green
    /// Black Lv.6") is a colour list in ONE requirement slot, which is an OR (Q2965,) —
    /// authored as MULTIPLE single-colour lines (the BT3-027/ST9-06 convention), never as one
    /// `&[Green, Black]` AND line; no in-set card currently needs this field's own AND capability
    /// for more than one colour. The single source of truth for the colour gate (there is no
    /// separate scalar `color` field — folded the old `color: Option<Color>` into this,
    /// since `Some(X)` ≡ `&[X]`).
    pub colors: &'static [Color],
    pub level: Option<u8>,
    pub cost: i32,
    /// 「特徴に「X」を持つ」 — every listed trait must be among the source's effective traits,
    /// compared whole (the Japanese printed string, ADR-0015).
    pub traits: &'static [&'static str],
    /// 「特徴に「X」を含む」 — the source must have SOME trait containing ANY of these fragments
    /// (BT24-059 「水棲」: 水棲型, 水棲獣人型, 古代水棲獣人型 …). Empty on almost every line.
    pub trait_fragments: &'static [&'static str],
    /// §8-1-2-1 a name-scoped digivolution condition — the source's name must CONTAIN this
    /// substring (alias-aware, §A7): "w/[Greymon] in name" (ST15-08/12) is name-contains, and a
    /// uniquely-named source like "[Koromon]" (ST15-02) is the degenerate case (only Koromon
    /// contains "Koromon"). `None` on almost every card. Matched by `digivolve_line_ok` via
    /// `name_contains` — NOT exact equality — so a "w/[X] in name" line accepts every X-named line.
    pub name: Option<&'static str>,
    /// N6 §2-3-1-2: a BARE-bracket name condition — "from `[Sakuyamon]`" references cards whose
    /// name IS exactly that (alias-aware via `name_is`, so "Sakuyamon ACE" with
    /// `also_named: &["サクヤモン"]` qualifies — §2-3-1-4 "ACE" is not part of the name). Distinct
    /// from `name` (§2-3-1-3 "w/[X] in its name" = contains): a contains match would wrongly let
    /// "Sakuyamon: Maid Mode" satisfy a `[Sakuyamon]` line. `None` on almost every card.
    pub name_exact: Option<&'static str>,
    /// Q5846 「「X」の記述がある」 — the source must have this token anywhere in its PRINTED text:
    /// name, traits, effects, inherited box, (Rule) clause, security text and every requirement
    /// line (digivolve / DNA / DigiXros / burst / App Fusion / Link / Assembly). Not a name read —
    /// Tempomon has [Pulsemon] in its text and not in its name, and 「三銃士」 is a trait nobody is
    /// named after. Matched by `digivolve_line_ok` through the closed
    /// [`crate::card_text::has_in_text`] table; a token with no entry there accepts nothing.
    ///
    /// Every printed line of this shape also prints a level, so a line using this slot carries
    /// `level: Some(N)`: the text family includes Options and Tamers, and a level gate is what
    /// keeps a ＜Delay＞ Option parked in the battle area from being a legal source.
    pub in_text: Option<TextToken>,
    /// M-PARTIAL (BT9-111 Alphamon: Ouryuken): a STACK-aware condition — the SOURCE
    /// instance's digivolution cards must contain a card whose name IS exactly this (alias-aware,
    /// `name_is`), e.g. `[Digivolve] 3 from [Alphamon] w/ [Ouryumon] digivolution card`. `None` on
    /// every other line. Because `digivolve_line_ok` is PURE (it only sees the source's TOP
    /// `&CardDef`, not its stack), this is checked where the source `&Instance` is in reach — the
    /// executor's `matching_printed_digivolve_requirements` and the shared
    /// `accepting_printed_line_costs` — a `None` `under_name` is unconstrained there, so the pure
    /// `digivolve_line_ok` stays the single line-eligibility source for every other card.
    pub under_name: Option<&'static str>,
    /// §8-1-2-1 a source PLAY-COST bound — "Play cost 10 or higher Lv.6 w/[Vortex Warriors]"
    /// (BT20-101), "Lv.6 w/[Insectoid] trait and play cost 13 or less" (BT16-048). `None` on every
    /// other line.
    ///
    /// ADR-0012 operation 1: a bound on ONE card is a THRESHOLD, so it reads the play cost the
    /// source HAS now — EX10-028 **Q5100** answers exactly this shape (a −2 debuff put a 6-cost
    /// Digimon inside "play cost 4 or less"), and §2-3-5-1 makes a digivolution condition a
    /// predicate over the source's INFORMATION. A source that has no play cost at all (a Tamer or
    /// Option carrier, which prints none — Q5895/Q6025) satisfies no bound; on the board every top
    /// answers `Some`, so this only bites an off-field carrier.
    ///
    /// Typed rather than encoded: this used to ride the `name` slot as the reserved `"@vortex10"`
    /// sentinel because adding a field meant touching the ~1300 `DigivolveReq` literals that predate
    /// `..EMPTY`. BT16-048 then printed the OTHER direction and simply went unimplemented (its file
    /// argued the cap "excludes nothing reachable", which is false: a deck runs 4 copies, and the
    /// 14-cost TyrantKabuterimon on the board is a legal source for the one in hand).
    /// paid the migration once so both directions are one field.
    pub source_play_cost: Option<PlayCostBound>,
    /// N1 (BT12) §4-23: `true` ⇒ this line additionally requires the SOURCE's top card to
    /// have ＜Save＞ in its printed text — "[Digivolve] N from a Lv.X Digimon with ＜Save＞ in its
    /// text" (BT12-008/035/057/… ). `digivolve_line_ok` ANDs `!prints_save || from.prints_save`. A
    /// multi-colour OR ("red/black/purple Lv.4 w/Save") is the established 3-separate-lines
    /// convention, each carrying its colour + `prints_save: true`. `false` on every pre-BT12 line.
    pub prints_save: bool,
}

impl DigivolveReq {
    /// The all-default `DigivolveReq` (no colour / level / trait / name / under-card gate, cost 0)
    /// — `..DigivolveReq::EMPTY` lets a card spell ONLY the fields a line actually constrains
    /// (mirrors [`CardDef::EMPTY`]). Pre-existing cards keep their full literals; new authoring
    /// should prefer `..DigivolveReq::EMPTY`.
    pub const EMPTY: DigivolveReq = DigivolveReq {
        colors: &[],
        level: None,
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        in_text: None,
        under_name: None,
        source_play_cost: None,
        prints_save: false,
    };
}

/// (§3-4-7-3): WHERE a [`ConditionalDigivolveFrom`] line is printed, which is what
/// decides its rules status. Both shapes reach the same engine field, so the field name cannot
/// answer the question and the card must say — hence an enum with no default: an author who does
/// not decide does not compile.
///
/// The distinction is not cosmetic. A `[Special Digivolution Condition]` is a digivolution
/// CONDITION: the breeding area honours it like any printed line. The effect-box wording is an
/// EFFECT, and §3-4-7-3 keeps effects away from a breeding-area source (Q1042 for BT2-111,
/// Q1291 for BT5-014).
///
/// Beware the trap that mis-sorted BT14-101 and BT15-101 while this spec was being written:
/// those cards print BOTH — an SDC (which lands in `digivolve` as its own `DigivolveReq`) and,
/// separately, an effect-box "one of your [Agumon] may digivolve into this card" (which lands
/// here). "The file mentions `[Special Digivolution Condition]`" is not the question; "what is
/// THIS line" is. No shipped card yet puts both kinds in one `conditional_digivolve_from` array,
/// but nothing stops one, which is why the §3-4-7-3 gate skips per entry rather than per card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigivolveLineKind {
    /// The text half of a `[Special Digivolution Condition]` — the part
    /// [`DigivolveReq`] cannot express ("Lv.5 w/[Gammamon] in **text**", "while you have
    /// [Ryoma Mogami], from [Astamon]"). A condition, not an effect: it applies in the
    /// breeding area too.
    Condition,
    /// An effect-box line: "while <board condition>, your [X] can digivolve into this card in
    /// your hand for cost N, ignoring this card's digivolution requirements." An effect, so it
    /// does not apply to a breeding-area source.
    EffectBox,
}

/// N6 (BT2-111 Beelzemon): a conditional self-printed ALTERNATE digivolve line
/// printed on the TARGET (in-hand) card — "while <board condition>, your [from_name] can
/// digivolve into this card for memory cost <cost>, ignoring this card's digivolution
/// requirements." Mirror of O1 [`DigivolveGrant`] but TARGET-side + board-conditional. A NARROW
/// new [`CardDef`] field rather than a new [`DigivolveReq`] field (332 cards write full
/// `DigivolveReq` literals — that would churn all of them). Scanned on the in-hand `hand_def`
/// in `Reader::digivolve_costs` (board ctx available); the `condition` reads the digivolving
/// player's board. The line ignores `hand_def`'s printed reqs (it is a standalone alternate
/// line), available only when the source's top matches `from_name` (alias-aware) AND the
/// condition holds.
pub struct ConditionalDigivolveFrom {
    /// Whether this line is printed as a `[Special Digivolution Condition]` or in the
    /// effect box — see [`DigivolveLineKind`]. Deliberately has no default: the answer comes from
    /// the printed card, and 41 of the 50 lines carrying this field go one way while 9 go the
    /// other, so a majority default would be a silent trap for the minority.
    pub kind: DigivolveLineKind,
    /// The source's top card must be named EXACTLY this (alias-aware, via `name_is`) — a BARE
    /// bracket reference "[X]". `None` when the line uses `from_name_contains` instead. (BT2-111
    /// Beelzemon: "[Beelzemon]"; BT5-014/067: "[Shoutmon]"/"[Keramon]".)
    pub from_name: Option<&'static str>,
    /// M11 (BT5-111 Omnimon X Antibody): a "w/[X] in its name" contains reference
    /// (§2-3-1-3, alias-aware via `name_contains`) — the mirror of [`DigivolveReq::name`] vs
    /// `name_exact`. `Some` when the source's name must merely CONTAIN the substring (so "[Omnimon]
    /// in its name" accepts Omnimon Zwart / Omnimon (X Antibody) / …). At most one of `from_name` /
    /// `from_name_contains` is set; `None` on every BT2-111-era card. Matched in `digivolve_costs`.
    pub from_name_contains: Option<&'static str>,
    /// N10 (BT23-070 Belphemon (X Antibody)): an arbitrary predicate the SOURCE must
    /// satisfy, ANDed with the name fields — encodes what the scalar name fields can't ("Lv.6
    /// w/[Belphemon] in name W/O [X Antibody] trait": level 6 AND NOT the hyphenated "X-Antibody"
    /// trait, with `from_name_contains: Some("ベルフェモン")` carrying the name half). `None` (every
    /// pre-BT23 line) = no extra constraint. Lives here rather than on [`DigivolveReq`] (BT16
    /// lesson: ~1090 explicit `DigivolveReq` literals would churn).
    ///
    /// The carrier is the SOURCE as it stands on the field ([`crate::LiveCard`]), not its
    /// printed [`CardDef`]. §8-1-2-1 compares a digivolution line against the card's CURRENT
    /// information (Q2080/Q2081: a rewritten name / colour / DP IS the card's information; Q1728:
    /// a gained colour makes it a two-colour Digimon), so a colour or name question here must read
    /// the board. Level and traits go through the same carrier's questions — [`CardFacts::is_level`]
    /// / [`CardFacts::has_trait`] — which answer the print today because no effect changes those,
    /// and become the single wiring point the day one does.
    pub from_pred: Option<fn(&crate::LiveCard<'_>) -> bool>,
    pub cost: i32,
    pub condition: fn(&crate::card_def::PersistentCtx) -> bool,
}

impl ConditionalDigivolveFrom {
    /// The all-default `[Special Digivolution Condition]` line — `..ConditionalDigivolveFrom::CONDITION`
    /// lets a card spell only the fields its line constrains (mirrors [`DigivolveReq::EMPTY`]).
    ///
    /// Two kind-named bases rather than one `EMPTY`, on purpose: [`DigivolveLineKind`] has no
    /// default because the answer comes from the printed card, and a single `EMPTY` would have to
    /// pick one — reinstating exactly the silent majority default refused. Spreading from
    /// `CONDITION` or [`Self::EFFECT_BOX`] keeps the kind an explicit authoring decision.
    pub const CONDITION: ConditionalDigivolveFrom = ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: None,
        from_pred: None,
        cost: 0,
        condition: |_| true,
    };
    /// The all-default effect-box line ("while <board condition>, your [X] can digivolve into this
    /// card…") — see [`Self::CONDITION`] for why the base is named by kind.
    pub const EFFECT_BOX: ConditionalDigivolveFrom = ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        ..Self::CONDITION
    };
}

/// B3 §7-2: one `[DigiXros]` requirement line — the specified material slots and the
/// per-card cost reduction. Each [`XrosMaterialSpec`] is a slot a material card must match
/// (by name / trait / level); `cost_reduction` is the §7-2-2-1 reduction *per card placed*.
/// The base play cost is [`CardDef::play_cost`]. Validation (`Sim::digixros`) requires a
/// slot-saturating assignment: each placed material maps to a distinct slot it matches, every
/// slot receives between 1 and its `max`, and no material is left over (so "A×B" needs one of each).
pub struct XrosReq {
    pub materials: &'static [XrosMaterialSpec],
    pub cost_reduction: i32,
    /// G7 (BT12-112 Shoutmon X7:SM Q2254): `true` ⇒ every placed material must have a
    /// DISTINCT card number ("& different card numbers") — a cross-material uniqueness constraint
    /// checked in `Sim::digixros_core` after the slot fit. Q2256: a would-play-staged card is NOT a
    /// DigiXros material, so it never enters this check. `false` (the default) on every other line.
    pub distinct_numbers: bool,
    /// M6 (EX3-014 Dorbickmon): `true` ⇒ every placed material must have a DISTINCT
    /// **name** ("w/different names") — the name-keyed sibling of [`Self::distinct_numbers`], checked
    /// in `Sim::digixros_core` after the slot fit via `xros_materials_distinct_names`. Two
    /// differently-numbered cards can share a name (reprints), so this is a strictly different
    /// constraint from `distinct_numbers`. `false` (the default) on every other line.
    pub distinct_names: bool,
}

/// M1 (§7-3): the `[Special Play Condition] Assembly -N: …` requirement on an Assembly
/// Digimon card (BT24-062 / 081). Unlike DigiXros (§7-2 — materials from hand/battle, a per-material
/// reduction), Assembly places the specified cards **from your trash**
/// underneath (as digivolution cards) and reduces the play cost by a SINGLE flat `discount` (§7-3-1).
/// [`AssemblyMaterials`] demands an EXACT count (§7-3-2-4 — no partial Assembly); every placed
/// card must participate in a complete requirement assignment. NOT reused from [`XrosReq`]: the source zone
/// (trash-only), the flat (not per-card) reduction, and the exact-count fit differ — folding it into
/// DigiXros would distort both (§7-3 is a distinct rules chapter).
pub struct AssemblyReq {
    /// §7-3-1 flat play-cost reduction (the "-N" in "Assembly -N").
    pub discount: i32,
    pub materials: AssemblyMaterials,
    /// M4 (EX9-073/074): when `true`, the placed materials must all have DIFFERENT printed
    /// NAMES ("N … cards w/different names") — a constraint the per-slot `is` predicate can't express
    /// (it would otherwise accept N copies of one card). Enforced after the perfect bipartite match in
    /// the shared material constraints. `false` for the count-only Assemblies (EX9-047/055, BT24).
    pub distinct_names: bool,
}

/// Fixed printed slots or a counted set with an injective information assignment (§4-25).
pub enum AssemblyMaterials {
    Slots(&'static [AssemblySlot]),
    DifferentLevels {
        count: u8,
        is: fn(LiveCard<'_>) -> bool,
        max_level: Option<u8>,
    },
    DifferentColors {
        count: u8,
        is: fn(LiveCard<'_>) -> bool,
    },
}

impl AssemblyMaterials {
    pub(in crate::internals) fn count(&self) -> usize {
        match self {
            Self::Slots(slots) => slots.iter().map(|slot| usize::from(slot.count)).sum(),
            Self::DifferentLevels { count, .. } | Self::DifferentColors { count, .. } => {
                usize::from(*count)
            }
        }
    }

    pub(in crate::internals) fn ordered_selection(&self) -> bool {
        match self {
            Self::Slots(slots) => {
                slots.len() == 1 && slots.first().is_some_and(|slot| slot.count > 1)
            }
            _ => true,
        }
    }
}

/// One Assembly slot (§7-3-2): `count` trash cards each matching `is` must be placed. A `fn`
/// predicate (not [`XrosMaterialSpec`]'s data fields) because a slot like BT24-062's "[Blimpmon] OR
/// a Tamer with the [TS] trait" ORs a name-match with a card-TYPE+trait match — which the AND-only
/// spec (no `card_type` field) cannot express. Lives on the `&'static CardDef` flyweight (never
/// serialized), so a fn pointer is fine — the same pattern as [`Effect::run`] / `ConditionalDigivolveFrom`.
pub struct AssemblySlot {
    pub level: Option<u8>,
    pub is: fn(LiveCard<'_>) -> bool,
    pub count: u8,
}

/// A material's additional level, scoped to the named Assembly result (§7-3).
pub struct AssemblyTreatAs {
    pub target_name: &'static str,
    pub level: u8,
}

impl AssemblySlot {
    pub fn matches(&self, material: &CardDef, into: &CardDef) -> bool {
        (self.is)(LiveCard::loose(material))
            && self.level.is_none_or(|level| {
                material.level.raw() == Some(level)
                    || material.assembly_treat_as.iter().any(|rule| {
                        rule.level == level && name_is_for(material, into, rule.target_name)
                    })
            })
    }
}

/// The two distinct name readings in §2-3; alternatives share one reading.
#[derive(Clone, Copy, Debug)]
pub enum NameRequirement {
    Any,
    Exact(&'static [&'static str]),
    Contains(&'static [&'static str]),
}

/// One material slot in a [`XrosReq`] (§7-2-2-5), with conjunctive criteria.
/// `max` is how many materials may fill the slot.
pub struct XrosMaterialSpec {
    /// §7-2-1: the CARD TYPE the requirement names — 「≪セーブ≫の記述があるデジモンカード1枚」 is a
    /// Digimon card, not any card that happens to satisfy the rest. `None` = the line names no
    /// type ("1 card"). Spelled out rather than implied: the other fields (`name` / `traits` /
    /// `level`) only imply a type by accident, and a text predicate such as `prints_save` implies
    /// none at all.
    pub card_type: Option<CardType>,
    /// §7-2-2-5: the COLOURS the printed line puts in front of the material (青の「グレイモン」).
    /// Empty = the line names no colour. Non-empty = the material must have at least one of them,
    /// read AS IT STANDS — a [Greymon] an effect also made blue is a blue Digimon (Q1728).
    pub colors: &'static [Color],
    pub name: NameRequirement,
    pub traits: &'static [&'static str],
    /// G7 (BT12-112 Shoutmon X7:SM, Q2254): an OR-set of traits — the placed card matches this
    /// slot if it has ANY one of these, compared whole (in addition to satisfying every ANDed
    /// `traits`). Empty `&[]` (the default) leaves the slot trait-unconstrained beyond `traits`.
    /// Lets a single slot express 「クロスハート」 OR 「ブルーフレア」 (which `traits`, ANDed, cannot).
    pub any_traits: &'static [&'static str],
    /// 「特徴に「X」を含む」 — the material must have SOME trait containing ANY of these fragments
    /// (EX3-014 「竜」, Q3377: 竜型, 角竜型, 恐竜型 … are one family). Empty on almost every slot.
    pub trait_fragments: &'static [&'static str],
    pub level: Option<u8>,
    pub max: u8,
    /// N1 (BT12) §4-23: `true` ⇒ this material slot additionally requires the placed
    /// card to have ＜Save＞ in its printed text ("1 Digimon card with ＜Save＞ in its text",
    /// BT12-011/037/048/074/075). ANDed in by [`Self::matches`]. `false` on every pre-BT12 slot.
    pub prints_save: bool,
    /// NEW (EX12-015/029/056): a free-form predicate ANDed into [`Self::matches`] for
    /// material shapes the fixed AND-only fields can't express — "1 Lv.5 or lower Digimon card
    /// w/[Gokuumon] in text OR w/[SW] trait" is an OR across a TEXT predicate and a trait, with a
    /// level MAXIMUM (the fixed `level` is exact-match). The closure expresses the whole shape
    /// internally. Lives on the `&'static CardDef` flyweight (never serialized), so a fn pointer is
    /// fine — the [`AssemblySlot::is`] pattern. `None` = no extra constraint (every legacy
    /// slot).
    ///
    /// The carrier is the material AS IT STANDS ([`crate::LiveCard`]) — a hand / trash /
    /// under-Tamer material is its print, a BATTLE-area material is what the board says it is now.
    /// EX4-020/021's printed "Blue [Greymon]" qualifier is the reason: a [Greymon] an effect turned
    /// blue IS a blue Digimon (Q1728/Q1729), and a printed read would refuse it as a material.
    pub is: Option<fn(&crate::LiveCard<'_>) -> bool>,
    /// The slot as the card's own four faces print it, for a slot whose requirement the data
    /// fields cannot state — every slot with an `is` closure has to carry one, because the
    /// heading the engine composes from the fields would otherwise omit the closure's half
    /// ("1 Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait", EX12-015). Printed
    /// VERBATIM in place of the composed heading, the line's count and cross-material constraint
    /// included, since the faces place those differently from line to line. `None` on every slot
    /// the fields state in full.
    pub heading: Option<&'static crate::HeadingRef>,
}

/// the declared contains-name query plus the DigiXros-scoped aliases ([`CardDef::xros_also_named`]) —
/// the name read a §7-2 material slot performs, and the ONLY place those aliases exist.
///
/// Stage B (Q7, user ruling 2026-08-25): the NAME half asks the carrier, so a material
/// standing on the field answers with the name it has RIGHT NOW (Q2080 — a rewritten name IS the
/// card's name; evidence A−, the ruling is applied to §7-2 rather than quoted about it).
///
/// The alias table survives a rename, and NOT because it is printed structure: a DigiXros alias is
/// an EFFECT-granted piece of card information whose scope is the DigiXros procedure, and Q2082
/// keeps effect-granted information across a rename where Q2081 washes `(Rule)` information away
/// (see the DigiXros alias ruling in `docs/rulings/identity-and-text.md`).
/// Being an effect does NOT put it behind a zone gate such as §3-4-7: DigiXros materials come from
/// the hand and the battle area, and official Q&A (Q3068/Q3089/Q3094/Q3105/Q3119) has the alias
/// filling a material slot from there. It is always on; only the PROCEDURE, not the zone, scopes
/// it.
fn xros_name_contains(card: &impl CardFacts, needle: &str) -> bool {
    card.name_contains(needle) || card.xros_alias_contains(needle)
}

/// the declared exact-name query plus the DigiXros-scoped aliases — the §2-3-1-2 read of a bare 「X」
/// slot, and the reason those aliases exist (a card the line does not name is placed because an
/// effect gave it that name for this procedure).
fn xros_name_is(card: &impl CardFacts, name: &str) -> bool {
    card.name_is(name) || card.xros_alias_is(name)
}

impl XrosMaterialSpec {
    #[cfg(test)]
    pub fn test_matches(&self, live: &crate::LiveCard<'_>) -> bool {
        self.matches(live)
    }

    /// A slot that constrains nothing and takes one card. Written like [`DigivolveReq::EMPTY`]:
    /// a slot lists only what its printed line says, so the line and the literal read alike.
    /// `max: 1` because 「…1枚」 is what a slot says unless it says a number.
    pub const EMPTY: XrosMaterialSpec = XrosMaterialSpec {
        card_type: None,
        colors: &[],
        name: NameRequirement::Any,
        traits: &[],
        any_traits: &[],
        trait_fragments: &[],
        level: None,
        max: 1,
        prints_save: false,
        is: None,
        heading: None,
    };

    /// Whether a material card satisfies this slot's name/trait/level/＜Save＞ criteria.
    ///
    /// ONE carrier: the material as it stands right now. A hand / trash / under-Tamer
    /// material has no instance behind it, so its print IS its current information; a BATTLE-area
    /// material answers off the board — its colours (EX4-020/021's "Blue [Greymon]", Q1728) and its
    /// NAME (Q7, ruling 2026-08-25, Q2080) alike. Trait / level / ＜Save＞ come out the same either
    /// way today, and route through the carrier so a future effect wires in at one place.
    pub(in crate::internals) fn matches(&self, live: &crate::LiveCard<'_>) -> bool {
        self.card_type.is_none_or(|t| match t {
            CardType::Digimon => live.field().map_or_else(|| live.is_digimon_card(), |field| field.is_digimon()),
            CardType::Tamer => live.field().map_or_else(|| live.is_tamer_card(), |field| field.is_tamer()),
            CardType::Option => live.is_option_card(),
            CardType::DigiEgg => live.is_digi_egg_card(),
        }) && (self.colors.is_empty() || self.colors.iter().any(|c| live.has_color(*c)))
            && match self.name {
                NameRequirement::Any => true,
                NameRequirement::Exact(names) => names.iter().any(|name| xros_name_is(live, name)),
                NameRequirement::Contains(names) => names.iter().any(|name| xros_name_contains(live, name)),
            }
            && self.traits.iter().all(|t| live.has_trait(t))
            // G7: an `any_traits` OR-set (「クロスハート」 OR 「ブルーフレア」) — empty = no
            // constraint; non-empty requires the card to carry AT LEAST ONE of the listed traits,
            // compared whole. A substring read here would let 「獣型」 accept 魔獣型.
            && (self.any_traits.is_empty() || self.any_traits.iter().any(|t| live.has_trait(t)))
            // 「特徴に「竜」を含む」 (Q3370/Q3377): a trait-FAMILY test — 竜人型, 岩竜型, 恐竜型 …
            // all count (EX3-014 Dorbickmon).
            && (self.trait_fragments.is_empty()
                || self
                    .trait_fragments
                    .iter()
                    .any(|f| live.has_trait_containing(f)))
            && self.level.is_none_or(|lv| live.is_level(lv))
            // N1 §4-23: a `prints_save` slot accepts only a card whose printed text prints ＜Save＞.
            && (!self.prints_save || live.prints_save())
            // NEW: the free-form predicate slot (OR-shapes / level maxima / text preds).
            && self.is.is_none_or(|pred| pred(live))
    }
}

/// B3 §8-2: one `[DNA Digivolution]` requirement — two source specs (left side stacks on
/// top, §8-2-2-2) and the cost.
pub struct DnaReq {
    pub left: DnaSourceSpec,
    pub right: DnaSourceSpec,
    pub cost: i32,
}

/// One DNA source slot: the color + level a source battle-area Digimon must satisfy.
pub struct DnaSourceSpec {
    pub color: Option<Color>,
    pub level: Option<u8>,
}

/// One DNA source slot's name or printed-text requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnaCardReq {
    /// §2-3-1-2 brackets-only "`[X]`": the source must BE named X ([`name_is`], alias-aware —
    /// an ACE qualifies through `also_named`, §2-3-1-4).
    Is(&'static str),
    /// §2-3-1-3 "w/`[X]` in its name": the source's name must CONTAIN X ([`name_contains`]).
    Contains(&'static str),
    /// Q4405: the source has the specified token in its printed text.
    InText(TextToken),
}

impl DnaCardReq {
    /// Whether the source satisfies the printed criterion.
    pub(in crate::internals) fn matches(&self, def: &impl CardFacts) -> bool {
        match *self {
            DnaCardReq::Is(n) => def.name_is(n),
            DnaCardReq::Contains(n) => def.name_contains(n),
            DnaCardReq::InText(n) => crate::card_text::has_in_text(n, def),
        }
    }
}

/// A battle-area Digimon's additional identity for a specific DNA destination.
/// Q4314/Q4359: this continuous effect does not apply to material cards in hand or trash.
/// The printed turn and destination-origin restrictions are checked by the shared DNA matcher.
pub struct DnaTreatAs {
    /// Exact destination name, including its explicitly declared aliases (§2-3-1-2).
    pub target_name: &'static str,
    pub turn: TurnScope,
    /// `None` allows every destination origin; EX3-020/041 specify a card in hand.
    pub target_origin: Option<DigivolveOrigin>,
    /// An additional material name, if the effect actually grants one.
    pub as_name: Option<&'static str>,
    pub as_level: u8,
}

/// N3 (BT20-037) §16-29: one ＜Partition (cards)＞ specified-card slot — a colour-OR-set
/// plus a level. An under-card matches iff its printed colours include AT LEAST ONE of `colors`
/// (so "Green/Black" is `&[Green, Black]`; N4 : an EMPTY set = any colour, for the
/// name-only specs) AND its level equals `level` (when set) AND its name is `name` (when set,
/// alias-aware). NOT reused from [`XrosMaterialSpec`] (which has no colour field) or
/// [`DnaSourceSpec`] (single colour, can't express "Green/Black") — this is the minimal honest
/// representation of "colour-set Lv.N" / "[Name]".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PartitionSpec {
    pub colors: &'static [Color],
    pub level: Option<u8>,
    /// N4 (BT23-102 ＜Partition ([Angewomon] & [LadyDevimon])＞): optional NAME criterion —
    /// matched alias-aware via [`name_is`] (an `also_named` "also treated as [X]" card qualifies,
    /// §A7). `None` = any name (every pre-N4 colour/level spec).
    pub name: Option<&'static str>,
}

impl PartitionSpec {
    /// Whether a digivolution under-card's printed [`CardDef`] satisfies this slot's colour-OR-set,
    /// level, and name. Reads PRINTED colours (the specified card's identity), like a §8-2 DNA
    /// source spec; the name check is alias-aware (`name_is`).
    pub fn matches(&self, def: &CardDef) -> bool {
        (self.colors.is_empty() || self.colors.iter().any(|c| def.colors.contains(c)))
            && self.level.is_none_or(|lv| def.level.raw() == Some(lv))
            && self.name.is_none_or(|n| name_is(def, n))
    }
}

/// N1 (BT22-015/021/024/027/028) §16-36 ＜Decode (spec)＞: one specified-card slot the
/// keyword may play from the leaving Digimon's digivolution cards. A colour-OR-set + trait-OR-set +
/// level matcher — the superset of [`PartitionSpec`] (which has colour + exact-level only), needed
/// because the real Decode cards gate on TRAITS (021 "[Aqua]/[Sea Animal] Lv.3") as often as colours
/// (015 "Red/Black Lv.3"), and one (028 Ariemon) gates "Lv.6 OR LOWER". An under-card matches iff its
/// printed colours include AT LEAST ONE of `colors` (empty = any colour), AND its [`base_traits`]
/// include AT LEAST ONE of `traits` (empty = any trait) AND one containing a `trait_fragments`
/// fragment (empty = any), AND its level satisfies `level`
/// (`level_or_lower`: `<=`; else `==`; `None` = any level). Reads the specified card's PRINTED identity
/// (like a §8-2 DNA source spec / [`PartitionSpec`]).
#[derive(Clone, Copy, Debug)]
pub struct DecodeSpec {
    pub colors: &'static [Color],
    pub traits: &'static [&'static str],
    /// ≪デコード《特徴「水棲」を含むLv.3》≫ — the under-card must have SOME trait containing ANY
    /// of these fragments (BT22-021 / EX11-018). Empty = no constraint.
    pub trait_fragments: &'static [&'static str],
    pub level: Option<u8>,
    /// `true` = `level` is a MAXIMUM (§ "Lv.N or lower", 028 Ariemon); `false` = exact level.
    pub level_or_lower: bool,
    /// M4 (BT24-014/023/027): a §2-3-1-2 BARE-BRACKET name slot — ＜Decode ([Aegiomon])＞
    /// matches an under-card whose name IS exactly that (alias-aware via [`name_is`], so an
    /// `also_named` card qualifies). `None` = any name (every BT22 colour/trait/level spec).
    pub name: Option<&'static str>,
    /// NEW-8 (EX12): a free-form predicate ANDed into [`Self::matches`] for spec shapes
    /// the fixed fields can't express — name-CONTAINS ("w/[Agumon]/[Greymon] in name", EX12-016/
    /// 017/032/035), text predicates ("w/[Gammamon] in text", EX12-014), trait SUBSTRING matches
    /// ("w/[Aqua]/[Sea Animal] in any trait", EX12-031/036). The closure receives the under-card's
    /// printed [`CardDef`] and expresses any OR internally. `None` = no extra constraint.
    pub is: Option<fn(LiveCard<'_>) -> bool>,
}

/// Hand-written (not derived) because of the NEW-8 `is` fn-pointer field: a derived compare
/// would trip `unpredictable_function_pointer_comparisons`. Equality on `DecodeSpec` only backs
/// [`Property`]'s derived `PartialEq` (keyword-modifier comparisons) — data fields compare
/// structurally, `is` by explicit fn address ([`std::ptr::fn_addr_eq`]; the same-`static`-spec
/// case that actually occurs always compares identical addresses).
impl PartialEq for DecodeSpec {
    fn eq(&self, other: &Self) -> bool {
        self.colors == other.colors
            && self.traits == other.traits
            && self.trait_fragments == other.trait_fragments
            && self.level == other.level
            && self.level_or_lower == other.level_or_lower
            && self.name == other.name
            && match (self.is, other.is) {
                (None, None) => true,
                (Some(a), Some(b)) => std::ptr::fn_addr_eq(a, b),
                _ => false,
            }
    }
}
impl Eq for DecodeSpec {}

impl DecodeSpec {
    /// The all-default spec (matches any under-card) — a card literal sets the criteria it has
    /// and spreads `..DecodeSpec::EMPTY`, so adding a criterion never churns every literal again.
    pub const EMPTY: DecodeSpec = DecodeSpec {
        colors: &[],
        traits: &[],
        trait_fragments: &[],
        level: None,
        level_or_lower: false,
        name: None,
        is: None,
    };

    /// Whether a digivolution under-card's printed [`CardDef`] satisfies this slot. Every PRESENT
    /// criterion (colour-set / trait-set / level / name / `is` predicate) must hold; within a set
    /// it is OR.
    pub fn matches(&self, def: &CardDef) -> bool {
        (self.colors.is_empty() || self.colors.iter().any(|c| def.colors.contains(c)))
            && (self.traits.is_empty() || base_traits(def).any(|t| self.traits.contains(&t)))
            && (self.trait_fragments.is_empty()
                || self
                    .trait_fragments
                    .iter()
                    .any(|f| def.has_base_trait_containing(f)))
            && self.level.is_none_or(|lv| {
                def.level.raw().is_some_and(|dl| {
                    if self.level_or_lower {
                        dl <= lv
                    } else {
                        dl == lv
                    }
                })
            })
            && self.name.is_none_or(|n| name_is(def, n))
            && self.is.is_none_or(|pred| pred(LiveCard::loose(def)))
    }
}

/// B3 §8-3: a `[Burst Digivolve]` requirement — return one named Tamer to hand, then
/// stack this card onto the specified source Digimon for `cost`.
pub struct BurstReq {
    pub return_tamer: &'static str,
    pub from_name: &'static str,
    pub cost: i32,
}

/// B3 §8-4: an `[App Fusion]` requirement — place a named link card (from a battle-area
/// Digimon) on top, then this card, for `cost`.
pub struct AppFusionReq {
    pub link_card: &'static str,
    pub from_name: &'static str,
    pub cost: i32,
}

/// §10-1 / §2-3-11-4: the target Digimon's Link condition, cost, and host allowance.
/// The reminder requires a current Digimon, including a treated Tamer (§15-12-1-4).
/// `Reader::link_req_for` checks that identity and every condition both at entry and
/// during §17-1-3-2-6/-7 revalidation; the Link card's own printed kind is unrestricted.
pub struct LinkReq {
    /// "Lv.X or higher" — the target's level must be `Some(l)` with `l >= min_level`.
    pub min_level: Option<u8>,
    /// Every listed trait must be among the target's current rule traits.
    pub traits: &'static [&'static str],
    /// §2-3-1-3 "w/[X] in its name" — name-contains (alias-aware), like [`DigivolveReq::name`].
    pub name: Option<&'static str>,
    /// §2-3-1-2 a BARE-bracket name — the card named exactly this (alias-aware), like
    /// [`DigivolveReq::name_exact`]. BT25-101 prints 〈リンク〉「ウルカヌスモン」, which a
    /// name-contains read would widen.
    pub name_exact: Option<&'static str>,
    /// Q5846 「「X」の記述がある」 — the token anywhere in the target's printed text, like
    /// [`DigivolveReq::in_text`], resolved by the closed [`crate::card_text::has_in_text`] table.
    pub in_text: Option<TextToken>,
    /// §10-1-3: the link cost, paid when linking (waived by "link … without paying the cost"
    /// effects — which never waive the condition above).
    pub cost: i32,
}

impl LinkReq {
    /// The all-default `[Link Condition]` — `..LinkReq::EMPTY` lets a card spell only the fields
    /// its printed condition constrains (mirrors [`DigivolveReq::EMPTY`]).
    pub const EMPTY: LinkReq = LinkReq {
        min_level: None,
        traits: &[],
        name: None,
        name_exact: None,
        in_text: None,
        cost: 0,
    };
}

/// §4-6 / §2-7: the **Option side** of a DUAL card. A DUAL card is a Digimon card
/// (`card_type == Digimon`, its on-field identity §4-6-3) that may ALSO be *used*
/// as an Option (§4-6-1).
///
/// **Which side is NOT decided by the card** — it is decided by the **player's
/// action from hand** (§4-6-2 "declare which side before use"):
/// * `Digivolve` ⇒ Digimon side ⇒ the engine uses [`CardDef`]'s stats (§4-6-2 leaves no `Play`
///   here: a DUAL card can't be played to the field — [`CardDef::cant_be_played_to_the_field`])
///   and scans [`CardDef::effects`] on the field.
/// * `Use` (as an Option) ⇒ Option side ⇒ the engine pays [`DualSide::use_cost`]
///   and runs [`DualSide::option_effect`] (the `[Main]`), then trashes it (§9-1).
///
/// On the field it is ALWAYS the Digimon (§4-6-3), so `option_effect` is **only**
/// reachable through the `Use` action — there is no ambiguity at scan time, and
/// no per-effect "side" tag is needed: the two sides are **two separate lists**.
pub struct DualSide {
    pub name: &'static str,
    pub colors: &'static [Color],
    pub use_cost: CardNumber<i32>,
    /// The Option-side `[Main]` (§9-1) — run only when the card is *used* as an
    /// Option, never scanned on the field. (A slice to allow conditional/multi-box
    /// Option text.)
    pub option_effect: &'static [Effect],
    // NOTE: `[Arts Digivolve]` (§4-20) is NOT a field here — it is a fixed printed
    // icon, declared in `CardDef::properties` as `Property::ArtsDigivolve`.
}

/// A printed-icon **rule** whose behaviour is **fixed and engine-defined**, shared
/// across every card that prints it: the §16 keywords + §4-19 `<Overflow>` + §4-20
/// `[Arts Digivolve]`. The card merely **declares which icons it has**; the engine
/// knows what each does (registering the right persistent / trigger / immediate
/// behaviour). This single list replaces the old scattered `keywords` / `overflow`
/// / `arts_digivolve` fields.
/// (Custom, per-card logic stays in [`CardDef::effects`] with a `run` fn —
/// `Property` is ONLY for the fixed, shared rules.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Property {
    /// §16-47: only the topmost specified source, excluding Succession itself.
    Succession {
        name: &'static crate::NameRef,
        level: Option<u8>,
    },
    // constant / persistent keywords (§16) — recomputed on read
    Blocker,             // §16-5
    SecurityAttack(i32), // §16-4 `<Security A. +N>`
    Rush,                // §16-15
    Reboot,              // §16-11
    Jamming,             // §16-9
    /// §16-16: this Digimon can attack while the opponent has 1+ memory (memory on the
    /// opponent's side) — the only thing that keeps the turn open in that window. A constant
    /// keyword read by the attack-timing gate (`Reader::can_attack` / `advance_turn_if_over`).
    Blitz,
    // immediate-type would-X keywords — engine expands to the fixed replacement
    Evade,   // §16-22 by suspending, prevent deletion
    Barrier, // §16-25 by trashing top security, prevent (battle)
    /// §16-19 ＜Armor Purge＞: when this Digimon would be deleted (any cause), by trashing its
    /// TOP card, prevent the deletion. An immediate-type would-be-deleted keyword like ＜Evade＞,
    /// expanded by `Sim::keyword_prevent_leave`; this is only the printed icon. ST17-06/13.
    ArmorPurge,
    /// §16-18 `<Decoy (X)>`: when another of your specified Digimon would be deleted by an
    /// opponent's effect, by deleting THIS Digimon, prevent that deletion. The §16-18 spec `(X)`
    /// can be a **colour** (`<Decoy (Red)(Black)>` = ST12-12 Sistermon Blanc) OR a **trait**
    /// (`<Decoy ([Puppet] trait)>` = ST19-02 Junkmon): a Digimon is protected iff its top card
    /// matches ANY listed `colors` OR ANY listed `traits`. `decoy_prevent_leave` reads both.
    Decoy {
        colors: &'static [Color],
        traits: &'static [&'static str],
    },
    /// §16-34 ＜Overclock (X)＞: a trigger-type keyword — at the end of your turn, by deleting 1 of
    /// your Tokens or 1 of your OTHER Digimon with the `trait_` trait, this Digimon attacks a player
    /// **without suspending** (e.g. ＜Overclock ([Puppet] Trait)＞). "By deleting" is optional; if
    /// executed, the attack is mandatory. Engine-fixed by `Sim::overclock_step` (the end-of-turn
    /// attack window) + the `suspend_on_declare=false` path on `Sim::attack`; this is only the
    /// printed icon (like ＜Vortex＞), no `Kw` mirror (ST19 never grants it). ST19-08/12.
    Overclock {
        trait_: &'static str,
    },
    // trigger-type keywords
    Piercing,    // §16-7
    Retaliation, // §16-13
    Raid,        // §16-23
    /// §16-24 ＜Alliance＞: when THIS Digimon attacks, by suspending 1 of your OTHER Digimon, add
    /// that Digimon's DP (snapshot at suspension, never re-modified) to the attacker and the
    /// attacker gains ＜Security A. +1＞ for the attack. A trigger-type keyword expanded by the
    /// `Sim::attack` "when attacking" step (like ＜Raid＞); this is only the printed/granted icon.
    /// Printed on ST17-09 Cherubimon, granted by ST17-03 Lopmon.
    Alliance,
    /// §16-26 ＜Blast Digivolve＞: a printed ICON declaring that this card (held in hand) may be
    /// digivolved into without paying the cost at counter timing. A0 (ST15-12 WarGreymon ACE). The
    /// behaviour lives in the `{Hand}[Counter]` effect + the hand-counter window in `Sim::attack`;
    /// this is the display/has-keyword icon (like `Property::Blocker`), not a continuous modifier.
    BlastDigivolve,
    /// §16-33 ＜Vortex＞: a trigger-type keyword — at the end of your turn this Digimon may attack
    /// an opponent's Digimon, AND it may attack the turn it was played (§7-1-2-1 summoning sickness
    /// is ignored for that end-of-turn attack). Engine-fixed by `Sim::vortex_step` (the end-of-turn
    /// attack window) + the `end_of_turn_keyword` flag on `Sim::attack`; this is only the printed
    /// icon (like ＜Raid＞), no `Kw` mirror (ST18 never grants it). ST18-08 Galemon / ST18-12 Zephagamon.
    Vortex,
    /// N1 (BT16-032/058/061/064) §16-30 ＜Collision＞: a DETECTION-ONLY printed icon — its
    /// force-block HALF is engine-fixed, NOT a `Kw` mirror (no BT16 card grants ＜Collision＞, like
    /// ＜Vortex＞). §16-30: "while this Digimon is attacking, all the opponent's Digimon gain ＜Blocker＞
    /// AND the opponent is forced to block whenever possible during block timing." The Blocker-grant
    /// half is authored ON THE CARD (a gated `Persistent` keyword grant); the FORCE-BLOCK half is the
    /// engine behaviour this icon declares: when the CURRENT attacker carries ＜Collision＞ and ≥1 legal
    /// blocker exists, the §12 block decision becomes mandatory (`min: 1`) — the defender still chooses
    /// WHICH blocker but can't decline (read in `Sim::run_attack`'s block step via
    /// `has_keyword(attacker, Property::Collision)`). "Whenever possible" = no legal blocker ⇒ no-op
    /// (the empty-options auto-decline). This is only the printed icon; the behaviour is engine-fixed.
    Collision,
    /// N1 (BT18-026 DaiPenmon) §16-35 ＜Iceclad＞: a DETECTION-ONLY printed icon — its
    /// battle-rule change is engine-fixed, NOT a `Kw` mirror (no BT18 card GRANTS ＜Iceclad＞, like
    /// ＜Vortex＞/＜Collision＞). §16-35: "while this Digimon battles (except vs a Security Digimon),
    /// compare the NUMBER OF DIGIVOLUTION CARDS instead of DP" — higher count wins, lower count loses,
    /// EQUAL counts = both lose (§14-2-1, the same double-lose rule). When the CURRENT §14
    /// Digimon-vs-Digimon battle has ＜Iceclad＞ on EITHER battler, `Sim::battle` decides win/lose by
    /// each side's `digivolution_card_count` (`stack.len() - 1`) instead of `battle_dp`; the
    /// ＜Retaliation＞ capture / deletions / `WonBattle` emit all key off WHO LOST and are unchanged.
    /// Does NOT apply vs a §13-1-8-3 Security Digimon (that is a separate `run_attack` arm, untouched).
    /// This is only the printed icon; the behaviour is engine-fixed.
    Iceclad,
    /// §16-38: at your turn end, may attack even an unsuspended opponent Digimon;
    /// delete this Digimon after that attack. Ordinary play-turn restrictions remain.
    Execute,
    /// §16-44: at your turn end, may attack under ordinary play-turn and target restrictions.
    Engage,
    /// N2 (BT20-080 Fenriloogamon) §16-32 ＜Scapegoat＞: an IMMEDIATE-type would-be-deleted
    /// keyword, DETECTION-ONLY printed icon (no `Kw` mirror). §16-32: "when this Digimon would be
    /// deleted OTHER THAN by one of YOUR effects, by deleting 1 of your OTHER Digimon, prevent that
    /// deletion" ("by deleting" optional; if executed, prevention mandatory). The INVERSE of ＜Decoy＞
    /// (§16-18): ＜Decoy＞ protects ANOTHER Digimon by sacrificing SELF; ＜Scapegoat＞ protects SELF by
    /// sacrificing ANOTHER. Engine-fixed in `Sim::keyword_prevent_leave` (the leaving card's own
    /// prevent poll); this is only the printed icon.
    Scapegoat,
    /// §16-46: trash a matching link card to prevent leaving other than by your effects.
    Detach {
        trait_: &'static crate::TraitRef,
    },
    /// NEW-2 (EX12-056 Cho-Hakkaimon / EX12-Paishu Token; granted by EX12-072) ＜Guard＞:
    /// an IMMEDIATE-type would-LEAVE keyword. "When any of your OTHER Digimon would leave the
    /// battle area BY YOUR OPPONENT'S EFFECTS, by deleting this Digimon, they don't leave."
    /// The leave-generalized sibling of ＜Decoy＞ (§16-18): fires on ANY leave kind (deletion /
    /// bounce / move-to-security), only when the cause is the protected side's OPPONENT's effect
    /// (`by_player == opponent`, never battle / rule-check), covers ALL the controller's other
    /// Digimon (no colour/trait spec), and its "they" is BATCH-wide — one ＜Guard＞ deletion
    /// shields every simultaneous leaver of the same frame (the D4 `LeaveShield` discipline).
    /// Engine-fixed by `Sim::guard_prevent_leave`, polled at the tail of
    /// `try_prevent_general_leave` (so deletions AND direct bounce/move ops each poll it exactly
    /// once). HAS a `Kw::Guard` mirror — EX12-072 grants it board-wide from face-up security.
    Guard,
    /// N3 (BT20-037 Chaosmon: Valdur Arm) §16-29 ＜Partition (cards)＞: an IMMEDIATE-type
    /// would-leave keyword carrying its own per-spec list (`specs`). §16-29: "when a Digimon with
    /// this effect and 1 of each specified card in its digivolution cards would be REMOVED from the
    /// battle area OTHER THAN by one of your effects or a battle, you may play 1 of EACH specified
    /// card from the digivolution cards WITHOUT paying their costs" (optional, all-or-nothing —
    /// must play ALL specified). Engine-fixed by `Sim::partition_reaction`, polled in the any-leave
    /// self window (`Sim::poll_would_leave_observers`, which carries the leave's `by_player`/`battle`
    /// so the §16-29 cause carve-out is exact). Each [`PartitionSpec`] is a colour-OR-set + level
    /// matcher (e.g. ＜Partition (Yellow Lv.6 & Green/Black Lv.6)＞). The behaviour reads these specs;
    /// the icon also makes "a Digimon with ＜Partition＞" detectable.
    Partition {
        specs: &'static [PartitionSpec],
    },
    /// §16-27 ＜Fortitude＞: a trigger-type keyword — when a Digimon that HAS digivolution cards and
    /// carries this icon is deleted (any cause), MANDATORILY play this card from the trash without
    /// paying the cost. Engine-fixed at the tail of `Sim::delete`; this is only the printed icon.
    /// ST18-02 Biyomon / ST18-13 Eaglemon.
    Fortitude,
    /// M3 (BT4) §16-14 ＜Digi-Burst x＞: a DETECTION-ONLY printed icon — it confers NO
    /// fixed engine behaviour (each ＜Digi-Burst＞ card composes its own `[Main]`/`[When
    /// Digivolving]` body from a `digivolution_card_count >= x` gate + an
    /// [`crate::Op::TrashChosenDigivolution`] cost, the ST4-13 pattern — : the ＜Digi-Burst＞
    /// reminder text is a 「選んで」 printing, so the cost is the PLAYER-CHOSEN trash op, never the
    /// positional one). The icon exists ONLY so
    /// that "a Digimon with ＜Digi-Burst＞" is detectable: via `has_keyword` for a persistent (BT4-004
    /// Budmon "[Your Turn] while this Digimon has ＜Digi-Burst＞ …") AND directly on a bare
    /// `&CardDef` for reveal-add / digivolve-window predicates (BT4-051/095/107). It NEVER grants any
    /// behaviour: `has_keyword` / a property read on it just reports presence. The `x` is the burst
    /// count for display; the behaviour-bearing gate lives in each card's `run`.
    DigiBurst(u8),
    /// M4 (BT5) §16-10 ＜Digisorption -N＞: a DETECTION-ONLY printed icon — it confers NO
    /// fixed engine behaviour (the cost-reduction itself is modelled by a `When::WouldDigivolve`
    /// immediate printed on the same card, the BT2-045 pattern — see `common::digisorption`). Exactly
    /// like [`Property::DigiBurst`], the icon exists ONLY so that "a Digimon card with ＜Digisorption＞"
    /// is DETECTABLE for reveal-add predicates (BT5-049 Kiwimon "add all Digimon with ＜Digisorption＞";
    /// BT5-100 Royal Nuts). Queried via [`has_digisorption`] on a bare `&CardDef`. The `N` is the
    /// printed reduction for display; the behaviour-bearing window lives in the card's `WouldDigivolve`
    /// effect. NOT carried by name-gated reducers (BT3-031/111, BT2-088) or game-window Options
    /// (BT3-103) — those reduce a cost but print no ＜Digisorption＞ keyword.
    Digisorption(i32),
    // §4-19 / §4-20 special rules (NOT §16 keywords, but same "fixed icon" shape)
    Overflow(u8),  // §4-19 ACE memory loss on leave
    ArtsDigivolve, // §4-20 DUAL: overwrite the Option-trash with a free digivolve-into
    /// M2 (BT10-009/013/024/111) §16-21 ＜Material Save N＞: a printed icon — when this
    /// DigiXros Digimon would be deleted, by placing up to N of its OWN digivolution cards that
    /// MATCH this card's `digixros` [`XrosMaterialSpec`]s under 1 of your Tamers, those cards are
    /// saved (then the deletion proceeds, trashing whatever remains, §4-4-2). A fixed shared
    /// behaviour driven by the [`crate::cards::common::material_save`] helper inside a
    /// `When::WouldBeDeletedSelf` self-trigger — this is only the printed icon (like ＜Overflow＞).
    /// `N` is the save cap. (DarkKnightmon BT10-066 uses the same non-preventing window with CUSTOM
    /// ops, so it prints no ＜Material Save＞ and writes its own `WouldBeDeletedSelf` body.)
    MaterialSave(u8),
    /// M8 (BT11-086 Mervamon): "when you would play this card, you may also place cards
    /// from your trash in digivolution cards for a DigiXros." A printed permission on the DigiXros
    /// card itself: when present, the player-initiated [`crate::decision::Action::DigiXros`] of THIS
    /// card may draw materials from the controller's TRASH ([`crate::sim::XrosMaterial::Trash`]) in
    /// addition to hand/battle/under-Tamer — read in `Sim::digixros_core` where `trash_allowed` is
    /// decided. Widens material SOURCES only; every other §7-2 DigiXros rule (fit / cost / placement)
    /// is unchanged, and a card WITHOUT this property still hard-rejects a trash material on the
    /// action path.
    TrashDigiXrosMaterials,
    /// §16-40: each effective copy adds its value to the host's default Link capacity of 1.
    /// Printed top keywords and inherited/granted copies use the shared keyword reader.
    LinkPlus(u8),
    /// N8 (BT21-025 Lamiamon / BT21-029 Medusamon) ＜Progress＞: a DETECTION-ONLY printed icon
    /// — "while attacking, your opponent's effects don't affect this Digimon." Engine-fixed at the single
    /// opponent-effect immunity choke `Sim::immune_to_current_effect`: when the card whose attack is
    /// CURRENTLY resolving (`game.current_attack.attacker == iid`, the §11 attack window already tracked
    /// for ＜Raid＞/＜Collision＞/block) carries ＜Progress＞, it is immune to opponent-source effects exactly
    /// like a time-boxed `Immunity::OpponentAllEffects` — but scoped PRECISELY to its own attack (not the
    /// whole turn). No `Kw` mirror (no BT21 card GRANTS it, like ＜Vortex＞/＜Collision＞). This is only the
    /// printed icon; the behaviour is engine-fixed.
    Progress,
    /// N1 (BT22-015/021/024/027/028) §16-36 ＜Decode (spec)＞: an IMMEDIATE-type would-leave
    /// keyword carrying its own [`DecodeSpec`]. §16-36: "when this Digimon would LEAVE the battle area
    /// OTHER THAN by a battle, you may play 1 specified Digimon card from its digivolution cards WITHOUT
    /// paying the cost" (optional; NON-preventing — the host still leaves, the unplayed cards leave with
    /// it). Engine-fixed by `Sim::decode_reaction`, polled in the any-leave self window
    /// (`Sim::poll_would_leave_observers`, which carries `battle` so the §16-36 "other than by a battle"
    /// carve-out is exact — note there is NO "by your own effect" exclusion, unlike ＜Partition＞). A card
    /// may carry ＜Decode＞ MORE THAN ONCE (015 Omnimon: Red/Black Lv.3 + Blue/Yellow Lv.3, Q4870 — each
    /// plays ONE card INDEPENDENTLY, not a combo of two from one), so the reaction polls EACH `Decode`
    /// property in order. DETECTION-ONLY printed icon (no `Kw` mirror — never granted, like ＜Vortex＞).
    Decode {
        spec: &'static DecodeSpec,
    },
    /// N2 (BT22-061 Vademon) §16-37 ＜Fragment «n»＞: an IMMEDIATE-type would-be-deleted
    /// keyword. §16-37: "when this Digimon would be DELETED, by choosing and trashing the specified
    /// number (`count`) of its digivolution cards, it isn't deleted" (the trashing is OPTIONAL; if
    /// executed, the prevention is MANDATORY). Engine-fixed in `Sim::keyword_prevent_leave` (the
    /// leaving card's own self-cost prevent poll, alongside ＜Evade＞/＜Armor Purge＞/＜Scapegoat＞) via the
    /// existing choose-and-trash-digivolution ops. Unpayable (fewer than `count` digivolution cards) ⇒
    /// not offered. DETECTION-ONLY printed icon (no `Kw` mirror — never granted).
    Fragment {
        count: u8,
    },
    /// A1 (BT25-034 Angemon) ≪天昇≫ ＜Ascension＞: a TRIGGER-type keyword — "when this
    /// Digimon is deleted, you may place this card as the top security card" (face DOWN, §3-1-3-5;
    /// the card is already in the trash when the reaction resolves, like ＜Fortitude＞).
    /// round 2: queues as a `PendingKind::Ascension` pending INTO the deletion's §15-4-3 batch
    /// (Q6815 — the player orders it against the card's other pending effects); the body is
    /// `Sim::ascension_reaction` (the ＜Fortitude＞ sibling — the presence is captured via the
    /// single `has_keyword` WHILE THE INSTANCE IS LIVE, so a GRANTED ＜Ascension＞ works too: it
    /// HAS a [`crate::Kw::Ascension`] mirror, unlike the printed-only icons). Optional ("you
    /// may" — its yes/no IS the activation gate); declining leaves the card in the trash. The
    /// move reuses [`crate::Op::ToSecurityFromTrash`]`{ top: true, face_up: false }` so the
    /// §3-1-3 add fact + the M2 `CardAddedToSecurity` trigger fire from the one op choke.
    Ascension,
    // … the remaining §16 keywords
}

/// The authored engine requirement whose localized description is being supplied.
/// This is display metadata, never a matcher or an index into database text arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DigivolveLabel {
    Printed(usize),
    Spirit(usize, Option<usize>),
    Granted(usize),
    Conditional(usize),
}

/// A card = **stats + effects**, all inline. The single source of truth — the
/// engine never consults a DB for this. (`CardDef` is static handler data, never
/// serialized, so it may hold `&'static` everywhere and `fn` pointers.)
pub struct CardDef {
    pub number: &'static str,
    pub name: &'static str,
    pub card_type: CardType,
    pub colors: &'static [Color],
    /// §2-6 printed attribute (Vaccine/Virus/Data/Free). `Unknown` for Options/Tamers or
    /// cards whose attribute is irrelevant. Referenced by effects that filter on it (ST9-02).
    pub attribute: Attribute,
    /// M1 (BT4) §2 printed Form (形態). `Unknown` for Options/Tamers / not-yet-backfilled
    /// cards (the `CardDef::EMPTY` default). BT4 cards declare it; queried by [`Filter::form`] /
    /// [`CardFilter::form`] and the [`CardTraits::has_trait`] predicate. Distinct from `level` (＜Hybrid＞ spans
    /// Lv.3–6).
    pub form: Form,
    pub level: CardNumber<u8>,
    pub dp: CardNumber<i32>,
    pub play_cost: CardNumber<i32>,
    /// Multi-line conditional digivolve cost (§8-1-2-1) — see [`DigivolveReq`].
    pub digivolve: &'static [DigivolveReq],
    /// Localized requirement descriptions, excluding the dynamically priced cost. Granted
    /// descriptions live on the granting card; all other kinds live on the incoming card.
    pub digivolve_labels: &'static [(DigivolveLabel, PromptText)],
    pub traits: &'static [TypeTrait],
    /// A7 rule-trait grant: `(Rule) Trait`s the card is treated as having on top of
    /// `traits` (§: "has [X] type"). Empty for almost every card.
    pub rule_traits: &'static [&'static str],
    /// A7 name-alias: extra names this card is "also treated as" — §2-3-4-3 `(Rule) Name:
    /// Also treated as [X]` and the §2-3-1-4 ACE suffix. Counts for BOTH exact-name reads
    /// (`name_is`) and contains reads (`name_contains`). Empty for almost every card.
    pub also_named: &'static [&'static str],
    /// §2-3-4-4 `(Rule) Name: Also treated as having [X]` (/"Treated as including [X]"):
    /// the card counts as having [X] IN ITS NAME — `name_contains` only, never `name_is`
    /// (Q1848: "does not allow this card to be chosen for text that specifies cards with
    /// the name [X]"). Empty for almost every card.
    pub also_having: &'static [&'static str],
    /// §2-3-4 "While this card is revealed from the deck, it is also treated as level N"
    /// (BT17-068 Mephistomon, Q2826). ADDITIVE and SCOPED: the card keeps its printed level and
    /// gains this one ON TOP, and only while a reveal is looking at it — so a Lv.5 printed card
    /// with `Some(6)` answers yes to BOTH "is it level 5" and "is it level 6" inside a reveal,
    /// and to neither anywhere else. Readable ONLY through [`crate::RevealedCard`]; a static
    /// field like [`also_named`] would leak onto the field, hand and trash, where the clause
    /// does not apply. `None` on almost every card.
    pub revealed_also_level: Option<u8>,
    /// §2-3-4-3's reveal-scoped sibling: "While this card is revealed from the deck, its name is
    /// also treated as [X]" (BT15-060 Omekamon, Q2543). Same additivity and same scope as
    /// [`revealed_also_level`] — deliberately NOT [`also_named`], which would make an opponent's
    /// "delete 1 [Omnimon]" hit it on the field. Empty on almost every card.
    pub revealed_also_named: &'static [&'static str],
    /// The DigiXros-scoped sibling of [`also_named`]: "When you would DigiXros, the name of this
    /// card/Digimon is also treated as [X]" (BT11-015 OmniShoutmon, BT19-035 ShootingStarmon,
    /// BT21-027 Shoutmon DX; Q3089 confirms such a card fills another card's [X] material slot).
    /// Read ONLY by [`XrosMaterialSpec::matches`], through [`CardFacts::answer_xros_alias`] —
    /// deliberately NOT [`also_named`], which is the
    /// UNSCOPED §2-3-4-3 alias and would leak the name into every other reference: BT11-015's own
    /// "[Digivolve] 4 from [Shoutmon]" line, BT9-013's "0 from [OmniShoutmon]", BT19-031's "place 1
    /// [Starmons] from your trash", BT5-019's per-[OmniShoutmon] count. The unscoped printings —
    /// "The name of this card/Digimon is also treated as [X]", BT11-009/BT11-018/BT15-012 — keep
    /// using [`also_named`].
    ///
    /// The difference between the two fields is what OFFICIAL calls each one, not how the faces
    /// look: [`also_named`] is `(Rule)` card information (no scope, and a rename washes it away
    /// with the printed name — Q2081), while this field is EFFECT-granted card information whose
    /// scope is the DigiXros procedure and which a rename therefore does NOT remove (Q2082). The
    /// current official JP card pages file all 8 of these under `[効果]` while sister cards covered
    /// by the 2026-04-17 conversion have already moved to `〈ルール〉`, and Bandai's own BT19
    /// product page calls it 「効果」. Applying Q2082 here is inference; see
    /// `docs/rulings/identity-and-text.md`. Being an effect does not add a zone gate (§3-4-7 and
    /// friends): see [`xros_name_contains`]. Empty on almost every card.
    pub xros_also_named: &'static [&'static str],
    /// A7 §4-21: a token. A token leaves the game (not the trash) when it leaves the
    /// field, and can't be a deck/digivolution/link card.
    pub token: bool,
    /// §4-23 "card with ＜Save＞ in its text": `true` iff this card's OWN printed text shows the
    /// §16-20 ＜Save＞ icon ANYWHERE — a requirement line (「≪セーブ≫の記述があるLv.4から3」), a
    /// condition sentence (「このデジモンに≪セーブ≫の記述があるとき」), an effect (「その後、≪セーブ≫。」),
    /// or the card's own inherited box. §4-23-3: the effect does NOT have to be usable, so a card
    /// that only names the icon on a requirement line still has it in its text. A static
    /// printed-text FACT (like [`token`] / [`security_effects_on_effect_trash`]), derived from the
    /// corpus rather than argued per card — `cards::guard::prints_save_is_what_the_face_prints`
    /// holds the field to the printed face.
    ///
    /// Printed exclusions: §4-23-5, the parenthetical annotation a keyword carries (「≪X≫（…）」) is
    /// not the card's text; §4-23-4, ＜Material Save N＞ is a DIFFERENT icon. Runtime exclusions:
    /// §4-23-2, a GAINED ＜Save＞ is not text the card has, and a buried digivolution card's ＜Save＞
    /// is that card's, not the Digimon's (ask a bound Save text query for the Digimon).
    ///
    /// TEXT ONLY: this flag never grants the ＜Save＞ ability. A card that can ＜Save＞ registers its
    /// own `[On Deletion]` effect; nothing in the engine turns this boolean into one.
    /// Read via [`prints_save`] from any zone.
    pub prints_save: bool,
    /// B3 §7-2 `[DigiXros]` requirement lines (one per `Action::DigiXros`); empty if not a
    /// DigiXros card.
    pub digixros: &'static [XrosReq],
    /// This card's conditional permission to use trash materials, read at preparation.
    pub xros_trash_condition: Option<fn(&PersistentCtx) -> bool>,
    /// M1 §7-3 `[Special Play Condition] Assembly -N` requirement; `None` on every
    /// non-Assembly card (BT24-062 / 081 are the only setters). Drives `Action::Assembly`.
    pub assembly: Option<AssemblyReq>,
    pub assembly_treat_as: &'static [AssemblyTreatAs],
    /// B3 §8-2 `[DNA Digivolution]` requirement lines.
    pub dna: &'static [DnaReq],
    /// The two exact material names printed by Blast DNA, independent of ordinary DNA lines.
    pub blast_dna: Option<[&'static str; 2]>,
    /// N7 (BT20-025/042) §8-2: this card's SCOPED DNA-material "treated-as" declarations —
    /// "also treated as Lv.X [Name] for [Target]'s DNA digivolution" (see [`DnaTreatAs`]). Empty on
    /// almost every card; set only on a material whose level/name is widened for one DNA result.
    pub dna_treat_as: &'static [DnaTreatAs],
    /// Optional name or printed-text criteria, index-aligned with `dna`.
    /// Each pair follows its source slots when the §8-2-2 order is swapped.
    /// A missing entry or `None` side adds no criterion beyond color and level.
    pub dna_card_reqs: &'static [[Option<DnaCardReq>; 2]],
    /// B3 §8-3 `[Burst Digivolve]` requirement (a DUAL/Digimon with the icon).
    pub burst: Option<BurstReq>,
    /// B3 §8-4 `[App Fusion]` requirement lines.
    pub app_fusion: &'static [AppFusionReq],
    /// B3 §10-1 `[Link]` requirement (the card linked FROM this source).
    pub link: Option<LinkReq>,
    /// L1-2 §2-3-11-4 / §4-3-4: this card's printed `[Link DP]` — added to the DP of the
    /// Digimon it is linked to. Folded into the single `effective_dp` by the link scan in
    /// `collect_modifiers_at`. `0` for cards with no `[Link]` lower text.
    pub link_dp: i32,
    /// Printed-icon rules with fixed engine-defined behaviour (§16 keywords +
    /// `<Overflow>` + `[Arts Digivolve]`) — see [`Property`]. Replaces the old
    /// `keywords`/`overflow`/`arts_digivolve` fields.
    pub properties: &'static [Property],
    /// `Some` iff this is a **DUAL** card (§4-6) — a Digimon usable as an Option.
    /// The Option side's `[Main]` lives in [`DualSide::option_effect`], NOT in
    /// `effects` below — so which side runs is decided purely by the player's
    /// action (Play/Digivolve vs Use), with no per-effect side tag.
    pub dual: Option<DualSide>,
    /// The card's **Digimon-side** non-persistent behaviour — trigger-type
    /// (§15-8-3), activation-type (§15-8-4), immediate-type (§15-8-5), AND zone
    /// effects, one flat list. (Replaces triggers()/on()/zone_triggers()/
    /// replacement_decls()/granted_bodies().) Each effect's [`When::category`]
    /// tells the engine how to fire it. For a DUAL card these are scanned only
    /// while it is a Digimon (on the field); its Option side is `dual.option_effect`.
    pub effects: &'static [Effect],
    pub effect_texts: &'static [EffectText],
    /// Registrations whose effect text includes this actor executing Blitz.
    pub blitz_effects: &'static [usize],
    /// Continuously-applied (§15-8-2) modifiers — kept apart because they are
    /// *recomputed on read*, not fired by an event.
    pub persistent: &'static [Persistent],
    /// Battle-only conditional DP (§14): extra DP this card contributes to ITS Digimon
    /// *while that Digimon is in a battle*, optionally conditioned on the opponent (e.g.
    /// "+1000 DP when battling a Digimon with no digivolution cards"). Evaluated ONLY in
    /// the §14 / §13-1-8-3 DP comparison — never folded into the general `effective_dp`
    /// used by filters / §17 — so a battle-conditional bonus can't leak into non-battle
    /// reads. Empty for almost every card.
    pub battle_mods: &'static [BattleMod],
    /// Continuous DP this card grants to its controller's **Security Digimon** (§13-1-7 /
    /// §15-1-8) while it sits in `active_at` — e.g. a Tamer's "[Opponent's Turn] all of
    /// your Security Digimon get +2000 DP". Recomputed on read inside the single
    /// `Sim::security_dp_bonus` (a §13-1-8-3 Security-Digimon battle), NOT folded into
    /// `effective_dp` (Security Digimon have no field instance). Distinct from the
    /// one-shot `Op::ModifySecurityDp`. Empty for almost every card. See [`SecurityMod`].
    pub security_mods: &'static [SecurityMod],
    /// O1: extra digivolution lines this card **grants while it sits in `active_at`** — a
    /// "this Digimon can digivolve into [X] in your hand for cost N, ignoring its
    /// digivolution requirements" ability that adds a path ON TOP of the printed
    /// [`CardDef::digivolve`] lines. The grant lives on the *source* Digimon (the one being
    /// digivolved); `Reader::digivolve_costs` scans the target's top card for these. Empty for
    /// almost every card. See [`DigivolveGrant`] (e.g. ST7-03 Guilmon → Gallantmon).
    pub digivolve_grants: &'static [DigivolveGrant],
    /// A: conditional reduction of THIS card's own play cost when it would be played from
    /// hand (§7-1-3). Each `PlayCostMod` whose `condition` reads true subtracts `delta` from
    /// the play cost (floored at 0). Only applies to `Action::PlayFromHand` — not digivolve /
    /// DNA / use-option. Empty for almost every card. See [`PlayCostMod`] (ST9-04/09).
    pub play_cost_mods: &'static [PlayCostMod],
    /// Conditional digivolve-cost reductions this card grants **while it is the source's top
    /// card** — "[Your Turn] when this Digimon would digivolve into [predicate], reduce the
    /// digivolve cost by N". Applied inside `Reader::digivolve_costs` (the single cost source), so
    /// `can_digivolve` / `legal_actions` / the actual digivolve all see the discount. Empty for
    /// almost every card. See [`DigivolveCostMod`] (ST10-04 Gatomon).
    pub digivolve_cost_mods: &'static [DigivolveCostMod],
    /// M3 (EX3-016 SnowAgumon / EX3-019 Paledramon): an INHERITED-only passive that
    /// SURCHARGES the opponent's digivolve cost — "[Opponent's Turn] when an opponent's Digimon with
    /// no digivolution cards would digivolve, increase the digivolution cost by `N`". Counted ONLY
    /// while this card sits as a digivolution card (an inherited-box source) — `Reader::digivolve_line_costs`
    /// (and the DNA path) sum this over the DIGIVOLVER's OPPONENT's under-cards when the digivolving
    /// source has no digivolution cards and it is the digivolver's turn (Q3379: each source instance
    /// stacks +N; Q3380: a DNA digivolve is ONE digivolution, so +N once). The opponent-facing POSITIVE
    /// delta is orthogonal to the self-scoped REDUCTION `digivolve_cost_mods`, so it is a separate
    /// field (ISP), not an overload. `0` (default) on almost every card.
    pub opponent_digivolve_surcharge: u8,
    /// The third declarative family: continuous GAME-RULE rewrites this card carries while
    /// it is a live source (an active battle-area TOP card whose `turn` window is open) —
    /// see [`RuleEffect`] / [`RuleLock`]. Scanned only by the single
    /// [`crate::sim::Reader::rule_lock_active`] board-read; distinct from `persistent` (whose
    /// modifiers land on instances) and `effects` (fired by events). Empty for almost
    /// every card (ST12-03 / ST13-08 / ST20-07 / ST21-02).
    pub rules: &'static [RuleEffect],
    /// Q5435: effect-trash queues this card's Security effects with ordinary pending triggers.
    /// A security check activates them through its own flow instead.
    pub security_effects_on_effect_trash: bool,
    /// A6: an optional conditional waiver of this Option card's §4-22/§9-1-1 colour requirement —
    /// "While <board condition>, you may use this card without meeting its colour requirements".
    /// When `Some`, `Reader::use_option_plan` lets the Option be used if the predicate reads true even
    /// when no field card matches its colours. The card is in hand (no field instance) so the
    /// [`PersistentCtx`]'s `self_iid` is the `Iid::MAX` sentinel — the predicate asks about the
    /// controller's board. `None` for almost every card (ST12-16).
    pub color_waiver: Option<fn(&PersistentCtx) -> bool>,
    /// §16-42: the specified card; the engine owns its area and Digimon/Tamer eligibility.
    pub use_requirement: Option<fn(&FieldCard<'_>) -> bool>,
    /// N6 (BT2-111 Beelzemon): conditional self-printed alternate digivolve lines —
    /// "while <board condition>, your [X] can digivolve into THIS card for cost N, ignoring its
    /// requirements". Scanned on the IN-HAND target card in `Reader::digivolve_costs`. Empty for
    /// almost every card. See [`ConditionalDigivolveFrom`].
    pub conditional_digivolve_from: &'static [ConditionalDigivolveFrom],
    /// Independent routes from a Tamer, including printed requirements and effects that treat
    /// the source as a Digimon (Q2913/Q2260). Every route retains its own identity gate, method,
    /// and payment. A named route can coexist with ordinary colour routes at different costs.
    pub digivolve_onto_tamer: &'static [SpiritEvolution],
    /// Override printed digivolution line costs when evolving from hand (Q1568).
    pub dynamic_digivolve_cost: Option<fn(&PersistentCtx) -> i32>,
    /// The card's current use cost; payment reductions do not change this value.
    pub option_cost: Option<OptionCost>,
    /// Replace the amount payable when using this card from hand (Q1501).
    pub option_payment_cost: Option<fn(&PersistentCtx) -> i32>,
    /// M15 (BT24-101 Jupitermon): a PER-LINE dynamic digivolve cost — one printed line's
    /// cost is computed from the board ("Lv.5 w/[Aegiochusmon] in name: Cost 1 **for each of your
    /// security cards**", Q5714: 0 security ⇒ cost 0) while the OTHER lines keep their flat costs
    /// (which is why the whole-card [`CardDef::dynamic_digivolve_cost`] override is the wrong shape here).
    /// Consumed in `Reader::digivolve_line_costs`' printed-line map: for each PASSING line, a
    /// `Some(c)` return replaces that line's base cost (§8-1-2-1 — the line's REQUIREMENT still
    /// gates above; reductions still stack after, Q1568); `None` keeps `req.cost`. The `ctx`'s
    /// `self_iid` is the digivolve TARGET. Don't set both this and `dynamic_digivolve_cost` on one card.
    /// NOT consulted by the name-keyed effect-digivolve helpers (`digivolve_line_cost` — blast /
    /// M3): no card drives those into a dynamic-line card today. `None` on almost every card.
    pub dynamic_line_cost: Option<fn(&DigivolveReq, &PersistentCtx) -> Option<i32>>,
    /// A source-side continuous effect limiting evolution destinations during its printed turn
    /// window. All evolution routes consult `Reader::digivolve_destination_allowed`.
    pub digivolve_into: Option<DigivolveIntoRestriction>,
    /// M11 (BT10-042 Venusmon): "[Opponent's Turn] all of your opponent's Digimon with
    /// ＜Security Attack＞ can't attack THIS Digimon" — a DEFENDER-keyed declaration. When `true`, the
    /// attack-legality gate (`Sim::attack_legal`) forbids declaring an attack AGAINST this instance by
    /// any opponent Digimon that currently has ＜Security Attack＞ (any sign, Q1966 — via
    /// `has_security_attack`). Distinct from the attacker-global [`Restriction::Attack`] /
    /// [`Restriction::AttackPlayers`] and from the too-broad [`Immunity::BeingAttacked`] (which is
    /// unconditional): this only fires when the SPECIFIC attacker has ＜Security Attack＞ (Q1969:
    /// "prevents Digimon with ＜Sec A.＞ from declaring the attack"). The `[Opponent's Turn]` window is
    /// implicit — an attack only happens on the attacker's turn, which is THIS instance's owner's
    /// opponent's turn. Read fresh in `attack_legal` (NOT inside `collect_modifiers`), so the attacker's
    /// effective ＜Sec A.＞ is read without recursion. `false` for almost every card. (The card's other
    /// box — "can't activate `[When Attacking]`/`[When Digivolving]` effects" — rides the two
    /// `Restriction`s landing on the attacker via a `KeywordReader` persistent.)
    ///
    /// §15-15-5: being a static flag rather than a `Modifier` does NOT put it outside the
    /// immunity gate — `security_attacker_barred_from` asks
    /// [`crate::state::live_effect_is_dormant`] with this card as the source, so an attacker immune
    /// to the flag-carrier's side/card type may declare. Both halves of the one printed sentence
    /// answer to the same immunity, which is what Q1963 states them as.
    pub cant_be_attacked_by_security_attacker: Option<TurnScope>,
    /// Live gains of specified digivolution cards' upper effects.
    pub effect_acquisitions: &'static [EffectAcquisition],
    /// M6 (BT5-091 Takumi Aiba): board-wide grants of a TRIGGERED effect to a Scope-matched
    /// set of instances (incl. ones that enter LATER) — the trigger-mirror of [`CardDef::persistent`]
    /// (which grants continuous MODIFIERS via `collect_modifiers`). The only existing granted-trigger
    /// path, [`Op::GrantEffect`], is a per-iid SNAPSHOT install (fixed recipients, doesn't re-evaluate
    /// for future Digimon); this is CONTINUOUSLY evaluated by `collect_responders`, so a Digimon
    /// played after the grant is still covered (Q1369/1370). Each [`BoardEffectGrant`] names which of
    /// THIS card's own `effects` to broadcast (a `grant_effect_idx`, the established index-resolution
    /// the installed-grant path uses — so the whole `PendingEffect`/OPT/prompt machinery is reused with
    /// no serializable-pending change) and to whom. Empty for almost every card. See [`BoardEffectGrant`].
    pub granted_board_effects: &'static [BoardEffectGrant],
    /// (BT17-102 Greymon): "[All Turns] This Digimon gains all the names of level 3 or
    /// lower cards in its digivolution cards" (§4-23 name reference, incl. (Rule) names — Q2901-2903).
    /// When `true`, the carrying instance's EFFECTIVE name ALSO matches the printed/alias/rule names of
    /// every OTHER card in its stack (`stack[..len-1]`) whose printed `level` is `Some(lv)` with `lv <=
    /// 3` (a level-less under-card contributes no name). Folded into the SINGLE instance-name read
    /// (`name_matches_is` / `name_matches_contains`, state.rs) — an additive name SOURCE, not a name
    /// OVERRIDE (`name_override` REPLACES; this AGGREGATES). `false` on every other card.
    pub gains_low_level_stack_names: Option<TurnScope>,
    /// M4 (BT24-014): this card's INHERITED ＜Decode (spec)＞ — live while the card is a
    /// DIGIVOLUTION CARD (§15-3), letting its HOST play a matching under-card on a §16-36
    /// non-battle leave. A NARROW field (not a `properties` scan of under-cards) so a buried
    /// card's PRINTED top-box ＜Decode＞ can never leak (§4-3-3 — BT22-024's printed icon must stay
    /// dead while buried); `Sim::decode_reaction` is the single consumer. `&'static [&DecodeSpec]`
    /// (references, not values) so one `static DEC` can back both the printed
    /// `Property::Decode { spec: &DEC }` and this field. Empty on every other card.
    pub inherited_decode: &'static [&'static DecodeSpec],
    /// M2 (EX9): this card's printed `When::Main` / `ActiveAt::Top` effect(s) are ALSO
    /// activatable while the card is the TOP of a BREEDING-area Digimon — ＜Training＞ ("this effect
    /// can also activate in the breeding area", EX9-008/…) and Negamon's `{Breeding}[Main]`
    /// (EX9-005). Breeding cards otherwise can't activate effects (§3-4-7); this narrow opt-in is the
    /// ONLY breeding-`[Main]` legality gate (`legal.rs` offers `ActivateMain` for a breeding host,
    /// `main_boxes` yields only this card's printed top `[Main]` boxes there — no absorbed/inherited).
    /// `false` on every other card.
    pub main_in_breeding: bool,
    /// §1-4-1-2 / §1-4-1-3 deck-construction exemption (both clauses carry the same
    /// "unless a rule lets you include more than 4" escape): the printed `(Rule) You can include
    /// up to N copies of cards with this card's card number in your deck.` — BT6-085 Eosmon /
    /// EX2-046 ADR-02 Searcher / BT11-061 Vemmon (the official Rule Changes turned that
    /// effect-style line into a `(Rule)`; see `docs/official-card-text-overrides.md`).
    ///
    /// A DECK-BUILD fact, which is why it is a plain printed field and NOT a [`RuleEffect`]: every
    /// [`RuleEffect`] is a BOARD-live rewrite (gated on `active_at` + `turn`, scanned only by
    /// [`crate::sim::Reader::rule_lock_active`] over field instances), whereas this one is true before a
    /// [`crate::Game`] exists and its only reader — `live_match::construction_violation` — holds a
    /// decoded deck, not a board. `None` = the card prints no such line, so §1-4-1-2's default of
    /// 4 applies; that DEFAULT deliberately stays at the single check site, so this field records
    /// nothing but the print.
    pub deck_copy_limit: Option<u32>,
    /// §2-3-4-5: additional card numbers, always valid in every area (Q4075/4078/4079).
    pub also_card_numbers: &'static [&'static str],
}

impl CardDef {
    pub(in crate::internals) fn name_identity(&self) -> NameIdentity<'static> {
        name_identity(base_name(self.name), in_collision_family(self))
    }

    pub fn effect_ref(&self, registration: usize) -> Option<EffectRef> {
        let text = self
            .effect_texts
            .iter()
            .find(|text| text.registrations.contains(&registration))?;
        Some(EffectRef {
            card: self.number.to_owned(),
            id: text.id.to_owned(),
        })
    }

    pub(crate) fn effect_ref_for(&self, effect: &Effect) -> Option<EffectRef> {
        self.effects
            .iter()
            .chain(
                self.dual
                    .as_ref()
                    .into_iter()
                    .flat_map(|dual| dual.option_effect),
            )
            .position(|candidate| std::ptr::eq(candidate, effect))
            .and_then(|index| self.effect_ref(index))
    }

    /// All-empty defaults for the rarely-used fields. A card literal sets the fields it
    /// cares about and spreads `..CardDef::EMPTY` for the rest (the new B3/A7 declaration
    /// fields are empty on almost every card, so this keeps per-card files focused). The
    /// identity fields (number/name/type) are placeholders meant to be overridden.
    pub const EMPTY: CardDef = CardDef {
        number: "",
        name: "",
        card_type: CardType::Digimon,
        colors: &[],
        attribute: Attribute::Absent,
        form: Form::Absent,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        play_cost: CardNumber::ABSENT,
        digivolve: &[],
        digivolve_labels: &[],
        traits: &[],
        rule_traits: &[],
        also_named: &[],
        also_having: &[],
        revealed_also_level: None,
        revealed_also_named: &[],
        xros_also_named: &[],
        token: false,
        prints_save: false,
        digixros: &[],
        xros_trash_condition: None,
        assembly: None,
        assembly_treat_as: &[],
        dna: &[],
        blast_dna: None,
        dna_treat_as: &[],
        dna_card_reqs: &[],
        burst: None,
        app_fusion: &[],
        link: None,
        link_dp: 0,
        properties: &[],
        dual: None,
        effects: &[],
        effect_texts: &[],
        blitz_effects: &[],
        persistent: &[],
        battle_mods: &[],
        security_mods: &[],
        digivolve_grants: &[],
        play_cost_mods: &[],
        digivolve_cost_mods: &[],
        opponent_digivolve_surcharge: 0,
        rules: &[],
        security_effects_on_effect_trash: false,

        color_waiver: None,
        use_requirement: None,
        conditional_digivolve_from: &[],
        digivolve_onto_tamer: &[],
        dynamic_digivolve_cost: None,
        option_cost: None,
        option_payment_cost: None,
        dynamic_line_cost: None,
        digivolve_into: None,
        cant_be_attacked_by_security_attacker: None,
        effect_acquisitions: &[],
        granted_board_effects: &[],
        gains_low_level_stack_names: None,
        inherited_decode: &[],
        main_in_breeding: false,
        deck_copy_limit: None,
        also_card_numbers: &[],
    };

    /// Printed Option use cost, separate from a DUAL card's absent play cost.
    pub fn printed_use_cost(&self) -> crate::CardNumber<i32> {
        match &self.dual {
            Some(dual) => dual.use_cost,
            None if self.card_type == CardType::Option => self.play_cost,
            None => CardNumber::ABSENT,
        }
    }

    /// §4-6-2: a DUAL card is USED in exactly two ways — "digivolving with the Digimon
    /// information" or "using the Option information" — and playing it to the field is neither.
    /// Every printed DUAL card says so in its own words: `Can't play to the field.` sits above the
    /// cost circle, and that circle holds a `D` badge where a Digimon prints a number (verified on
    /// BT25-043, EX12-018 and ST24-07). Read by BOTH play chokes — the §7-1 hard play
    /// (`Reader::can_play_from_hand`) and the effect-driven one (`Reader::cant_effect_play_card`) — so
    /// the two cannot drift apart.
    ///
    /// DUAL cards have no play cost; their Option use cost is separate.
    /// The action prohibition is independent of numeric cost comparisons.
    pub const fn cant_be_played_to_the_field(&self) -> bool {
        self.dual.is_some()
    }
}

/// M2 (BT4 Spirit Evolution; M1/M2, BT7): the declarative payload of
/// [`CardDef::digivolve_onto_tamer`] — a ＜Hybrid＞ / fusion card "may digivolve from your hand onto
/// your Tamer, treating it as a level-`level` Digimon" for the cost described by `cost`. Rides the
/// static `CardDef` (never serialized).
#[derive(Clone, Copy, Debug)]
pub struct SpiritEvolution {
    /// The Tamer colour this card may digivolve onto (§8-1). `Some(c)` = the controller's Tamer of
    /// colour `c` (every base spirit); `None` = ANY-colour Tamer (BT7-112 Susanoomon, Q1692) — OR a
    /// NAME-keyed line (see `name`), where the colour gate is waived in favour of the Tamer's name.
    pub color: Option<Color>,
    pub method: TamerEvolutionMethod,
    /// How the spirit-evolution cost is paid — see [`SpiritCost`].
    pub cost: SpiritCost,
    /// E2 (BT12-012/…) + N2 (BT18-018/042/102): the OR-set of Tamer NAMES this
    /// line may digivolve onto (alias-aware, §2-3-1-4) — "onto one of your [Takuya Kanbara]s". A
    /// non-empty slice REPLACES the `color` gate (the colour form would wrongly accept any same-colour
    /// Tamer); the Tamer's name must equal ANY listed name. `&[]` (the default) = the colour-keyed
    /// form (every base BT4/BT6/BT7 spirit, which gates by `color`). `&["X"]` = the BT12 single-name
    /// case; `&["X","Y"]` = BT18-102 Susanoomon (＜[Takuya Kanbara]＞ OR ＜[Koji Minamoto]＞).
    pub names: &'static [&'static str],
    /// N2 (BT18-018/042/102): the named Tamer SOURCE must ALREADY have ≥ `min_under_cards`
    /// digivolution (under-)cards whose `CardDef` passes `under_pred` for this line to be legal —
    /// "digivolve from a [Takuya Kanbara] with 5 or more [Hybrid] trait cards in its digivolution
    /// cards". Q2925/Q2966/Q3055: the gate is **≥N** (MORE than N still qualifies). `0` / `None` (the
    /// default) = no under-card precondition (every BT4–BT12 spirit). The count is read in
    /// `Reader::digivolve_costs` against the matched Tamer instance's stack (the site already holding the
    /// source `&Instance`). `under_pred` rides the static `CardDef` (an `fn` pointer, like
    /// [`SpiritCost::PlaceCards`] — keeps the no-`PartialEq` shape).
    pub min_under_cards: u8,
    pub under_pred: Option<fn(LiveCard<'_>) -> bool>,
}

/// Q2913: printed requirements keep the Tamer's type. Q2260: an effect may instead treat it as a Digimon.
#[derive(Clone, Copy, Debug)]
pub enum TamerEvolutionMethod {
    /// Level of the printed cost row used by SpiritCost::PrintedLine, not the Tamer's level.
    Requirement {
        printed_cost_level: u8,
    },
    TreatAsDigimon {
        level: u8,
    },
}

impl TamerEvolutionMethod {
    pub const fn treats_as_digimon(self) -> bool {
        matches!(self, Self::TreatAsDigimon { .. })
    }
    pub const fn printed_cost_level(self) -> u8 {
        match self {
            Self::Requirement { printed_cost_level } => printed_cost_level,
            Self::TreatAsDigimon { level } => level,
        }
    }
}

impl SpiritEvolution {
    pub(in crate::internals) fn accepts_identity(&self, source: &impl CardFacts) -> bool {
        if self.names.is_empty() {
            self.color.is_none_or(|color| source.has_color(color))
        } else {
            self.names.iter().any(|name| source.name_is(name))
        }
    }

    /// The colour-keyed Lv.3 spirit-evolution default (the BT4/BT6/BT7 base shape) — `..EMPTY` lets a
    /// card spell only the fields it constrains, like [`CardDef::EMPTY`].
    pub const EMPTY: SpiritEvolution = SpiritEvolution {
        color: None,
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        cost: SpiritCost::PrintedLine,
        names: &[],
        min_under_cards: 0,
        under_pred: None,
    };
}

/// M1/M2 (BT7): how a [`SpiritEvolution`] line is paid.
/// (No `PartialEq`/`Eq`: the `PlaceCards` variant carries an `fn` pointer — like [`Scope`], this is
/// only ever *matched*, never compared for equality, and a derived `==` on the `fn` pointer would be
/// meaningless.)
#[derive(Clone, Copy, Debug)]
pub enum SpiritCost {
    /// Today's behaviour: use the hand card's own printed level-`level` digivolve line cost(s) —
    /// every matching printed line coexists (Q1158). The base BT4/BT6 spirits + BT7-021/035/… .
    PrintedLine,
    /// A FIXED memory cost ("for a memory cost of N", BT7-011/022/023/036/047/073) — a single line
    /// at cost `n`, independent of the card's printed Lv.3 line.
    Memory(i32),
    /// BT7-112 Susanoomon: pay by PLACING `count` cards (each matching `pred`, e.g. Tamer or
    /// [Hybrid]) from hand+trash at the bottom of the deck (Q1680/Q1684/Q1691). This pays the
    /// permission to use a Tamer source, before source selection and Would processing; the
    /// matching printed digivolution line still charges its memory cost. The incoming card
    /// cannot also pay this condition. At least `count` eligible material cards are required.
    PlaceCards {
        count: u8,
        pred: fn(LiveCard<'_>) -> bool,
    },
}

/// M6 (BT5-091 Takumi Aiba): one continuous board-grant of a TRIGGERED effect — see
/// [`CardDef::granted_board_effects`]. While the granting card sits in `active_at` on its
/// controller's `turn` window, every instance whose top-card matches `recipient` on the `side`(s)
/// this targets is GRANTED the effect at `grant_effect_idx` of the GRANTING card's own
/// `effects`. The grant is re-evaluated every time `collect_responders` runs, so a Digimon entering
/// AFTER the grant is still covered (§15-13, Q1369/1370); two copies of the granting card stack
/// (each adds its own responder, Q1370). The referenced `effects[grant_effect_idx]` carries the
/// `when` / `run` / `once_per_turn` (its `active_at` must be [`ActiveAt::Granted`] so the printed
/// sweeps skip it and it fires ONLY through this grant). The `run` resolves via the same
/// `(source, effect_idx)` path as a printed/installed effect — no new serializable-pending channel.
pub struct BoardEffectGrant {
    /// WHERE the GRANTING card must sit for the grant to be live (almost always [`ActiveAt::Top`]).
    pub active_at: ActiveAt,
    /// WHEN the grant is live, relative to the granting card's controller (BT5-091: `[All Turns]`).
    pub turn: TurnScope,
    /// WHOSE Digimon receive the granted effect (BT5-091: [`GrantSide::Both`] — "all Lv.3 Digimon").
    pub side: GrantSide,
    /// Tests the recipient's effective information while the grant is active.
    pub recipient: fn(&crate::FieldCard<'_>) -> bool,
    /// The index into the GRANTING card's OWN `effects` of the trigger body to broadcast. That
    /// effect's `when`/`run`/`once_per_turn` drive the grant; its `active_at` MUST be
    /// [`ActiveAt::Granted`] (so the printed responder sweep never fires it directly).
    pub grant_effect_idx: usize,
}

/// M6: whose Digimon a [`BoardEffectGrant`] lands on, relative to the granting card's
/// controller. (`Scope` can't express `Both` — it always gates `friendly` — so this is a dedicated
/// small enum, like [`SecuritySide`] for security DP.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GrantSide {
    /// Only the granting controller's own Digimon.
    Yours,
    /// The granting controller's own Digimon EXCEPT the granter itself — the §1 "other"
    /// of "your OTHER Digimon" (BT10-056 Lotosmon). The mirror of [`crate::Scope::YourOther`]
    /// (`friendly && !is_self`), which the continuous-modifier family has had all along; the
    /// broadcast loops skip the granting instance, so the card file says what the card says and
    /// never has to spell "not me" as a name check. Two copies of the granting card each grant the
    /// OTHER (each is "other" from where the other one stands) — which a name check cannot express.
    YourOther,
    /// Only the granting controller's opponent's Digimon.
    Opponents,
    /// BOTH players' Digimon (BT5-091 "all level 3 Digimon", Q1369).
    Both,
}

#[cfg(test)]
pub fn test_base_traits(def: &CardDef) -> impl Iterator<Item = &'static str> + use<> {
    base_traits(def)
}
#[cfg(test)]
pub fn test_name_is(def: &CardDef, name: &str) -> bool {
    name_is(def, name)
}
#[cfg(test)]
pub fn test_name_contains(def: &CardDef, name: &str) -> bool {
    name_contains(def, name)
}
#[cfg(test)]
pub fn test_name_is_for(referrer: &impl CardFacts, candidate: &impl CardFacts, name: &str) -> bool {
    name_is_for(referrer, candidate, name)
}

#[cfg(test)]
pub fn test_printed_number_is_any(card: &impl CardFacts, numbers: &[&str]) -> bool {
    card.printed_number_is_any(numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    static A: CardDef = CardDef {
        number: "BT1-010",
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "ST1-01",
        ..CardDef::EMPTY
    };
    static C: CardDef = CardDef {
        number: "ST1-02",
        ..CardDef::EMPTY
    };

    // F7: `get` is a binary search over a constructor-sorted table — it must
    // find every card regardless of the registration order `build.rs` (or a test) used,
    // and miss cleanly on an unknown number.
    #[test]
    fn registry_get_finds_all_cards_from_unsorted_input() {
        let reg = Registry::new(vec![&C, &A, &B]); // deliberately unsorted
        assert_eq!(reg.get("ST1-01").map(|d| d.number), Some("ST1-01"));
        assert_eq!(reg.get("ST1-02").map(|d| d.number), Some("ST1-02"));
        assert_eq!(reg.get("BT1-010").map(|d| d.number), Some("BT1-010"));
        assert!(reg.get("ST1-03").is_none());
        assert!(reg.get("").is_none());
    }

    /// Every printed field of [`CardDef`] answers to a QUESTION, and the table below
    /// says which. The destructuring pattern is exhaustive on purpose — add a field to `CardDef`
    /// and this stops compiling (E0027) until the field gets a row here, which is the moment to
    /// decide its question (a `CardFacts` method, an engine read, or "authoring machinery — not a
    /// stat"). This is also what keeps the deliberate pass-through shells alive:
    /// [`crate::LiveCard::effective_level`] and [`CardFacts::is_tamer_card`] look removable ("they just
    /// return the print") precisely because no effect can change those stats YET — the rows below
    /// record that they are the future hook, not dead weight.
    #[test]
    fn every_printed_field_answers_to_a_question() {
        // Stage 3A: the two pass-through hooks are pinned by NAME here, so "simplifying"
        // either away fails this test's build even if every caller were inlined to the print.
        let _: fn(&crate::LiveCard<'static>) -> CardNumber<u8> = crate::LiveCard::effective_level;
        let _: fn(&CardDef) -> bool = <CardDef as CardFacts>::is_tamer_card;
        let CardDef {
            // ── player-visible stats: current-state question / printed question ──
            number: _,      // CardFacts::number (a print by definition)
            name: _,        // name_is / name_contains (live) — no raw-name getter on purpose
            card_type: _,   // printed_card_type / is_digimon_card / is_tamer_card
            colors: _,      // has_color / color_count (live) ⁄ printed_colors
            attribute: _,   // base_traits / has_trait (§2-3-2: the cell is a trait)
            form: _,        // is_hybrid + base_traits (Form::as_trait)
            level: _,       // is_level* → LiveCard::effective_level ⁄ printed_level
            dp: _,          // dp (live, one fold) ⁄ printed_dp
            play_cost: _,   // play_cost (live, one fold) ⁄ printed_play_cost
            traits: _,      // has_trait / base_traits ⁄ printed_traits
            rule_traits: _, // folded into base_traits (§2-3-4-2)
            also_named: _,  // folded into name_is / name_contains (§2-3-4-3)
            also_having: _, // folded into name_contains only (§2-3-4-4 / Q1848)
            properties: _,  // has_keyword (live) ⁄ printed_properties
            token: _,       // is_token
            prints_save: _, // prints_save (§4-23: a printed-text fact, never live)
            // ── reveal-/xros-scoped identity: readable only through their scoped carrier ──
            revealed_also_level: _, // RevealedCard::is_level*
            revealed_also_named: _, // RevealedCard::name_is / name_contains
            xros_also_named: _,     // CardFacts::answer_xros_alias (XrosMaterialSpec::matches only)
            // ── printed structure: requirement lines and effect bodies, asked via dedicated
            //    predicates or consumed by the engine's own machinery ──
            digivolve: _,            // digivolve_line_ok / Reader::digivolve_costs
            digivolve_labels: _,     // localized presentation, never a rule predicate
            xros_trash_condition: _, // incoming material permission
            digixros: _,             // digixros() / has_digixros
            assembly_treat_as: _,
            assembly: _,      // Action::Assembly machinery
            dna: _,           // dna() / dna_card_reqs alignment in sim::dna_req_ok
            blast_dna: _,     // Reader::mixed_dna_requirement (Blast method)
            dna_treat_as: _,  // dna_treat_as()
            dna_card_reqs: _, // sim::dna_req_ok
            burst: _,         // Burst digivolve machinery
            app_fusion: _,    // App Fusion machinery
            link: _,          // CardFacts::link() (printed structure)
            link_dp: _,       // folded into effective_dp by the link scan
            dual: _,          // cant_be_played_to_the_field / use-option path
            effect_texts: _,
            blitz_effects: _,       // keyword possession, independent of execution
            effects: _,             // effects()
            persistent: _,          // collect_modifiers fold
            battle_mods: _,         // §14 battle DP comparison only
            security_mods: _,       // Sim::security_dp_bonus
            digivolve_grants: _,    // Reader::digivolve_costs
            play_cost_mods: _,      // §7-1-3 hand-play cost path
            digivolve_cost_mods: _, // Reader::digivolve_costs
            opponent_digivolve_surcharge: _, // Reader::digivolve_line_costs
            rules: _,               // rule_lock_active
            security_effects_on_effect_trash: _, // effect-trash security activation

            use_requirement: _,            // Reader::option_color_ok
            color_waiver: _,               // Reader::use_option_plan
            conditional_digivolve_from: _, // Reader::digivolve_costs
            digivolve_onto_tamer: _,       // Spirit Evolution lines
            option_cost: _,
            option_payment_cost: _,
            dynamic_digivolve_cost: _, // digivolution base cost
            dynamic_line_cost: _,      // Reader::digivolve_line_costs
            digivolve_into: _,         // Reader::digivolve_costs source restriction
            cant_be_attacked_by_security_attacker: _, // Sim::attack_legal
            effect_acquisitions: _,
            granted_board_effects: _,       // collect_responders
            gains_low_level_stack_names: _, // name_matches_is / name_matches_contains
            inherited_decode: _,            // Sim::decode_reaction
            main_in_breeding: _,            // breeding [Main] legality gate
            // ── deck-BUILD fact: asked before a game exists, never during one ──
            deck_copy_limit: _, // live_match::construction_violation (§1-4-1-2/-3 exemption)
            also_card_numbers: _, // number_identity / Registry::rule_number_counts
        } = CardDef::EMPTY;
    }
}
