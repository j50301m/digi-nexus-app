use super::*;
use std::mem::discriminant;

/// A self-play-cost reduction (§7-1-3) — see [`CardDef::play_cost_mods`]. When this card would be
/// played from hand, `reduction` returns how much to subtract from its play cost GIVEN THE BOARD
/// (the Σ across all mods is floored at 0). This single computed amount expresses both shapes:
/// a **gated** reduction returns 0 when its condition is false (e.g. ST9-04 "if you have a green
/// Digimon in play, reduce its play cost by 1" → `|c| if has_green(c) { 1 } else { 0 }`); a
/// **per-count** reduction scales with the board (M3 — ST14-09 BeelStarmon "reduce the play cost
/// by 4 for every 10 cards in your trash" → `|c| 4 * (trash_len(c) / 10)`).
///
/// `reduction` gets a [`PersistentCtx`] whose `controller` is the player playing the card. The
/// card is still in hand, so it has no live field instance (`self_iid` is `None`). Ask
/// about the controller's board (`ctx.matching(…)` / `ctx.game`), NOT about `self_iid`.
pub struct PlayCostMod {
    pub reduction: fn(&PersistentCtx) -> i32,
}

/// O1: a granted alternate digivolution line (§8-1 / §8-1-2-1) — see
/// [`CardDef::digivolve_grants`]. While the source Digimon (the one being digivolved) sits
/// in `active_at` on the controller's turn window `turn`, it may digivolve into a qualifying
/// hand card for `cost` memory, **ignoring that card's printed digivolution requirements**.
/// `condition` reads the board (e.g. "your opponent has a Lv.6+ Digimon"); it must use only
/// the **static** [`PersistentCtx::matching`] criteria (no effective-DP / keyword filter),
/// like any [`Persistent`]. Everything else (pay cost, stack, §8-1-3 draw-1, `[When
/// Digivolving]`) reuses the normal digivolve path.
///
/// The legal hand TARGET is identified one of two ways: by EXACT name `into_name` (the
/// common case, ST7-03 Guilmon→Gallantmon), OR — M2 (BT6-060 Deputymon) — by the
/// trait/predicate `into_pred` ("a Digimon card with [Three Musketeers] in its type"). When
/// `into_pred` is `Some(p)`, a hand card qualifies iff `p(card_def)` (and `into_name` is
/// unused, conventionally `""`); when `None`, it falls back to the exact name. A name is a
/// degenerate predicate, so we WIDEN the single existing grant rather than mint a parallel
/// one ([`DigivolveCostMod::applies`] is the precedent for a `fn(&CardDef)->bool` TARGET half;
/// the `fn` pointer is fine because [`CardDef`] is a never-serialized `&'static` flyweight).
pub struct DigivolveGrant {
    pub active_at: ActiveAt,
    pub turn: TurnScope,
    pub into_name: &'static str,
    /// M2: if `Some(p)`, the legal hand target is any card where `p(def)` holds
    /// (e.g. "[Three Musketeers] in its type"), and `into_name` is ignored. `None` falls back
    /// to the exact `into_name` match.
    pub into_pred: Option<fn(LiveCard<'_>) -> bool>,
    pub cost: i32,
    pub condition: fn(&PersistentCtx) -> bool,
}

#[derive(Clone, Copy)]
pub enum DigivolveCostSubject {
    /// "This Digimon"; a selected treat-as-Digimon route qualifies.
    Digimon,
    /// "This Tamer"; the actual Tamer also retains this effect when treated as a Digimon.
    Tamer,
}

/// A conditional **digivolve-cost reduction** (§8-1) — see [`CardDef::digivolve_cost_mods`].
/// While the selected source matches `subject` and sits in `active_at` on its
/// controller's turn window `turn`, every digivolution with matching `origin` and target `applies`
/// reads true has its memory cost reduced by `delta` (the Σ across matching mods, floored at
/// 0 inside `Reader::digivolve_costs`). Unlike [`DigivolveGrant`] this adds no new line — it
/// discounts the existing printed / granted lines. `applies` is a predicate on the TARGET
/// card's [`CardDef`] (e.g. "the card has [Archangel] or [Fallen Angel] in its traits").
/// E.g. ST10-04 Gatomon "[Your Turn] when this Digimon would digivolve into a card with
/// [Archangel] or [Fallen Angel] in its traits, reduce the memory cost by 2".
pub struct DigivolveCostMod {
    pub subject: DigivolveCostSubject,
    /// None accepts any origin; Some restricts the incoming card to the printed zone.
    pub origin: Option<DigivolveOrigin>,
    pub active_at: ActiveAt,
    pub turn: TurnScope,
    pub delta: i32,
    pub applies: fn(LiveCard<'_>) -> bool,
}

/// A battle-only conditional DP modifier (§14) — see [`CardDef::battle_mods`]. `apply`
/// returns the extra DP this card's Digimon gets while battling, given a [`BattleCtx`]
/// (which exposes the opponent). `active_at`/`turn` gate it exactly like a [`Persistent`].
pub struct BattleMod {
    pub active_at: ActiveAt,
    pub turn: TurnScope,
    pub apply: fn(&BattleCtx) -> i32,
}

/// Read-only context for a [`BattleMod`] (§14 DP computation). Exposes the battling
/// Digimon (`self_iid`) and its `opponent` — `None` when the opponent is a §13-1-8-3
/// Security Digimon (a single revealed card, which by definition has no digivolution
/// cards).
pub struct BattleCtx<'a> {
    pub game: CardBoard<'a>,
    pub registry: CardReader<'a>,
    pub self_iid: InstanceRef,
    pub controller: Pid,
    pub opponent: Option<InstanceRef>,
}

impl<'a> BattleCtx<'a> {
    pub(in crate::internals) fn on_board(
        board: Board<'a>,
        registry: &'a Registry,
        self_iid: Iid,
        controller: Pid,
        opponent: Option<Iid>,
    ) -> Self {
        let game = CardBoard::from_runtime(board);
        Self {
            game,
            registry: registry.read_registry(),
            self_iid: game.expose(self_iid),
            controller,
            opponent: opponent.map(|iid| game.expose(iid)),
        }
    }

    /// How many digivolution cards are under the opponent's top, face-down ones included
    /// (§4-3-2) — `0` for a Security Digimon (no field stack). Lets a `BattleMod` express
    /// "battling a Digimon with no digivolution cards" as `ctx.opponent_digivolution_cards() == 0`.
    pub fn opponent_digivolution_cards(&self) -> usize {
        match &self.opponent {
            Some(iid) => self
                .game
                .instance(iid)
                .map_or(0, |inst| inst.digivolution_len()),
            None => 0,
        }
    }
}

/// A continuous Security-Digimon DP modifier (§13-1-7 / §15-1-8) — see
/// [`CardDef::security_mods`]. `apply` returns the DP this card grants to a Security
/// Digimon while it sits in `active_at`; `turn` gates it like a [`Persistent`] (relative
/// to the source's controller); `side` says WHOSE Security Digimon it lands on
/// ([`SecuritySide::Yours`] = the source controller's own, [`SecuritySide::Opponents`] =
/// the opponent's, e.g. ST19-03 "[Your Turn] all of your opponent's Security Digimon get
/// -3000 DP"). The [`PersistentCtx`] exposes the source (`self_iid` / `controller`) so a
/// conditional buff can read the board, but NOT the specific Security Digimon (a face-down
/// stack card with no instance).
pub struct SecurityMod {
    pub active_at: ActiveAt,
    pub turn: TurnScope,
    /// Whose Security Digimon this DP modifier applies to. `Yours` (the default, the source
    /// controller's own) for the M2 ST3-12 buff; `Opponents` for an ST19-03/08 debuff.
    pub side: SecuritySide,
    pub apply: fn(&PersistentCtx) -> i32,
}

/// Whose Security Digimon a [`SecurityMod`] lands on, relative to the source card's controller.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SecuritySide {
    /// The source controller's OWN Security Digimon (M2 — e.g. a Tamer buffing your security).
    Yours,
    /// The source controller's OPPONENT's Security Digimon (e.g. ST19-03/08 "-3000 to all of
    /// your opponent's Security Digimon" — weakens the security you are attacking into).
    Opponents,
}

/// A continuously-applied effect (§15-8-2) — **recomputed on read**, never fired.
/// `apply` returns the modifiers this card contributes WHILE it sits in `active_at`
/// (e.g. an inherited `[All Turns] This Digimon gets +1000 DP`). `scope` decides WHICH
/// instances those modifiers land on (this one, or your other Digimon board-wide).
pub struct Persistent {
    pub active_at: ActiveAt,
    /// Which instances the modifiers apply to (§15-8-2). Defaults conceptually to
    /// [`Scope::This`] (self); board-wide variants reach the controller's other cards.
    pub scope: Scope,
    /// WHEN this is live — `[All Turns]` / `[Your Turn]` / `[Opponent's Turn]`. Gated
    /// against the current turn relative to the source's controller.
    pub turn: TurnScope,
    /// What this persistent contributes — and, by its variant, WHAT it is allowed to read.
    /// See [`PersistentApply`]: the variant encodes the read contract in the type, so a
    /// conditional grant cannot smuggle an unbudgeted board read past review.
    pub apply: PersistentApply,
}

/// Contributions share budgeted reads and declare a fixed or snapshot-bounded output domain.
pub enum PersistentApply {
    /// Open output for adversarial evaluator fixtures.
    #[cfg(test)]
    DpAndKeyword(fn(&PersistentCtx) -> Vec<Modifier>),
    /// Open recipient output for adversarial evaluator fixtures.
    #[cfg(test)]
    KeywordReader(fn(&PersistentCtx) -> Vec<NonKeywordModifier>),
    /// A recipient condition with fixed grants that cannot grant a keyword.
    RecipientConditional {
        condition: fn(&PersistentCtx) -> bool,
        grants: &'static [NonKeywordModifier],
    },
    /// A source condition with fixed grants; prior recipient eligibility seeds its verification.
    Conditional {
        condition: fn(&PersistentCtx) -> bool,
        grants: &'static [Modifier],
    },
    /// A source count drawn from this snapshot, with statically declared contributions.
    Counted {
        count: for<'a> fn(&PersistentCtx<'a>) -> Option<CardCount<'a>>,
        grants: &'static [CountedModifier],
    },
    /// A recipient count that can only contribute DP.
    RecipientCountedDp {
        count: for<'a> fn(&PersistentCtx<'a>) -> Option<CardCount<'a>>,
        amount: i32,
    },
    /// A recipient count that contributes Security Attack (presence ignores the sign).
    RecipientCountedSecurityAttack {
        count: for<'a> fn(&PersistentCtx<'a>) -> Option<CardCount<'a>>,
        amount: i32,
    },
    /// A recipient condition with fixed keyword grants.
    RecipientKeywordConditional {
        condition: fn(&PersistentCtx) -> bool,
        grants: &'static [Property],
    },
    /// The source gains the distinct printed colours of its face-up digivolution cards.
    DigivolutionColors,
    /// Grant keywords while the recipient has the required effective keyword.
    KeywordGate {
        reads: Property,
        grants: &'static [Property],
    },
    /// Open keyword output for adversarial evaluator fixtures.
    #[cfg(test)]
    KeywordCounter(fn(&PersistentCtx) -> Vec<Modifier>),
    /// Grant keywords while the recipient's effective DP meets the threshold.
    DpThresholdKeyword {
        min_dp: i32,
        grants: &'static [Property],
    },
    /// Grant while the recipient's effective DP is at most the source's.
    SourceDpThresholdGrant { grants: &'static [Modifier] },
    /// Grant while the recipient's digivolution-card count is at most the source's (Q3844).
    SourceDvCountThresholdGrant { grants: &'static [Modifier] },
}

/// Static coefficients keep a counted contribution within the snapshot's finite domain.
pub enum CountedModifier {
    Dp(i32),
    SecurityAttack(i32),
    SecurityAttackPer { amount: i32, per: usize },
    Keyword { minimum: usize, property: Property },
}

/// A physical-card or distinct-colour count, tied to the board that produced it.
#[derive(Clone, Copy)]
pub struct CardCount<'a> {
    game: &'a Game,
    value: usize,
}

impl CardCount<'_> {
    pub fn value(self) -> usize {
        self.value
    }

    pub fn pairs(mut self) -> Self {
        self.value /= 2;
        self
    }

    pub fn triples(mut self) -> Self {
        self.value /= 3;
        self
    }

    pub fn tens(mut self) -> Self {
        self.value /= 10;
        self
    }

    pub fn nonzero(self) -> Option<Self> {
        (self.value != 0).then_some(self)
    }

    pub(in crate::internals) fn checked_value(self, ctx: &PersistentCtx) -> Option<usize> {
        if std::ptr::eq(self.game, ctx.game.runtime().raw()) {
            Some(self.value)
        } else {
            ctx.game
                .runtime()
                .reject_persistent_output(ctx.runtime_iid());
            None
        }
    }
}

/// Fixed recipient grants that cannot contain a keyword.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonKeywordModifier {
    Dp(i32),
    Immune(Immunity),
    Restrict(Restriction),
}

impl NonKeywordModifier {
    pub fn widen(self) -> Modifier {
        match self {
            NonKeywordModifier::Dp(d) => Modifier::Dp(d),
            NonKeywordModifier::Immune(i) => Modifier::Immune(i),
            NonKeywordModifier::Restrict(r) => Modifier::Restrict(r),
        }
    }
}

/// The turn window a [`Persistent`] effect is active in (the `[…Turn]` label).
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum TurnScope {
    /// No printed turn label; active on either turn.
    Unmarked,
    /// `[All Turns]` — always active.
    Always,
    /// `[Your Turn]` — active only on the source controller's turn.
    YourTurn,
    /// `[Opponent's Turn]` — active only on the opponent's turn.
    OpponentTurn,
}

/// Which instances a [`Persistent`] effect's modifiers land on (§15-8-2). The `apply`
/// closure returns the modifier *value*; `scope` decides the *recipients*.
///
/// The four predicate-bearing variants — [`Scope::YourMatching`], [`Scope::YourOtherMatching`],
/// [`Scope::YourInstanceMatching`], [`Scope::OpponentInstanceMatching`] — are the SAME eligibility
/// shape: `<side> && the recipient's live card (+ its [`crate::InstanceRead`]) passes the
/// predicate`. They differ only in the side flag (`friendly` / `friendly && !is_self` /
/// `!friendly`) and whether the predicate also reads the recipient's window (the window,
/// never a raw `&Instance`). `collect_modifiers_at` routes all four
/// through one `matches_recipient` matcher so they can't diverge: `YourMatching` ⊇
/// `YourOtherMatching` (same predicate, plus the §1 "other" self-exclusion); `YourMatching(f)` ≡
/// `YourInstanceMatching(|d, _| f(d))`; `OpponentInstanceMatching` is `YourInstanceMatching` with
/// the side flipped to the opponent. (No collapse to a single variant: the def-only predicate
/// forms have ~40 card call sites — keeping the ergonomic aliases over one matcher is the
/// low-churn single-source.)
///
/// (No `PartialEq`/`Eq`: [`Scope::YourMatching`] carries an `fn` pointer, and `Scope` is only
/// ever *matched* in `collect_modifiers_at` — never compared for equality — so the derives
/// are unneeded and a derived `==` on the `fn` pointer would be an unpredictable comparison.)
///
/// # Writing a predicate
///
/// The predicate is handed the recipient as a [`crate::LiveCard`] — the carrier whose
/// unprefixed questions answer CURRENT STATE off the instance rather than off the print: NAME
/// (§15-12-2 / Q2080: "its original name is [Sukamon]"), COLOUR, and DP, play cost,
/// card-type membership and keyword possession. So write it against the [`crate::CardFacts`]
/// methods: `d.name_is("X")` / `d.name_contains("X")` for a name, `d.has_color(Color::X)` for a
/// colour, `d.dp()` / `d.play_cost()` / `d.has_keyword(kw)` / `d.is_digimon()` for the live
/// stats, and `d.has_trait("X")` / `d.is_level_at_least(n)` / `d.number()` — or an explicit
/// `d.printed_*()` where the text genuinely reads the print.
///
/// There is no `&CardDef` in a predicate body, so `crate::name_contains(d, "X")` and `d.colors`
/// do not compile there — the printed read is withheld by the type, the same way
/// `Board` withholds a fresh `&Game`. The carrier the fold hands over was built at
/// `depth.nested()`, so every current-state question spends the fold's own budget and converges
/// exactly like [`Scope::YourColor`]'s colour read does — the free `effective_*` functions, which
/// would RESTART the fold at full depth, remain unreachable from here.
///
/// A generic `fn(&impl CardFacts)` helper CANNOT be handed to a variant directly — a higher-ranked
/// `fn` pointer is not a place a generic can be instantiated. Reach it through a closure,
/// `Scope::YourMatching(|d| shared_rule(d))`, which is what the card files that share one rule
/// between the board grant and a hand/trash filter do.
#[derive(Clone, Copy, Debug)]
pub enum Scope {
    /// Only the instance the effect sits on ("this Digimon").
    This,
    /// The controller's OTHER Digimon (every friendly instance except the source).
    YourOther,
    /// ALL the controller's Digimon, including the source.
    YourAll,
    /// All the controller's Digimon **of this colour** (incl. the source if it matches) — the
    /// target-colour-filtered board-wide grant, e.g. ST10-12 LadyDevimon's inherited "[Your Turn]
    /// All of your yellow Digimon gain ＜Retaliation＞". The recipient's TOP card must carry the
    /// colour EFFECTIVELY (checked in `collect_modifiers_at`). Still a dedicated variant after
    /// Taught the predicates to read colour: a single-colour filter said declaratively is
    /// a filter no card file can get wrong.
    YourColor(Color),
    /// A1②: all the controller's Digimon whose TOP card passes the predicate (incl. the source if
    /// it matches) — a board-wide grant filtered by an arbitrary name/trait/etc. predicate that a
    /// declarative colour filter can't express (e.g. ST12-13 Sistermon Ciel "all of your Digimon
    /// with [Huckmon] in their name OR [Royal Knight] in their traits gain ＜Reboot＞"). Checked in
    /// `collect_modifiers_at` against the recipient's [`crate::LiveCard`].
    ///
    /// A TWO-colour filter ("your red or blue Digimon with the [TS] trait", BT25-094)
    /// belongs here and now answers correctly — `d.has_color(c)` spends the fold's budget exactly
    /// as [`Scope::YourColor`] does. Prefer [`Scope::YourColor`] for a SINGLE colour.
    YourMatching(fn(&crate::FieldCard<'_>) -> bool),
    /// (Q3237, EX1-051 Infermon / BT5-063 Kurisarimon): "all of your OTHER Digimon with
    /// the SAME NAME as this Digimon". Carries no predicate, deliberately — both sides of the
    /// comparison are board facts, so there is nothing for a card file to get wrong, and no `fn`
    /// that could be handed a printed `CardDef` and answer from it.
    ///
    /// "This Digimon" is the INSTANCE the box is running on, not the card the box is printed on —
    /// Q3237: "It's not referring to this card's name, but the name of the Digimon that has this
    /// card in its digivolution cards." For an `ActiveAt::Inherited` box (both shipped users) that
    /// is the HOST's name; if an effect renamed the host (§15-12-2 / Q2080), the grant follows the
    /// new name. Resolved in `collect_modifiers_at` through `effective_names_in` on the source and
    /// `name_matches_is_at` on the recipient, both at `depth.nested()` — the same budgeted,
    /// §15-15-5-gated reads [`Scope::YourColor`] makes for colour.
    YourOtherSameName,
    /// M1 (BT5-008 Gaossmon): like [`Scope::YourMatching`] but EXCLUDING the source
    /// itself — "your OTHER [name] all +DP" (§1 "other" self-exclusion). [`Scope::YourMatching`]
    /// grants to ALL matching friendlies INCLUDING the source; [`Scope::YourOther`] excludes the
    /// source but carries NO predicate — neither can express "your OTHER matching Digimon". Matched
    /// in `collect_modifiers_at` as `friendly && !is_self && target_def matches` (the `is_self`
    /// flag is already computed there for `Scope::This`/`YourOther`). E.g. BT5-008 "[Your Turn] your
    /// OTHER [Gaossmon] all get +3000 DP" (granting itself +3000 too would be a rule error).
    YourOtherMatching(fn(&crate::FieldCard<'_>) -> bool),
    /// H (BT1-085 Tai Kamiya): like [`Scope::YourMatching`] but the predicate ALSO sees
    /// the recipient as an [`crate::InstanceRead`], so a board grant can filter on INSTANCE STATE
    /// — e.g. "all of your red Digimon **with 4 or more digivolution cards** gain ＜Security Attack
    /// +1＞" reads `inst.digivolution_len()`. The card half stays inside what [`crate::LiveCard`]
    /// answers (no `effective_dp` / `has_keyword` — those restart the fold); the instance half
    /// reads the static window. Checked in `collect_modifiers_at` against the recipient's
    /// [`crate::LiveCard`] + its [`crate::InstanceRead`].
    ///
    /// The second parameter is the WINDOW, not a raw `&Instance` — a `Scope` predicate
    /// was the last place a card file was handed one, and through it the top card's printed id
    /// (the read this wall exists to close). Nothing this variant could express is lost: every
    /// board-grant filter in the pool asks a stack/link/face-down COUNT.
    ///
    /// "EFFECTIVE colour AND instance state" — BT1-085's "all of your red Digimon with 4
    /// or more digivolution cards" — is exactly what this variant could not say before, and now
    /// says as `d.has_color(Color::Red) && inst.digivolution_len() >= 4`.
    YourInstanceMatching(fn(&crate::FieldCard<'_>, crate::CardInstanceRead<'_>) -> bool),
    /// NEW-6 (BT3-040 Shakkoumon): the OPPONENT-side mirror of
    /// [`Scope::YourInstanceMatching`] — all the source controller's OPPONENT's Digimon whose top
    /// card + [`crate::InstanceRead`] pass the predicate (e.g. "[Opponent's Turn] all of your
    /// opponent's Digimon **with no digivolution cards** gain ＜Security Attack -1＞" reads
    /// `inst.digivolution_len() == 0`). Every other `Scope` gates `friendly`; this one is matched
    /// at `!friendly`. Same predicate rules as [`Scope::YourInstanceMatching`]. `Scope` is never
    /// serialized (it lives on `&CardDef`).
    OpponentInstanceMatching(fn(&crate::FieldCard<'_>, crate::CardInstanceRead<'_>) -> bool),
}

/// (§15-12-1-3 / §15-12-2-3): which CLASS of effect contributed a piece of card info.
///
/// The derived `Ord` IS the rule: `Timed < Persistent`, so info from a persistent effect
/// "always overwrites" info from a timed one no matter which the fold collected first, while two
/// contributions of the SAME class still fall back to recency (§15-12-1 / §15-12-2's default,
/// Q6503/Q2963). There is no third class: everything the persistent half of the fold collects is
/// persistent, everything the buff/aura half collects is timed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum InfoOrigin {
    /// A timed effect — an `Instance` buff or a [`crate::TimedAura`], which runs once and leaves a
    /// contribution behind for a duration. Also the conservative DEFAULT of [`CardInfo::new`]: a
    /// contribution is timed unless the fold saw it come out of a persistent source.
    Timed,
    /// A persistent (`[Your Turn]` / `[All Turns]` / `[Opponent's Turn]`) effect, re-derived from
    /// its source card on every board read. Stamped by `PersistentScan::apply` — the one place a
    /// persistent contribution can enter the fold — never chosen by the producing card file.
    Persistent,
}

/// One §15-12 card-info contribution — the value together with the [`InfoOrigin`] of the
/// effect that produced it. The carrier of the four card-info [`Modifier`] payloads (original DP,
/// treated-as DP, original colours, original name).
///
/// **The fields are private and the only value getter is [`CardInfo::for_display`]**, whose one
/// legitimate caller is `view.rs::modifier_view`. Every read that answers "what IS this card's
/// DP / name / colour" goes through [`winning_card_info`], which applies the §15-12-1-3 ranking.
///
/// Privacy alone would NOT have enforced that: card files are `include!`d into this crate, so
/// `pub(crate)` is in their reach, and tightening it to `pub(in crate::view)` is illegal because
/// `card_def::persistent` and `view` are siblings. So `for_display` demands a
/// [`crate::view::DisplayOnly`] witness whose field only `view` can fill — a card file that
/// reaches for the raw value stops at `E0603: tuple struct constructor DisplayOnly is private`.
/// The rest of the engine can still build one, so this is a fence around the card corpus, not a
/// proof about every caller: a future consumer inside `src/` that takes the raw value instead of
/// [`winning_card_info`] reinstates the last-one-wins bug this type exists to kill.
///
/// EQUALITY IS ORIGIN-SENSITIVE. The derive below compares `origin` as well as `value`, while the
/// only constructor reachable from a card file or a test — [`CardInfo::new`], through
/// [`Modifier::base_dp`] / [`Modifier::treated_as_digimon`] — always builds an
/// [`InfoOrigin::Timed`] one. So `mods.contains(&Modifier::base_dp(N))` silently reads FALSE
/// against a contribution the fold stamped [`InfoOrigin::Persistent`], with nothing in the failure
/// naming `origin` as the reason. No card produces a persistent `BaseDp` / `OverrideColors` /
/// `NameOverride` today, but the static `grants` slice of [`PersistentApply::Conditional`] can,
/// as can [`PersistentApply::SourceDpThresholdGrant`]
/// / [`PersistentApply::SourceDvCountThresholdGrant`]. For a contribution that MIGHT be persistent,
/// assert on the resolved value instead — [`winning_card_info`], or the `effective_dp` /
/// `base_dp_from` / `effective_colors` / `name_override_at` reads built on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardInfo<T> {
    value: T,
    origin: InfoOrigin,
    started: u64,
}

impl<T> CardInfo<T> {
    /// A contribution AS PRODUCED — [`InfoOrigin::Timed`]. Every producer builds one of these, and
    /// `PersistentScan::apply` promotes the ones it collected via [`Modifier::stamp_persistent`].
    /// The origin is therefore decided by WHICH HALF OF THE FOLD picked the contribution up, never
    /// by the card file that wrote it, so a card author has no way to get it wrong.
    pub(crate) const fn new(value: T) -> Self {
        CardInfo {
            value,
            origin: InfoOrigin::Timed,
            started: 0,
        }
    }

    /// See [`Modifier::stamp_persistent`] — the fold's one promotion.
    const fn stamp_persistent(&mut self, started: u64) {
        self.origin = InfoOrigin::Persistent;
        self.started = started;
    }

    const fn rank(&self, position: usize) -> (InfoOrigin, u64, usize) {
        (self.origin, self.started, position)
    }

    /// DISPLAY ONLY: the raw payload WITHOUT the §15-12-1-3 ranking. The one legitimate caller is
    /// `view.rs::modifier_view`, which projects EVERY contribution into the client's modifier list
    /// rather than resolving which one governs. Any read that answers "what IS this card's
    /// DP / name / colour" must go through [`winning_card_info`] (or the `effective_*` /
    /// `base_dp_from` / `name_override_at` reads built on it).
    pub(crate) fn for_display(self, _w: crate::view::DisplayOnly) -> T {
        self.value
    }
}

/// (§15-12-1-3 / §15-12-2-3): the winning value of ONE card-info competition in `mods` —
/// the contribution with the highest `(origin, start time, position)`, i.e. the latest-starting PERSISTENT one if any
/// persistent contributed and the last TIMED one otherwise. `None` when nothing contributed.
///
/// The ONE ranking. Every last-wins card-info read goes through it, so "a persistent effect's card
/// info always overwrites, and same-class info still overwrites by recency" is a property of one
/// function rather than of four consumers agreeing. Position is the index in the fold's own output,
/// which is why the ranking survives `drop_dormant_modifiers`' `retain`: a §15-15-5-silenced
/// contribution is simply not in `mods`.
///
/// One competition per QUANTITY-AND-CLAUSE, never across two: §15-12-1-3 ranks added info against
/// other added info and §15-12-2-3 changed info against other changes, and Q4865 confirms a timed
/// CHANGE still beats a persistent ADD of the same quantity (see `crate::state::base_dp_from`).
pub(crate) fn winning_card_info<T: Copy>(
    mods: &[Modifier],
    pick: impl Fn(&Modifier) -> Option<CardInfo<T>>,
) -> Option<T> {
    mods.iter()
        .enumerate()
        .filter_map(|(i, m)| pick(m).map(|c| (c.rank(i), c.value)))
        .max_by_key(|&(rank, _)| rank)
        .map(|(_, value)| value)
}

/// Which entries of `mods` are NOT in force — the display half of every "which contribution
/// governs" read ([`winning_card_info`] and [`crate::state::base_dp_from`]), for the inspector's
/// modifier list.
///
/// THREE reasons live under this one name, and the name is deliberately not "superseded": only the
/// first is a §15-12 competition.
///
/// 1. It lost its §15-12 competition — a later or persistent contribution of the same
///    kind overwrote it.
/// 2. It was never consulted — a treat-as behind a printed DP, or behind a "change the
///    original DP" that replaced the base it offered (Q4865).
/// 3. It has nothing to apply to — a DP delta, floor or change on a card with NO DP at
///    all. [`crate::effective_dp_from`] returns 0 before it reaches them, so they change nothing;
///    the inspector lists them (they ARE on the card) struck through.
///
/// The client is shown EVERY contribution (`view::modifier_view` projects the raw payload), and it
/// cannot re-derive which one governs: [`InfoOrigin`] never crosses the wire. So a losing "change
/// the original DP to 1000" sits beside the winning "…to 3000" as an equal, and the player is left
/// guessing which number the DP field came from.
///
/// SAME JUDGEMENT AS [`winning_card_info`], stated the other way round: a competition is one
/// `Modifier` variant (one quantity-and-clause each — §15-12-1-3 ranks added info only against
/// added info, §15-12-2-3 changes only against changes, and Q4865 keeps `BaseDp` and
/// `TreatedAsDigimon` in separate lanes), the rank is `(origin, start time, index)`, and an entry loses exactly
/// when its own competition holds a higher-ranked one. `dp_override_breakdown_tests` pins the two together.
///
/// A contribution also fails to be in force when it was never CONSULTED. `printed` is the
/// top card's printed DP, and [`crate::state::base_dp_from`] reads a [`Modifier::TreatedAsDigimon`]
/// only when there is none — §15-12-1 grants an original DP to a card that HAS no DP, so on a
/// printed-DP card the marker adds nothing. Without this the chip would read as the answer while the
/// DP field came from the printed value, and with two such markers one would even be struck to make
/// the other look decisive. No card in today's pool can produce it (`op_treat_tamer_as_digimon`
/// admits only Tamers; the two persistent granters name a Digi-Egg and Tamers), so this is the
/// display keeping a promise the card pool currently keeps for it.
///
/// Quadratic over a slice that holds a handful of modifiers, and only on the view path.
pub(crate) fn not_in_force(printed: Option<i32>, mods: &[Modifier]) -> Vec<bool> {
    // Reason 3. `effective_dp_from` bails with 0 the moment `base_dp_from` is `None`, so on a card
    // with no DP every DP-shaped modifier is inert. `TreatedAsDigimon` is the one exception BY
    // CONSTRUCTION: it is what a DP-less card's DP would come FROM, so it is never inert for want
    // of a DP — reason 2 above is what judges it.
    let has_dp = crate::base_dp_from(printed, mods).is_some();
    mods.iter()
        .enumerate()
        .map(|(i, m)| {
            if !has_dp
                && matches!(
                    m,
                    Modifier::Dp(_) | Modifier::MinDp(_) | Modifier::BaseDp(_)
                )
            {
                return true;
            }
            let Some(rank) = m.card_info_rank(i) else {
                return false;
            };
            // A treat-as supplies the base ONLY when nothing else does. `base_dp_from` reaches for
            // it after a printed DP and then lets a "change the original DP" replace whatever base
            // applied (Q4865), so its number is the base in exactly one case: no printed DP and no
            // change present. Otherwise the chip is showing a DP that governs nothing.
            //
            // This does NOT merge the two §15-12 lanes. Ranking stays per-clause — a persistent
            // treat-as still outranks a timed one, a `BaseDp` is never struck by a treat-as — and
            // the asymmetry here is the rule's own: the change replaces the add, never the reverse.
            if matches!(m, Modifier::TreatedAsDigimon(_))
                && (printed.is_some() || mods.iter().any(|o| matches!(o, Modifier::BaseDp(_))))
            {
                return true;
            }
            mods.iter().enumerate().any(|(j, other)| {
                discriminant(other) == discriminant(m)
                    && other.card_info_rank(j).is_some_and(|other| other > rank)
            })
        })
        .collect()
}

/// What a persistent effect contributes when active.
/// Which effects receive a carrier's DP-deletion threshold increase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DpDeletionCapScope {
    ThisDigimon,
    YourEffects,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    /// §15-12 / §2-5: add (or subtract) DP.
    Dp(i32),
    /// §15-12-2-3: replace original DP using the ranked [`winning_card_info`] contribution.
    BaseDp(CardInfo<i32>),
    /// §15-13 / §16: grant a keyword/property while active (e.g. inherited `<Blocker>`).
    Keyword(Property),
    /// EX6-031 Shakamon, Q3751/Q3752: a typed reader marker. While at least one active
    /// instance lands on a recipient, each negative ＜Security Attack＞ instance is read as
    /// its positive counterpart. It is deliberately not a keyword grant: the shared Security
    /// Attack iterator performs the per-instance transform after the normal modifier fold.
    FlipNegativeSecurityAttack,
    /// §15-1-3: a prohibiting (immunity) effect — "can't be deleted/attacked", etc.
    Immune(Immunity),
    /// A prohibiting effect on an *action* — "can't attack" / "can't block".
    Restrict(Restriction),
    /// ST13-05 Durandamon inherited: this Digimon (the CHECKER) "doesn't activate the [Security]
    /// effects of Option cards it checks" (§13-1-8-2 suppression). A marker modifier on the
    /// ATTACKER, read in `Sim::security_check`; the revealed Option is still trashed normally
    /// (§13-1-8-4). A prohibiting effect (§15-1-3).
    SuppressCheckedOptionSecurity,
    /// N3 (BT2-051 RustTyrannomon): §11-2-7 "this Digimon may also attack the
    /// opponent's unsuspended Digimon" — a POSITIVE permission relaxing the §11-2-7-1
    /// "suspended only" target rule, read in `Sim::may_attack_unsuspended`. Surfaced from the
    /// ST12-08 one-shot `BuffKind::AttackUnsuspended` AND from a board-static `Persistent`
    /// (RustTyrannomon "[Your Turn] when you have a green Tamer in play"), so the two share the
    /// one `collect_modifiers` read (a marker, never a continuous DP/keyword). M7 (
    /// BT7-095 Blue Hawaii Death): the payload [`AttackUnsuspendedScope`] NARROWS which
    /// unsuspended targets the permission opens — `Any` (the BT2-051/ST12-08 broad permission)
    /// or `NoDigivolutionCards` (only unsuspended Digimon with no digivolution cards). One
    /// parameterized marker, not two parallel variants.
    AttackUnsuspended(AttackUnsuspendedScope),
    /// NEW-2 (EX11-062 Shoto Kazama): §16-33 "your ＜Vortex＞ can also attack players" — a
    /// POSITIVE permission that WIDENS the ＜Vortex＞ end-of-turn window (normally opponent-Digimon
    /// only) to also offer the opponent PLAYER as a target. A pure marker (no DP/keyword/immunity),
    /// read ONLY in `Sim::vortex_step` through the single `collect_modifiers` fold
    /// (`Sim::may_vortex_attack_player`) — the exact single-surface discipline as `AttackUnsuspended`.
    /// Granted board-wide (`Scope::YourAll`) under a board condition; inert on any Digimon without
    /// ＜Vortex＞ (`vortex_step` only iterates ＜Vortex＞ holders, so the marker never affects a
    /// non-Vortex attacker).
    VortexAttackPlayer,
    /// Only attacks declared by Blitz may use this permission.
    BlitzAttackUnsuspended,
    /// NEW-6 (EX11-070 Unchained inherited): "[All Turns] This Digimon … can't have less than
    /// 1000 DP" (§2-5, Q5941) — a DP FLOOR. Applied in the single `effective_dp_from` fold AFTER the
    /// printed base + all `Dp` deltas (and the §17-1-3-1 `.max(0)`): the effective DP is raised to at
    /// least the floor while the modifier is active. Multiple floors → the highest wins. Distinct from
    /// `BaseDp` (which OVERRIDES the base and lets deltas subtract below it); a floor only clamps the
    /// final result up. Off a DP-less top (printed `None`, a Tamer/Digi-Egg) it is inert (that path
    /// returns 0 before the floor — the grant only ever reaches a `[Maquinamon]`-in-text Digimon).
    MinDp(i32),
    /// NEW-5 (BT3-014 Silphymon / BT3-040 Shakkoumon): "[Your Turn] this Digimon is
    /// ALSO treated as [colour]" (§2-2). An ADDED instance-level colour (turn-conditional via the
    /// printing `Persistent`'s `TurnScope`). Consumed by the single-source `effective_colors`
    /// (state.rs) — printed `def.colors` ∪ every `AddColor` — through which every "effective
    /// colour" read routes (`Scope::YourColor`, field colour filter, §4-22 colour requirement,
    /// §8-1-2-1 digivolve source-colour line). Off-field zone reads keep the printed `def.colors`.
    AddColor(Color),
    /// Add a trait while the granting effect applies; traits form a set, not a ranked scalar.
    AddTrait(&'static str),
    /// Add a trigger timing without copying the effect or changing its usage identity.
    AddTiming { from: When, added: When },
    /// M4 (BT7-055 Ebonwumon): a granted "[Your Turn] you must trash 1 card in your hand
    /// to unsuspend this Digimon" tax. A MARKER (no DP/keyword) read in the single `Sim::unsuspend`
    /// choke. The COUNT of `UnsuspendTax` modifiers `collect_modifiers` returns on an instance = how
    /// many cards must be trashed to unsuspend it — so two copies of the granting source naturally
    /// stack to a 2-card tax (Q1600), with NO bespoke counting field.
    UnsuspendTax,
    /// Added only to printed numeric DP-deletion thresholds (Q7224/Q7225).
    DpDeletionCapBonus {
        amount: i32,
        scope: DpDeletionCapScope,
    },
    /// M9b / C1 (BT10-111 Shoutmon King): a per-instance "this Digimon may replace 1 of the
    /// DigiXros requirements this turn" wildcard permission. A MARKER (no DP/keyword), surfaced from
    /// the one-shot [`crate::BuffKind::XrosWildcard`] so the DigiXros site reads it through the single
    /// `collect_modifiers` fold (`Sim::has_xros_wildcard`) instead of a buff side-channel — the same
    /// single-surface discipline as `UnsuspendTax` / `AttackUnsuspended`. Read ONLY at the §7-2
    /// DigiXros material-fit site; contributes nothing continuous (it is not a DP/keyword/immunity).
    XrosWildcard,
    /// M1 (BT11-043 KingSukamon): OVERRIDE the §2-2 ORIGINAL COLOUR of a Digimon to exactly
    /// this [`ColorSet`] (Q2080: "original colour is white"). REPLACES printed `def.colors` ∪ every
    /// [`Modifier::AddColor`] in the single-source [`crate::effective_colors`] (when several override,
    /// the §15-12-2-3 winner replaces — see below) — distinct from `AddColor`, which only ADDS. A `Copy` bitset so the
    /// `Modifier` stays `Copy`; comes ONLY from a [`crate::BuffKind::OverrideCardInfo`] (the buff
    /// stores the serde-safe owned `Vec<Color>`, folded into the bitset). The NAME half rides
    /// [`Modifier::NameOverride`]; the DP half reuses [`Modifier::BaseDp`]. Ranked by
    /// §15-12-2-3 like its two siblings, so a persistent colour override outranks a timed one
    /// regardless of fold order.
    OverrideColors(CardInfo<ColorSet>),
    /// (§15-15-5, Q4303/Q4306): the NAME half of a [`crate::BuffKind::OverrideCardInfo`],
    /// carried as a `Copy` handle to the `String` that stays on the buff. Before this it was read
    /// straight off the buff by a free `name_override`, out of the read-time gate's reach — so the
    /// WHOLE `OverrideCardInfo` buff had to be excluded from gating (a rename that outlived the DP
    /// and colour it arrived with, once the target later gained "isn't affected by your opponent's
    /// effects"). Now all three halves push into the SAME contiguous `out` range
    /// ([`crate::state::push_buff_modifiers`]), so §15-15-5 silences and restores them as one unit —
    /// exactly [`crate::state::buff_kind_is_gateable`]'s one remaining exception, `Immune`, and no
    /// second one. Resolved by [`crate::name_override_at`] at whatever [`crate::state::ReadDepth`]
    /// the caller is reading at, the same budgeted family as [`Self::OverrideColors`] / [`Self::BaseDp`]
    /// and the same §15-12-2-3 ranking.
    NameOverride(CardInfo<NameSlot>),
    /// N4 (BT12-092 Marcus Damon): the carrying TAMER instance is "also treated as a Digimon
    /// with this DP for the turn" (§4-3). A MARKER+DP read by the ONE instance-aware
    /// [`crate::is_field_digimon`] (so the Tamer counts as a field Digimon for attack/target/§17) and
    /// by `effective_dp_from` (the DP base when the top card prints no DP — so a §17-1-3-1 0-DP rule
    /// deletion applies, Q2230). Comes ONLY from a [`crate::BuffKind::TreatTamerAsDigimon`]. A normal
    /// printed-DP Digimon never carries this (its DP comes from `def.dp`), so it cannot leak DP onto a
    /// real Digimon — it is consulted as a DP base ONLY when there is no printed DP. The
    /// §15-12-1-3 exception makes a PERSISTENT treat-as (BT25-104, BT22-007) outrank a timed one
    /// (BT12-092 and friends) whichever the fold collected first, and outrank a timed
    /// [`Self::BaseDp`] contesting the same DP-less card's base (Q6506).
    TreatedAsDigimon(CardInfo<i32>),
    /// Q2647/Q2648: a field-instance cost delta, summed and floored at zero.
    /// Off-field cards retain printed cost; §7-1-3 play-time reductions are separate (Q1785).
    PlayCost(i32),
    /// (l3 H5, BT9-109 X Antibody inherited, Q1920/Q1922/Q1923): "Effects can't trash
    /// [X Antibody] in this Digimon's digivolution cards" — a per-POSITION, ANY-source guard on the
    /// carrier's digivolution under-cards, the finer-grained sibling of
    /// [`Immunity::DigivolutionTrashByEffects`] (which is whole-stack and opponent-source only).
    /// Collected on the CARRIER instance (BT9-109 declares it as an `ActiveAt::Inherited` +
    /// `Scope::This` persistent, so it is live exactly while the card sits buried) and read through
    /// budgeted Board digivolution-trash reader, shared by cost declarations and resolution.
    /// Ordinary effect targets remain selectable when protected (§15-15-5); optional cost
    /// choices cannot select an unpayable card (§15-7-4). An under-card whose
    /// printed def the payload [`UnderCardGuard`] protects is SKIPPED by those trashes — from ANY
    /// player's effect, own costs included (Q1923) — while §4-7-8 whole-stack leaves, top-card
    /// peels (`TrashTopOfStack` / ＜De-Digivolve＞), non-trash moves, and §17 rule trims
    /// (`source == None`) are untouched. Produced only by a `Persistent`, never serialized.
    ///
    /// ⚠️ WHY ＜De-Digivolve＞ IS NOT GATED, precisely. Because a peel is not a
    /// digivolution-card trash at all. Q4563 separates the two categories in one answer —
    /// ＜De-Digivolve＞ removes the cards 「上に重ねられている」, an effect that trashes digivolution
    /// cards removes the ones 「下に重ねられている」 — and this guard is worded about the latter
    /// ("effects can't trash [X Antibody] in this Digimon's **digivolution cards**"). A peel only
    /// ever takes the ACTIVE TOP, which by §4-3-2 is not a digivolution card, so the guard has
    /// nothing to protect there whatever the protected card's level. (§16-12's own level-3 floor
    /// is a second, independent reason BT9-109 is never peeled: it is an Option with no printed
    /// level, read as 0, so the peel halts the moment it would surface.) This supersedes the older
    /// note here, which cited Q1920 for the claim that a ＜De-Digivolve＞ trash is an effect trash
    /// of digivolution cards and rested the whole argument on "the protected card has no level ≥ 4".
    /// Q1921 adds that a surfaced card which cannot stand alone is trashed there by RULE, together
    /// with what is left beneath it (the §17-1-3-2-2 sweep in `Sim::is_trash_target`).
    /// That trash is outside this guard by construction — it is the RULES trashing, and the guard
    /// bars 「効果で破棄できない」 — so the protected card leaves with the stack.
    UnderCardTrashGuard(UnderCardGuard),
}

impl Modifier {
    /// The [`InfoOrigin`] of this modifier's §15-12 card-info contribution — `None` when
    /// it carries none.
    ///
    /// EXHAUSTIVE ON PURPOSE, and it partitions the enum exactly as [`Modifier::stamp_persistent`]
    /// does: those are the two halves of one fact (a contribution that can be STAMPED persistent is
    /// a contribution that must be RANKED). A `_ => None` arm here would let the next
    /// [`CardInfo`]-carrying variant be stamped and then quietly render as an equal chip beside the
    /// one governing it — the exact defect this ranking exists to close.
    pub(crate) const fn card_info_rank(&self, position: usize) -> Option<(InfoOrigin, u64, usize)> {
        match self {
            Modifier::BaseDp(c) => Some(c.rank(position)),
            Modifier::TreatedAsDigimon(c) => Some(c.rank(position)),
            Modifier::OverrideColors(c) => Some(c.rank(position)),
            Modifier::NameOverride(c) => Some(c.rank(position)),
            Modifier::Dp(_)
            | Modifier::MinDp(_)
            | Modifier::PlayCost(_)
            | Modifier::DpDeletionCapBonus { .. }
            | Modifier::AddColor(_)
            | Modifier::AddTrait(_)
            | Modifier::AddTiming { .. }
            | Modifier::Keyword(_)
            | Modifier::FlipNegativeSecurityAttack
            | Modifier::Immune(_)
            | Modifier::Restrict(_)
            | Modifier::SuppressCheckedOptionSecurity
            | Modifier::AttackUnsuspended(_)
            | Modifier::BlitzAttackUnsuspended
            | Modifier::VortexAttackPlayer
            | Modifier::UnsuspendTax
            | Modifier::XrosWildcard
            | Modifier::UnderCardTrashGuard(_) => None,
        }
    }

    /// A "change the original DP to `v`" contribution. `const` so it can sit
    /// in a `&'static [Modifier]` grant list. The [`InfoOrigin`] is NOT a parameter — see
    /// [`Modifier::stamp_persistent`].
    pub const fn base_dp(v: i32) -> Modifier {
        Modifier::BaseDp(CardInfo::new(v))
    }

    /// N4 / : an "is also treated as a Digimon with `dp` DP" contribution.
    /// `const` for the same reason as [`Modifier::base_dp`]; the [`InfoOrigin`] is not a parameter.
    pub const fn treated_as_digimon(dp: i32) -> Modifier {
        Modifier::TreatedAsDigimon(CardInfo::new(dp))
    }

    /// (§15-12-1-3 / §15-12-2-3): mark this contribution as coming from a PERSISTENT
    /// effect. Called by `PersistentScan::apply` over the range one persistent entry just pushed —
    /// the ONE path a persistent contribution has into the fold — so the class is decided by where
    /// the fold found the contribution, never by the card file that produced it.
    ///
    /// The match is EXHAUSTIVE with no wildcard on purpose: adding a `Modifier` variant does not
    /// compile until its author has said whether it is §15-12 card info (ranked) or not (a DP
    /// delta, a keyword, an immunity, a marker — all order-independent, so nothing to stamp).
    #[cfg(test)]
    pub(crate) fn stamp_persistent(&mut self) {
        self.stamp_persistent_at(0);
    }

    pub(crate) fn stamp_persistent_at(&mut self, started: u64) {
        match self {
            // The §15-12 card-info axes: original DP (added or changed), original colours,
            // original name.
            Modifier::BaseDp(c) => c.stamp_persistent(started),
            Modifier::TreatedAsDigimon(c) => c.stamp_persistent(started),
            Modifier::OverrideColors(c) => c.stamp_persistent(started),
            Modifier::NameOverride(c) => c.stamp_persistent(started),
            // Not card info: summed / max-ed values, set unions, and markers whose only question is
            // "is one present". §15-12-1-3 has nothing to say about any of them.
            Modifier::Dp(_)
            | Modifier::MinDp(_)
            | Modifier::PlayCost(_)
            | Modifier::DpDeletionCapBonus { .. }
            | Modifier::AddColor(_)
            | Modifier::AddTrait(_)
            | Modifier::AddTiming { .. }
            | Modifier::Keyword(_)
            | Modifier::FlipNegativeSecurityAttack
            | Modifier::Immune(_)
            | Modifier::Restrict(_)
            | Modifier::SuppressCheckedOptionSecurity
            | Modifier::AttackUnsuspended(_)
            | Modifier::BlitzAttackUnsuspended
            | Modifier::VortexAttackPlayer
            | Modifier::UnsuspendTax
            | Modifier::XrosWildcard
            | Modifier::UnderCardTrashGuard(_) => {}
        }
    }
}

/// M1: a `Copy` set of the seven §2-2 [`Color`]s as a bitset — the carrier for
/// [`Modifier::OverrideColors`] (a `Modifier` must stay `Copy`, so it can't hold a `Vec<Color>`).
/// Built from the serde-safe owned `Vec<Color>` on [`crate::BuffKind::OverrideCardInfo`] at fold
/// time; iterated back into the override colour list in `effective_colors`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorSet(u8);

impl ColorSet {
    fn bit(c: Color) -> u8 {
        // Stable bit per colour (the enum has 7 variants; order is irrelevant to correctness).
        match c {
            Color::Red => 1 << 0,
            Color::Blue => 1 << 1,
            Color::Yellow => 1 << 2,
            Color::Green => 1 << 3,
            Color::Black => 1 << 4,
            Color::Purple => 1 << 5,
            Color::White => 1 << 6,
        }
    }
    /// Fold an owned colour list into the bitset (deduping is implicit — a bit is set at most once).
    pub fn from_colors(colors: &[Color]) -> Self {
        ColorSet(colors.iter().fold(0, |acc, &c| acc | Self::bit(c)))
    }
    /// Expand back into a deterministic [`Color`] list (enum order) for the REPLACE branch.
    pub fn to_colors(self) -> Vec<Color> {
        const ALL: [Color; 7] = [
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ];
        ALL.into_iter()
            .filter(|&c| self.0 & Self::bit(c) != 0)
            .collect()
    }
}

/// A `Copy` handle to the name `String` of a [`crate::BuffKind::OverrideCardInfo`] — the
/// index of that buff inside the RECIPIENT instance's own `buffs` list, which is the only list the
/// fold that produced the [`Modifier::NameOverride`] ever walked.
///
/// A handle rather than a new instance-keyed name table on [`crate::Game`], because the buff
/// already owns the `String`, already carries its [`crate::EffectProvenance`], and already ages
/// out: a second table would be new SERIALIZED state that has to be kept in step with the buff's
/// lifetime (and migrated into existing saves) to say nothing more than "buffs[i]" says.
///
/// Resolution is `buffs.get(index)` — an out-of-range handle (a fold and a mutation racing, which
/// is not possible today) yields `None`, never a panic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameSlot(u32);

impl NameSlot {
    /// `usize` → handle. An index past `u32::MAX` cannot exist (it would need 4 billion buffs on
    /// one instance) and saturates rather than truncating, so it can only ever fail to resolve.
    pub(crate) fn new(index: usize) -> Self {
        NameSlot(u32::try_from(index).unwrap_or(u32::MAX))
    }
    pub(crate) fn index(self) -> usize {
        self.0 as usize
    }
}

/// M7: which unsuspended attack targets a [`Modifier::AttackUnsuspended`] /
/// [`crate::BuffKind::AttackUnsuspended`] permission opens (§11-2-7-1 relaxation). `Serialize` so it
/// can ride in the `BuffKind` (which lives in [`crate::Game`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackUnsuspendedScope {
    /// "may also attack the opponent's UNSUSPENDED Digimon" — any unsuspended target (BT2-051
    /// RustTyrannomon, ST12-08 SaviorHuckmon, BT4-090, BT5-017, BT6-093).
    Any,
    /// M7 (BT7-095 Blue Hawaii Death): "may also attack unsuspended Digimon WITH NO digivolution
    /// cards" — only an unsuspended target whose stack has no digivolution cards (`stack.len() <= 1`).
    NoDigivolutionCards,
    /// EX1-061: the target must have a level at or below this limit.
    LevelAtMost(u8),
}

/// A protection a continuous effect can confer (§15-1-3 prohibiting effects take
/// precedence over enabling ones). `Serialize`/`Deserialize` so it can ride in a
/// serializable [`Op::GrantImmunity`] / [`crate::BuffKind::Immune`] timed grant (ST13-14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Immunity {
    /// Cannot leave the battle area except by deletion (Q2642).
    NonDeletionLeave,
    /// Can't be deleted by anything.
    Deletion,
    /// Can't be deleted **by effects** (a lost battle still deletes it).
    DeletionByEffects,
    /// Effects cannot trash this whole Digimon (Q4745); rule processing is unaffected.
    TrashByEffects,
    /// G2 (BT14-028 ShogunGekomon, Q2396/Q2397): "can't be deleted **in battle**". The
    /// battle-only mirror of [`Self::DeletionByEffects`] — enforced in `protected_from_deletion`
    /// ONLY when `cause == Cause::Battle` (§14 battle loss, INCLUDING the §13-1-8-3 Security-Digimon
    /// battle, Q2396). An EFFECT deletion (`Cause::Effect`) or a §17 DP→0 rule check (`Cause::DpZero`)
    /// is unaffected (Q2397). Narrower than the board-wide `no_battle_deletion_this_turn` rule flag
    /// (that gates EVERY Digimon's battle deletion for the turn); this is a per-instance grant.
    DeletionInBattle,
    /// Can't be chosen as an attack target (§11-2-7).
    BeingAttacked,
    /// ST13-14 box1 / general: can't be **returned to hand or deck by effects** (the "leave the
    /// field by an effect" family — `Op::ReturnToHand` / `Op::ReturnToDeckBottom` /
    /// `Op::FieldToSecurity`). A battle/rule departure is unaffected. §15-1-3 prohibiting effect.
    ReturnByEffects,
    /// ST13-14 BryweLudramon inherited: "[Opponent's Turn] while this is [RagnaLoardmon], it isn't
    /// affected by the effects of your opponent's Digimon" (§15-1-3 prohibiting). Enforced ONLY
    /// against an op whose currently-resolving effect SOURCE is a **Digimon** controlled by this
    /// instance's OWNER's opponent — narrow but correct (see `Sim::immune_to_current_effect`).
    OpponentDigimonEffects,
    /// Negative DP modifiers are inactive while this immunity applies.
    DpReduction,
    /// M6 (BT11-069 MetalGreymon (X Antibody)): "this Digimon isn't affected by
    /// ＜De-Digivolve＞ effects" (§15-1-3 prohibiting). Enforced ONLY at the `Op::DeDigivolve`
    /// handler — a target carrying it is skipped (no cards trashed from its stack). Q5628: a
    /// "for each …" printing issues one op per instance, so an immunity gained part-way through
    /// stops the later ones. UNCONDITIONAL
    /// for the duration (not source-scoped like `OpponentDigimonEffects`): the printed wording
    /// names the *effect kind*, not the source player, so even a same-side ＜De-Digivolve＞ would
    /// be ignored (none ships, but the rule is the literal text). Other "DP reduced / returned /
    /// deleted" ops are NOT gated — ＜De-Digivolve＞ only.
    DeDigivolve,
    /// M7 (BT11-093 Yuuya Kuga box2): "this Digimon isn't affected by your opponent's
    /// Option cards" (§15-1-3 prohibiting). The Option mirror of [`Self::OpponentDigimonEffects`]:
    /// enforced ONLY against an op whose currently-resolving effect SOURCE is an **Option** card
    /// controlled by this instance's OWNER's opponent (the Option branch of
    /// `Sim::immune_to_current_effect`; there has never been a separate function). A
    /// battle/rule departure, an own-side effect, or a Digimon/Tamer-sourced effect never trips it.
    OpponentOptionEffects,
    /// (BT13-088 Belphemon: Sleep Mode): "this Digimon isn't affected by your opponent's
    /// effects" — the BROAD form covering EVERY opponent-controlled effect source (Digimon, Tamer,
    /// AND Option), not just Digimon ([`Self::OpponentDigimonEffects`]) or Option
    /// ([`Self::OpponentOptionEffects`]). Enforced against any op whose currently-resolving effect
    /// SOURCE is controlled by this instance's OWNER's opponent, regardless of the source card type
    /// (see `Sim::immune_to_current_effect`).
    OpponentAllEffects,
    /// Effects of either player's chosen category, except effects from this same instance (Q4003).
    OtherEffectsOfType(CardType),
    /// Opponent effects cannot return individual stacked cards; whole-Digimon returns still work.
    StackReturnByOpponentEffects,
    /// N5 (BT21-060 Destromon, Q4563): "until your opponent's turn ends, THEIR effects can't
    /// trash this Digimon's STACKED CARDS" (§15-1-3 prohibiting). Protects BOTH the active top AND the
    /// under (digivolution) cards (Q4563), OPPONENT-source only, time-boxed (`UntilNextTurn`). Enforced
    /// ONCE, at the protection checkpoint ahead of the op dispatcher, for the seven ops that take cards
    /// off a stack — `TrashBottomDigivolution`, `TrashChosenDigivolution`, `TrashTopDigivolution`,
    /// `TrashDigivolutionAt`, `TrashBottomFacedownDigivolution`, `TrashTopOfStack`, and `DeDigivolve`
    /// (which trashes the top) — via the
    /// source-scoped [`Sim::immune_to_stack_trash`] (opponent-controlled effect only, ANY card type,
    /// like [`Self::OpponentAllEffects`] but limited to the trash-stacked ops, NOT a blanket
    /// effect-immunity). An OWN-side §17 trim or a self ＜Save＞/＜Digi-Burst＞ cost (`source` own or
    /// `None`) is unaffected — the immunity names "their effects", not all trashing.
    DigivolutionTrashByEffects,
    /// N7 (BT23-033/044/054): "can't be returned to hands or decks by your OPPONENT's
    /// effects" — the opponent-source-scoped form of [`Self::ReturnByEffects`]. Enforced at the
    /// same "leave the field by an effect" ops (`Op::ReturnToHand` / `Op::ReturnToDeckBottom` /
    /// `Op::FieldToSecurity`) but ONLY when the resolving effect's controller is the protected
    /// instance's OWNER's opponent (the `immune_to_current_effect` source-owner gate). The scope
    /// is load-bearing in-set: BT23-084/090 pay costs by returning YOUR OWN [Hudie] Digimon to
    /// hand — an unconditional immunity would wrongly block that own-side cost payment.
    ReturnByOpponentEffects,
    /// Suppresses negative DP modifiers from the opponent's effects.
    DpReductionByOpponentEffects,
    /// N7 (BT23-033 [Link Effect]): "their effects can't … affect it with
    /// ＜De-Digivolve＞ effects" — the opponent-source-scoped form of [`Self::DeDigivolve`].
    /// Enforced ONLY at the single `Op::DeDigivolve` handler, and only against an
    /// opponent-controlled effect (unlike the unconditional form, an own-side ＜De-Digivolve＞ still
    /// applies). ("The two handlers" was written when a second ＜De-Digivolve＞ op was planned;
    /// Kept one op — an N-instance printing issues N `max: 1` ops through this same arm.)
    DeDigivolveByOpponentEffects,
    /// (BT8-069 Ouryumon): "can't be deleted by your OPPONENT's effects" — the
    /// opponent-source-scoped form of [`Self::DeletionByEffects`]. Enforced in
    /// `Sim::protected_from_deletion` against an EFFECT deletion (`Cause::Effect`/`Overclock`)
    /// whose authoritative cause-player (`by_player`, the same channel the ST13-14 narrow
    /// immunity reads) is the protected instance's OWNER's opponent. The scope is load-bearing:
    /// "delete 1 of your Digimon" COSTS and own-side effect deletions are printed all over the
    /// pool and must keep working inside the window. A §17 0-DP rule-check deletion carries
    /// `by_player: None` (a rule deletion is not "an opponent's effect" — the same doctrine as
    /// the ST13-14 gate), so unlike the unscoped form this one does not gate `Cause::DpZero`.
    DeletionByOpponentEffects,
}

/// (l3 H5, BT9-109 X Antibody): WHICH digivolution under-cards a
/// [`Modifier::UnderCardTrashGuard`] protects — the per-POSITION criterion that
/// [`Immunity::DigivolutionTrashByEffects`] (whole-stack, opponent-only) cannot express.
/// Declarative data (not an `fn` pointer), so the guard stays comparable and cannot smuggle
/// an arbitrary board read into the trash handlers. NOT an `Immunity` variant on purpose:
/// `Immunity` is `Serialize`/`Deserialize` (it rides in `BuffKind::Immune` timed grants) and a
/// `&'static str` cannot round-trip through serde — this guard comes ONLY from a [`Persistent`]
/// (recomputed on read, never serialized), which is exactly the shape BT9-109's inherited
/// `[All Turns]` box needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnderCardGuard {
    /// §2-3-1-2 bare-bracket name reference ("Effects can't trash [X Antibody] …"): protects an
    /// under-card whose name IS the given name — printed name OR an `also_named` alias (§2-3-4-3,
    /// so EX5-070's "(Rule) Name: Also treated as [X Antibody]" is covered), never a mere
    /// name-contains or a trait match (Q1899/Q1902/Q1834: the [X-Antibody] TRAIT does NOT count).
    NameIs(&'static crate::NameRef),
}

impl UnderCardGuard {
    /// Whether this guard protects the under-card `def` (a stack card has no live instance, so
    /// the read is the printed definition — the same doctrine as every under-card name gate).
    pub fn protects(&self, def: &CardDef) -> bool {
        match self {
            UnderCardGuard::NameIs(query) => query.matches(def),
        }
    }
}

/// An action a prohibiting effect forbids a Digimon from taking ("can't attack or
/// block until …"). Serializable because it rides in a runtime [`crate::Buff`] /
/// [`Op::Restrict`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Restriction {
    /// Q3878–Q3880: declaration only; target-switch effects remain legal.
    OnlyAttackSuspended,
    /// §11-1-2: can't declare an attack (against anything).
    Attack,
    /// §12-1: can't be declared as a Blocker.
    Block,
    /// O2 / §11-2-7: can't declare an attack **against a player** — but may still attack a
    /// Digimon. A strict subset of [`Restriction::Attack`], gated only when the declared
    /// [`crate::AttackTarget`] is `Player` (e.g. ST7-04 Biyomon "[Your Turn] This Digimon
    /// can't attack players").
    AttackPlayers,
    /// N9 (BT23-051 Golemon) §11-2-7: can't declare an attack **against a Digimon** —
    /// but may still attack the player. The Digimon-target mirror of
    /// [`Self::AttackPlayers`], gated in `attack_legal` only when the declared
    /// [`crate::AttackTarget`] is `Digimon` ("[Your Turn] This Digimon can't attack your
    /// opponent's Digimon").
    AttackDigimon,
    /// §12-1-1: "this Digimon is unblockable" — the opponent can't switch the attack's target
    /// to a `<Blocker>` against this **attacking** Digimon, so no block can be declared. Like
    /// [`Restriction::AttackPlayers`] this restricts the attacker itself; it is read from the
    /// attacker's modifiers during block timing (e.g. ST8-09 Slayerdramon "[Your Turn] This
    /// Digimon is unblockable").
    Unblockable,
    /// §12-1-1 (BT1-034 Ikkakumon): "this Digimon can't be blocked by your opponent's
    /// Digimon **with no digivolution cards**" — a SUBSET of [`Restriction::Unblockable`]. Read
    /// from the ATTACKER's modifiers during block timing; a candidate Blocker with no digivolution
    /// cards (`stack.len() <= 1`) is excluded, while a Blocker that HAS digivolution cards can
    /// still block. Printed as an inherited `[Your Turn]` `Persistent` → `Modifier::Restrict`.
    UnblockableByNoDigivolutionCards,
    /// §6-2-1 "can't unsuspend until …": this instance is skipped (kept suspended) during its
    /// owner's unsuspend phase — both the turn-player unsuspend sweep AND the ＜Reboot＞ non-turn
    /// unsuspend. The marker rides the same `Op::Restrict` / `collect_modifiers` path; the
    /// unsuspend loop reads `restricted(iid, Unsuspend)`. ST17-08 MegaGargomon / ST17-12.
    Unsuspend,
    /// "can't digivolve until …": this instance can't be a digivolution SOURCE (no standard /
    /// DNA / burst / app-fusion digivolve off it). Read by the digivolve legality functions
    /// (`digivolve_costs` / `dna_cost` / `burst_cost` / `app_fusion_plan`). ST17-08 MegaGargomon.
    Digivolve,
    /// Prohibits a destination level, including DNA digivolution (Q3434).
    DigivolveToLevel(u8),
    /// N8 (ST22-09): "can't suspend until …" — a §15-1-3 prohibiting effect on a Digimon OR
    /// Tamer. Four enforcement points: `Sim::suspend` no-ops (the hard backstop covering
    /// `Op::Suspend` and every keyword cost), §11-2-5 a suspending attack can't be DECLARED
    /// (`attack_legal` — an ＜Overclock＞ "without suspending" attack is exempt), §12-1-4 it
    /// can't be a blocker (blocking suspends, §12-1-7), and "by suspending X" costs are
    /// unpayable (§15-7-2 fail-closed — the engine cost sites filter candidates; per-card
    /// costs gate via `Ctx::restricted`).
    Suspend,
    /// N7 (ST22-04): "this Digimon can't activate its `[When Digivolving]` effects until …" —
    /// a §15-1-3 prohibiting effect. Enforced at the single self-trigger enqueue in
    /// `Sim::emit_digivolved`: the digivolving instance's own `When::WhenDigivolving` effects
    /// (printed + inherited + installed) are not enqueued. OTHER cards' `WhenYouDigivolve`
    /// broadcasts still fire — those are not the restricted Digimon's `[When Digivolving]`
    /// effects, the restriction reads "this Digimon can't activate".
    WhenDigivolvingEffects,
    /// M11 (BT10-042 Venusmon): "this Digimon can't activate its `[When Attacking]`
    /// effects" — the §11-2-7 mirror of [`Restriction::WhenDigivolvingEffects`]. A §15-1-3
    /// prohibiting effect enforced at the single self-trigger enqueue in `Sim::emit_attacking`
    /// (the attacker's own `When::WhenAttacking` self-trigger is skipped). The BROADCAST
    /// `When::WhenYouAttack` / `When::WhenOpponentAttacks` halves still fire — those are not the
    /// restricted Digimon's own `[When Attacking]` effects (Q1970: "when this Digimon attacks"
    /// effects are not `[When Attacking]` effects and are unaffected).
    WhenAttackingEffects,
    /// N4 (BT20-037 Chaosmon: Valdur Arm) §15-1-3: "[this Digimon / Tamer] can't activate
    /// its `[On Play]` effects" — a prohibiting effect on a Digimon OR Tamer (Q4718). Enforced at the
    /// single `[On Play]` self-trigger choke in `Sim::emit_trigger`: when the played card carries this
    /// restriction its OWN `When::OnPlay` self-trigger (`Event::Played`, subject-keyed) is not
    /// enqueued. The mirror of [`Restriction::WhenDigivolvingEffects`] for the play timing — a
    /// `[When Digivolving]` activation of a combined `[On Play] [When Digivolving]` box still fires
    /// (that is a digivolve activation via `Event::Digivolved`, not an `[On Play]` one), and other
    /// cards' "when a Digimon is played" broadcasts are likewise unaffected.
    OnPlayEffects,
    /// §11-2-7-2/3 (Q6081 / Q2280): "this Digimon's attack target can't change" — since
    /// The ONLY representation of that printed line. Read from the
    /// **ATTACKER** (the printed subject is "*this* Digimon's attack target"), and read at exactly
    /// one place: `Sim::attack_target_locked`, the reader behind the single switch choke
    /// `Sim::set_current_target` — so it covers all three §11-2-7-2/3 retargets at once (the
    /// ＜Raid＞ re-target, the `Op::SwitchAttackTarget` effect switch, and the §12-1-1 block
    /// switch), including switches driven by the attacker's OWN side (Q6081).
    ///
    /// STRICTLY STRONGER than [`Restriction::Unblockable`], and deliberately NOT merged with it:
    /// ＜Unblockable＞ ("can't be blocked", ST8-09) bars only the §12-1-1 blocker switch and leaves
    /// an effect / ＜Raid＞ retarget legal, so the two stay separate `Modifier::Restrict` values
    /// that the block-timing gate ORs together.
    ///
    /// Why a restriction and not a per-attack flag: every printed instance of this
    /// line states a span WIDER than one attack — `[Your Turn]` continuous (12 cards, e.g.
    /// BT19-023 / AD1-012 / EX7-022), "for the turn" (BT13-029), or "until the end of the turn"
    /// (AD1-011). None says "this attack". A per-attack flag could only be raised from a
    /// `[When Attacking]` context, which both truncated the printed span and re-sampled the
    /// card's condition at every declaration; a live restriction spans exactly what the card
    /// prints and is re-read at the switch, so a lock gained or lost mid-attack is honoured.
    AttackTargetChange,
}

/// Read-only context for recomputing a persistent effect (§15-8-2).
pub struct PersistentCtx<'a> {
    pub game: CardBoard<'a>,
    pub registry: CardReader<'a>,
    pub self_iid: Option<InstanceRef>,
    pub controller: Pid,
    source_iid: Iid,
}

impl<'a> PersistentCtx<'a> {
    pub fn this_instance(&self) -> Option<CardInstanceRead<'a>> {
        self.self_iid
            .as_ref()
            .and_then(|iid| self.game.instance(iid))
    }
    pub fn this_card(&self) -> Option<FieldCard<'a>> {
        self.self_iid
            .as_ref()
            .and_then(|iid| self.game.live_top(self.registry, iid))
    }

    fn card_count(&self, value: usize) -> CardCount<'a> {
        CardCount {
            game: self.game.runtime().raw(),
            value,
        }
    }

    pub fn count_matching(&self, filter: InstanceFilter) -> CardCount<'a> {
        self.card_count(self.matching(filter).len())
    }

    pub fn count_battle(
        &self,
        side: Side,
        mut accepts: impl FnMut(CardInstanceRead<'a>) -> bool,
    ) -> CardCount<'a> {
        let count = (0..2)
            .filter(|&pid| match side {
                Side::Yours => pid == self.controller,
                Side::Opponent => self.controller < 2 && pid != self.controller,
                Side::Either => self.controller < 2,
            })
            .flat_map(|pid| self.game.battle(pid))
            .filter(|instance| accepts(*instance))
            .count();
        self.card_count(count)
    }

    pub fn count_under(
        &self,
        iid: &InstanceRef,
        mut accepts: impl FnMut(usize, LiveCard<'static>) -> bool,
    ) -> CardCount<'a> {
        self.card_count(self.game.instance(iid).map_or(0, |instance| {
            instance
                .under_cards(self.registry)
                .filter(|&(index, card)| accepts(index, card))
                .count()
        }))
    }

    pub fn digivolution_count(&self, iid: &InstanceRef) -> CardCount<'a> {
        self.card_count(
            self.game
                .instance(iid)
                .map_or(0, |instance| instance.digivolution_len()),
        )
    }

    pub fn facedown_count(&self, iid: &InstanceRef) -> CardCount<'a> {
        self.card_count(
            self.game
                .instance(iid)
                .map_or(0, |instance| instance.face_down_under_count()),
        )
    }

    pub fn count_trash(
        &self,
        pid: Pid,
        mut accepts: impl FnMut(LiveCard<'static>) -> bool,
    ) -> CardCount<'a> {
        self.card_count(
            self.game
                .trash(pid)
                .iter()
                .filter_map(|number| self.registry.get(number))
                .filter(|&card| accepts(card))
                .count(),
        )
    }

    pub fn trash_count(&self, pid: Pid) -> CardCount<'a> {
        self.card_count(self.game.trash_len(pid))
    }
    pub fn security_count(&self, pid: Pid) -> CardCount<'a> {
        self.card_count(self.game.security_len(pid))
    }
    pub fn count_colors(&self, colors: &[Color]) -> CardCount<'a> {
        self.card_count(ColorSet::from_colors(colors).to_colors().len())
    }

    pub(in crate::internals) fn unbudgeted(
        game: &'a Game,
        registry: &'a Registry,
        self_iid: Iid,
        controller: Pid,
    ) -> Self {
        Self::on_board(
            Board::full(game, controller),
            registry,
            self_iid,
            controller,
        )
    }

    #[cfg(test)]
    pub(crate) fn test_unbudgeted(
        game: &'a Game,
        registry: &'a Registry,
        self_iid: Iid,
        controller: Pid,
    ) -> Self {
        Self::unbudgeted(game, registry, self_iid, controller)
    }

    pub(in crate::internals) fn on_board(
        board: Board<'a>,
        registry: impl RegistryRead<'a>,
        self_iid: Iid,
        controller: Pid,
    ) -> Self {
        let game = CardBoard::from_runtime(board);
        Self {
            game,
            registry: registry.read_registry(),
            self_iid: (self_iid != Iid::MAX).then(|| game.expose(self_iid)),
            controller,
            source_iid: self_iid,
        }
    }

    pub(in crate::internals) fn runtime_iid(&self) -> Iid {
        self.source_iid
    }

    pub(in crate::internals) fn for_instance(&self, self_iid: Iid) -> Self {
        Self::on_board(
            self.game.runtime(),
            self.registry,
            self_iid,
            self.controller,
        )
    }

    /// Changing whose cards are counted does not widen the viewer's information access.
    pub fn for_controller(&self, controller: Pid) -> Self {
        Self::on_board(
            self.game.runtime(),
            self.registry,
            self.source_iid,
            controller,
        )
    }

    pub fn has_keyword(&self, iid: &InstanceRef, kw: Property) -> bool {
        self.game.has_keyword(self.registry, iid, kw)
    }
    pub fn has_security_attack(&self, iid: &InstanceRef) -> bool {
        self.game.has_security_attack(self.registry, iid)
    }
    pub fn dp(&self, iid: &InstanceRef) -> CardNumber<i32> {
        self.game.dp(self.registry, iid)
    }
    pub fn effective_colors(&self, iid: &InstanceRef) -> Vec<Color> {
        self.game.effective_colors(self.registry, iid)
    }
    pub fn restricted(&self, iid: &InstanceRef, restriction: Restriction) -> bool {
        self.game.restricted(self.registry, iid, restriction)
    }
    pub fn matching(&self, filter: InstanceFilter) -> Vec<InstanceRef> {
        self.game.matching(self.registry, filter, self.controller)
    }
    pub fn matches_name(&self, iid: &InstanceRef, query: &NameRef) -> bool {
        self.game
            .live_top(self.registry, iid)
            .is_some_and(|card| query.matches(&card))
    }
    pub fn shares_name(&self, reference: &InstanceRef, other: &InstanceRef) -> bool {
        self.game.shares_name(self.registry, reference, other)
    }

    #[cfg(test)]
    pub(in crate::internals) fn effective_dp(&self, iid: Iid) -> i32 {
        self.game.runtime().effective_dp(self.registry, iid)
    }
    #[cfg(test)]
    pub(in crate::internals) fn name_is(&self, iid: Iid, name: &str) -> bool {
        self.game.runtime().name_is(self.registry, iid, name)
    }
    #[cfg(test)]
    pub(in crate::internals) fn name_contains(&self, iid: Iid, needle: &str) -> bool {
        self.game
            .runtime()
            .name_contains(self.registry, iid, needle)
    }
}
