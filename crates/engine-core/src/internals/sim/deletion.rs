use super::loop_execution::{ExecutionFact, FactKind};
use super::*;
use crate::internals::loop_references::LoopReferences;
use crate::internals::reference::ReferenceMapper;
use crate::state::PendingEffect;
use crate::state::{KeywordAbility, KeywordCopy};
use triggers::{PendingKey, pending_key};

/// A deletion whose existing leave reactions have completed. The field instance ID
/// identifies this stay in the battle area; zone re-entry receives a different ID.
pub(super) struct PreparedDeletion<'s> {
    iid: Iid,
    cause: Cause,
    by_player: Option<Pid>,
    source: Option<EffectSource<'s>>,
    generation: u32,
}

/// Facts read after all preparations, before any simultaneous battler is removed.
pub(super) struct DeletionCapture<'s> {
    pub(super) battle_opponent: Option<Iid>,
    pub(super) battle_facts: Option<BattleCounterpart>,
    prepared: PreparedDeletion<'s>,
    had_fortitude: bool,
    had_ascension: bool,
    had_retaliation: bool,
    held_effects: Vec<Responder>,
    was_field_digimon: bool,
    fact: Option<DeletedFact>,
    deleted_facts: Option<CardAtEvent>,
    deletion_effect: Option<EventEffect>,
    dp_reducers: Vec<CardId>,
    dp_explanation: Option<DpExplanation>,
}

impl DeletionCapture<'_> {
    pub(super) fn iid(&self) -> Iid {
        self.prepared.iid
    }
}

// shortcut: over-budget rule processing faults until the official loop procedure is implemented.
pub(super) const SETTLE_ROUNDS_CAP: usize = 512;

/// The fail-safe on how deep a §15-8-5 "would trash digivolution cards" REDIRECT may nest.
///
/// **The rule is what stops the chain, not this number.** §18-2-4: overwrite processing for
/// immediate-type effects can't be interrupted — a redirect pays its cost on the responder's own
/// stack, and that trash does NOT re-open the window, so the nesting is one level deep by rule
/// (`EffectSource::overwrite_processing`). Before that was carried, the nesting was native
/// recursion: two responders whose piles are wholly guarded (BT9-109 under BT10-084) never shrink,
/// so they traded the trash for as long as their controller kept answering yes.
///
/// The bound stays because "the engine may never panic" must not rest on one rule staying
/// implemented: exceeding it ABANDONS the action ([`crate::EngineFault::RedirectChainTooLong`])
/// instead of blowing the stack. No board reaches it today.
///
/// The same 64 as [`triggers::MAX_THEN_STEPS`], and for the same reason: it is the engine's
/// existing ceiling on how much work one replayed action may cost, and one number is easier to
/// reason about than two.
pub(super) const MAX_REDIRECT_STEPS: usize = triggers::MAX_THEN_STEPS;

// Descriptive prompts for the engine-fixed deletion-prevention KEYWORD steps (they used
// to raise a bare `ask_yesno` / `system(MayActivate)`). Each names the keyword + the cost it pays.
use crate::decision::prompt::catalog::engine_sim_deletion::ARMOR_PURGE;
use crate::decision::prompt::catalog::engine_sim_deletion::BARRIER;
use crate::decision::prompt::catalog::engine_sim_deletion::DECOY;
use crate::decision::prompt::catalog::engine_sim_deletion::DECOY_TARGET;
use crate::decision::prompt::catalog::engine_sim_deletion::EVADE;
use crate::decision::prompt::catalog::engine_sim_deletion::GUARD;
use crate::decision::prompt::catalog::engine_sim_deletion::SCAPEGOAT;

/// One §16-29 ＜Partition＞ slot as the face writes it, `language` indexed en/ja/zh-Hant/zh-Hans:
/// the colour words joined by `/`, the level, the name in that language's quotes. One builder, so
/// the keyword's own gate and the per-slot picks can never describe the same card differently.
/// A name criterion prints that language's own name of the card (`display_name_for`, the
/// ＜Partition＞ card `referrer` first) — the face writes 「戰鬥暴龍獸」 where the engine compares
/// ウォーグレイモン.
fn partition_spec_text(referrer: &str, spec: &PartitionSpec, language: usize) -> String {
    const NAME_OPEN: [&str; 4] = ["[", "「", "「", "“"];
    const NAME_CLOSE: [&str; 4] = ["]", "」", "」", "”"];
    let pick = |table: [&'static str; 4]| table.get(language).copied().unwrap_or(table[0]);
    let mut out = String::new();
    // The ＜Partition＞ face writes the colour without 色 in zh-Hant (《分裂《紅Lv.4＆黃Lv.4》》),
    // the DNA-line form, not the requirement-line form.
    let colors: Vec<&str> = spec
        .colors
        .iter()
        .map(|c| crate::card_def::color_word_short(*c, language))
        .collect();
    if !colors.is_empty() {
        out.push_str(&colors.join("/"));
    }
    if let Some(level) = spec.level {
        if language == 0 && !out.is_empty() {
            out.push(' '); // the English face spaces the colour from the level
        }
        out.push_str(&format!("Lv.{level}"));
    }
    if let Some(name) = spec.name {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(pick(NAME_OPEN));
        out.push_str(crate::display_name::display_name_for(
            referrer, name, language,
        ));
        out.push_str(pick(NAME_CLOSE));
    }
    out
}

/// The keyword with its specified cards, as the face prints it — ＜Partition (red Lv.4 & yellow
/// Lv.4)＞ and its three siblings. The gate spells it out because an inherited or granted
/// ＜Partition＞ has no icon on the source card for the UI to show.
fn partition_keyword_text(referrer: &str, specs: &[PartitionSpec], language: usize) -> String {
    const KEYWORD: [&str; 4] = ["＜Partition", "≪パーティション", "《分裂", "《分裂"];
    const OPEN: [&str; 4] = [" (", "《", "《", "<"];
    const CLOSE: [&str; 4] = [")＞", "》≫", "》》", ">》"];
    const SEP: [&str; 4] = [" & ", "＆", "＆", "&"];
    let pick = |table: [&'static str; 4]| table.get(language).copied().unwrap_or(table[0]);
    let slots: Vec<String> = specs
        .iter()
        .map(|spec| partition_spec_text(referrer, spec, language))
        .collect();
    format!(
        "{}{}{}{}",
        pick(KEYWORD),
        pick(OPEN),
        slots.join(pick(SEP)),
        pick(CLOSE)
    )
}

/// §16-29's own all-or-nothing gate, naming the specified cards this set asks for — the keyword
/// as the face prints it, name slots included (＜Partition ([WarGreymon] & [MetalGarurumon])＞).
fn partition_gate_prompt(referrer: &str, specs: &[PartitionSpec]) -> PromptText {
    const BODY: [&str; 4] = [
        "play 1 of each specified card from this Digimon's digivolution cards without paying the cost?",
        "このデジモンの進化元から指定カードを各1枚コストを支払わずに登場させる？",
        "從此數碼寶貝的進化元各登場 1 張指定卡片（不需耗費消耗值）？",
        "从此数码宝贝的进化源各登场 1 张指定卡牌（不支付费用）？",
    ];
    let line = |language: usize| {
        format!(
            "{}{}{}",
            partition_keyword_text(referrer, specs, language),
            if language == 0 { ": " } else { "：" },
            BODY.get(language).copied().unwrap_or(BODY[0])
        )
    };
    PromptText::owned(line(0), line(1), line(2), line(3))
}

/// Test-only: every ＜Partition＞ prompt this card's PRINTED icons can put in front of a player —
/// the gate per spec set and the pick per slot. A granted set (AD1-011's inherited box) reuses the
/// same static specs, so the printed ones are the population the display-table guard needs.
#[cfg(test)]
pub(crate) fn every_partition_label(def: &CardDef) -> Vec<PromptText> {
    def.properties
        .iter()
        .filter_map(|p| match p {
            Property::Partition { specs } => Some(*specs),
            _ => None,
        })
        .flat_map(|specs| {
            std::iter::once(partition_gate_prompt(def.number, specs)).chain(
                specs
                    .iter()
                    .map(|spec| partition_slot_prompt(def.number, spec)),
            )
        })
        .collect()
}

/// The short requirement belongs beside its live selection count.
fn partition_slot_prompt(referrer: &str, spec: &PartitionSpec) -> PromptText {
    let line = |language| partition_spec_text(referrer, spec, language);
    PromptText::owned(line(0), line(1), line(2), line(3))
}
// N1 §16-36 ＜Decode＞: optional play-one-from-under on a non-battle leave. The yes/no gate,
// then a pick over the qualifying digivolution cards.
use crate::decision::prompt::catalog::engine_sim_deletion::DECODE_PICK;
// N2 §16-37 ＜Fragment «n»＞: optional trash-N-digivolution-cards to prevent this deletion.
use crate::decision::prompt::catalog::engine_sim_deletion::FRAGMENT_PICK;
// D3 (Q6370): the §17-1-3-2-5 excess-link trim — the host's OWNER picks WHICH link
// cards are trashed when over the limit (was oldest-first).
use crate::decision::prompt::catalog::engine_sim_deletion::LINK_TRIM;
// A1 ≪天昇≫ ＜Ascension＞: optional trash→security-top placement of the just-deleted card.
use crate::decision::prompt::catalog::engine_sim_deletion::ASCENSION;

/// Reactions and tracked sources belonging to the first unresolved immediate cause.
#[derive(Default)]
pub(super) struct ImmediateWindow {
    observers: Vec<SelfLeaveObserver>,
    fired: Vec<(Option<Iid>, ReactionKey)>,
    pub(super) deck_fired: Vec<PendingKey>,
}

impl ImmediateWindow {
    pub(super) fn has_pending_state(&self) -> bool {
        !self.observers.is_empty() || !self.fired.is_empty() || !self.deck_fired.is_empty()
    }
}

impl Sim<'_> {
    pub(super) fn begin_immediate_cause(&mut self) -> bool {
        let root = self.immediate_window.is_none();
        self.immediate_window
            .get_or_insert_with(ImmediateWindow::default);
        root
    }

    pub(super) fn finish_immediate_cause(&mut self, root: bool) {
        if root && let Some(window) = self.immediate_window.take() {
            for observer in window.observers {
                if let ObserverSlot::Public(handle) = observer.slot {
                    self.decisions.information.release_tracked(handle);
                }
            }
        }
    }
}

/// One source in an unresolved leave window; slot handles are released with the window.
struct SelfLeaveObserver {
    origin: Option<EffectOrigin>,
    iid: Iid,
    source: CardId,
    effect_idx: usize,
    slot: ObserverSlot,
    fired: bool,
}

#[derive(Clone, Copy)]
enum ObserverSlot {
    Public(usize),
    Installed(usize),
    RemoteGrant,
    Departed,
}

// ── : the unified §15-8-5-4 reaction menu ────────────────────────────────

/// The leave-reaction menu header — the leaving card rides as the prompt
/// `source`, so the dialog shows WHO is about to leave.
use crate::decision::prompt::catalog::engine_sim_deletion::REACTION_MENU;
/// The §16 prevent keywords the LEAVING card itself can pay, in today's fixed
/// poll order (＜Evade＞ → ＜Barrier＞ → ＜Armor Purge＞ → ＜Scapegoat＞ → ＜Fragment≪n≫＞).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreventKw {
    Evade,
    Barrier,
    ArmorPurge,
    Scapegoat,
    Fragment { count: usize },
}

impl PreventKw {
    fn from_property(property: Property) -> Option<Self> {
        Some(match property {
            Property::Evade => Self::Evade,
            Property::Barrier => Self::Barrier,
            Property::ArmorPurge => Self::ArmorPurge,
            Property::Scapegoat => Self::Scapegoat,
            Property::Fragment { count } => Self::Fragment {
                count: count as usize,
            },
            _ => return None,
        })
    }

    /// The FE keyword identifier (`play.kw.*`) — the same strings `ModifierView` uses.
    fn tag(self) -> &'static str {
        match self {
            PreventKw::Evade => "Evade",
            PreventKw::Barrier => "Barrier",
            PreventKw::ArmorPurge => "ArmorPurge",
            PreventKw::Scapegoat => "Scapegoat",
            PreventKw::Fragment { .. } => "Fragment",
        }
    }
}

/// One collected reaction candidate of a leave-family event — which executor
/// runs it when picked. Internal only (the wire face is [`ReactionOption`]). Variants
/// include preventing and non-preventing self reactions; slot indices (`trash_ix` / `sec_ix`) are execution
/// hints re-validated at run time, and excluded from the §15-8-5-4 fired identity.
#[derive(Clone, Debug)]
enum LeaveReaction {
    /// A `When::WouldBeDeleted` immediate reached through the standard responder scan
    /// (the leaver's Top / Inherited / Link / installed / absorbed boxes).
    Field {
        responder: Responder,
    },
    /// The leaver's printed Top / Inherited non-preventing deletion reaction.
    SelfDeleted {
        origin: Option<EffectOrigin>,
        source: CardId,
        effect_idx: usize,
    },
    /// A non-replacing self observer survives prevention of the attempted leave (Q3681).
    SelfObserver {
        observer: usize,
    },
    Partition {
        copy: KeywordCopy,
    },
    Decode {
        copy: KeywordCopy,
    },
    Detach {
        copy: KeywordCopy,
    },
    /// A trash copy observing the complete deletion set.
    Trash {
        origin: Option<EffectOrigin>,
        trash_ix: usize,
        source: CardId,
        effect_idx: usize,
    },
    /// An engine-fixed §16 keyword on the leaver itself.
    Kw {
        keyword: PreventKw,
        copy: KeywordCopy,
    },
    /// The leaver's own `When::WouldLeave` immediate (any leave kind).
    SelfLeave {
        responder: Responder,
    },
    /// An A5 board-wide `When::WouldLeaveBoard` prevent (ST23-05 / BT20-027 / Mother Eater).
    Board {
        responder: Responder,
    },
    /// A face-up security copy observing the complete departure set.
    SecurityZone {
        origin: Option<EffectOrigin>,
        sec_ix: usize,
        source: CardId,
        effect_idx: usize,
    },
    Protector {
        holder: Iid,
        copy: KeywordCopy,
        keyword: Property,
        controller: Pid,
    },
}

/// §15-8-5-4: identity of an already-activated ("fired") reaction — the same immediate
/// must not re-fire for the SAME cause. Volatile slot indices are excluded (a failed
/// candidate's cost attempt may have shifted the board between collections).
#[derive(Clone, Debug, PartialEq, Eq)]
enum ReactionKey {
    Effect(u8, Option<EffectOrigin>, usize),
    Keyword(KeywordCopy),
}

/// Qualification belongs to the shared leave event, before any cost changes the board.
fn protector_targets(event: &Event, holder: Iid, owner: Pid, keyword: Property) -> Vec<Iid> {
    let Event::WouldLeaveBoard { members } = event else {
        return Vec::new();
    };
    members
        .iter()
        .filter(|member| {
            let Some(facts) = &member.facts else {
                return false;
            };
            if member.iid == holder
                || facts.owner != owner
                || !facts.is_digimon
                || member.battle
                || member.by_player != Some(1 - owner)
            {
                return false;
            }
            match keyword {
                Property::Guard => true,
                Property::Decoy { colors, traits } => {
                    member.kind == LeaveKind::Deleted
                        && (colors.iter().any(|c| facts.colors.contains(c))
                            || traits.iter().any(|t| facts.has_trait(t)))
                }
                _ => false,
            }
        })
        .map(|m| m.iid)
        .collect()
}

impl LeaveReaction {
    fn batch_key(&self, subject: Iid) -> (Option<Iid>, ReactionKey) {
        let holder = match self {
            Self::Board { .. } | Self::SecurityZone { .. } | Self::Trash { .. } => None,
            Self::Protector { holder, .. } => Some(*holder),
            Self::Field { responder } | Self::SelfLeave { responder } => responder.iid,
            _ => Some(subject),
        };
        (holder, self.key())
    }

    fn controller(&self, owner: Pid) -> Pid {
        match self {
            Self::Field { responder }
            | Self::SelfLeave { responder }
            | Self::Board { responder } => responder.controller,
            Self::Protector { controller, .. } => *controller,
            _ => owner,
        }
    }

    fn key(&self) -> ReactionKey {
        match self {
            Self::Field { responder } => {
                ReactionKey::Effect(0, responder.origin.clone(), responder.effect_idx)
            }
            Self::Trash {
                origin, effect_idx, ..
            } => ReactionKey::Effect(1, origin.clone(), *effect_idx),
            Self::Kw { copy, .. } => ReactionKey::Keyword(copy.clone()),
            Self::SelfLeave { responder } => {
                ReactionKey::Effect(3, responder.origin.clone(), responder.effect_idx)
            }
            Self::Board { responder } => {
                ReactionKey::Effect(4, responder.origin.clone(), responder.effect_idx)
            }
            Self::SecurityZone {
                origin, effect_idx, ..
            } => ReactionKey::Effect(5, origin.clone(), *effect_idx),
            Self::Protector { copy, .. } => ReactionKey::Keyword(copy.clone()),
            Self::SelfDeleted {
                origin, effect_idx, ..
            } => ReactionKey::Effect(9, origin.clone(), *effect_idx),
            Self::SelfObserver { observer } => ReactionKey::Effect(10, None, *observer),
            Self::Partition { copy } | Self::Decode { copy } | Self::Detach { copy } => {
                ReactionKey::Keyword(copy.clone())
            }
        }
    }
}

/// DISPLAY ONLY: WHICH text box of the sole DP reducer took the DP — its timing plus
/// the relation that says where that box is printed (`inherited` = §4-3-3 digivolution card,
/// `link` = §4-3-5 link card, neither = the source card's own printed effect). Named fields
/// rather than a tuple of bools: the two relations are mutually exclusive but not
/// interchangeable, and a swapped pair sends the dialog to a text box the card does not have.
#[derive(PartialEq, Eq)]
pub(super) struct ReducerBox {
    pub(super) effect_ref: Option<EffectRef>,
    pub(super) invoked_from: Option<CardId>,
    pub(super) when: Option<When>,
    pub(super) inherited: bool,
    pub(super) link: bool,
    pub(super) granted: bool,
}

/// Collection helper: append `cand` unless it already fired for this cause (§15-8-5-4)
/// or the same source candidate is already listed. Distinct copies remain separate choices.
/// `undone` is per-option mark: activating this one WOULD resolve, and the very next
/// §17 check undoes it. It rides beside the wire view rather than on it — the view is what the
/// dialog draws, the mark is a [`ChoiceWarning`] the menu stamps once it knows the option order.
fn push_cand(
    out: &mut Vec<(LeaveReaction, ReactionOption, bool)>,
    fired: &[ReactionKey],
    cand: LeaveReaction,
    opt: ReactionOption,
    undone: bool,
) {
    let key = cand.key();
    if fired.contains(&key) || out.iter().any(|(c, _, _)| c.key() == key) {
        return;
    }
    out.push((cand, opt, undone));
}

impl Reader<'_> {
    fn detach_links(&self, iid: Iid, trait_: &crate::TraitRef) -> Vec<usize> {
        let Some((owner, index)) = self.find_instance(iid) else {
            return Vec::new();
        };
        self.game.players[owner].battle[index]
            .links
            .iter()
            .enumerate()
            .filter_map(|(position, card)| {
                self.registry
                    .get(card.number())
                    .is_some_and(|def| trait_.matches(&LiveCard::loose(def)))
                    .then_some(position)
            })
            .collect()
    }

    fn leave_keyword_payable(&self, iid: Iid, property: Property) -> bool {
        let Some((owner, index)) = self.find_instance(iid) else {
            return false;
        };
        let stack = &self.game.players[owner].battle[index].stack;
        let cards: Vec<_> = stack
            .iter()
            .take(stack.len().saturating_sub(1))
            .filter_map(|card| card.face_up().and_then(|card| self.registry.get(card)))
            .collect();
        match property {
            Property::Decode { spec } => cards.iter().any(|card| spec.matches(card)),
            Property::Partition { specs } => {
                let admitted: Vec<Vec<usize>> = specs
                    .iter()
                    .map(|spec| {
                        cards
                            .iter()
                            .enumerate()
                            .filter_map(|(index, card)| spec.matches(card).then_some(index))
                            .collect()
                    })
                    .collect();
                !specs.is_empty()
                    && crate::decision::can_assign_distinct(&admitted, &mut Vec::new())
            }
            _ => false,
        }
    }

    /// §15-1-3: whether `iid` is currently immune to deletion from `cause` (a
    /// continuous "can't be deleted [by effects]" effect).
    ///
    /// (BT8-069): ALSO true when `iid` carries the opponent-source-scoped
    /// `DeletionByOpponentEffects` AND the deletion's authoritative cause-player (`by_player`,
    /// the channel `Sim::delete` threads for the ST13-14 narrow immunity) is `iid`'s OWNER's
    /// opponent — the [`Self::immune_to_return`]/`ReturnByOpponentEffects` pattern. An own-side
    /// effect deletion (a "delete 1 of your Digimon" cost) is deliberately NOT blocked, and a
    /// battle / §17 rule deletion carries `by_player: None` so it never trips the scoped form
    /// (the unscoped `DeletionByEffects` still gates `DpZero`).
    pub(in crate::internals) fn protected_from_deletion(
        &self,
        iid: Iid,
        cause: Cause,
        by_player: Option<Pid>,
    ) -> bool {
        let mods = self.collect_modifiers(iid);
        // `DpZero` (§17-1-3-1 drop-to-0) is immunity-equivalent to `Effect` here: M1 only
        // splits it out to LABEL the deletion for the trigger, not to change what
        // "can't be deleted by effects" stops.
        mods.contains(&Modifier::Immune(Immunity::Deletion))
            || (matches!(cause, Cause::Effect | Cause::DpZero | Cause::Overclock)
                && mods.contains(&Modifier::Immune(Immunity::DeletionByEffects)))
            || (matches!(cause, Cause::Effect | Cause::Overclock)
                && mods.contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects))
                && self
                    .find_field_instance(iid)
                    .is_some_and(|(owner, _, _)| by_player == Some(1 - owner)))
            // G2 (BT14-028, Q2396/Q2397): the battle-only mirror — gates ONLY a `Cause::Battle`
            // deletion (incl. the §13-1-8-3 security battle), never an effect / DP→0 deletion.
            || (cause == Cause::Battle
                && mods.contains(&Modifier::Immune(Immunity::DeletionInBattle)))
    }

    /// §15-1-3 ST13-14: whether `iid` is immune to being **returned to hand/deck/security by an
    /// effect** (`Op::ReturnToHand` / `Op::ReturnToDeckBottom` / `Op::FieldToSecurity` — the
    /// "leave the field by an effect" family). Mirrors [`Self::protected_from_deletion`]'s
    /// modifier scan. (A battle/rule departure never routes through these ops, so it is unaffected.)
    /// Read from ONE place: the protection checkpoint (`sim/checkpoint.rs`), ahead of the op
    /// dispatcher, for those three ops. None of the three handlers asks it any more.
    ///
    /// N7 (BT23-033/044/054): ALSO true when `iid` carries the opponent-source-scoped
    /// `ReturnByOpponentEffects` AND the resolving effect `(source, controller)` is the opponent's
    /// (the same explicit-threading gate as `immune_to_current_effect`). An own-side return — e.g.
    /// the BT23-084/090 "return 1 of your [Hudie] Digimon to hand" COST — is deliberately NOT
    /// blocked by the scoped form.
    pub(in crate::internals) fn immune_to_return(
        &self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        let mods = self.collect_modifiers(iid);
        mods.contains(&Modifier::Immune(Immunity::NonDeletionLeave))
            || mods.contains(&Modifier::Immune(Immunity::ReturnByEffects))
            || (mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects))
                && self.opponent_effect_resolving(iid, source, controller))
    }

    /// Apply the shared DP-reduction predicate to the resolving effect's controller.
    pub(super) fn immune_to_dp_reduction(
        &self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        let mods = self.collect_modifiers(iid);
        crate::state::immunity_bars_dp_reduction(
            &mods,
            self.opponent_effect_resolving(iid, source, controller),
        )
    }

    /// M6 (BT11-069): whether `iid` currently "isn't affected by ＜De-Digivolve＞ effects"
    /// (`Immunity::DeDigivolve`) — an immune target is skipped (no stack cards trashed).
    /// UNCONDITIONAL for the duration (not source-scoped): the printed wording names the effect
    /// kind, not the source player. Read from ONE place: the protection checkpoint
    /// (`sim/checkpoint.rs`), ahead of the op dispatcher, for `Op::DeDigivolve` — the only op whose
    /// classification asks it. The handler no longer asks, and has no guard left.
    ///
    /// N7 (BT23-033): ALSO true for the opponent-source-scoped
    /// `DeDigivolveByOpponentEffects` when the resolving effect is the opponent's ("THEIR effects
    /// can't … affect it with ＜De-Digivolve＞ effects" — an own-side ＜De-Digivolve＞ still applies).
    pub(super) fn immune_to_dedigivolve(
        &self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        let mods = self.collect_modifiers(iid);
        mods.contains(&Modifier::Immune(Immunity::DeDigivolve))
            || (mods.contains(&Modifier::Immune(Immunity::DeDigivolveByOpponentEffects))
                && self.opponent_effect_resolving(iid, source, controller))
    }

    /// N7: the shared §15-1-3 "their effects" gate for the opponent-source-scoped
    /// immunities — an effect must be resolving (`source` is `Some`) AND its `controller` must be
    /// `iid`'s OWNER's opponent. The same explicit-threading discipline as
    /// [`Self::immune_to_current_effect`] / [`Self::immune_to_stack_trash`] (no ambient state);
    /// unlike those it applies no source-card-type filter ("their effects" — any card type).
    fn opponent_effect_resolving(
        &self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        if source.is_none() {
            return false;
        }
        let Some((owner, _)) = self.find_instance(iid) else {
            return false;
        };
        controller == 1 - owner
    }

    /// Protection against removing stacked cards includes general source immunity (§4-7-7).
    pub(in crate::internals) fn immune_to_stack_trash(
        &self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        self.immune_to_current_effect(iid, source, controller)
            || (self.opponent_effect_resolving(iid, source, controller)
                && self
                    .collect_modifiers(iid)
                    .contains(&Modifier::Immune(Immunity::DigivolutionTrashByEffects)))
    }

    /// The same source contract used by modifier dormancy and candidate previews.
    pub(in crate::internals) fn immune_to_current_effect(
        &self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        source.is_some_and(|source| {
            self.board.effect_is_dormant(
                self.registry,
                iid,
                source.provenance(controller, self.board, self.registry),
            )
        })
    }

    /// Q6995/Q7195: individual stacked cards are distinct from a whole Digimon leaving.
    pub(in crate::internals) fn immune_to_stack_return(
        &self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        self.immune_to_current_effect(iid, source, controller)
            || (self.opponent_effect_resolving(iid, source, controller)
                && self
                    .collect_modifiers(iid)
                    .contains(&Modifier::Immune(Immunity::StackReturnByOpponentEffects)))
    }
}

impl<'a> Sim<'a> {
    /// §4-15: delete an instance. Immediate `[… would be deleted]` effects (§15-8-5)
    /// poll synchronously first; if one prevents it the deletion aborts. Else remove
    /// (trash the stack, §4-7-8) and queue the former top card's `[On Deletion]`
    /// (§15-8-3-5) as a derived trigger.
    /// `by_player` = whose EFFECT is causing this deletion (`Some(controller)` for an effect
    /// deletion, `None` for a §14 battle loss / §17 DP→0 rule check). Threaded through so the
    /// A5 ＜Decoy＞ poll can tell "by an opponent's effect" (§16-18) from a battle/rule deletion.
    /// `source` = the deleting effect's source card (`Some` only for an effect-op deletion; `None`
    /// for battle / rule / a ＜Decoy＞ self-sacrifice), used by the ST13-14 narrow immunity check.
    pub(super) fn delete(
        &mut self,
        iid: Iid,
        cause: Cause,
        by_player: Option<Pid>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        Ok(self
            .delete_report(iid, cause, by_player, source, generation, None)?
            .took())
    }

    /// §18-1: the deferred processing retains its scheduling effect's actor.
    pub(super) fn delete_scheduled(
        &mut self,
        iid: Iid,
        by_player: Option<Pid>,
        mut by: Option<EventEffect>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let origin = by.clone();
        let source = origin
            .as_ref()
            .map(|by| EffectSource::scheduled(by, self.registry));
        let Some(prepared) =
            self.prepare_deletion(iid, Cause::Effect, by_player, source, generation)?
        else {
            return Ok(false);
        };
        let Some(mut captured) = self.capture_deletion(prepared, None)? else {
            return Ok(false);
        };
        if let Some(effect) = &mut by
            && let Some(actor) = effect.actor
            && let Some(facts) = self.capture_card_at_event(actor)?
        {
            effect.actor_facts = Some(facts);
        }
        captured.deletion_effect = by;
        Ok(self.commit_deletion(captured)?.took())
    }

    /// Return only this deletion's result; nested sacrifices keep their own receipts.
    #[allow(clippy::too_many_arguments)] // leave context and requested fact stay explicit
    pub(super) fn delete_report(
        &mut self,
        iid: Iid,
        cause: Cause,
        by_player: Option<Pid>,
        source: Option<EffectSource<'_>>,
        generation: u32,
        requested: Option<DeletedFactKind>,
    ) -> Result<OpReport, NeedDecision> {
        let Some(prepared) = self.prepare_deletion(iid, cause, by_player, source, generation)?
        else {
            return Ok(OpReport::Failed);
        };
        let Some(captured) = self.capture_deletion(prepared, requested)? else {
            return Ok(OpReport::Failed);
        };
        self.commit_deletion(captured)
    }

    fn deletion_allowed(
        &mut self,
        iid: Iid,
        cause: Cause,
        by_player: Option<Pid>,
        source: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        if self.find_instance(iid).is_none() {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        }
        if self.read_query(|r| r.protected_from_deletion(iid, cause, by_player))? {
            self.refuse_immune(iid, source);
            return Ok(false);
        }
        if cause == Cause::Battle && self.game.no_battle_deletion_this_turn {
            self.refuse(Some(iid), FailReason::Prohibited);
            return Ok(false);
        }
        if matches!(cause, Cause::Effect | Cause::Overclock)
            && let Some(controller) = by_player
            && self.read_query(|r| r.immune_to_current_effect(iid, source, controller))?
        {
            self.refuse_immune(iid, source);
            return Ok(false);
        }
        Ok(true)
    }

    pub(super) fn delete_together(
        &mut self,
        targets: &[Iid],
        cause: Cause,
        by_player: Option<Pid>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let captured = self.prepare_deletions(targets, cause, by_player, source, generation)?;
        let mut committed = self.commit_deletions(captured, by_player, generation)?;
        Ok(targets
            .iter()
            .map(|iid| {
                committed
                    .iter()
                    .position(|(i, _)| i == iid)
                    .map(|index| committed.remove(index).1)
                    .unwrap_or(OpReport::Failed)
            })
            .collect())
    }

    pub(super) fn prepare_deletions<'s>(
        &mut self,
        targets: &[Iid],
        cause: Cause,
        by_player: Option<Pid>,
        source: Option<EffectSource<'s>>,
        generation: u32,
    ) -> Result<Vec<DeletionCapture<'s>>, NeedDecision> {
        let mut allowed = Vec::new();
        for &iid in targets {
            if !allowed.contains(&iid) && self.deletion_allowed(iid, cause, by_player, source)? {
                allowed.push(iid);
            }
        }
        let prevented = self
            .prevent_leaves(
                &allowed,
                Some(cause),
                by_player,
                cause == Cause::Battle,
                LeaveKind::Deleted,
                generation,
            )
            .map_err(|e| self.deletion_pause(e, cause, by_player, source))?;
        if self.game.result.is_some() {
            return Ok(Vec::new());
        }
        let mut captured = Vec::new();
        for (&iid, &prevented) in allowed.iter().zip(&prevented) {
            if prevented {
                self.refuse(Some(iid), FailReason::Prevented);
                continue;
            }
            if let Some(capture) = self.capture_deletion(
                PreparedDeletion {
                    iid,
                    cause,
                    by_player,
                    source,
                    generation,
                },
                None,
            )? {
                captured.push(capture);
            }
        }
        Ok(captured)
    }

    fn deletion_pause(
        &self,
        mut e: NeedDecision,
        cause: Cause,
        by_player: Option<Pid>,
        source: Option<EffectSource<'_>>,
    ) -> NeedDecision {
        if e.0.prompt.cause_deletion.is_none() {
            e.0.prompt.cause_deletion = Some(cause);
        }
        // DpZero names no single card here — its causes are the DP reductions, which
        // the §17 rule-check stamp fills once this unwinds past it.
        if let Some(src) = source.filter(|_| cause != Cause::DpZero)
            && e.0.prompt.cause.is_none()
            && !self.probe.as_ref().is_some_and(|p| p.hidden_exit)
            && e.0.prompt.cause_cards.is_empty()
        {
            // The WHOLE `cause_*` payload, exactly as `apply_sequence` builds it. Naming
            // the card without its box would be worse than saying nothing: this
            // pause unwinds through `apply_sequence` too, and a half-filled `cause` makes
            // its richer stamp skip (`cause.is_none()` no longer holds), so the UI
            // would lose the timing it uses to quote the causing effect.
            e.0.prompt.cause_effect_ref = src.effect_ref(self.registry);
            e.0.prompt.cause = Some(src.card.to_string());
            e.0.prompt.cause_invoked_from = src.invoked_from.map(str::to_owned);
            e.0.prompt.cause_owner = if src.granted { src.granter } else { by_player };
            e.0.prompt.cause_timing = src.when.and_then(EffectTiming::from_when);
            e.0.prompt.cause_granted = src.granted;
            e.0.prompt.cause_inherited = src.inherited;
            e.0.prompt.cause_link = src.link;
        }
        e
    }

    pub(super) fn commit_deletions(
        &mut self,
        mut captured: Vec<DeletionCapture<'_>>,
        by_player: Option<Pid>,
        generation: u32,
    ) -> Result<Vec<(Iid, OpReport)>, NeedDecision> {
        // §4-19-5: resolve the turn player's simultaneous Overflow first.
        captured.sort_by_key(|c| {
            c.deleted_facts
                .as_ref()
                .is_none_or(|f| f.owner != self.game.turn)
        });
        self.atomic_step(|sim| {
            let mut committed = Vec::new();
            let mut members = Vec::new();
            let mut placements = Vec::new();
            for capture in captured {
                let iid = capture.prepared.iid;
                let cause = PlacementCause::Deletion {
                    cause: capture.prepared.cause,
                    by: capture.deletion_effect.clone(),
                };
                let start = sim.game.placements.len();
                let (report, member) = sim.commit_deletion_member(capture)?;
                placements.extend(sim.take_placements(start, cause));
                committed.push((iid, report));
                members.extend(member);
            }
            sim.publish_deletions(members, by_player, generation)?;
            sim.emit_placements(placements, generation)?;
            Ok(committed)
        })
    }

    /// Run the existing leave window without removing its subject yet.
    pub(super) fn prepare_deletion<'s>(
        &mut self,
        iid: Iid,
        cause: Cause,
        by_player: Option<Pid>,
        source: Option<EffectSource<'s>>,
        generation: u32,
    ) -> Result<Option<PreparedDeletion<'s>>, NeedDecision> {
        if !self.deletion_allowed(iid, cause, by_player, source)? {
            return Ok(None);
        }
        // A prevent gate asks the player to spend real resources to stop THIS
        // deletion, but ＜Evade＞/＜Barrier＞/＜Armor Purge＞/＜Scapegoat＞/＜Fragment＞ have no
        // printed text, so the window could not say what it was stopping. Everything needed
        // is already in scope right here — stamping as the pause unwinds keeps `cause`,
        // `by_player` and `source` on their existing rules-load-bearing paths untouched
        // (threading them down four signatures would put display data next to the ＜Decoy＞ /
        // §15-1-3 decisions they drive). Guarded on emptiness, exactly like
        // rule-check stamp below: whoever named a cause first was closer to the effect.
        match self.try_prevent_leave(iid, cause, by_player, generation) {
            Ok(_) if self.game.result.is_some() => return Ok(None),
            Ok(true) => {
                // Someone paid to stop this one (or redirected it elsewhere) — the leave is
                // real to the payer and absent to the deleter, which is why it is not `Immune`.
                self.refuse(Some(iid), FailReason::Prevented);
                return Ok(None);
            }
            Ok(false) => {}
            Err(e) => return Err(self.deletion_pause(e, cause, by_player, source)),
        }
        Ok(Some(PreparedDeletion {
            iid,
            cause,
            by_player,
            source,
            generation,
        }))
    }

    /// Capture on the final shared board, after both battlers' leave reactions.
    pub(super) fn capture_deletion<'s>(
        &mut self,
        prepared: PreparedDeletion<'s>,
        requested: Option<DeletedFactKind>,
    ) -> Result<Option<DeletionCapture<'s>>, NeedDecision> {
        let PreparedDeletion {
            iid,
            cause,
            by_player,
            source,
            ..
        } = prepared;
        if !self.deletion_allowed(iid, cause, by_player, source)? {
            return Ok(None);
        }
        let Some((p, _)) = self.find_instance(iid) else {
            // A nested deletion or another leave has already consumed this subject.
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(None);
        };
        // BUG 8 §16-27: capture whether this Digimon HAS ＜Fortitude＞ (printed-top OR granted —
        // via the single `has_keyword`) while the instance is STILL LIVE. After `remove_battle_instance`
        // below the instance is gone, so a granted ＜Fortitude＞ (an installed/buff/link
        // `Modifier::Keyword`) could no longer be read by iid — hence the capture here.
        let had_fortitude =
            self.read_query(|reader| reader.has_keyword(iid, Property::Fortitude))?;
        // A1 §16 ＜Ascension＞: same live-capture rule as ＜Fortitude＞ (BUG 8) — a
        // GRANTED ＜Ascension＞ (`Kw::Ascension` buff / installed / link modifier) could not be
        // re-read once the instance is gone.
        let had_ascension =
            self.read_query(|reader| reader.has_keyword(iid, Property::Ascension))?;
        let held_effects =
            self.read_query(|reader| reader.held_effect_boxes(iid, When::OnDeletion))?;
        // §16-27 / §16-43 scope themselves to "this DIGIMON", not "this Digimon card"
        // (ADR-0010), so the subject gate is the §4-3 current-state question — and it too can only
        // be answered while the instance is standing: a `TreatTamerAsDigimon` marker leaves with it.
        let was_field_digimon = self.read_query(|reader| reader.is_field_digimon(iid))?;

        let fact = match requested {
            Some(read) => {
                Some(self.read_query(|reader| read.read(reader.board, reader.registry, iid))?)
            }
            None => None,
        };
        let deleted_facts =
            self.read_query(|reader| CardAtEvent::capture_on(reader.board, reader.registry, iid))?;
        let deletion_effect =
            match source.filter(|_| matches!(cause, Cause::Effect | Cause::Overclock)) {
                Some(source) => Some(self.read_query(|reader| {
                    source.event(reader.board, reader.registry, by_player.unwrap_or(p))
                })?),
                None => None,
            };
        let dp_reducers = if cause == Cause::DpZero {
            self.read_query(|reader| crate::state::dp_reducers(reader.board, reader.registry, iid))?
        } else {
            Vec::new()
        };
        let dp_explanation = if cause == Cause::DpZero {
            Some(self.read_query(|r| {
                crate::internals::dp_explanation::dp_explanation(r.board, r.registry, iid)
            })?)
        } else {
            None
        };
        Ok(Some(DeletionCapture {
            battle_opponent: None,
            battle_facts: None,
            prepared,
            had_fortitude,
            had_ascension,
            had_retaliation: self.read_query(|r| r.has_keyword(iid, Property::Retaliation))?,
            held_effects,
            was_field_digimon,
            fact,
            deleted_facts,
            deletion_effect,
            dp_reducers,
            dp_explanation,
        }))
    }

    /// Apply a captured deletion without reopening its leave window. Queued effects
    /// remain pending until the caller has committed every simultaneous battler.
    pub(super) fn commit_deletion(
        &mut self,
        captured: DeletionCapture<'_>,
    ) -> Result<OpReport, NeedDecision> {
        let generation = captured.prepared.generation;
        let by_player = captured.prepared.by_player;
        Ok(self
            .commit_deletions(vec![captured], by_player, generation)?
            .into_iter()
            .next()
            .map(|(_, report)| report)
            .unwrap_or(OpReport::Failed))
    }

    fn commit_deletion_member(
        &mut self,
        captured: DeletionCapture<'_>,
    ) -> Result<(OpReport, Option<Deletion>), NeedDecision> {
        self.atomic_step(|sim| {
            let DeletionCapture {
                battle_opponent,
                battle_facts,
                prepared:
                    PreparedDeletion {
                        iid,
                        cause,
                        by_player: _,
                        source,
                        generation,
                    },
                had_fortitude,
                had_ascension,
                had_retaliation,
                held_effects,
                was_field_digimon,
                fact,
                deleted_facts,
                deletion_effect,
                dp_reducers,
                dp_explanation,
            } = captured;
            let Some((p, ix)) = sim.find_instance(iid) else {
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok((OpReport::Failed, None));
            };
            let retaliation_target = battle_opponent.filter(|_| had_retaliation);
            let inst = sim.remove_battle_instance(p, ix, PileExit::Disclose)?;
            // §4-3-2: "this Digimon HAD digivolution cards" counts every card under the top, face-down
            // ones included — for the §16-27 ＜Fortitude＞ gate AND the `Event::Deleted.had_digivolution`
            // fact (BT2-083 / EX1-066 read it).
            let had_digivolution_cards = inst.stack.len() >= 2;
            // N-A: keep the full stack ids so `[On Deletion]` fires on the top card AND every
            // digivolution card (§4-3-3 / §15-3-4 "this card" = the deleted digivolution card),
            // not just the top — e.g. ST6-01 Pagumon's inherited `[On Deletion]`.
            let stack = inst.stack.clone();
            let links = inst.links.clone();
            sim.events.push(ClientEvent::Deleted {
                card: CardRef {
                    iid: Some(iid),
                    card: stack.last().and_then(|c| c.face_up().cloned()),
                },
                cause,
                by: deletion_effect
                    .as_ref()
                    .map(|effect| effect.source.clone())
                    .or_else(|| source.map(|s| s.card.to_owned())),
                attack_id: sim.current_attack_id(),
                // Capture effective reductions before the recipient and its immunity leave.
                by_cards: dp_reducers,
                dp_explanation,
            });
            // §4-7-8: under-cards leave by rule, even when an effect deletes the host.
            // Keep stack-before-links order for Fortitude and Overflow.
            let stack_slots = sim.trash_whole_stack(p, inst.stack, inst.links);
            // Round 2 (Q6866/Q6815/Q3648): ＜Fortitude＞/＜Ascension＞ no longer resolve
            // inline here — they queue as `PendingKind::{Fortitude,Ascension}` pendings of this
            // same §15-4-3 family (tail of `enqueue_deletion_triggers`), so the PLAYER orders
            // them against the deleted card's `[On Deletion]` boxes ("the player can choose the
            // activation order", Q6866). Their bodies run in [`Self::fortitude_replay`] /
            // [`Self::ascension_reaction`] when the settle drain reaches them.
            let deletion = sim.enqueue_deletion_triggers(
                &stack,
                &links,
                &stack_slots,
                p,
                iid,
                cause,
                had_fortitude,
                had_ascension,
                retaliation_target,
                had_digivolution_cards,
                was_field_digimon,
                deleted_facts.clone(),
                deletion_effect,
                battle_facts,
                &held_effects,
                generation,
            )?;
            Ok((
                match fact {
                    Some(fact) => OpReport::DeletedWithFacts(DeletedDigimon {
                        iid,
                        fact,
                        card: deleted_facts.map(Box::new),
                    }),
                    None => OpReport::Deleted(iid),
                },
                Some(deletion),
            ))
        })
    }

    fn publish_deletions(
        &mut self,
        members: Vec<Deletion>,
        by_player: Option<Pid>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if members.is_empty() {
            return Ok(());
        }
        let mut actors = Vec::new();
        for member in &members {
            if member.facts.as_ref().is_some_and(|f| f.is_digimon)
                && let Some(actor) = member.by.as_ref().and_then(|by| by.actor)
                && actor != member.iid
                && !actors.contains(&(actor, member.cause))
            {
                actors.push((actor, member.cause));
            }
        }
        for (actor, cause) in actors {
            let deleted = members
                .iter()
                .filter(|m| {
                    m.iid != actor
                        && m.facts.as_ref().is_some_and(|f| f.is_digimon)
                        && m.by.as_ref().and_then(|by| by.actor) == Some(actor)
                        && m.cause == cause
                })
                .map(|m| m.iid)
                .collect();
            self.emit_deleted_another(actor, deleted, cause, generation)?;
        }
        let departures = members
            .iter()
            .map(|m| Departure {
                iid: m.iid,
                by_player,
                battle: m.cause == Cause::Battle,
                kind: LeaveKind::Deleted,
                facts: m.facts.clone(),
            })
            .collect();
        self.enqueue_deletion_observers(members, generation)?;
        self.emit_trigger(
            Event::LeftBattle {
                members: departures,
            },
            generation,
        )
    }

    /// Retaliation keeps the deleted actor's facts and waits with the other battle triggers.
    pub(super) fn retaliation_reaction(
        &mut self,
        pe: &PendingEffect,
        target: Iid,
    ) -> Result<(), NeedDecision> {
        let Some(Deletion { iid, facts, .. }) = pe.event.single_deletion() else {
            return Ok(());
        };
        self.events.push(ClientEvent::KeywordActivated {
            card: CardRef {
                iid: None,
                card: Some(pe.source.clone()),
            },
            keyword: Kw::Retaliation,
            inherited_from: None,
            attack_id: self.current_attack_id(),
        });
        self.delete(
            target,
            Cause::Effect,
            Some(pe.controller),
            Some(
                EffectSource::effect(&pe.source, BoxIdx::Keyword)
                    .acting_as(Some(*iid), facts.as_ref()),
            ),
            pe.generation,
        )?;
        Ok(())
    }

    /// A1 (BT25-034 Angemon) ≪天昇≫ ＜Ascension＞ (§16-43): "when this Digimon is
    /// deleted, you may place this card as the top security card." round 2: the body of
    /// a [`PendingKind::Ascension`] pending — queued into the deletion's §15-4-3 family (tail of
    /// `enqueue_deletion_triggers`, Q6815: the player orders it against the card's other pending
    /// effects) and dispatched from `run_effect_gated`. The card it acts on is the pending's
    /// ANCHOR slot (ADR 0009 red line 2 — never re-found by card number; the exit choke kept the
    /// slot true through every intervening move). OPTIONAL ("you may"): the yes/no IS this
    /// keyword's activation gate — a picker click pre-answers YES (§15-6 intent,),
    /// skip-all pre-answers NO, the default drain asks the owner. On yes the move reuses
    /// [`crate::Op::ToSecurityFromTrash`]`{ top: true, face_up: false }` (§3-1-3-5 face down) so
    /// the public `Moved` fact + the M2 `CardAddedToSecurity` trigger fire from the one existing
    /// op choke — no duplicate emit. The op is applied with the deleted card as `source`, so the
    /// M4 (BT9-103) "can't add cards to security with effects" lock suppresses it like any other
    /// effect-driven security add. No-op (no-panic) on a missing anchor/slot.
    pub(super) fn ascension_reaction(
        &mut self,
        pe: &PendingEffect,
        gate_preanswer: Option<bool>,
        decision_scope: DecisionScope,
    ) -> Result<(), NeedDecision> {
        let Some(ZoneAnchor::Trash { owner, ix }) = pe.anchor else {
            return Ok(()); // no live trash slot — nothing to ascend (Departed died upstream)
        };
        // The card AT the anchored slot (reading the slot is the sanctioned direction —
        // slot → card; the banned direction is card number → slot).
        let Some(card) = self
            .game
            .players
            .get(owner)
            .and_then(|pl| pl.trash.get(ix))
            .cloned()
        else {
            return Ok(()); // defensive: the exit choke should have crossed a stale slot out
        };
        let yes = self
            .read_answer(
                decision_scope,
                owner,
                Some(Answer::Bool(false)),
                gate_preanswer.map(Answer::Bool),
                |answer| match answer {
                    Answer::Bool(value) => Some(*value),
                    _ => None,
                },
            )
            .ok_or_else(|| {
                NeedDecision::new(Decision {
                    chooser: owner,
                    kind: DecisionKind::YesNo,
                    prompt: DecisionPrompt::system_labeled(
                        PickIntent::MayActivate,
                        card.number().clone(),
                        ASCENSION.text().clone(),
                    ),
                })
            })?;
        if !yes {
            return Ok(()); // "you may" declined — the card stays in the trash
        }
        // Round 3 (A9): the attribution line for the accepted ascend — the `Moved`
        // to security otherwise reads as causeless. Log line only (`attack_id: None`).
        self.events.push(ClientEvent::KeywordActivated {
            card: CardRef {
                iid: None,
                card: Some(card.number().clone()),
            },
            keyword: Kw::Ascension,
            inherited_from: None,
            attack_id: None,
        });
        let op = Op::ToSecurityFromTrash {
            player: owner,
            index: ix,
            top: true,
            face_up: false,
        };
        self.apply_sequence(
            vec![op],
            // ＜Ascension＞ is keyword machinery, not an `effects[]` box — no index exists.
            Some(EffectSource::effect(&card, BoxIdx::Keyword)),
            owner,
            pe.generation,
        )?;
        Ok(())
    }

    /// §16-27 ＜Fortitude＞ (ST18-02 Biyomon / ST18-13 Eaglemon): a deleted Digimon that HAD
    /// digivolution cards and the icon is played from the trash without paying the cost.
    /// Round 2: the body of a [`PendingKind::Fortitude`] pending — queued into the
    /// deletion's §15-4-3 family (Q6866/Q3648: the player orders it against the card's other
    /// pending effects; resolving it first kills their anchors) and dispatched from
    /// `run_effect_gated`. The "with digivolution cards" + `had_fortitude` gates were checked
    /// at ENQUEUE time (facts of the deletion, captured while the instance was live). The card
    /// to replay is the pending's ANCHOR slot (ADR 0009 red line 2 — never re-found by card
    /// number). MANDATORY (§16-27): no activation gate — a skip-all pre-answer cannot decline
    /// it. The replay enters as a fresh Digimon (its old digivolution cards stayed in the
    /// trash) and fires its `[On Play]` like any free play. No-op (no-panic) on a missing
    /// anchor/slot.
    pub(super) fn fortitude_replay(&mut self, pe: &PendingEffect) -> Result<(), NeedDecision> {
        let Some(ZoneAnchor::Trash { owner, ix }) = pe.anchor else {
            return Ok(()); // no live trash slot — nothing to replay (Departed died upstream)
        };
        // Round 3 (A9): the attribution line — without it the replay's `Played` is
        // causeless in the log. `attack_id: None` deliberately: a log line, not a spotlight
        // cue (the FE cue path keys on a present attack id).
        if let Some(card) = self
            .game
            .players
            .get(owner)
            .and_then(|pl| pl.trash.get(ix))
            .cloned()
        {
            self.events.push(ClientEvent::KeywordActivated {
                card: CardRef {
                    iid: None,
                    card: Some(card.number().clone()),
                },
                keyword: Kw::Fortitude,
                inherited_from: None,
                attack_id: None,
            });
        }
        self.play_card_from_zone(
            owner,
            Zone::Trash,
            ix,
            Payment::WithoutPaying,
            true,
            false,
            pe.generation,
        )?;
        Ok(())
    }

    /// §15-8-5 immediate poll: a `WouldBeDeleted` replacement accepting via
    /// `Outcome::Prevent` pays its cost and aborts the deletion. Also expands the
    /// immediate-type **keyword properties** (§16) that a card merely *declares* — no
    /// hand-written `Effect` needed (see [`Self::keyword_prevent_leave`]).
    ///
    /// (§15-8-5-4): when MORE THAN ONE reaction is currently activatable for this
    /// one deletion, the controller picks from ONE menu ([`DecisionKind::ChooseReaction`])
    /// instead of the old fixed-order serial gates — so paying ＜Fragment＞ is never blind
    /// to a waiting jogress responder. A single live candidate keeps the serial flow
    /// (its own prompt, no menu); zero candidates fall through silently. A picked
    /// reaction that activates without resolving the cause is excluded from the re-raised
    /// menu (`fired`, §15-8-5-4 one activation per immediate per cause).
    pub(super) fn try_prevent_leave(
        &mut self,
        iid: Iid,
        cause: Cause,
        by_player: Option<Pid>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        Ok(self
            .prevent_leaves(
                &[iid],
                Some(cause),
                by_player,
                cause == Cause::Battle,
                LeaveKind::Deleted,
                generation,
            )?
            .first()
            .copied()
            .unwrap_or(false))
    }

    /// §15-8-5: all members share one immediate window before any removal.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prevent_leaves(
        &mut self,
        targets: &[Iid],
        cause: Option<Cause>,
        by_player: Option<Pid>,
        battle: bool,
        kind: LeaveKind,
        generation: u32,
    ) -> Result<Vec<bool>, NeedDecision> {
        let mut members = Vec::new();
        for &iid in targets {
            if members
                .iter()
                .any(|member: &crate::state::Departure| member.iid == iid)
            {
                continue;
            }
            if let Some(facts) = self.capture_card_at_event(iid)? {
                members.push(crate::state::Departure {
                    iid,
                    by_player,
                    battle,
                    kind,
                    facts: Some(facts),
                });
            }
        }
        let board_event = Event::WouldLeaveBoard { members };
        let root = self.begin_immediate_cause();
        let captured: Vec<_> = targets
            .iter()
            .map(|&iid| self.capture_leave_self_observers(iid))
            .collect();
        let result = (|| {
            let mut initial = None;
            let mut declined = [false; 2];
            let mut prevented = vec![false; targets.len()];
            loop {
                if self.game.result.is_some() {
                    break;
                }
                let query = self.next_read_query();
                let reads = self.live_reads(Some(query), false);
                let mut candidates = Vec::new();
                let mut dormant = Vec::new();
                let mut keys = Vec::new();
                for (index, &iid) in targets.iter().enumerate() {
                    let Event::WouldLeaveBoard { members } = &board_event else {
                        continue;
                    };
                    let Some(owner) = members
                        .iter()
                        .find(|m| m.iid == iid)
                        .and_then(|m| m.facts.as_ref())
                        .map(|f| f.owner)
                    else {
                        continue;
                    };
                    let mut inactive = Vec::new();
                    let mut available = self.collect_leave_reactions(
                        iid,
                        cause,
                        by_player,
                        battle,
                        kind,
                        &[],
                        &board_event,
                        reads.as_ref(),
                        &mut inactive,
                    );
                    if index == 0 {
                        available
                            .extend(self.collect_protector_reactions(&board_event, reads.as_ref()));
                        available.extend(self.collect_board_leave_reactions(
                            &board_event,
                            reads.as_ref(),
                            &mut inactive,
                        ));
                    }
                    let reader = Reader::on(
                        self.board(owner).with_probe_reads(reads.as_ref()),
                        self.registry,
                    );
                    for ability in reader.keyword_abilities(iid) {
                        let (candidate, payable, undone) = match ability.property {
                            Property::Detach { trait_ } if by_player != Some(owner) => (
                                LeaveReaction::Detach {
                                    copy: ability.copy.clone(),
                                },
                                !reader.detach_links(iid, trait_).is_empty(),
                                false,
                            ),
                            Property::Decode { .. } if !battle => (
                                LeaveReaction::Decode {
                                    copy: ability.copy.clone(),
                                },
                                reader.leave_keyword_payable(iid, ability.property),
                                false,
                            ),
                            Property::Partition { .. } if !battle && by_player != Some(owner) => (
                                LeaveReaction::Partition {
                                    copy: ability.copy.clone(),
                                },
                                reader.leave_keyword_payable(iid, ability.property),
                                false,
                            ),
                            property => {
                                let Some(keyword) = PreventKw::from_property(property) else {
                                    continue;
                                };
                                let Some(cause) = cause else {
                                    continue;
                                };
                                if !reader.keyword_triggered(iid, keyword, cause, by_player) {
                                    continue;
                                }
                                (
                                    LeaveReaction::Kw {
                                        keyword,
                                        copy: ability.copy.clone(),
                                    },
                                    reader.keyword_payable(iid, keyword, cause, by_player),
                                    reader.keyword_futile(iid, keyword, cause),
                                )
                            }
                        };
                        if payable {
                            available.push((
                                candidate,
                                self.keyword_reaction_option(iid, &ability),
                                undone,
                            ));
                        } else {
                            inactive.push(candidate);
                        }
                    }
                    for &observer in &captured[index] {
                        let Some(responder) = self.live_leave_self_observer(observer) else {
                            continue;
                        };
                        let source = responder.source.clone();
                        let effect_idx = responder.effect_idx;
                        let Some(eff) = self.resolve(&source, effect_idx) else {
                            continue;
                        };
                        if self.leave_self_observer_at_cap(observer, &source, effect_idx, eff) {
                            continue;
                        }
                        let origin = self
                            .immediate_window
                            .as_ref()
                            .and_then(|window| window.observers.get(observer))
                            .and_then(|r| r.origin.clone());
                        let candidate = LeaveReaction::SelfObserver { observer };
                        if EffectProbe::decision(self, owner, reads.as_ref())
                            .immediate_from(
                                RunSite::new(
                                    eff,
                                    Some(iid),
                                    None,
                                    owner,
                                    Event::WouldLeave {
                                        iid,
                                        by_player,
                                        battle,
                                        kind,
                                    },
                                )
                                .with_program(source.clone()),
                                Some(responder.effect_source(
                                    eff,
                                    self.board(self.game.turn),
                                    self.registry,
                                )),
                            )
                            .is_proven_dead()
                        {
                            inactive.push(candidate);
                        } else {
                            available.push((
                                candidate,
                                self.effect_reaction_option(origin, Some(iid), &source, eff),
                                false,
                            ));
                        }
                    }
                    // Menu presentation is stable; the chosen entry determines execution order.
                    available.sort_by_key(|(candidate, ..)| match candidate {
                        LeaveReaction::SelfDeleted { .. } => 0,
                        LeaveReaction::Field { .. } => 1,
                        LeaveReaction::Trash { .. } => 2,
                        LeaveReaction::Kw { .. } => 3,
                        LeaveReaction::SelfLeave { .. } => 4,
                        LeaveReaction::Board { .. } => 5,
                        LeaveReaction::SecurityZone { .. } => 6,
                        LeaveReaction::Protector { .. } => 7,
                        LeaveReaction::SelfObserver { .. } => 10,
                        LeaveReaction::Partition { .. }
                        | LeaveReaction::Decode { .. }
                        | LeaveReaction::Detach { .. } => 11,
                    });
                    for (candidate, option, undone) in available {
                        let key = candidate.batch_key(iid);
                        keys.push(key.clone());
                        if self
                            .immediate_window
                            .as_ref()
                            .is_some_and(|w| w.fired.contains(&key))
                            || initial
                                .as_ref()
                                .is_some_and(|initial: &Vec<_>| !initial.contains(&key))
                        {
                            continue;
                        }
                        let controller = candidate.controller(owner);
                        candidates.push((index, controller, candidate, option, undone));
                    }
                    for candidate in inactive {
                        let key = candidate.batch_key(iid);
                        keys.push(key.clone());
                        if !self
                            .immediate_window
                            .as_ref()
                            .is_some_and(|w| w.fired.contains(&key))
                            && initial
                                .as_ref()
                                .is_none_or(|initial: &Vec<_>| initial.contains(&key))
                        {
                            dormant.push((index, candidate.controller(owner), candidate));
                        }
                    }
                }
                self.finish_live_reads(reads.as_ref())?;
                if initial.is_none() {
                    initial = Some(keys);
                }
                // A dormant processing condition stays pending while another immediate can change it.
                let controller = [self.game.turn, 1 - self.game.turn]
                    .into_iter()
                    .find(|p| candidates.iter().any(|(_, controller, ..)| controller == p));
                let (index, candidate, gate) = if let Some(controller) = controller {
                    candidates.retain(|(_, p, ..)| *p == controller);
                    let mut seen = Vec::new();
                    candidates.retain(|(index, _, candidate, ..)| {
                        let key = candidate.batch_key(targets[*index]);
                        if seen.contains(&key) {
                            false
                        } else {
                            seen.push(key);
                            true
                        }
                    });
                    let gate = if declined[controller] {
                        Some(false)
                    } else if candidates.len() > 1 {
                        let options = candidates
                            .iter()
                            .map(|(_, _, _, option, _)| option.clone())
                            .collect();
                        let undone: Vec<_> = candidates
                            .iter()
                            .map(|(_, _, _, _, undone)| *undone)
                            .collect();
                        let source = candidates
                            .first()
                            .and_then(|(i, ..)| self.top_face(targets[*i]))
                            .unwrap_or_default();
                        let selected = self.ask_reaction(
                            controller,
                            &source,
                            &REACTION_MENU,
                            options,
                            &undone,
                        )?;
                        if selected >= candidates.len() {
                            declined[controller] = true;
                            continue;
                        }
                        candidates.swap(0, selected);
                        Some(true)
                    } else {
                        None
                    };
                    let Some((index, _, candidate, ..)) = candidates.into_iter().next() else {
                        break;
                    };
                    (index, candidate, gate)
                } else if let Some((index, controller, candidate)) =
                    dormant.into_iter().find(|(_, _, candidate)| {
                        !matches!(
                            candidate,
                            LeaveReaction::Kw { .. }
                                | LeaveReaction::Partition { .. }
                                | LeaveReaction::Decode { .. }
                                | LeaveReaction::Detach { .. }
                        )
                    })
                {
                    (index, candidate, declined[controller].then_some(false))
                } else {
                    break;
                };
                let iid = targets[index];
                let key = candidate.batch_key(iid);
                if let Some(window) = &mut self.immediate_window {
                    window.fired.push(key);
                }
                let replaced = self.run_leave_reaction(
                    candidate,
                    iid,
                    cause,
                    by_player,
                    battle,
                    kind,
                    generation,
                    gate,
                    &board_event,
                )?;
                for (index, target) in targets.iter().enumerate() {
                    prevented[index] |= replaced.contains(target);
                }
            }
            Ok(prevented)
        })();
        self.finish_immediate_cause(root);
        result
    }

    /// Collect live reactions while retaining dormant processing conditions for this window.
    #[allow(clippy::too_many_arguments)] // keep leave context and its observer explicit
    fn collect_leave_reactions(
        &self,
        iid: Iid,
        cause: Option<Cause>,
        by_player: Option<Pid>,
        battle: bool,
        kind: LeaveKind,
        fired: &[ReactionKey],
        board_event: &Event,
        reads: Option<&crate::state::ProbeReads>,
        inactive: &mut Vec<LeaveReaction>,
    ) -> Vec<(LeaveReaction, ReactionOption, bool)> {
        let reader = Reader::on(
            self.board(self.game.turn).with_probe_reads(reads),
            self.registry,
        );
        let Some((owner, _)) = self.find_instance(iid) else {
            return Vec::new();
        };
        let mut out: Vec<(LeaveReaction, ReactionOption, bool)> = Vec::new();
        if let Some(cause) = cause {
            let self_event = Event::WouldBeDeletedSelf {
                iid,
                owner,
                cause,
                by_player,
            };
            for responder in self.deleted_self_reactors(iid) {
                let source = responder.source.clone();
                let effect_idx = responder.effect_idx;
                let origin = responder.origin.clone();
                let candidate = LeaveReaction::SelfDeleted {
                    origin: origin.clone(),
                    source: source.clone(),
                    effect_idx,
                };
                let Some(eff) = self.resolve(&source, effect_idx) else {
                    continue;
                };
                if self.at_cap(&source, effect_idx, eff, origin.clone()) {
                    continue;
                }
                if EffectProbe::decision(self, owner, reads)
                    .immediate_from(
                        RunSite::new(eff, Some(iid), None, owner, self_event.clone())
                            .with_program(source.clone()),
                        Some(responder.effect_source(
                            eff,
                            self.board(self.game.turn),
                            self.registry,
                        )),
                    )
                    .is_proven_dead()
                {
                    if !fired.contains(&candidate.key()) {
                        inactive.push(candidate);
                    }
                    continue;
                }
                let option = self.effect_reaction_option(origin, Some(iid), &source, eff);
                push_cand(&mut out, fired, candidate, option, false);
            }
            let event = Event::WouldBeDeleted { iid, cause };
            for r in reader.collect_responders(&event, Category::Immediate) {
                let candidate = LeaveReaction::Field {
                    responder: r.clone(),
                };
                let Some(eff) = self.resolve(&r.source, r.effect_idx) else {
                    continue;
                };
                if self.at_cap(&r.source, r.effect_idx, eff, r.origin.clone()) {
                    continue;
                }
                if EffectProbe::decision(self, owner, reads)
                    .immediate_from(
                        RunSite::new(eff, r.iid, None, r.controller, event.clone())
                            .with_program(r.source.clone()),
                        Some(r.effect_source(eff, self.board(self.game.turn), self.registry)),
                    )
                    .is_proven_dead()
                {
                    if !fired.contains(&candidate.key()) {
                        inactive.push(candidate);
                    }
                    continue;
                }
                let opt = self.effect_reaction_option(r.origin, r.iid, &r.source, eff);
                push_cand(&mut out, fired, candidate, opt, false);
            }
            for (trash_ix, card, idx, origin) in self.trash_prevent_candidates(owner) {
                let candidate = LeaveReaction::Trash {
                    origin: origin.clone(),
                    trash_ix,
                    source: card.clone(),
                    effect_idx: idx,
                };
                let Some(eff) = self.resolve(&card, idx) else {
                    continue;
                };
                if self.at_cap(&card, idx, eff, origin.clone()) {
                    continue;
                }
                let Some(EffectOrigin::Card(reference)) = origin else {
                    continue;
                };
                let site = RunSite::new(eff, None, Some(card.clone()), owner, board_event.clone())
                    .at_trash(owner, trash_ix, reference);
                if EffectProbe::decision(self, owner, reads)
                    .immediate_from(
                        site,
                        Some(
                            EffectSource::effect(&card, BoxIdx::Effect(idx))
                                .resolving(eff.when, eff.active_at),
                        ),
                    )
                    .is_proven_dead()
                {
                    if !fired.contains(&candidate.key()) {
                        inactive.push(candidate);
                    }
                    continue;
                }
                let opt = ReactionOption {
                    effect_ref: self.registry.get(&card).and_then(|def| def.effect_ref(idx)),
                    card: card.clone(),
                    copy_position: self.effect_copy_position(origin, None),
                    iid: None,
                    label: ReactionLabel::Effect(EffectTiming::from_when(eff.when)),
                    inherited_from: None,
                    link: false,
                    granted: false,
                    granter: None,
                };
                push_cand(&mut out, fired, candidate, opt, false);
            }
        }
        let levent = Event::WouldLeave {
            iid,
            by_player,
            battle,
            kind,
        };
        for r in reader.collect_responders(&levent, Category::Immediate) {
            let candidate = LeaveReaction::SelfLeave {
                responder: r.clone(),
            };
            let Some(eff) = self.resolve(&r.source, r.effect_idx) else {
                continue;
            };
            if self.at_cap(&r.source, r.effect_idx, eff, r.origin.clone()) {
                continue;
            }
            if EffectProbe::decision(self, owner, reads)
                .immediate_from(
                    RunSite::new(eff, r.iid, None, r.controller, levent.clone())
                        .with_program(r.source.clone()),
                    Some(r.effect_source(eff, self.board(self.game.turn), self.registry)),
                )
                .is_proven_dead()
            {
                if !fired.contains(&candidate.key()) {
                    inactive.push(candidate);
                }
                continue;
            }
            let opt = self.effect_reaction_option(r.origin, r.iid, &r.source, eff);
            push_cand(&mut out, fired, candidate, opt, false);
        }
        for (sec_ix, card, idx, origin) in self.security_zone_candidates(owner) {
            let candidate = LeaveReaction::SecurityZone {
                origin: origin.clone(),
                sec_ix,
                source: card.clone(),
                effect_idx: idx,
            };
            let Some(eff) = self.resolve(&card, idx) else {
                continue;
            };
            if self.at_cap(&card, idx, eff, origin.clone()) {
                continue;
            }
            if EffectProbe::decision(self, owner, reads)
                .immediate_from(
                    RunSite::new(eff, None, Some(card.clone()), owner, board_event.clone())
                        .at_security((owner, sec_ix), self.game),
                    Some(
                        EffectSource::effect(&card, BoxIdx::Effect(idx))
                            .resolving(eff.when, eff.active_at),
                    ),
                )
                .is_proven_dead()
            {
                if !fired.contains(&candidate.key()) {
                    inactive.push(candidate);
                }
                continue;
            }
            let opt = ReactionOption {
                effect_ref: self
                    .registry
                    .get(&card)
                    .and_then(|def| def.effect_ref_for(eff)),
                card: card.clone(),
                copy_position: self.effect_copy_position(origin, None),
                iid: None,
                label: ReactionLabel::Effect(EffectTiming::from_when(eff.when)),
                inherited_from: None,
                link: false,
                granted: false,
                granter: None,
            };
            push_cand(&mut out, fired, candidate, opt, false);
        }
        out
    }

    fn keyword_reaction_option(&self, iid: Iid, ability: &KeywordAbility) -> ReactionOption {
        let tag = match ability.property {
            Property::Partition { .. } => "Partition",
            Property::Decode { .. } => "Decode",
            Property::Detach { .. } => "Detach",
            Property::Guard => "Guard",
            Property::Decoy { .. } => "Decoy",
            property => PreventKw::from_property(property).map_or("", PreventKw::tag),
        };
        ReactionOption {
            effect_ref: None,
            card: self.top_face(iid).unwrap_or_default(),
            copy_position: self.effect_copy_position(ability.origin.clone(), Some(iid)),
            iid: Some(iid),
            label: ReactionLabel::Keyword(tag.to_string()),
            inherited_from: (matches!(
                ability.active_at,
                ActiveAt::Inherited | ActiveAt::Breeding | ActiveAt::Link
            ) || (ability.active_at == ActiveAt::Granted
                && ability.origin.is_some()))
            .then(|| ability.source.clone()),
            link: ability.active_at == ActiveAt::Link,
            granted: ability.active_at == ActiveAt::Granted,
            granter: ability.granter,
        }
    }

    /// The actor and source box shown in a reaction menu.
    pub(super) fn effect_reaction_option(
        &self,
        origin: Option<EffectOrigin>,
        iid: Option<Iid>,
        source: &str,
        eff: &'static Effect,
    ) -> ReactionOption {
        let top = iid.and_then(|i| self.top_face(i));
        let inherited = matches!(
            eff.active_at,
            ActiveAt::Inherited | ActiveAt::Breeding | ActiveAt::Link | ActiveAt::Granted
        ) || top.as_deref().is_some_and(|top| top != source);
        let granted = eff.active_at == ActiveAt::Granted
            || matches!(origin, Some(EffectOrigin::Absorbed { .. }));
        ReactionOption {
            effect_ref: self
                .registry
                .get(source)
                .and_then(|card| card.effect_ref_for(eff)),
            card: top.unwrap_or_else(|| source.to_string()),
            copy_position: self.effect_copy_position(origin.clone(), iid),
            iid,
            label: ReactionLabel::Effect(EffectTiming::from_when(eff.when)),
            inherited_from: inherited.then(|| source.to_string()),
            link: eff.active_at == ActiveAt::Link,
            granted,
            granter: self.effect_granter(origin),
        }
    }

    /// Raise the §15-8-5-4 reaction menu (replay-aware — mirrors the `ask_*`
    /// machinery: an in-range recorded `Number` is consumed, anything else re-raises).
    /// `k == options.len()` = activate none. The event's subject card is the prompt
    /// `source` so the dialog shows WHO is leaving.
    /// `undone` parallels `options`: per-option mark for a prevent the very next §17
    /// check would undo, carried as a [`ChoiceWarning`] so the menu and the single-candidate
    /// gate say the same thing the same way.
    pub(super) fn ask_reaction(
        &mut self,
        chooser: Pid,
        source: &str,
        prompt: &PromptText,
        options: Vec<ReactionOption>,
        undone: &[bool],
    ) -> Result<usize, NeedDecision> {
        // Callers only raise with ≥2 candidates — made explicit: an empty menu can only
        // mean "activate none" (index == options.len()), never a zero-option decision.
        if options.is_empty() {
            return Ok(options.len());
        }
        let n = options.len() + 1;
        if let Some(value) =
            self.read_answer(DecisionScope::default(), chooser, None, None, |answer| {
                if let Answer::Number(k) = answer
                    && (0..n as i32).contains(k)
                {
                    return Some(*k as usize);
                }
                None
            })
        {
            return Ok(value);
        }
        let mut decision_prompt = DecisionPrompt::system_labeled(
            PickIntent::MayActivate,
            source.to_string(),
            prompt.clone(),
        );
        decision_prompt.warnings = options
            .iter()
            .enumerate()
            .filter(|(i, _)| undone.get(*i).copied().unwrap_or(false))
            .map(|(i, o)| ChoiceWarning {
                blocked: None,
                source_zone: None,
                option: Some(i),
                kind: WarningKind::NoEffect(NoEffectReason::UndoneImmediately),
                card: Some(o.card.clone()),
            })
            .collect();
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseReaction { options },
            prompt: decision_prompt,
        }))
    }

    /// Run one reaction with its own gate, a menu acceptance, or a decline-all pre-answer.
    /// Sub-picks still ask; mandatory bodies cannot be declined. Returns whether it prevented
    /// the leave. Otherwise the caller excludes it and collects the remaining reactions.
    #[allow(clippy::too_many_arguments)] // distinct leave-context parameters, not a bag
    fn run_leave_reaction(
        &mut self,
        cand: LeaveReaction,
        iid: Iid,
        cause: Option<Cause>,
        by_player: Option<Pid>,
        battle: bool,
        kind: LeaveKind,
        generation: u32,
        gate: Option<bool>,
        board_event: &Event,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let prevented = self.run_leave_reaction_inner(
            cand,
            iid,
            cause,
            by_player,
            battle,
            kind,
            generation,
            gate,
            board_event,
        )?;
        self.loop_execution.record(|| {
            ExecutionFact::build(FactKind::PreventionResult, |mapper| {
                Ok(serde_json::json!(
                    prevented
                        .iter()
                        .map(|id| mapper.instance(*id))
                        .collect::<Result<Vec<_>, _>>()?
                ))
            })
        });
        Ok(prevented)
    }

    #[allow(clippy::too_many_arguments)]
    fn run_leave_reaction_inner(
        &mut self,
        cand: LeaveReaction,
        iid: Iid,
        cause: Option<Cause>,
        by_player: Option<Pid>,
        battle: bool,
        kind: LeaveKind,
        generation: u32,
        gate: Option<bool>,
        board_event: &Event,
    ) -> Result<Vec<Iid>, NeedDecision> {
        if gate == Some(false)
            && matches!(
                cand,
                LeaveReaction::Kw { .. }
                    | LeaveReaction::Protector { .. }
                    | LeaveReaction::Partition { .. }
                    | LeaveReaction::Decode { .. }
                    | LeaveReaction::Detach { .. }
            )
        {
            return Ok(Vec::new());
        }
        let keyword = match &cand {
            LeaveReaction::Partition { copy } => Some(("Partition", copy, iid, None, None)),
            LeaveReaction::Decode { copy } => Some(("Decode", copy, iid, None, None)),
            LeaveReaction::Detach { copy } => Some(("Detach", copy, iid, None, None)),
            LeaveReaction::Kw { keyword, copy } => Some((
                "Prevent",
                copy,
                iid,
                Some(serde_json::json!(keyword.tag())),
                None,
            )),
            LeaveReaction::Protector {
                holder,
                copy,
                keyword,
                controller,
            } => Some((
                "Protector",
                copy,
                *holder,
                Some(match keyword {
                    Property::Guard => serde_json::json!(["Guard"]),
                    Property::Decoy { colors, traits } => {
                        serde_json::json!(["Decoy", colors, traits])
                    }
                    _ => {
                        self.loop_execution
                            .record(|| Err(crate::internals::loop_references::Uncertified));
                        serde_json::Value::Null
                    }
                }),
                Some(*controller),
            )),
            LeaveReaction::Field { .. }
            | LeaveReaction::SelfDeleted { .. }
            | LeaveReaction::SelfObserver { .. }
            | LeaveReaction::Trash { .. }
            | LeaveReaction::SelfLeave { .. }
            | LeaveReaction::Board { .. }
            | LeaveReaction::SecurityZone { .. } => None,
        };
        if let Some((kind, copy, holder, property, controller)) = keyword {
            self.loop_execution.record(|| {
                ExecutionFact::build(FactKind::Keyword, |mapper| {
                    let mut copy = copy.clone();
                    copy.map_loop_references(mapper)?;
                    Ok(serde_json::json!([
                        kind,
                        copy,
                        mapper.instance(holder)?,
                        mapper.instance(iid)?,
                        property,
                        controller
                    ]))
                })
            });
        }
        let partition = matches!(cand, LeaveReaction::Partition { .. });
        let prevented = match cand {
            LeaveReaction::Detach { copy } => {
                let ability = self.read_query(|reader| {
                    reader
                        .keyword_abilities(iid)
                        .into_iter()
                        .find(|a| a.copy == copy)
                })?;
                match ability {
                    Some(ability) => self.detach_reaction(iid, ability, generation),
                    None => Ok(false),
                }
            }
            LeaveReaction::Partition { copy } | LeaveReaction::Decode { copy } => {
                let Some(ability) = self.read_query(|reader| {
                    reader.keyword_abilities(iid).into_iter().find(|a| {
                        a.copy == copy
                            && if partition {
                                matches!(a.property, Property::Partition { .. })
                            } else {
                                matches!(a.property, Property::Decode { .. })
                            }
                    })
                })?
                else {
                    return Ok(Vec::new());
                };
                match ability.property {
                    Property::Partition { .. } => {
                        self.partition_reaction(iid, ability, generation, gate == Some(true))?
                    }
                    Property::Decode { .. } => {
                        self.decode_reaction(iid, ability, generation, gate == Some(true))?
                    }
                    _ => {}
                }
                Ok(false)
            }
            LeaveReaction::Field { responder } => {
                let event = Event::WouldBeDeleted {
                    iid,
                    // `Field` candidates are collected only for a deletion — the fallback
                    // is unreachable, kept for the no-panic discipline.
                    cause: cause.unwrap_or(Cause::Effect),
                };
                self.run_would_be_deleted_responder(&responder, event, gate, generation)
            }
            LeaveReaction::SelfDeleted {
                origin,
                source,
                effect_idx,
            } => {
                let Some((owner, _)) = self.find_instance(iid) else {
                    return Ok(Vec::new());
                };
                let Some(cause) = cause else {
                    return Ok(Vec::new());
                };
                self.run_self_reaction(
                    origin,
                    iid,
                    &source,
                    effect_idx,
                    Event::WouldBeDeletedSelf {
                        iid,
                        owner,
                        cause,
                        by_player,
                    },
                    gate,
                    generation,
                    None,
                )?;
                Ok(false)
            }
            LeaveReaction::SelfObserver { observer } => {
                let origin = self
                    .immediate_window
                    .as_ref()
                    .and_then(|window| window.observers.get(observer))
                    .and_then(|record| record.origin.clone());
                let Some(responder) = self.live_leave_self_observer(observer) else {
                    return Ok(Vec::new());
                };
                self.run_self_reaction(
                    origin,
                    iid,
                    &responder.source,
                    responder.effect_idx,
                    Event::WouldLeave {
                        iid,
                        by_player,
                        battle,
                        kind,
                    },
                    gate,
                    generation,
                    Some(observer),
                )?;
                Ok(false)
            }
            LeaveReaction::Trash {
                origin,
                trash_ix,
                source,
                effect_idx,
            } => {
                let Some((owner, _)) = self.find_instance(iid) else {
                    return Ok(Vec::new());
                };
                return self.run_trash_prevent_responder(
                    origin,
                    owner,
                    trash_ix,
                    &source,
                    effect_idx,
                    board_event.clone(),
                    gate,
                    generation,
                );
            }
            LeaveReaction::Kw { keyword: kw, copy } => {
                if !self.read_query(|reader| {
                    reader.keyword_abilities(iid).iter().any(|ability| {
                        ability.copy == copy
                            && PreventKw::from_property(ability.property) == Some(kw)
                    })
                })? {
                    return Ok(Vec::new());
                }
                let futile = self.read_query(|reader| {
                    cause.is_some_and(|cause| reader.keyword_futile(iid, kw, cause))
                })?;
                self.run_keyword_reaction(iid, kw, generation, gate == Some(true), futile)
            }
            LeaveReaction::SelfLeave { responder } => {
                let event = Event::WouldLeave {
                    iid,
                    by_player,
                    battle,
                    kind,
                };
                self.run_would_leave_responder(&responder, event, gate, generation)
            }
            LeaveReaction::Board { responder } => {
                return self.run_board_leave_responder(
                    &responder,
                    board_event.clone(),
                    gate,
                    generation,
                );
            }
            LeaveReaction::SecurityZone {
                origin,
                sec_ix,
                source,
                effect_idx,
            } => {
                let Some((owner, _)) = self.find_instance(iid) else {
                    return Ok(Vec::new());
                };
                return self.run_security_zone_responder(
                    origin,
                    owner,
                    sec_ix,
                    &source,
                    effect_idx,
                    board_event.clone(),
                    gate,
                    generation,
                );
            }
            LeaveReaction::Protector {
                holder,
                copy,
                keyword,
                controller,
            } => {
                return self.run_protector_reaction(
                    holder,
                    copy,
                    keyword,
                    controller,
                    board_event,
                    generation,
                    gate == Some(true),
                );
            }
        }?;
        Ok(if prevented { vec![iid] } else { Vec::new() })
    }

    /// §15-7-2 / §15-7-3 — the ONE gate every card-authored `Outcome::Prevent` pays
    /// through: apply the "by X" `cost` ops, and grant the replacement (`true`) only when EVERY
    /// one of them took effect ([`Applied::cost_paid`]). A cost that could not be executed in full
    /// (the sacrificed Digimon evaded / was immune, a redirected or guarded digivolution-card
    /// trash came up short — Q2006, Q5599, Q4775) yields no prevention: the leave / deletion
    /// proceeds. The `EffectActivated(Prevent)` log line is emitted only on payment, so a failed
    /// cost never reports a prevention that did not happen (mirrors `decoy_prevent_leave`, whose
    /// sacrifice-`delete()?` boolean is this same predicate for the engine-fixed keywords).
    /// `r_iid` = the responder's instance for the log's actor naming (`None` off-field).
    /// A terminal cost retains its executed prefix and grants no later replacement processing.
    pub(super) fn apply_replacement_cost(
        &mut self,
        cost: Vec<Op>,
        source: EffectSource<'_>,
        controller: Pid,
        generation: u32,
    ) -> Result<Option<Applied>, NeedDecision> {
        if self.game.result.is_some() {
            return Ok(None);
        }
        let applied = self.apply_sequence(cost, Some(source), controller, generation)?;
        Ok(self.game.result.is_none().then_some(applied))
    }

    pub(super) fn pay_prevent_cost(
        &mut self,
        cost: Vec<Op>,
        rules_source: EffectSource<'_>,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if self.game.result.is_some() {
            return Ok(false);
        }
        let source = rules_source.card;
        let box_idx = rules_source.box_idx;
        let r_iid = rules_source.actor;
        // Actor face captured BEFORE the cost (a self-sacrificing cost removes the instance).
        let active_at = match box_idx {
            BoxIdx::Effect(i) => self
                .resolve(source, i)
                .map_or(ActiveAt::Top, |e| e.active_at),
            _ => ActiveAt::Top,
        };
        let (actor, inherited_from) = self.prevent_src(r_iid, source, active_at);
        let link = active_at == ActiveAt::Link;
        let effect_ref = rules_source.effect_ref(self.registry);
        let Some(applied) =
            self.apply_replacement_cost(cost, rules_source, controller, generation)?
        else {
            return Ok(false);
        };
        if !Self::prevent_cost_paid(&applied) {
            // §15-7-2: the replacement's cost was not executed, so the replacement does not
            // happen. Two lines: the activation (the card DID declare its replacement — without
            // the `Prevent` marker, which says "it prevented"), then why nothing followed; or the
            // leave reads as if the card never answered. Declaring the replacement IS the
            // activation, so the line goes through the one rule and the pair cannot come apart.
            let line = actor.clone();
            self.events.push(ClientEvent::EffectActivated {
                processing_label: None,
                effect_ref: effect_ref.clone(),
                source: line,
                owner: controller,
                timing: None,
                inherited_from,
                granted: rules_source.granted,
                link,
                invoked_from: None,
                prevent_kw: None,
            });

            self.say_processing_condition_unmet(actor, controller);
            return Ok(false);
        }
        self.events.push(ClientEvent::EffectActivated {
            processing_label: None,
            effect_ref: effect_ref.clone(),
            source: actor,
            owner: controller,
            timing: Some(EffectTiming::Prevent),
            inherited_from,
            granted: rules_source.granted,
            link,
            invoked_from: None,
            prevent_kw: None,
        });
        Ok(true)
    }

    /// §15-7-2 / §15-7-3: the ONE question every prevent cost is asked — did EVERY op of it take
    /// effect? [`Self::pay_prevent_cost`] hands the batch a card's `Outcome::Prevent` produced; an
    /// engine-fixed §16 keyword hands the report the equivalent op would have written for what it
    /// actually paid. A cost short of what it asked for grants no replacement either way.
    fn prevent_cost_paid(cost: &Applied) -> bool {
        cost.cost_paid()
    }

    /// Serial and menu responders share complete body execution and prevention payment.
    #[allow(clippy::too_many_arguments)]
    fn run_would_be_deleted_responder(
        &mut self,
        responder: &Responder,
        event: Event,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let origin = responder.origin.clone();
        let r_iid = responder.iid;
        let source = responder.source.as_str();
        let effect_idx = responder.effect_idx;
        let controller = responder.controller;
        let Some(eff) = self.resolve(source, effect_idx) else {
            return Ok(false);
        };
        if self.at_cap(source, effect_idx, eff, origin.clone()) {
            return Ok(false); // §15-14-1: already used this turn
        }
        let site = if let Some(iid) = r_iid {
            RunSite::board_responder(
                eff,
                iid,
                source.to_owned(),
                self.top_face(iid),
                controller,
                event,
            )
        } else {
            RunSite::new(eff, None, Some(source.to_owned()), controller, event)
        };
        let rules_source = responder
            .effect_source(eff, self.board(self.game.turn), self.registry)
            .acting_as(site.self_iid, None);
        let result = self.apply_in_run(&site, |sim| {
            let (outcome, _) = sim.run_activated_at(
                &site,
                gate,
                Activation::Responder {
                    source,
                    index: effect_idx,
                    origin,
                },
                rules_source,
            )?;
            let (outcome, _chain) = sim.resolve_body(outcome, &site, |sim, ops| {
                sim.apply_sequence(ops, Some(rules_source), controller, generation)
            })?;
            if let Some(crate::PendingReplacement {
                cost_sequence: cost,
                replace,
            }) = outcome.accept(sim, ReplacementWindow::Leave)
            {
                match replace {
                    Replace::PreventLeave | Replace::MoveTo(_) => {
                        // A shield with no "by X" cost emits no op, so the coverage trace would say
                        // this card's effect never ran. The accepted replacement IS its board result.
                        #[cfg(test)]
                        crate::trace::record(
                            "RPL",
                            Some(&format!("{source}#{effect_idx}")),
                            &replace,
                        );

                        // Cost triggers stay in this leave's generation; only complete payment
                        // grants the replacement (§15-7-2).
                        return sim.pay_prevent_cost(cost, rules_source, controller, generation);
                    }
                    // M6/A3: a cost reduction has no meaning on a leave — a mis-scoped
                    // responder is skipped without paying its cost or burning its OPT.
                    Replace::DeckTrash { .. }
                    | Replace::PreventLeaves { .. }
                    | Replace::ReducePlayCost(_)
                    | Replace::PermitDigiXros { .. }
                    | Replace::ReduceDigivolveCost(_)
                    | Replace::ReduceUseCost(_)
                    | Replace::PermitOpponentDigisorption
                    | Replace::ReduceLinkCost(_) => {}
                }
            }
            Ok(false)
        });
        self.finish_site(&site, result)
    }

    /// Snapshot physical trash copies carrying a shared leave responder.
    fn trash_prevent_candidates(
        &self,
        owner: Pid,
    ) -> Vec<(usize, CardId, usize, Option<EffectOrigin>)> {
        let Some(pl) = self.game.players.get(owner) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, c) in pl.trash.iter().enumerate() {
            if let Some(def) = self.registry.get(c) {
                for (idx, eff) in def.effects.iter().enumerate() {
                    if eff.active_at == ActiveAt::Trash && eff.when == When::WouldLeaveBoard {
                        out.push((
                            i,
                            c.number().clone(),
                            idx,
                            Some(EffectOrigin::Card(c.identity)),
                        ));
                    }
                }
            }
        }
        out
    }

    /// Resolve one trash copy against the complete departure set.
    #[allow(clippy::too_many_arguments)]
    fn run_trash_prevent_responder(
        &mut self,
        origin: Option<EffectOrigin>,
        owner: Pid,
        trash_ix: usize,
        source: &CardId,
        effect_idx: usize,
        event: Event,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<Vec<Iid>, NeedDecision> {
        // Slot re-validation: the same card must still sit at this trash index.
        let still_there = self
            .game
            .players
            .get(owner)
            .and_then(|pl| pl.trash.get(trash_ix))
            .is_some_and(|c| Some(EffectOrigin::Card(c.identity)) == origin);
        if !still_there {
            return Ok(Vec::new());
        }
        let Some(eff) = self.resolve(source, effect_idx) else {
            return Ok(Vec::new());
        };
        // §15-14-1: the allowance belongs to this trash copy.
        if self.at_cap(source, effect_idx, eff, origin.clone()) {
            return Ok(Vec::new());
        }
        let site = RunSite::new(eff, None, Some(source.clone()), owner, event).at_trash(
            owner,
            trash_ix,
            self.game.players[owner].trash[trash_ix].identity,
        );
        let rules_source = EffectSource::effect(source, BoxIdx::Effect(effect_idx))
            .resolving(eff.when, eff.active_at)
            .acting_as(site.self_iid, None);
        self.run_leave_set_responder(&site, origin, effect_idx, rules_source, gate, generation)
    }

    /// One self-keyed `When::WouldLeave` responder (prevent OR the NEW-5 ops arm) —
    /// shared by the serial loop and the menu dispatch.
    #[allow(clippy::too_many_arguments)]
    fn run_would_leave_responder(
        &mut self,
        responder: &Responder,
        event: Event,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let origin = responder.origin.clone();
        let r_iid = responder.iid;
        let source = responder.source.as_str();
        let effect_idx = responder.effect_idx;
        let controller = responder.controller;
        let Some(eff) = self.resolve(source, effect_idx) else {
            return Ok(false);
        };
        if self.at_cap(source, effect_idx, eff, origin.clone()) {
            return Ok(false); // §15-14-1: already used this turn
        }
        let site =
            RunSite::new(eff, r_iid, None, controller, event).with_program(source.to_owned());
        let rules_source = responder
            .effect_source(eff, self.board(self.game.turn), self.registry)
            .acting_as(site.self_iid, None);
        let result = self.apply_in_run(&site, |sim| {
            let (outcome, _) = sim.run_activated_at(
                &site,
                gate,
                Activation::Responder {
                    source,
                    index: effect_idx,
                    origin,
                },
                rules_source,
            )?;
            let (outcome, _chain) = sim.resolve_body(outcome, &site, |sim, ops| {
                sim.apply_sequence(ops, Some(rules_source), controller, generation)
            })?;
            match outcome.accept(sim, ReplacementWindow::Leave) {
                Some(crate::PendingReplacement {
                    cost_sequence: cost,
                    replace,
                }) => match replace {
                    Replace::PreventLeave | Replace::MoveTo(_) => {
                        // A shield with no "by X" cost emits no op, so the coverage trace would say
                        // this card's effect never ran. The accepted replacement IS its board result.
                        #[cfg(test)]
                        crate::trace::record(
                            "RPL",
                            Some(&format!("{source}#{effect_idx}")),
                            &replace,
                        );
                        // A `Then` that ends in `Prevent` already burned its use above (its step 1
                        // activated it); a plain `Prevent` burns it here.

                        // The cost (e.g. "by deleting a Token/[Puppet]") runs as a DERIVED action of
                        // this leave — thread `generation` so its `[On Deletion]` triggers order
                        // correctly (§15-4), matching the ＜Decoy＞ delete-cost path
                        // (`decoy_prevent_leave`). (§15-7-2): the replacement is granted only
                        // when the cost went through in full — the same rule ＜Decoy＞ / ＜Guard＞ /
                        // ＜Scapegoat＞ / ＜Overclock＞ apply to their own sacrifice (BT24-018 Q5599:
                        // a prevented cost deletion ⇒ "yes, it leaves").
                        sim.pay_prevent_cost(cost, rules_source, controller, generation)
                    }
                    // M6/A3: a cost reduction has no meaning on a leave — a mis-scoped
                    // responder is skipped without paying its cost or burning its OPT.
                    Replace::DeckTrash { .. }
                    | Replace::PreventLeaves { .. }
                    | Replace::ReducePlayCost(_)
                    | Replace::PermitDigiXros { .. }
                    | Replace::ReduceDigivolveCost(_)
                    | Replace::ReduceUseCost(_)
                    | Replace::PermitOpponentDigisorption
                    | Replace::ReduceLinkCost(_) => Ok(false),
                },
                _ => Ok(false),
            }
        });
        self.finish_site(&site, result)
    }

    /// Snapshot face-up security copies carrying a shared leave responder.
    fn security_zone_candidates(
        &self,
        owner: Pid,
    ) -> Vec<(usize, CardId, usize, Option<EffectOrigin>)> {
        let Some(pl) = self.game.players.get(owner) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, s) in pl.security.iter().enumerate() {
            if !s.faceup {
                continue;
            }
            if let Some(def) = self.registry.get(&s.card) {
                for (idx, eff) in def.effects.iter().enumerate() {
                    if eff.when == When::WouldLeaveBoard && eff.active_at == ActiveAt::Security {
                        out.push((
                            i,
                            s.card.number().clone(),
                            idx,
                            Some(EffectOrigin::Card(s.card.identity)),
                        ));
                    }
                }
            }
        }
        out
    }

    /// Resolve one face-up security copy against the complete departure set.
    #[allow(clippy::too_many_arguments)]
    fn run_security_zone_responder(
        &mut self,
        origin: Option<EffectOrigin>,
        owner: Pid,
        sec_ix: usize,
        source: &CardId,
        effect_idx: usize,
        event: Event,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<Vec<Iid>, NeedDecision> {
        // Slot re-validation: still the same FACE-UP card at this index.
        let still_there = self
            .game
            .players
            .get(owner)
            .and_then(|pl| pl.security.get(sec_ix))
            .is_some_and(|s| s.faceup && Some(EffectOrigin::Card(s.card.identity)) == origin);
        if !still_there {
            return Ok(Vec::new());
        }
        let Some(eff) = self.resolve(source, effect_idx) else {
            return Ok(Vec::new());
        };
        if self.at_cap(source, effect_idx, eff, origin.clone()) {
            return Ok(Vec::new());
        }
        let site = RunSite::new(eff, None, Some(source.clone()), owner, event)
            .at_security((owner, sec_ix), self.game);
        let rules_source = EffectSource::effect(source, BoxIdx::Effect(effect_idx))
            .resolving(eff.when, eff.active_at)
            .acting_as(site.self_iid, None);
        self.run_leave_set_responder(&site, origin, effect_idx, rules_source, gate, generation)
    }

    fn collect_board_leave_reactions(
        &self,
        event: &Event,
        reads: Option<&crate::state::ProbeReads>,
        inactive: &mut Vec<LeaveReaction>,
    ) -> Vec<(LeaveReaction, ReactionOption, bool)> {
        let reader = Reader::on(
            self.board(self.game.turn).with_probe_reads(reads),
            self.registry,
        );
        let mut available = Vec::new();
        for responder in reader.collect_responders(event, Category::Immediate) {
            let Some(iid) = responder.iid else {
                continue;
            };
            let Some(eff) = self.resolve(&responder.source, responder.effect_idx) else {
                continue;
            };
            if self.at_cap(
                &responder.source,
                responder.effect_idx,
                eff,
                responder.origin.clone(),
            ) {
                continue;
            }
            let candidate = LeaveReaction::Board {
                responder: responder.clone(),
            };
            let site = RunSite::new(eff, Some(iid), None, responder.controller, event.clone())
                .with_program(responder.source.clone());
            if EffectProbe::decision(self, responder.controller, reads)
                .immediate_from(
                    site,
                    Some(responder.effect_source(eff, self.board(self.game.turn), self.registry)),
                )
                .is_proven_dead()
            {
                inactive.push(candidate);
            } else {
                let option = self.effect_reaction_option(
                    responder.origin.clone(),
                    Some(iid),
                    &responder.source,
                    eff,
                );
                available.push((candidate, option, false));
            }
        }
        available
    }

    /// Resolve one live source against the frozen departure collection.
    #[allow(clippy::too_many_arguments)]
    fn run_board_leave_responder(
        &mut self,
        responder: &Responder,
        event: Event,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let Some(r_iid) = responder.iid else {
            return Ok(Vec::new());
        };
        let origin = responder.origin.clone();
        let source = &responder.source;
        let effect_idx = responder.effect_idx;
        let owner = responder.controller;
        // The source must remain live; event members retain their trigger-time facts.
        if self.find_field_instance(r_iid).is_none() {
            return Ok(Vec::new());
        }
        let Some(eff) = self.resolve(source, effect_idx) else {
            return Ok(Vec::new());
        };
        if self.at_cap(source, effect_idx, eff, origin.clone()) {
            return Ok(Vec::new()); // §15-14-1: already used this turn
        }
        let site = RunSite::board_responder(
            eff,
            r_iid,
            source.clone(),
            self.top_face(r_iid),
            owner,
            event,
        );
        let rules_source = responder
            .effect_source(eff, self.board(self.game.turn), self.registry)
            .acting_as(site.self_iid, None);
        self.run_leave_set_responder(&site, origin, effect_idx, rules_source, gate, generation)
    }

    fn run_leave_set_responder(
        &mut self,
        site: &RunSite,
        origin: Option<EffectOrigin>,
        effect_idx: usize,
        rules_source: EffectSource<'_>,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let source = rules_source.card;
        let owner = site.controller;
        let result = self.apply_in_run(site, |sim| {
            let (outcome, _) = sim.run_activated_at(
                site,
                gate,
                Activation::Responder {
                    source,
                    index: effect_idx,
                    origin,
                },
                rules_source,
            )?;
            let (outcome, _chain) = sim.resolve_body(outcome, site, |sim, ops| {
                sim.apply_sequence(ops, Some(rules_source), owner, generation)
            })?;

            if let Some(crate::PendingReplacement {
                cost_sequence: cost,
                replace: Replace::PreventLeaves { targets },
            }) = outcome.accept(sim, ReplacementWindow::LeaveSet)
            {
                let paid = sim.pay_prevent_cost(cost, rules_source, owner, generation)?;
                if paid {
                    #[cfg(test)]
                    crate::trace::record("RPL", Some(&format!("{source}#{effect_idx}")), &targets);
                    return Ok(targets);
                }
            }
            Ok(Vec::new())
        });
        self.finish_site(site, result)
    }

    /// §16-46: choosing the payment also accepts activation; an empty answer declines.
    fn detach_reaction(
        &mut self,
        iid: Iid,
        ability: KeywordAbility,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Property::Detach { trait_ } = ability.property else {
            return Ok(false);
        };
        let Some((owner, index)) = self.find_instance(iid) else {
            return Ok(false);
        };
        let positions = self.read_query(|reader| reader.detach_links(iid, trait_))?;
        if positions.is_empty() {
            return Ok(false);
        }
        let options = positions
            .iter()
            .filter_map(|&position| {
                self.game.players[owner].battle[index]
                    .links
                    .get(position)
                    .map(|c| c.number().clone())
            })
            .collect();
        let source = self.top_face(iid).unwrap_or_default();
        let selected = self
            .choose_cards_count_masked(
                owner,
                options,
                Vec::new(),
                None,
                (1, 1),
                true,
                Vec::new(),
                &source,
                &crate::decision::prompt::catalog::engine_sim_deletion::DETACH,
            )
            .map_err(|mut need| {
                need.0.prompt.intent = PickIntent::MayActivate;
                need.0.prompt.source_iid = Some(iid);
                need
            })?;
        let Some(position) = selected
            .and_then(|picks| picks.first().copied())
            .and_then(|pick| positions.get(pick).copied())
        else {
            return Ok(false);
        };
        let actor = self.card_ref(iid);
        let applied = self.apply_effect_ops(
            vec![Op::TrashLinkAt {
                iid,
                index: position,
            }],
            &ability.source,
            BoxIdx::Keyword,
            Some(iid),
            owner,
            generation,
        )?;
        if self.game.result.is_some() || !Self::prevent_cost_paid(&applied) {
            return Ok(false);
        }
        self.push_keyword_prevent_activated(actor, owner, "Detach");
        Ok(true)
    }

    /// §16-36: resolve one chosen Decode copy while its source remains live.
    fn decode_reaction(
        &mut self,
        iid: Iid,
        ability: KeywordAbility,
        generation: u32,
        pre_answered: bool,
    ) -> Result<(), NeedDecision> {
        let Property::Decode { spec } = ability.property else {
            return Ok(());
        };
        let Some((owner, _)) = self.find_instance(iid) else {
            return Ok(());
        };
        let carrier = (ability.active_at != ActiveAt::Top).then_some(ability.source);
        let Some((p, ix)) = self.find_instance(iid) else {
            return Ok(());
        };
        let stack = self.game.players[p].battle[ix].stack.clone();
        let top_ix = stack.len().saturating_sub(1);
        // Candidate under-cards (strictly below the top) that match this spec, as (stack_index).
        let candidates: Vec<usize> = (0..top_ix)
            .filter(|&i| {
                stack
                    .get(i)
                    .and_then(StackCard::face_up)
                    .and_then(|c| self.registry.get(c))
                    .is_some_and(|d| spec.matches(d))
            })
            .collect();
        if candidates.is_empty() {
            return Ok(()); // no qualifying card for this spec → skip it
        }
        let src = self.top_face(iid).unwrap_or_default();
        let cards: Vec<CardId> = candidates
            .iter()
            .filter_map(|&i| stack.get(i).and_then(|c| c.face_up().cloned()))
            .collect();
        let Some(choice) = self
            .choose_cards_count_masked(
                owner,
                cards,
                Vec::new(),
                Some((iid, candidates.clone())),
                (1, 1),
                !pre_answered,
                Vec::new(),
                &src,
                &DECODE_PICK,
            )
            .map_err(|mut need| {
                need.0.prompt.intent = PickIntent::MayActivate;
                need.0.prompt.source_iid = Some(iid);
                need.0.prompt.inherited_from = carrier.clone();
                need
            })?
        else {
            return Ok(());
        };
        let Some(&pick_pos) = choice.first() else {
            return Ok(());
        };
        let Some(&stack_index) = candidates.get(pick_pos) else {
            return Ok(());
        };
        // Name the accepted ＜Decode＞ before the free play's facts land —
        // "X was played" out of a leaving stack read as causeless without it.
        self.events.push(ClientEvent::KeywordActivated {
            card: self.card_ref(iid),
            keyword: Kw::Decode,
            // Parity: an inherited ＜Decode＞ names its carrier (the digivolution
            // source whose inherited box grants it), so the log reads "Omnimon (inherited
            // from MetalGreymon) activated ＜Decode＞". `None` for a printed top-box ＜Decode＞.
            inherited_from: carrier.clone().map(CardRef::named),
            attack_id: self.current_attack_id(),
        });
        self.play_under_card_as_digimon(
            iid,
            stack_index,
            Payment::WithoutPaying,
            true,
            None, // no `then_grant`, so no §15-15-5 provenance to carry
            true,
            generation,
        )?;
        Ok(())
    }

    /// §16-29: select a complete distinct assignment for one chosen Partition copy.
    fn partition_reaction(
        &mut self,
        iid: Iid,
        ability: KeywordAbility,
        generation: u32,
        pre_answered: bool,
    ) -> Result<(), NeedDecision> {
        let Property::Partition { specs } = ability.property else {
            return Ok(());
        };
        if specs.is_empty() {
            return Ok(());
        }
        let Some((owner, ix)) = self.find_instance(iid) else {
            return Ok(());
        };
        // §16-29 "1 of EACH specified card in its digivolution cards": a DISTINCT under-card
        // (strictly below the top) per spec.
        let Some(stack) = self
            .game
            .players
            .get(owner)
            .and_then(|pl| pl.battle.get(ix))
            .map(|inst| inst.stack.clone())
        else {
            return Ok(());
        };
        let top_ix = stack.len().saturating_sub(1);
        // The face-up slots each spec admits, kept per spec so the assignment search and the
        // per-spec pick read the same pool.
        let admitted: Vec<Vec<usize>> = specs
            .iter()
            .map(|spec| {
                (0..top_ix)
                    .filter(|&i| {
                        stack
                            .get(i)
                            .and_then(StackCard::face_up)
                            .and_then(|c| self.registry.get(c))
                            .is_some_and(|d| spec.matches(d))
                    })
                    .collect()
            })
            .collect();
        // All-or-nothing per set, decided over EVERY distinct assignment rather than a greedy
        // first match: a dual-colour card taken by an earlier spec can leave a later one empty
        // while another assignment fills them all.
        if !crate::decision::can_assign_distinct(&admitted, &mut Vec::new()) {
            return Ok(()); // a specified card is missing → this set can't ＜Partition＞
        }
        let src = self.top_face(iid).unwrap_or_default();
        let gate = partition_gate_prompt(&src, specs);
        let positions: Vec<usize> = (0..top_ix)
            .filter(|position| admitted.iter().any(|slots| slots.contains(position)))
            .collect();
        let options: Vec<CardId> = positions
            .iter()
            .filter_map(|&position| stack.get(position).and_then(StackCard::face_up).cloned())
            .collect();
        let constraints = MaterialConstraints {
            eligible: positions
                .iter()
                .map(|position| {
                    admitted
                        .iter()
                        .enumerate()
                        .filter_map(|(role, slots)| slots.contains(position).then_some(role))
                        .collect()
                })
                .collect(),
            capacities: vec![1; specs.len()],
            wildcards: Vec::new(),
            conflicts: Vec::new(),
            limits: Vec::new(),
        };
        let selected = self.read_answer(
            DecisionScope::default(),
            owner,
            (!pre_answered).then(|| Answer::Indices(Vec::new())),
            None,
            |answer| match answer {
                Answer::Indices(selected)
                    if (!pre_answered && selected.is_empty())
                        || (selected.len() == specs.len() && constraints.accepts(selected)) =>
                {
                    Some(selected.clone())
                }
                _ => None,
            },
        );
        let Some(selected) = selected else {
            let mut prompt = DecisionPrompt::system_labeled(PickIntent::MayActivate, src, gate);
            prompt.source_iid = Some(iid);
            prompt.inherited_from =
                (ability.active_at != ActiveAt::Top).then(|| ability.source.clone());
            return Err(NeedDecision::new(Decision {
                chooser: owner,
                kind: DecisionKind::ChooseMaterials {
                    options,
                    zones: vec![CardZone::Battle; positions.len()],
                    locations: positions
                        .iter()
                        .map(|&position| {
                            Some(PickLocation {
                                iid,
                                position: Some(position),
                            })
                        })
                        .collect(),
                    requirements: specs
                        .iter()
                        .map(|spec| {
                            GroupLabel::Text(partition_slot_prompt(
                                &self.top_face(iid).unwrap_or_default(),
                                spec,
                            ))
                        })
                        .collect(),
                    constraints,
                    min: specs.len(),
                    optional: !pre_answered,
                    preview: None,
                },
                prompt,
            }));
        };
        if selected.is_empty() {
            return Ok(());
        }
        let assigned: Vec<usize> = selected
            .into_iter()
            .filter_map(|index| positions.get(index).copied())
            .collect();
        self.events.push(ClientEvent::KeywordActivated {
            card: self.card_ref(iid),
            keyword: Kw::Partition,
            inherited_from: (ability.active_at != ActiveAt::Top)
                .then(|| CardRef::named(ability.source.clone())),
            attack_id: self.current_attack_id(),
        });
        self.play_without_paying_together(
            assigned
                .into_iter()
                .map(|stack_index| PlaySource::Under {
                    card: SelectedUnderCard::at(self.game, iid, stack_index),
                })
                .collect(),
            true,
            false,
            None,
            Some(EffectSource::effect(&ability.source, BoxIdx::Keyword).on_instance(Some(iid))),
            owner,
            generation,
        )?;
        Ok(())
    }

    /// Capture each printed or granted copy before another reaction can remove it.
    fn leave_self_reactors(&self, iid: Iid) -> Vec<Responder> {
        let mut reactors = Vec::new();
        Reader::on(self.board(self.game.turn), self.registry).collect_field_responders(
            When::WouldLeaveSelf,
            When::WouldLeaveSelf.category(),
            Some(iid),
            &mut reactors,
        );
        reactors
    }

    fn observer_copy(&self, observer: &SelfLeaveObserver) -> Option<crate::state::EffectCopy> {
        match observer.slot {
            ObserverSlot::Public(handle) => {
                let (zone, index) = self.decisions.information.tracked_slot(handle)?;
                if let Some(EffectOrigin::Absorbed {
                    absorber,
                    grant,
                    via: lineage,
                    ..
                }) = observer.origin.clone()
                {
                    let (owner, host_ix) = self.find_instance(observer.iid)?;
                    let via = self.game.players[owner].battle[host_ix]
                        .stack
                        .iter()
                        .position(|card| card.card.identity == absorber)?;
                    return Some(crate::state::EffectCopy::Absorbed {
                        absorber: via,
                        donor: index,
                        grant,
                        via: lineage,
                    });
                }
                crate::state::EffectCopy::from_zone(zone, index)
            }
            ObserverSlot::Installed(index) => Some(crate::state::EffectCopy::Installed(index)),
            ObserverSlot::RemoteGrant | ObserverSlot::Departed => None,
        }
    }

    fn capture_leave_self_observers(&mut self, iid: Iid) -> Vec<usize> {
        let mut captured = Vec::new();
        for responder in self.leave_self_reactors(iid) {
            let source = responder.source;
            let effect_idx = responder.effect_idx;
            let copy = self.resolve(&source, effect_idx).and_then(|effect| {
                crate::state::effect_source_copies(
                    self.game,
                    self.registry,
                    iid,
                    &source,
                    effect_idx,
                    effect,
                )
                .into_iter()
                .find(|copy| {
                    crate::state::effect_copy_origin(self.game, iid, copy.clone())
                        == responder.origin
                })
            });
            let Some(window) = &self.immediate_window else {
                break;
            };
            let existing = window.observers.iter().position(|observer| {
                observer.iid == iid
                    && observer.source == source
                    && observer.effect_idx == effect_idx
                    && match &copy {
                        Some(copy) => self.observer_copy(observer) == Some(copy.clone()),
                        None => observer.origin == responder.origin,
                    }
            });
            let index = if let Some(index) = existing {
                index
            } else {
                let slot = if let Some((zone, index)) = copy.clone().and_then(|c| c.zone_slot(iid))
                {
                    let Some(handle) = self
                        .decisions
                        .information
                        .track_public(self.game, zone, index)
                    else {
                        continue;
                    };
                    ObserverSlot::Public(handle)
                } else if let Some(crate::state::EffectCopy::Installed(index)) = copy {
                    ObserverSlot::Installed(index)
                } else if matches!(
                    responder.origin,
                    Some(EffectOrigin::BoardGrant { .. } | EffectOrigin::Granted { .. })
                ) {
                    ObserverSlot::RemoteGrant
                } else {
                    continue;
                };
                let Some(window) = &mut self.immediate_window else {
                    break;
                };
                window.observers.push(SelfLeaveObserver {
                    origin: responder.origin,
                    iid,
                    source,
                    effect_idx,
                    slot,
                    fired: false,
                });
                window.observers.len().saturating_sub(1)
            };
            captured.push(index);
        }
        captured
    }

    fn live_leave_self_observer(&self, index: usize) -> Option<Responder> {
        let observer = self.immediate_window.as_ref()?.observers.get(index)?;
        if observer.fired || matches!(observer.slot, ObserverSlot::Departed) {
            return None;
        }
        let copy = self.observer_copy(observer);
        self.leave_self_reactors(observer.iid)
            .into_iter()
            .find(|current| {
                if current.source != observer.source || current.effect_idx != observer.effect_idx {
                    return false;
                }
                if matches!(observer.slot, ObserverSlot::RemoteGrant) {
                    return current.origin == observer.origin;
                }
                copy.as_ref().is_some_and(|copy| {
                    self.resolve(&current.source, current.effect_idx)
                        .is_some_and(|effect| {
                            crate::state::effect_source_copies(
                                self.game,
                                self.registry,
                                observer.iid,
                                &current.source,
                                current.effect_idx,
                                effect,
                            )
                            .contains(copy)
                        })
                })
            })
    }

    fn leave_self_observer_at_cap(
        &self,
        index: usize,
        source: &str,
        idx: usize,
        eff: &Effect,
    ) -> bool {
        let Some(observer) = self
            .immediate_window
            .as_ref()
            .and_then(|w| w.observers.get(index))
        else {
            return true;
        };
        self.at_cap(source, idx, eff, observer.origin.clone())
    }

    pub(super) fn reserved_self_observers(&self, zone: ZoneId, index: usize) -> Vec<usize> {
        self.immediate_window
            .iter()
            .flat_map(|w| &w.observers)
            .enumerate()
            .filter_map(|(i, observer)| {
                let slot = self.observer_copy(observer)?.zone_slot(observer.iid)?;
                (slot == (zone, index)).then_some(i)
            })
            .collect()
    }

    pub(super) fn restore_reserved_self_observers(
        &mut self,
        indices: &[usize],
        zone: ZoneId,
        index: usize,
    ) {
        for &i in indices {
            let Some(observer) = self
                .immediate_window
                .as_mut()
                .and_then(|w| w.observers.get_mut(i))
            else {
                continue;
            };
            if let ObserverSlot::Public(old) = observer.slot
                && let Some(handle) = self
                    .decisions
                    .information
                    .track_public(self.game, zone, index)
            {
                self.decisions.information.release_tracked(old);
                observer.slot = ObserverSlot::Public(handle);
            }
        }
    }

    pub(super) fn forget_installed_observer(&mut self, iid: Iid, removed: usize) {
        if let Some(window) = &mut self.immediate_window {
            for observer in window.observers.iter_mut().filter(|o| o.iid == iid) {
                if let ObserverSlot::Installed(index) = observer.slot {
                    observer.slot = if index == removed {
                        ObserverSlot::Departed
                    } else {
                        ObserverSlot::Installed(index.saturating_sub(usize::from(index > removed)))
                    };
                }
            }
        }
    }

    /// Collect the departing instance's printed Top / Inherited `WouldBeDeletedSelf`
    /// boxes in stack order, preserving each printed source and effect index. This is
    /// the self-keyed half of the deletion's immediate reaction window, not a broadcast
    /// sweep. Collection neither executes effects nor records their OPT use.
    /// The shared reaction runner orders these boxes with prevention, revalidates their
    /// source and OPT before activation, and resolves their Ops / Then / Paid while the
    /// stack is still present. Saving or playing a source changes later candidates;
    /// successful prevention closes the cause without running its remaining self boxes.
    fn deleted_self_reactors(&self, iid: Iid) -> Vec<Responder> {
        let mut reactors = Vec::new();
        Reader::on(self.board(self.game.turn), self.registry).collect_field_responders(
            When::WouldBeDeletedSelf,
            When::WouldBeDeletedSelf.category(),
            Some(iid),
            &mut reactors,
        );
        reactors
    }

    #[allow(clippy::too_many_arguments)] // source record and leave context stay explicit
    fn run_self_reaction(
        &mut self,
        origin: Option<EffectOrigin>,
        iid: Iid,
        source: &str,
        idx: usize,
        event: Event,
        gate: Option<bool>,
        generation: u32,
        observer: Option<usize>,
    ) -> Result<(), NeedDecision> {
        let Some((owner, _)) = self.find_instance(iid) else {
            return Ok(());
        };
        let Some(eff) = self.resolve(source, idx) else {
            return Ok(());
        };
        let mut responders = Vec::new();
        Reader::on(self.board(self.game.turn), self.registry).collect_field_responders(
            eff.when,
            eff.when.category(),
            Some(iid),
            &mut responders,
        );
        let responder = responders
            .into_iter()
            .find(|r| r.source == source && r.effect_idx == idx && r.origin == origin);
        let live = match observer {
            Some(index) => self.live_leave_self_observer(index).is_some(),
            None => responder.is_some(),
        };
        if !live {
            return Ok(());
        }
        let at_cap = observer.map_or_else(
            || self.at_cap(source, idx, eff, origin.clone()),
            |index| self.leave_self_observer_at_cap(index, source, idx, eff),
        );
        if at_cap {
            return Ok(());
        }
        let site = RunSite::new(eff, Some(iid), None, owner, event).with_program(source.to_owned());
        let facts = self.capture_card_at_event(iid)?;
        let fallback = match origin.as_ref() {
            Some(EffectOrigin::Granted { .. } | EffectOrigin::BoardGrant { .. }) => {
                EffectSource::granted(source, None, BoxIdx::Effect(idx))
            }
            _ => EffectSource::effect(source, BoxIdx::Effect(idx)).on_instance(Some(iid)),
        }
        .resolving(eff.when, eff.active_at);
        let src = responder
            .as_ref()
            .map_or(fallback, |r| {
                r.effect_source(eff, self.board(self.game.turn), self.registry)
            })
            .acting_as(Some(iid), facts.as_ref());
        let (outcome, _) = self.run_activated_at(
            &site,
            gate,
            Activation::Responder {
                source,
                index: idx,
                origin,
            },
            src,
        )?;
        if outcome.activates()
            && let Some(observer) =
                observer.and_then(|index| self.immediate_window.as_mut()?.observers.get_mut(index))
        {
            observer.fired = true;
        }
        // Preserve the original non-preventing Outcome contract, including Paid/Then,
        // source attribution and nested questions. Ordinary pending effects remain parked.
        self.resolve_and_apply(outcome, &site, |sim, ops| {
            sim.apply_sequence(ops, Some(src), owner, generation)
        })
    }

    /// Q2004: one accepted redirect replaces the complete simultaneous trash.
    pub(super) fn poll_would_trash_digivolution(
        &mut self,
        targets: &[Iid],
        shape: TrashDigivolutionShape,
        generation: u32,
    ) -> Result<Option<(Iid, usize)>, NeedDecision> {
        let digimon_targets = self.read_query(|reader| {
            targets
                .iter()
                .copied()
                .filter(|&iid| reader.is_field_digimon(iid))
                .collect::<Vec<_>>()
        })?;
        if digimon_targets.is_empty() {
            return Ok(None);
        }
        let root = self.begin_immediate_cause();
        let result = (|| {
            let event = Event::WouldTrashDigivolution {
                targets: targets.to_vec(),
                shape,
            };
            let mut programs =
                self.read_query(|reader| reader.collect_responders(&event, Category::Immediate))?;
            programs.retain(|r| {
                r.iid.is_some_and(|holder| {
                    digimon_targets.iter().any(|&target| {
                        target != holder
                            && self
                                .find_instance(target)
                                .is_some_and(|(owner, _)| owner == r.controller)
                    })
                })
            });
            let mut declined = [false; 2];
            while let Some((index, gate)) = self.next_immediate(
                programs.iter().map(|r| (r, &event)),
                &mut declined,
                &triggers::IMMEDIATE_REACTIONS,
            )? {
                let r = programs.remove(index);
                if let Some(count) = self.run_trash_digivolution_responder(
                    &r,
                    targets,
                    event.clone(),
                    gate,
                    generation,
                )? {
                    return Ok(Some(count));
                }
            }
            Ok(None)
        })();
        self.finish_immediate_cause(root);
        result
    }

    /// One `WouldTrashDigivolution` redirect responder — the single opt-in bookkeeping,
    /// shared by the serial loop and the menu dispatch. `Some(n)` = redirected, with `n` the
    /// digivolution cards the redirected cost really removed from the responder (E-5).
    #[allow(clippy::too_many_arguments)]
    fn run_trash_digivolution_responder(
        &mut self,
        responder: &Responder,
        targets: &[Iid],
        event: Event,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<Option<(Iid, usize)>, NeedDecision> {
        let Some(r_iid) = responder.iid else {
            return Ok(None);
        };
        let origin = responder.origin.clone();
        let source = &responder.source;
        let effect_idx = responder.effect_idx;
        let owner = responder.controller;
        // The responder (and the target) must still be on the field.
        if self.find_instance(r_iid).is_none()
            || !targets
                .iter()
                .any(|&target| self.find_instance(target).is_some())
        {
            return Ok(None);
        }
        let Some(eff) = self.resolve(source, effect_idx) else {
            return Ok(None);
        };
        if self.at_cap(source, effect_idx, eff, origin.clone()) {
            return Ok(None); // §15-14-1: already used this turn
        }
        // A FAIL-SAFE, not the rule: §18-2-4 keeps the window shut inside an overwrite processing,
        // so no board reaches this bound today. It stays because "the engine may never panic"
        // must not depend on one rule staying implemented. Asked before the gate so the bound
        // never throws away an answer it just took.
        if self.redirect_depth >= MAX_REDIRECT_STEPS {
            self.record_redirect_overflow(source, effect_idx, eff);
            return Ok(None);
        }
        let site =
            RunSite::new(eff, Some(r_iid), None, owner, event).with_program(source.to_owned());
        let rules_source = responder
            .effect_source(eff, self.board(self.game.turn), self.registry)
            .acting_as(site.self_iid, None);
        let result = self.apply_in_run(&site, |sim| {
            let (outcome, _) = sim.run_activated_at(
                &site,
                gate,
                Activation::Responder {
                    source,
                    index: effect_idx,
                    origin,
                },
                rules_source,
            )?;
            // Only the `Prevent` cost below is marked as the overwrite processing and counted
            // against the depth bound. A responder answering `Outcome::ThenSequence` would run its first
            // step here, outside both — no registrant does today (BT10-084 is the only one).
            let (outcome, _chain) = sim.resolve_body(outcome, &site, |sim, ops| {
                sim.apply_sequence(ops, Some(rules_source), owner, generation)
            })?;
            if let Some(crate::PendingReplacement {
                cost_sequence: cost,
                replace,
            }) = outcome.accept(sim, ReplacementWindow::TrashRedirect)
            {
                match replace {
                    Replace::PreventLeave | Replace::MoveTo(_) => {
                        // A shield with no "by X" cost emits no op, so the coverage trace would say
                        // this card's effect never ran. The accepted replacement IS its board result.
                        #[cfg(test)]
                        crate::trace::record(
                            "RPL",
                            Some(&format!("{source}#{effect_idx}")),
                            &replace,
                        );

                        // The `cost` ops ARE the redirected trash on the responder's own stack
                        // (generation-threaded so any derived triggers order correctly, §15-4).
                        // (E-5): the redirect happened as soon as the responder opted in —
                        // what its cost really removed is what the issuing op reports (Q2006: a
                        // responder that could not supply all N leaves the "by" cost unmet).
                        // §18-2-4: this IS the overwrite processing, and it can't be interrupted — so
                        // the batch is marked and the window stays shut for its whole length. The
                        // depth counter below is the fail-safe behind that rule, not the thing that
                        // stops the chain.
                        sim.redirect_depth += 1;
                        let applied = sim.apply_sequence(
                            cost,
                            Some(rules_source.carrying_out_an_overwrite()),
                            owner,
                            generation,
                        );
                        sim.redirect_depth = sim.redirect_depth.saturating_sub(1);
                        let applied = applied?;
                        if sim.game.result.is_some() {
                            return Ok(None);
                        }
                        return Ok(Some((r_iid, applied.trashed_dv(r_iid))));
                    }
                    // A cost reduction has no meaning here — a mis-scoped responder is skipped.
                    Replace::DeckTrash { .. }
                    | Replace::PreventLeaves { .. }
                    | Replace::ReducePlayCost(_)
                    | Replace::PermitDigiXros { .. }
                    | Replace::ReduceDigivolveCost(_)
                    | Replace::ReduceUseCost(_)
                    | Replace::PermitOpponentDigisorption
                    | Replace::ReduceLinkCost(_) => {}
                }
            }
            Ok(None)
        });
        self.finish_site(&site, result)
    }

    /// Name the responder that would have nested past [`MAX_REDIRECT_STEPS`] and record the
    /// fault. First writer wins, like the `Then` chain's overflow: the run keeps unwinding
    /// through sites that cannot know a fault is outstanding.
    fn record_redirect_overflow(
        &mut self,
        source: &CardId,
        effect_idx: usize,
        eff: &'static Effect,
    ) {
        if self.fault.get().is_some() {
            return;
        }
        self.fault.set(Some(EngineFault::RedirectChainTooLong {
            box_id: self.registry.get(source).map(|def| EffectBoxId {
                card: def.number,
                index: effect_idx,
                active_at: eff.active_at,
            }),
            limit: MAX_REDIRECT_STEPS,
        }));
    }

    fn collect_protector_reactions(
        &self,
        event: &Event,
        reads: Option<&crate::state::ProbeReads>,
    ) -> Vec<(LeaveReaction, ReactionOption, bool)> {
        let reader = Reader::on(
            self.board(self.game.turn).with_probe_reads(reads),
            self.registry,
        );
        let mut candidates = Vec::new();
        for (controller, player) in self.game.players.iter().enumerate() {
            for holder in player.battle.iter().map(|i| i.iid) {
                if !reader.is_field_digimon(holder) {
                    continue;
                }
                for ability in reader.keyword_abilities(holder) {
                    if protector_targets(event, holder, controller, ability.property).is_empty() {
                        continue;
                    }
                    candidates.push((
                        LeaveReaction::Protector {
                            holder,
                            copy: ability.copy.clone(),
                            keyword: ability.property,
                            controller,
                        },
                        self.keyword_reaction_option(holder, &ability),
                        false,
                    ));
                }
            }
        }
        candidates
    }

    #[allow(clippy::too_many_arguments)]
    fn run_protector_reaction(
        &mut self,
        holder: Iid,
        copy: KeywordCopy,
        keyword: Property,
        controller: Pid,
        event: &Event,
        generation: u32,
        pre_answered: bool,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let Some(ability) = self.read_query(|reader| {
            reader
                .keyword_abilities(holder)
                .into_iter()
                .find(|a| a.copy == copy && a.property == keyword)
        })?
        else {
            return Ok(Vec::new());
        };
        let mut targets = protector_targets(event, holder, controller, keyword);
        let prompt = if keyword == Property::Guard {
            &GUARD
        } else {
            &DECOY
        };
        if !pre_answered
            && !self
                .ask_yesno_labeled(controller, &ability.source, prompt)
                .map_err(|mut question| {
                    question.0.prompt.source_iid = Some(holder);
                    question.0.prompt.prevention = Some(PreventionContext {
                        payer: self.card_ref(holder),
                        targets: targets
                            .iter()
                            .map(|&target| self.card_ref(target))
                            .collect(),
                        choose_one: keyword != Property::Guard,
                    });
                    question
                })?
        {
            return Ok(Vec::new());
        }
        let source =
            EffectSource::effect(&ability.source, BoxIdx::Keyword).on_instance(Some(holder));
        let actor = self.card_ref(holder);
        if !self.delete(
            holder,
            Cause::Effect,
            Some(controller),
            Some(source),
            generation,
        )? {
            return Ok(Vec::new());
        }
        let tag = if keyword == Property::Guard {
            "Guard"
        } else {
            "Decoy"
        };
        self.push_keyword_prevent_activated(actor, controller, tag);
        targets.retain(|iid| self.find_instance(*iid).is_some());
        if keyword == Property::Guard {
            Ok(targets)
        } else {
            Ok(self
                .choose_required_labeled(controller, targets, &ability.source, &DECOY_TARGET)?
                .into_iter()
                .collect())
        }
    }

    /// One engine-fixed §16 prevent keyword: ask its gate (unless the menu
    /// pre-answered it — clicking the option IS the activation intent, so the yes/no is
    /// skipped and the optional sacrifice pick becomes a required pick) and pay. Called
    /// only when [`Self::keyword_payable`] held at collection/poll time; each arm keeps
    /// the original defensive re-finds.
    fn run_keyword_reaction(
        &mut self,
        iid: Iid,
        kw: PreventKw,
        generation: u32,
        pre_answered: bool,
        futile: bool,
    ) -> Result<bool, NeedDecision> {
        let Some((p, _)) = self.find_instance(iid) else {
            return Ok(false);
        };
        let src = self.top_face(iid).unwrap_or_default(); // The keyword-bearing card
        // Keep the payer's printed provenance even when Armor removes its top card.
        let actor = CardRef {
            iid: Some(iid),
            card: Some(src.clone()),
        };
        match kw {
            // §16-22 `<Evade>`: by suspending this Digimon, prevent the deletion.
            PreventKw::Evade => {
                if !pre_answered && !self.ask_yesno_labeled_futile(p, &src, &EVADE, futile)? {
                    return Ok(false);
                }
                // Q3416: Evade suspends by an effect.
                if !self.suspend(iid, generation, true)? {
                    return Ok(false);
                }
                self.push_keyword_prevent_activated(actor.clone(), p, kw.tag());
                Ok(true)
            }
            // §16-25 `<Barrier>`: when this would be deleted **in battle**, by trashing the
            // top of your security stack, prevent the deletion.
            PreventKw::Barrier => {
                if !pre_answered && !self.ask_yesno_labeled_futile(p, &src, &BARRIER, futile)? {
                    return Ok(false);
                }
                let Some(index) = self
                    .game
                    .players
                    .get(p)
                    .and_then(|pl| pl.security.len().checked_sub(1))
                else {
                    return Ok(false);
                };
                if !self.trash_security_card_at(p, index, generation)? {
                    return Ok(false);
                }
                self.push_keyword_prevent_activated(actor.clone(), p, kw.tag());
                Ok(true)
            }
            // §16-19: pay the top card while retaining at least one digivolution card.
            // A stale entry that can no longer pay does not prevent deletion.
            PreventKw::ArmorPurge => {
                if !pre_answered && !self.ask_yesno_labeled_futile(p, &src, &ARMOR_PURGE, futile)? {
                    return Ok(false);
                }
                let Some((pp, ix)) = self.find_instance(iid) else {
                    return Ok(false);
                };
                if self.game.players[pp].battle[ix].stack.len() <= 1 {
                    return Ok(false);
                }
                let Some(top) = self.remove_top_card(ZoneId::Under(iid, UnderPile::Stack)) else {
                    return Ok(false);
                };
                self.events.push(ClientEvent::StackTrashed {
                    card: self.card_ref(iid),
                    cards: vec![top.number().clone()],
                    de_digivolve: false,
                });
                self.trash_or_remove_stack(pp, vec![top]); // §4-21 token / §4-19 ＜Overflow＞
                self.push_keyword_prevent_activated(actor.clone(), p, kw.tag());
                Ok(true)
            }
            // N2 (BT20-080 Fenriloogamon) §16-32 ＜Scapegoat＞: when this Digimon would be
            // deleted OTHER THAN by one of the controller's OWN effects, by deleting 1 of their OTHER
            // Digimon, prevent that deletion. The INVERSE of ＜Decoy＞ (§16-18): ＜Decoy＞ deletes SELF to
            // protect ANOTHER; ＜Scapegoat＞ deletes ANOTHER to protect SELF. The `by_player != Some(p)`
            // cause carve-out lives in [`Self::keyword_payable`].
            PreventKw::Scapegoat => {
                let sacrifices = self.read_query(|reader| reader.scapegoat_sacrifices(iid, p))?;
                // §16-32 "by deleting 1 of your other Digimon" is optional — pick a sacrifice or
                // decline (a menu pick makes it required, auto-resolved when only one qualifies).
                let picked = if pre_answered {
                    self.choose_required_labeled(p, sacrifices, &src, &SCAPEGOAT)?
                } else {
                    self.choose_optional_labeled(
                        p,
                        sacrifices,
                        PickIntent::MayActivate,
                        None,
                        &src,
                        &SCAPEGOAT,
                    )?
                };
                let Some(sac) = picked else {
                    return Ok(false);
                };
                // Pay the cost: delete the chosen OTHER Digimon (the controller's OWN effect ⇒ won't
                // recursively trip another ＜Scapegoat＞/＜Decoy＞). §15-7-2: only prevent if the
                // sacrifice actually left (a prevented/immune sacrifice grants no prevention) —
                // and only THEN log the activation (no phantom "prevented" line otherwise).
                let source = EffectSource::effect(&src, BoxIdx::Keyword).on_instance(Some(iid));
                if self.delete(sac, Cause::Effect, Some(p), Some(source), generation)? {
                    self.push_keyword_prevent_activated(actor.clone(), p, kw.tag());
                    return Ok(true);
                }
                Ok(false)
            }
            // §16-37: protected sources stay visible but cannot pay Fragment.
            // Replacements can still change the actual payment, checked under §15-7-2.
            PreventKw::Fragment { count } => {
                let under_cards = self.read_query(|reader| reader.fragment_pool(iid))?;
                let open = self
                    .read_query(|reader| reader.stack_positions_open_to_a_trash(iid, true))?
                    .open;
                if count == 0 || open.len() < count {
                    return Ok(false);
                }
                let cards: Vec<CardId> = under_cards.iter().map(|(_, c)| c.clone()).collect();
                let untrashable = under_cards
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (pos, _))| (!open.contains(pos)).then_some(i))
                    .collect();
                let positions = under_cards.iter().map(|(pos, _)| *pos).collect();
                let Some(chosen) = self
                    .choose_cards_count_masked(
                        p,
                        cards,
                        Vec::new(),
                        Some((iid, positions)),
                        (count, count),
                        !pre_answered,
                        untrashable,
                        &src,
                        &FRAGMENT_PICK,
                    )
                    .map_err(|mut need| {
                        need.0.prompt.intent = PickIntent::MayActivate;
                        need.0.prompt.source_iid = Some(iid);
                        if futile {
                            need.0.prompt.warnings.push(ChoiceWarning {
                                blocked: None,
                                source_zone: None,
                                option: None,
                                kind: WarningKind::NoEffect(NoEffectReason::UndoneImmediately),
                                card: Some(src.clone()),
                            });
                        }
                        need
                    })?
                else {
                    return Ok(false);
                };
                if chosen.is_empty() {
                    return Ok(false);
                }
                // Chosen indices are into the POOL — map each back to its stack position, drop
                // the ones BT9-109's guard holds (Q1920: a ＜Fragment＞ trash is an effect's
                // trash), then remove high→low so lower indices stay valid, and route to the
                // trash (§4-21 token / §4-19 ＜Overflow＞) and note the digivolution trash.
                let mut guarded: Vec<CardId> = Vec::new();
                let mut paid = 0usize;
                if let Some((p2, ix2)) = self.find_instance(iid) {
                    let open = self
                        .read_query(|r| r.stack_positions_open_to_a_trash(iid, true))?
                        .open;
                    let len = self.game.players[p2].battle[ix2].stack.len();
                    // A position that is still a §4-3-2 digivolution card and still may not be
                    // taken is one the guard holds; one past the pile is a slot the pause took.
                    let held = |pos: usize| pos < len.saturating_sub(1) && !open.contains(&pos);
                    // §15-15-5 names the CARDS that were chosen and not affected, so they are kept
                    // in pick order — the positions below have to be sorted for the removal.
                    guarded = chosen
                        .iter()
                        .filter_map(|&i| under_cards.get(i))
                        .filter(|&&(pos, _)| held(pos))
                        .map(|(_, card)| card.clone())
                        .collect();
                    let mut idxs: Vec<usize> = chosen
                        .into_iter()
                        .filter_map(|i| under_cards.get(i).map(|&(s, _)| s))
                        .collect();
                    idxs.sort_unstable_by(|a, b| b.cmp(a));
                    idxs.dedup();
                    idxs.retain(|pos| open.contains(pos));
                    let by = Some(self.capture_effect_event(
                        EffectSource::effect(&src, BoxIdx::Keyword).on_instance(Some(iid)),
                        p,
                    )?);
                    let host = self.game.players[p2].battle[ix2].iid;
                    let source_host = self.capture_digivolution_host(host)?;
                    let mut removed = Vec::new();
                    for i in idxs {
                        if i < len.saturating_sub(1)
                            && let Some(c) =
                                self.remove_card(ZoneId::Under(host, UnderPile::Stack), i)
                        {
                            removed.push(c);
                        }
                    }
                    if !removed.is_empty() {
                        self.events.push(ClientEvent::StackTrashed {
                            card: self.card_ref(iid),
                            cards: card_numbers(&removed),
                            de_digivolve: false,
                        });
                    }
                    paid = removed.len();
                    let slots = self.trash_or_remove_stack(p2, removed.clone());
                    let noted: Vec<(CardInstance, Option<usize>)> =
                        removed.into_iter().zip(slots).collect();
                    self.note_host_digivolution_cards_trashed(
                        source_host,
                        host,
                        &noted,
                        by,
                        generation,
                    )?;
                }
                // §15-7-2: fewer than `count` of the picked cards went, so the "by trashing"
                // condition was not executed — no prevention, and the Digimon is deleted as it
                // would have been. What did go stays gone; the refusal names why the rest did not
                // (the guard that held them, or a slot the pause left behind).
                let cost = Applied::from_reports(vec![OpReport::dv_removed(iid, count, paid)]);
                if !Self::prevent_cost_paid(&cost) {
                    if !guarded.is_empty() {
                        // A protection refusal is silent on the board, so say it the way the
                        // checkpoint says it: one line per digivolution card the guard kept,
                        // against the keyword carrier whose cost they left short.
                        self.refuse_immune_chosen(iid, &guarded, Some(src.as_str()));
                    } else {
                        self.refuse(Some(iid), FailReason::Gone);
                    }
                    // Two lines (activation, then why nothing followed), like every payer: the
                    // keyword was declared, so its carrier is named — without the keyword's
                    // "prevented" marker, which is the SUCCESS line's.
                    let carrier = CardRef {
                        iid: Some(iid),
                        card: Some(src.clone()),
                    };
                    self.events.push(ClientEvent::EffectActivated {
                        processing_label: None,
                        effect_ref: None,
                        source: carrier.clone(),
                        owner: p,
                        timing: None,
                        inherited_from: None,
                        granted: false,
                        link: false,
                        invoked_from: None,
                        prevent_kw: None,
                    });
                    self.say_processing_condition_unmet(carrier, p);
                    return Ok(false);
                }
                self.push_keyword_prevent_activated(actor.clone(), p, kw.tag());
                Ok(true) // §16-37: deletion prevented (the cost was paid in full)
            }
        }
    }

    /// §15-4 + §17: stabilize rule checks before selecting each pending effect.
    /// Checks never interrupt an effect's Then/Paid processing.
    pub(super) fn settle(&mut self) -> Result<(), NeedDecision> {
        self.settle_after(None, None)
    }

    /// Drain this window and its descendants through the ordinary pending rules.
    /// Older entries stay in Game so zone exits still invalidate their anchors.
    pub(super) fn settle_after(
        &mut self,
        after: Option<u64>,
        checked: Option<&mut security::CheckedSecurity<'_>>,
    ) -> Result<(), NeedDecision> {
        self.publish_placements(0, PlacementCause::Action, 0)?;
        self.refresh_persistent_order()?;
        self.restrict_probe_pending();
        let generation = self
            .pending_batch(after)
            .map_or(0, |(generation, _, _)| generation);
        self.resume_processing(
            super::loop_processing::ProcessingResume {
                after,
                stage: super::loop_processing::ProcessingStage::PrepareRules { generation },
                order: None,
            },
            checked,
        )
    }

    pub(super) fn resume_processing(
        &mut self,
        mut resume: super::loop_processing::ProcessingResume,
        mut checked: Option<&mut security::CheckedSecurity<'_>>,
    ) -> Result<(), NeedDecision> {
        use super::loop_processing::ProcessingStage;
        let after = resume.after;
        let mut advanced = false;
        let initial_sequence = self.game.next_pending_sequence;
        let mut rounds = 0usize;
        let mut pending_steps = 0usize;
        let mut cycle = super::loops::CompulsoryCycle::forced();
        let mut optional_cycle = super::loop_procedure::OptionalCycle::default();
        loop {
            if self.fault.get().is_some() {
                return Ok(());
            }
            if self.game.result.is_some() {
                self.game.pending.clear();
                return Ok(());
            }
            match resume.stage {
                ProcessingStage::PrepareRules { generation }
                | ProcessingStage::Rules { generation } => {
                    if matches!(resume.stage, ProcessingStage::PrepareRules { .. }) {
                        self.finish_rule_attacks()?;
                        if self.fault.get().is_some() || self.game.result.is_some() {
                            continue;
                        }
                    } else if self.observe_processing(
                        &resume,
                        checked.as_deref_mut(),
                        advanced,
                        true,
                        &mut cycle,
                        &mut optional_cycle,
                    )? {
                        return Ok(());
                    }
                    let start = self.used;
                    let execution = self.loop_execution.begin();
                    let changed = self.rule_check_in_window(generation)?;
                    optional_cycle.record_step(
                        None,
                        self.answers,
                        start,
                        self.used,
                        execution.finish(),
                    );
                    advanced = true;
                    if changed {
                        if rounds >= SETTLE_ROUNDS_CAP {
                            self.fault.set(Some(EngineFault::RuleChecksTooLong {
                                limit: SETTLE_ROUNDS_CAP,
                            }));
                            return Ok(());
                        }
                        rounds += 1;
                        resume.stage = ProcessingStage::Rules { generation };
                        self.mark_settled();
                    } else {
                        resume.stage = ProcessingStage::PreparePending;
                    }
                    continue;
                }
                ProcessingStage::PreparePending => {
                    self.finish_rule_attacks()?;
                    if self.fault.get().is_some() || self.game.result.is_some() {
                        continue;
                    }
                    self.prune_dead_pending()?;
                    if let Some(checked) = checked.as_deref() {
                        self.game.pending.retain(|pe| {
                            !(after.is_none_or(|base| pe.sequence > base)
                                && checked.consumed_pending(pe))
                        });
                    }
                    resume.stage = ProcessingStage::Pending;
                    continue;
                }
                ProcessingStage::Pending => {}
            }
            let Some((generation, chooser, positions)) = self.pending_batch(after) else {
                break;
            };
            // A committed sentinel keeps applying while the SAME batch continues; any
            // batch change (derived generation, chooser flip, batch drained) resets it
            // and the next batch gets a fresh picker (§15-4-3: choose again after every
            // resolution).
            let sequences: Vec<u64> = positions
                .iter()
                .filter_map(|&i| self.game.pending.get(i))
                .map(|pe| pe.sequence)
                .collect();
            let continuing = match &resume.order {
                Some((g, c, ordered))
                    if *g == generation
                        && *c == chooser
                        && sequences.iter().all(|s| ordered.contains(s)) =>
                {
                    true
                }
                _ => {
                    resume.order = None;
                    false
                }
            };
            if self.observe_processing(
                &resume,
                checked.as_deref_mut(),
                advanced,
                self.game.next_pending_sequence > initial_sequence && resume.order.is_none(),
                &mut cycle,
                &mut optional_cycle,
            )? {
                return Ok(());
            }
            let answers_before_pending = self.used;
            let execution = self.loop_execution.begin();
            if pending_steps >= super::loops::PENDING_STEPS_CAP {
                self.fault.set(Some(EngineFault::PendingEffectsTooLong {
                    limit: super::loops::PENDING_STEPS_CAP,
                }));
                return Ok(());
            }
            pending_steps += 1;
            let probing_descendants = self.probe.as_ref().is_some_and(|p| {
                p.effect_stop && p.after_answer(self.used) && p.baseline_sequence.is_some()
            });
            if !continuing || probing_descendants {
                // §15-4-3: the picker — only when ≥2 options are DISTINGUISHABLE.
                // Round 2 (B1): an OFF-FIELD pending's identity ADDS
                // (effect_idx, kind) — the Q6815 two-box trash card and the §16
                // keyword pendings are DIFFERENT effects whose order now decides
                // which of them LIVES (resolving one moves the shared anchored
                // card), so they must be offered, never resolved in queue order
                // unasked.
                //
                // A pending whose activation would provably do nothing used
                // to be dropped from this list. It is now offered and MARKED — the
                // choice of resolution order is the player's, and one of the options
                // being inert is a fact about it, not a reason to decide for them. The
                // queue is untouched either way: an inert-now effect re-probes on the
                // next iteration (an earlier resolution may create its targets).
                // §15-7-5 rides the same probe: a row that would pay its "by X" in full
                // and buy nothing says THAT instead (`Sim::probe_row_no_effect`).
                let live: Vec<usize> = positions.to_vec();
                let row_reason = |sim: &Self, i: usize| {
                    sim.game
                        .pending
                        .get(i)
                        .and_then(|pe| sim.probe_row_no_effect(i, pe, chooser))
                };
                // §15-4-3: distinct effect boxes are choices even on one instance.
                let mut idents: Vec<PendingKey> = live
                    .iter()
                    .filter_map(|&i| self.game.pending.get(i))
                    .map(|pending| pending_key(pending, self.registry))
                    .collect();
                idents.sort_unstable();
                idents.dedup();
                if idents.len() >= 2 {
                    if probing_descendants && let Some(p) = &mut self.probe {
                        p.ordering_stop = true;
                        return Err(p.pause(&PROBE_EFFECT));
                    }
                    // The picker DISPLAY collapses exact-duplicate pendings — the
                    // same `PendingKey` queued once per triggering event in one
                    // batch — a DISPLAY-ONLY fold: the queue is untouched and
                    // outcomes are symmetric between the folded copies. For effect
                    // boxes the leftovers die at the §15-14-1 use cap (ST24-13 /
                    // BT25-029: a [Once Per Turn] reactor hit by N events); for §16
                    // keyword pendings (which bypass `at_cap`) every folded copy
                    // resolves on later drain iterations — two same-number
                    // ＜Fortitude＞ Digimon fold to one row and BOTH still replay,
                    // each off its own anchor, in either click order (round-3 B1).
                    // Distinct boxes keep different keys, so all still list; the
                    // earliest live position is the representative the player clicks.
                    // The `kind` component is defensive: no shipped
                    // Fortitude/Ascension card has an [On Deletion] at effect_idx 0,
                    // so today nothing collides without it (round-2 lens-3 scan).
                    let mut seen: Vec<PendingKey> = Vec::new();
                    let mut distinct: Vec<usize> = Vec::new();
                    for &i in &live {
                        if let Some(pe) = self.game.pending.get(i) {
                            let key = pending_key(pe, self.registry);
                            if !seen.contains(&key) {
                                seen.push(key);
                                distinct.push(i);
                            }
                        }
                    }
                    let shown: Vec<PendingEffectView> = distinct
                        .iter()
                        .filter_map(|&i| self.game.pending.get(i))
                        .map(|pe| self.pending_effect_view(pe))
                        .collect();
                    let (active, can_skip) = self.decisions.status(chooser, &sequences);
                    let marks: Vec<Option<NoEffectReason>> =
                        distinct.iter().map(|&i| row_reason(self, i)).collect();
                    let probe = EffectProbe::row(self, chooser);
                    let ineffective_options = distinct
                        .iter()
                        .zip(&marks)
                        .enumerate()
                        .filter_map(|(index, (&position, reason))| {
                            let pending = self.game.pending.get(position)?;
                            (reason.is_some()
                                && probe.can_leave_ineffective_pending_unselected(pending))
                            .then_some(index)
                        })
                        .collect();
                    let n = shown.len();
                    let k = self.ask_pending_effect(
                        chooser,
                        shown,
                        &marks,
                        PendingSkip {
                            active,
                            can_skip,
                            ineffective_options,
                        },
                    )?;
                    if k < n {
                        // Clicking an effect = the §15-6 intent to activate it: its
                        // gate is pre-answered YES and it resolves NOW.
                        if let Some(&pos) = distinct.get(k)
                            && pos < self.game.pending.len()
                        {
                            let pe = self.game.pending.remove(pos);
                            self.run_window_pending(&pe, Some(true), checked.as_deref_mut())?;
                            optional_cycle.record_step(
                                Some(&pe),
                                self.answers,
                                answers_before_pending,
                                self.used,
                                execution.finish(),
                            );
                            self.decisions
                                .finish(DecisionScope::pending(pe.controller, pe.sequence));
                            resume.stage = ProcessingStage::PrepareRules {
                                generation: pe.generation.saturating_add(1),
                            };
                            advanced = true;
                        }
                        continue;
                    }
                    if k == n {
                        resume.order = Some((generation, chooser, sequences));
                    } else {
                        self.decisions.cover(chooser, &sequences);
                        optional_cycle.record_step(
                            None,
                            self.answers,
                            answers_before_pending,
                            self.used,
                            execution.finish(),
                        );
                        resume.stage = ProcessingStage::PreparePending;
                        advanced = true;
                        continue; // Declining optional processing does not choose an order.
                    }
                }
            }
            let head = positions.first().copied();
            let Some(head) = head else {
                break;
            };
            if head >= self.game.pending.len() {
                break;
            }
            let pe = self.game.pending.remove(head);
            self.run_window_pending(&pe, None, checked.as_deref_mut())?;
            optional_cycle.record_step(
                Some(&pe),
                self.answers,
                answers_before_pending,
                self.used,
                execution.finish(),
            );
            self.decisions
                .finish(DecisionScope::pending(pe.controller, pe.sequence));
            resume.stage = ProcessingStage::PrepareRules {
                generation: pe.generation.saturating_add(1),
            };
            advanced = true;
        }
        self.mark_settled();
        #[cfg(test)]
        assert!(
            self.game
                .pending
                .iter()
                .all(|pe| after.is_some_and(|base| pe.sequence <= base)),
            "settle returned with eligible pending effects"
        );
        Ok(())
    }

    /// §15-4-3-3: rule-processing triggers join the window already being formed.
    fn rule_check_in_window(&mut self, generation: u32) -> Result<bool, NeedDecision> {
        let before = self.game.next_pending_sequence;
        let start = self.game.placements.len();
        let changed = self.rule_check_step()?;
        self.publish_placements(start, PlacementCause::Rule, generation)?;
        for pending in &mut self.game.pending {
            if pending.sequence > before {
                pending.generation = generation;
            }
        }
        Ok(changed)
    }

    /// §17-1-3: every rule removal in this sweep uses the same initial target set.
    pub(super) fn rule_check_step(&mut self) -> Result<bool, NeedDecision> {
        let all_iids: Vec<Iid> = [self.game.turn, 1 - self.game.turn]
            .into_iter()
            .flat_map(|p| {
                self.game.players[p]
                    .battle
                    .iter()
                    .map(|i| i.iid)
                    .collect::<Vec<_>>()
            })
            .collect();
        // §17-1-3-1: 0-DP Digimon (those that HAVE DP — `has_dp`, whose exact complement is the
        // §17-1-3-2 stray-trash sweep) → deletion.
        let doomed: Vec<Iid> = self.read_query(|reader| {
            all_iids
                .iter()
                .copied()
                .filter(|&iid| {
                    reader.is_field_digimon(iid)
                        && reader.has_dp(iid)
                        && reader.effective_dp(iid) == 0
                })
                .collect()
        })?;
        // §17-1-3-2-1 + -2-2 + -2-4: DP-less Digimon, Options in the battle area that no effect
        // placed there (/ Q1921 — a ＜De-Digivolve＞-surfaced [X Antibody]), and face-down
        // field cards placed by no effect → trashed (whole instance, §4-7-8). Gathered from the
        // SAME entry snapshot as `doomed` (§17-1-3 processes both lists simultaneously); anything
        // still doomed above is excluded by construction, because `is_trash_target`'s DP test is
        // `has_dp`'s exact complement. A field Digi-Egg has no printed DP; if it sits in the battle
        // area as a top card it is a trash target unless it can otherwise be a Digimon. (Eggs reach
        // the battle area only via effects; we DON'T trash a normal hatched egg in the breeding
        // area — that zone is never scanned here.) §8-3-2-1's own parenthetical settles the sibling
        // case the other way: a stack whose top "became a Tamer via ＜De-Digivolve＞" stays on the
        // field — a Tamer in the battle area IS its own home, so it is on none of the §17-1-3-2
        // lists.
        let strays: Vec<(Iid, LeaveReason)> = self.read_query(|reader| {
            all_iids
                .iter()
                .copied()
                .filter_map(|iid| {
                    let (p, ix) = reader.find_instance(iid)?;
                    let inst = &reader.game.players[p].battle[ix];
                    let reason = if inst.stack.last().is_some_and(|c| c.face_down) {
                        LeaveReason::FaceDown
                    } else if reader.is_trash_target(iid) {
                        if reader
                            .board
                            .live_top(reader.registry, iid)
                            .is_some_and(|c| c.is_option())
                        {
                            LeaveReason::OptionOnTop
                        } else {
                            LeaveReason::DigimonWithoutDp
                        }
                    } else {
                        return None;
                    };
                    Some((iid, reason))
                })
                .collect()
        })?;
        // §17-1-3-2-4 reaches the breeding area too: a pile whose top is face down is neither a
        // Digimon nor a Tamer there either.
        let hidden_tops_breeding: Vec<Iid> = self.read_query(|reader| {
            (0..2)
                .flat_map(|p| reader.game.players[p].breeding.iter())
                .filter(|inst| {
                    inst.stack.last().is_some_and(|card| card.face_down)
                        || (!inst.stack.last().is_some_and(|top| top.card.effect_placed)
                            && reader
                                .board
                                .live_field_top(reader.registry, inst.iid)
                                .is_some_and(|card| !card.is_digimon()))
                })
                .map(|inst| inst.iid)
                .collect()
        })?;
        let field_iids: Vec<_> = [self.game.turn, 1 - self.game.turn]
            .into_iter()
            .flat_map(|p| {
                self.game.players[p]
                    .battle
                    .iter()
                    .chain(&self.game.players[p].breeding)
                    .map(|inst| inst.iid)
            })
            .collect();
        let link_trims = self.plan_rule_link_trims(&field_iids)?;
        if !doomed.is_empty()
            || !strays.is_empty()
            || !hidden_tops_breeding.is_empty()
            || !link_trims.is_empty()
        {
            self.loop_execution.record(|| {
                ExecutionFact::build(FactKind::RuleTargets, |mapper| {
                    let doomed = doomed
                        .iter()
                        .map(|id| mapper.instance(*id))
                        .collect::<Result<Vec<_>, _>>()?;
                    let strays = strays
                        .iter()
                        .map(|(id, reason)| Ok((mapper.instance(*id)?, reason)))
                        .collect::<Result<Vec<_>, crate::internals::loop_references::Uncertified>>(
                        )?;
                    let breeding = hidden_tops_breeding
                        .iter()
                        .map(|id| mapper.instance(*id))
                        .collect::<Result<Vec<_>, _>>()?;
                    let links = link_trims
                        .iter()
                        .map(|(id, cards)| {
                            let mut cards = cards.clone();
                            cards.map_loop_references(mapper)?;
                            Ok((mapper.instance(*id)?, cards))
                        })
                        .collect::<Result<Vec<_>, crate::internals::loop_references::Uncertified>>(
                        )?;
                    Ok(serde_json::json!([doomed, strays, breeding, links]))
                })
            });
        }
        let board_before = (!doomed.is_empty()).then(|| self.game.clone());
        let frame = self.next_frame;
        self.next_frame += 1;
        self.apply_frames.push(frame);
        let sweep = self.prepare_deletions(&doomed, Cause::DpZero, None, None, 0);
        self.apply_frames.pop();
        let captured = match sweep {
            Ok(captured) => captured,
            Err(mut pause) => {
                if pause.0.prompt.cause.is_none()
                    && pause.0.prompt.cause_cards.is_empty()
                    && !self.probe.as_ref().is_some_and(|p| p.hidden_exit)
                {
                    pause.0.prompt.dp_explanations = self.read_query(|reader| {
                        doomed
                            .iter()
                            .map(|&iid| {
                                crate::internals::dp_explanation::dp_explanation(
                                    reader.board,
                                    reader.registry,
                                    iid,
                                )
                            })
                            .collect()
                    })?;
                    let (cards, boxes, owners) = self.read_query(|reader| {
                        let mut cards = Vec::new();
                        let mut boxes = Vec::new();
                        let mut owners = Vec::new();
                        for &iid in &doomed {
                            for card in
                                crate::state::dp_reducers(reader.board, reader.registry, iid)
                            {
                                if !cards.contains(&card) {
                                    cards.push(card);
                                }
                            }
                            boxes.push(reader.sole_reducer_box(iid));
                            owners.push(reader.sole_reducer_owner(iid));
                        }
                        (cards, boxes, owners)
                    })?;
                    if let [only] = cards.as_slice() {
                        pause.0.prompt.cause = Some(only.clone());
                        if let Some(Some(reducer)) = boxes.first()
                            && boxes.iter().all(|item| item.as_ref() == Some(reducer))
                        {
                            pause.0.prompt.cause_invoked_from = reducer.invoked_from.clone();
                            pause.0.prompt.cause_effect_ref = reducer.effect_ref.clone();
                            pause.0.prompt.cause_timing =
                                reducer.when.and_then(EffectTiming::from_when);
                            pause.0.prompt.cause_inherited = reducer.inherited;
                            pause.0.prompt.cause_link = reducer.link;
                            pause.0.prompt.cause_granted = reducer.granted;
                        }
                    }
                    if let Some(owner) = owners.first()
                        && owners.iter().all(|item| item == owner)
                    {
                        pause.0.prompt.cause_owner = *owner;
                    }
                    pause.0.prompt.cause_cards = cards;
                }
                return Err(pause);
            }
        };
        let any = self.atomic_step(|sim| {
            let mut captured = captured;
            let mut members = Vec::new();
            let mut options = Vec::new();
            let mut any = false;
            // §4-19-5: all simultaneous Overflow belongs to its owner's turn priority.
            for owner in [sim.game.turn, 1 - sim.game.turn] {
                let mut index = 0;
                while index < captured.len() {
                    if captured
                        .get(index)
                        .and_then(|c| c.deleted_facts.as_ref())
                        .is_some_and(|facts| facts.owner == owner)
                    {
                        let capture = captured.remove(index);
                        let (report, member) = sim.commit_deletion_member(capture)?;
                        any |= report.took();
                        members.extend(member);
                    } else {
                        index += 1;
                    }
                }
                for &(iid, reason) in &strays {
                    if let Some((p, index)) = sim.find_instance(iid).filter(|(p, _)| *p == owner) {
                        options.extend(sim.commit_trash_instance(iid, p, index, reason)?);
                        any = true;
                    }
                }
                for &iid in &hidden_tops_breeding {
                    if let Some((p, FieldZone::Breeding, ix)) = sim.find_field_instance(iid)
                        && p == owner
                    {
                        sim.trash_breeding_pile(p, ix)?;
                        any = true;
                    }
                }
                for (iid, cards) in &link_trims {
                    let Some((p, _, _)) = sim
                        .find_field_instance(*iid)
                        .filter(|(p, _, _)| *p == owner)
                    else {
                        continue;
                    };
                    any |= sim.trash_link_copies(*iid, p, cards);
                }
            }
            sim.publish_deletions(members, None, 1)?;
            if !options.is_empty() {
                sim.emit_trigger(Event::OptionTrashedFromBattle { members: options }, 1)?;
            }
            Ok(any)
        })?;
        self.mark_settled();
        Ok(any || board_before.is_some_and(|before| !before.board_eq(self.game)))
    }

    fn plan_rule_link_trims(
        &mut self,
        all_iids: &[Iid],
    ) -> Result<Vec<(Iid, Vec<CardInstance>)>, NeedDecision> {
        let mut trims = Vec::new();
        for &iid in all_iids {
            let Some((p, _, _)) = self.find_field_instance(iid) else {
                continue;
            };
            let Some(inst) = crate::state::field_instance(self.game, iid) else {
                continue;
            };
            if inst.links.is_empty() {
                continue; // the common case: nothing linked, nothing to check
            }
            let links = inst.links.clone();
            let limit = self.read_query(|reader| reader.link_limit(iid))?;
            // §17-1-3-2-6/-7: requirements and recipient identity match the Link entry gate.
            let mut keep: Vec<(usize, CardInstance)> = Vec::new();
            let mut doomed: Vec<(usize, CardInstance)> = Vec::new();
            for (index, c) in links.into_iter().enumerate() {
                let fails = self.read_query(|reader| {
                    reader.registry.get(&c).is_some_and(|d| {
                        d.link.is_some() && reader.link_req_for(d, p, iid).is_none()
                    })
                })?;
                if fails {
                    doomed.push((index, c));
                } else {
                    keep.push((index, c));
                }
            }
            // D3 (Q6370): the -5 excess among the survivors is the OWNER's choice
            // ("the link cards to trash are chosen by the player") — a labeled pick of the
            // excess count (auto-resolved when there is no real choice; pausable, replay-safe:
            // a pause unwinds the draft before any removal).
            if keep.len() > limit {
                let excess = keep.len() - limit;
                let options = keep.iter().map(|(_, card)| card.number().clone()).collect();
                let positions = keep.iter().map(|(position, _)| *position).collect();
                if let Some(mut idxs) = self.choose_exact_link_cards(
                    p,
                    options,
                    excess,
                    (iid, positions),
                    None,
                    &LINK_TRIM,
                )? {
                    // Remove high→low so lower indices stay valid.
                    idxs.sort_unstable_by(|a, b| b.cmp(a));
                    idxs.dedup();
                    for i in idxs {
                        if i < keep.len() {
                            doomed.push(keep.remove(i));
                        }
                    }
                }
                // Defensive: `choose_exact_cards_labeled` never under-delivers, but a stale
                // replayed answer must not leave the host over the limit — fail-closed to
                // the oldest-first §17 trim for any remainder.
                while keep.len() > limit {
                    doomed.push(keep.remove(0));
                }
            }
            if !doomed.is_empty() {
                trims.push((iid, doomed.into_iter().map(|(_, card)| card).collect()));
            }
        }
        Ok(trims)
    }

    /// Trash a breeding-area pile whole: the instance leaves (face-down slots disclosed), every
    /// card of it is named to the trash, and the digivolution cards are noted as trashed.
    pub(super) fn trash_breeding_pile(&mut self, p: Pid, ix: usize) -> Result<(), NeedDecision> {
        let inst = self.remove_breeding_instance(p, ix, PileExit::Disclose)?;
        let mut cards: Vec<Option<CardId>> = inst.all_ids().cloned().map(Some).collect();
        cards.extend(inst.links.iter().map(|card| Some(card.number().clone())));
        self.events.push(ClientEvent::Moved {
            player: p,
            from: Zone::Breeding,
            to: Zone::Trash,
            cards,
            from_iid: None,
        });
        self.trash_whole_stack(p, inst.stack, inst.links);
        Ok(())
    }

    /// THE one exit through which a battle-area instance leaves the field — every site that
    /// pulls an [`Instance`] out of a `battle` vec MUST go through here (delete, bounce,
    /// field→security, DNA/DigiXros/link absorption, burst Tamer return, place-under,
    /// ＜Delay＞/stray trash). §4-7-8: every card of the pile leaves with the instance, the
    /// face-down slots included; `exit` says which of them become public HERE, so no leave
    /// site can forget (grep check: `battle.remove(` must appear only in this function). The
    /// caller routes the pile through [`Self::trash_whole_stack`] (§4-21 token routing, §4-19-1
    /// ＜Overflow＞ — leaving from under a card is a trigger).
    /// Deliberately does NOT emit `Event::UnderTamerTrashed`: the Tamer is gone, there is
    /// no instance left to react (only `Op::TrashUnderTamerFacedownBottom` emits it).
    /// Returns the whole pile for the caller to trash or re-home. Q1037: rule disposal of
    /// its remaining cards does not broadcast digivolution-card trash effects.
    pub(super) fn remove_battle_instance(
        &mut self,
        p: Pid,
        ix: usize,
        exit: PileExit,
    ) -> Result<Instance, NeedDecision> {
        if let Some(inst) = self.game.players.get(p).and_then(|pl| pl.battle.get(ix)) {
            let iid = inst.iid;
            let face_down = exit.disclosed(inst);
            self.probe_read_attached(iid)?;
            if !face_down.is_empty() {
                self.disclose_cards(
                    ZoneId::Under(iid, UnderPile::Stack),
                    &face_down,
                    Recipients::Public,
                )?;
            }
        }
        Ok(self.game.detach_field(p, FieldZone::Battle, ix))
    }

    /// The information the pile's top carries: what each player knows of its identity. Read
    /// before the instance leaves, and handed to the zone the top enters, so a face-down top
    /// bounced to the hand or placed under another card stays unknown to the opponent.
    pub(super) fn top_known(&self, iid: Iid) -> KnownIdentity {
        let zone = ZoneId::Under(iid, UnderPile::Stack);
        super::zone_exit::zone_len(self.game, zone)
            .and_then(|len| len.checked_sub(1))
            .and_then(|ix| self.decisions.information.capture(self.game, zone, ix))
            .unwrap_or(KnownIdentity::PUBLIC)
    }

    /// M2 (EX9-005 Negamon): the BREEDING-area mirror of [`Self::remove_battle_instance`] —
    /// pull the breeding instance out, dumping its face-down cards (§4-7-8) to the owner's trash, and
    /// return `(instance, noted-face-down-dv-cards)`. The ONLY caller is `place_under_as_digivolution`
    /// (a breeding Digimon that places ITSELF under a just-played battle Digimon). A breeding Digimon
    /// has no links and (Negamon) no digivolution stack, but face-down cards can exist via ＜Training＞,
    /// so they take the same face-down→trash exit as the battle path.
    pub(super) fn remove_breeding_instance(
        &mut self,
        p: Pid,
        ix: usize,
        exit: PileExit,
    ) -> Result<Instance, NeedDecision> {
        if let Some(inst) = self.game.players.get(p).and_then(|pl| pl.breeding.get(ix)) {
            let iid = inst.iid;
            let face_down = exit.disclosed(inst);
            self.probe_read_attached(iid)?;
            if !face_down.is_empty() {
                self.disclose_cards(
                    ZoneId::Under(iid, UnderPile::Stack),
                    &face_down,
                    Recipients::Public,
                )?;
            }
        }
        Ok(self.game.detach_field(p, FieldZone::Breeding, ix))
    }

    /// Move a leaving stack/link list to the trash, EXCEPT tokens which are removed from
    /// the game (§4-21). Used wherever a stack leaves the field. A4: each card here is leaving
    /// the field (a deleted top) or leaving from under a card (a trashed digivolution / link
    /// card), so the §4-19 ＜Overflow＞ choke fires for any ACE among them — this is the central
    /// "stack leaves to trash" site, so it covers delete / bounce-under-cards / field→security
    /// under-cards / DNA-take / burst-top in one place. (Tokens leave the game and have no
    /// Overflow.) The direct top-card-to-hand/deck/security and de-digivolve sites that DON'T
    /// route through here call `on_card_leaves_field` themselves.
    /// Returns each input card's TRASH SLOT, parallel to `cards` (`None` = a token
    /// that left the game). The slots are the pre-anchor facts the trigger enqueues consume;
    /// nothing removes from the trash between these pushes and those enqueues, so they stay
    /// valid until the pendings carrying them exist (from then on the zone exit maintains them).
    pub(super) fn trash_or_remove_stack(
        &mut self,
        owner: Pid,
        cards: Vec<CardInstance>,
    ) -> Vec<Option<usize>> {
        let mut slots: Vec<Option<usize>> = Vec::with_capacity(cards.len());
        for c in cards {
            if self.registry.get(&c).is_some_and(|d| d.token) {
                self.game
                    .note_placement(&c, PlacementZone::Trash(owner), true);
                slots.push(None);
                continue;
            }
            self.on_card_leaves_field(&c, owner);
            let Some(slot) = self.game.players.get(owner).map(|pl| pl.trash.len()) else {
                slots.push(None);
                continue;
            };
            self.insert_card(ZoneId::Trash(owner), usize::MAX, c);
            slots.push(Some(slot));
        }
        slots
    }

    /// Explicit digivolution-card disposal: one host broadcast and each card's self trigger.
    /// §4-7-8 / Q1037: leaving-top residue must not enter this path.
    /// Each self trigger anchors to the card's actual trash arrival.
    pub(super) fn note_digivolution_cards_trashed(
        &mut self,
        iid: Iid,
        source_host: &CardAtEvent,
        cards: &[(CardInstance, Option<usize>)],
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        self.note_digivolution_card_batch(
            &cards
                .iter()
                .map(|(card, slot)| (iid, source_host.clone(), card.clone(), *slot))
                .collect::<Vec<_>>(),
            by,
            generation,
        )
    }

    pub(super) fn note_digivolution_card_batch(
        &mut self,
        cards: &[(Iid, CardAtEvent, CardInstance, Option<usize>)],
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if cards.is_empty() {
            return Ok(());
        }
        let mut hosts = Vec::new();
        for (iid, facts, _, _) in cards {
            if !hosts.iter().any(|(host, _)| host == iid) {
                hosts.push((*iid, facts.clone()));
            }
        }
        self.emit_trigger(Event::DigivolutionCardTrashed { hosts }, generation)?;
        let mut queued: Vec<PendingEffect> = Vec::new();
        for (_, source_host, card, slot) in cards {
            let owner = source_host.owner;
            if owner < self.game.players.len() {
                let Some(def) = self.registry.get(card) else {
                    continue;
                };
                for (idx, eff) in def.effects.iter().enumerate() {
                    if eff.when == When::ThisDigivolutionCardTrashed
                        && eff.active_at == ActiveAt::Inherited
                    {
                        queued.push(PendingEffect {
                            display_grant: None,
                            processing: None,
                            prior_position: None,
                            origin: Some(EffectOrigin::Card(card.identity)),
                            sequence: 0,
                            iid: None,
                            source: card.number().clone(),
                            effect_idx: idx,
                            controller: owner,
                            event: Event::ThisDigivolutionCardTrashed {
                                owner,
                                card: card.number().clone(),
                                source_host: source_host.clone(),
                                by: by.clone(),
                            },
                            generation,
                            owned_scan: false,
                            added_timing: None,
                            granter: None,
                            granted_source: None,
                            anchor: slot.map(|ix| ZoneAnchor::Trash { owner, ix }),
                            kind: PendingKind::Effect,
                        });
                    }
                }
            }
        }
        self.queue_effects(queued)?;
        Ok(())
    }

    /// §4-7-8 / Q1037 / Q2251: leaving-top residue is rule disposal, not an under-card trash event.
    pub(super) fn trash_left_under_cards(
        &mut self,
        owner: Pid,
        under_cards: Vec<CardInstance>,
        links: Vec<CardInstance>,
    ) {
        self.trash_or_remove_stack(owner, under_cards);
        self.trash_or_remove_stack(owner, links);
    }

    /// Trash a leaving pile and retain exact arrival slots for its deletion triggers.
    pub(super) fn trash_whole_stack(
        &mut self,
        owner: Pid,
        stack: Vec<StackCard>,
        links: Vec<CardInstance>,
    ) -> Vec<Option<usize>> {
        let stack_slots =
            self.trash_or_remove_stack(owner, stack.into_iter().map(|c| c.card).collect());
        self.trash_or_remove_stack(owner, links);
        stack_slots
    }

    /// §4-19: leaving the field or an under-card pile for another area incurs Overflow.
    pub(super) fn on_card_leaves_field(&mut self, card: &CardId, controller: Pid) {
        if controller >= 2 {
            return;
        }
        let Some(n) = self.registry.get(card).and_then(|d| {
            d.properties.iter().find_map(|p| match p {
                Property::Overflow(n) => Some(*n),
                _ => None,
            })
        }) else {
            return; // not an ＜Overflow＞ card → no-op
        };
        if n == 0 {
            return;
        }
        // §4-19-1: lose N memory, controller-relative (p0-signed internal marker).
        let before = self.game.memory;
        self.game.memory = crate::state::clamp_memory(
            self.game.memory
                + if controller == 0 {
                    -(n as i32)
                } else {
                    n as i32
                },
        );
        if self.game.memory != before {
            self.events.push(ClientEvent::MemoryChanged {
                to: self.game.memory,
            });
        }
    }

    /// §4-28-1: only effect-placed battle Options can pay an Option trash operation.
    pub(super) fn trash_battle_options_together(
        &mut self,
        targets: &[Iid],
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let eligible: Vec<_> = targets
            .iter()
            .map(|&iid| {
                if self
                    .board(self.game.turn)
                    .is_battle_option(self.registry, iid)
                {
                    true
                } else {
                    self.refuse(
                        Some(iid),
                        if self.find_instance(iid).is_some() {
                            FailReason::NothingToActOn
                        } else {
                            FailReason::Gone
                        },
                    );
                    false
                }
            })
            .collect();
        let allowed: Vec<_> = targets
            .iter()
            .zip(&eligible)
            .filter_map(|(&iid, &valid)| valid.then_some(iid))
            .collect();
        let mut reports = self
            .trash_instances_together(&allowed, generation)?
            .into_iter();
        Ok(eligible
            .into_iter()
            .map(|valid| {
                if valid {
                    reports.next().unwrap_or(OpReport::Failed)
                } else {
                    OpReport::Failed
                }
            })
            .collect())
    }

    pub(super) fn trash_instances_together(
        &mut self,
        targets: &[Iid],
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        self.atomic_step(|sim| {
            let mut reports = vec![OpReport::Failed; targets.len()];
            let mut members = Vec::new();
            let mut seen = Vec::new();
            let mut ordered: Vec<_> = targets.iter().copied().enumerate().collect();
            ordered.sort_by_key(|(_, iid)| {
                sim.find_instance(*iid)
                    .is_none_or(|(owner, _)| owner != sim.game.turn)
            });
            for (position, iid) in ordered {
                if seen.contains(&iid) {
                    continue;
                }
                seen.push(iid);
                let Some((owner, index)) = sim.find_instance(iid) else {
                    sim.refuse(Some(iid), FailReason::Gone);
                    continue;
                };
                members.extend(sim.commit_trash_instance(
                    iid,
                    owner,
                    index,
                    LeaveReason::EffectTrash,
                )?);
                reports[position] = OpReport::Took;
            }
            if !members.is_empty() {
                sim.emit_trigger(Event::OptionTrashedFromBattle { members }, generation)?;
            }
            Ok(reports)
        })
    }

    fn commit_trash_instance(
        &mut self,
        iid: Iid,
        owner: Pid,
        index: usize,
        reason: LeaveReason,
    ) -> Result<Option<TrashedOption>, NeedDecision> {
        // §4-28-1 / Q5323: only an effect-placed Option satisfies this trigger.
        let was_option = self
            .board(self.game.turn)
            .is_battle_option(self.registry, iid);
        let inst = self.remove_battle_instance(owner, index, PileExit::Disclose)?;
        let top = inst.top().cloned();
        self.events.push(ClientEvent::LeftField {
            reason: Some(reason),
            card: CardRef {
                iid: Some(iid),
                card: top.clone(),
            },
            to: Zone::Trash,
            attack_id: self.current_attack_id(),
        });
        // Q1921/Q2167: the under-cards follow by rule.
        let slots = self.trash_whole_stack(owner, inst.stack, inst.links);
        if was_option && let Some(card) = top {
            let arrival = slots
                .last()
                .copied()
                .flatten()
                .and_then(|slot| self.game.players.get(owner)?.trash.get(slot))
                .map(|card| card.identity);
            return Ok(Some(TrashedOption {
                iid,
                owner,
                card,
                arrival,
            }));
        }
        Ok(None)
    }
}

impl Reader<'_> {
    /// A6 §4-3-1: whether the battle-area instance `iid`'s top card is a **Digimon on the
    /// field** — a Digimon card OR a Digi-Egg card (both are Digimon on the field). The
    /// single gate used by every attack/target/block/raid/§17 path so a field Digi-Egg is
    /// uniformly treated as a Digimon.
    pub(super) fn is_field_digimon(&self, iid: Iid) -> bool {
        self.board.is_field_digimon(self.registry, iid)
    }

    /// [`Reader::is_field_digimon`] at a given level of the iteration — the ONE
    /// implementation. The `TreatedAsDigimon` marker scan below folds `collect_modifiers`, so a
    /// caller already inside a fold (the `Filter` card-type criterion reached from
    /// [`crate::PersistentCtx::matching`]) has to spend its budget here rather than restart.
    pub(super) fn is_field_digimon_at(
        &self,
        iid: Iid,
        budget: crate::state::ReadBudget<'_>,
    ) -> bool {
        if self.find_instance(iid).is_none() {
            return false;
        }
        crate::FieldCard::at_budget(self.game, self.registry, iid, budget)
            .is_some_and(|card| card.is_digimon())
    }
}

impl Reader<'_> {
    /// §16 keyword payability — the EXACT cost gates the serial poll asks behind, shared
    /// with the menu collection (single source of truth):
    /// * ＜Evade＞ (§16-22): carrier unsuspended, no "can't suspend" restriction (N8
    ///   §15-7-2 fail-closed).
    /// * ＜Barrier＞ (§16-25): a BATTLE deletion only, security stack non-empty.
    /// * ＜Armor Purge＞ (§16-19): any cause, but only with a digivolution card beneath —
    ///   the official glossary states "Digimon with no digivolution cards can't
    ///   activate this effect", so a 1-card stack is never offered the gate.
    /// * ＜Scapegoat＞ (§16-32): not by the controller's OWN effect, and another §4-3-1
    ///   field Digimon exists to sacrifice.
    /// * ＜Fragment≪n≫＞ (§16-37): at least n effect-trashable digivolution cards.
    fn keyword_triggered(
        &self,
        iid: Iid,
        kw: PreventKw,
        cause: Cause,
        by_player: Option<Pid>,
    ) -> bool {
        let Some((owner, _)) = self.find_instance(iid) else {
            return false;
        };
        match kw {
            PreventKw::Evade => self.has_keyword(iid, Property::Evade),
            PreventKw::Barrier => {
                cause == Cause::Battle && self.has_keyword(iid, Property::Barrier)
            }
            PreventKw::ArmorPurge => self.has_keyword(iid, Property::ArmorPurge),
            PreventKw::Scapegoat => {
                by_player != Some(owner) && self.has_keyword(iid, Property::Scapegoat)
            }
            PreventKw::Fragment { count } => count > 0,
        }
    }

    fn keyword_payable(
        &self,
        iid: Iid,
        kw: PreventKw,
        cause: Cause,
        by_player: Option<Pid>,
    ) -> bool {
        let Some((p, ix)) = self.find_instance(iid) else {
            return false;
        };
        match kw {
            PreventKw::Evade => {
                self.has_keyword(iid, Property::Evade)
                    && !self.game.players[p].battle[ix].suspended
                    && !self.restricted(iid, Restriction::Suspend)
            }
            PreventKw::Barrier => {
                cause == Cause::Battle
                    && self.has_keyword(iid, Property::Barrier)
                    && !self.game.players[p].security.is_empty()
            }
            // §16-19 glossary: "Digimon with no digivolution cards can't activate this
            // effect" — the top card alone is not a payable cost, so require a card beneath.
            PreventKw::ArmorPurge => {
                self.has_keyword(iid, Property::ArmorPurge)
                    && self.game.players[p]
                        .battle
                        .get(ix)
                        .is_some_and(|i| i.stack.len() >= 2)
            }
            PreventKw::Scapegoat => {
                self.has_keyword(iid, Property::Scapegoat)
                    && by_player != Some(p)
                    && !self.scapegoat_sacrifices(iid, p).is_empty()
            }
            PreventKw::Fragment { count } => {
                count > 0 && self.stack_positions_open_to_a_trash(iid, true).open.len() >= count
            }
        }
    }
    /// Whether a pure prevent would just re-enter the §17 deletion check — only
    /// meaningful for a `Cause::DpZero` deletion (the DP stays ≤0 after preventing, so
    /// the next rule check deletes again and the cost was wasted). ＜Armor Purge＞ changes
    /// the top card, so its post-prevention DP is the card BELOW's printed DP under the
    /// CURRENT modifiers (a top-keyed aura lapsing with the purge is accepted
    /// imprecision). Sacrifice prevents (＜Scapegoat＞/＜Guard＞/＜Decoy＞) and card-effect
    /// prevents are never flagged — their board impact isn't statically knowable.
    fn keyword_futile(&self, iid: Iid, kw: PreventKw, cause: Cause) -> bool {
        if cause != Cause::DpZero {
            return false;
        }
        match kw {
            // Suspending / trashing security / trashing under-cards never RAISES the
            // leaver's DP — at a DpZero check it stays 0.
            PreventKw::Evade | PreventKw::Barrier | PreventKw::Fragment { .. } => {
                self.effective_dp(iid) <= 0
            }
            PreventKw::ArmorPurge => {
                let Some((p, ix)) = self.find_instance(iid) else {
                    return false;
                };
                let stack = &self.game.players[p].battle[ix].stack;
                if stack.len() <= 1 {
                    // Defensive only: `keyword_payable` rejects 1-card stacks (§16-19
                    // glossary forbids activating with no digivolution cards), so a
                    // futility probe never reaches this with a bare stack.
                    return true;
                }
                let below = stack
                    .get(stack.len().saturating_sub(2))
                    .and_then(StackCard::face_up)
                    .and_then(|c| self.registry.get(c))
                    .and_then(|d| d.dp.raw());
                self.board
                    .dp_from_modifiers(iid, below, &self.collect_modifiers(iid))
                    .is_none_or(|dp| dp <= 0)
            }
            PreventKw::Scapegoat => false,
        }
    }
    /// "1 of your OTHER Digimon" — the §16-32 ＜Scapegoat＞ sacrifice pool (a §4-3-1 field
    /// Digimon that is not the protected `iid`).
    pub(super) fn scapegoat_sacrifices(&self, iid: Iid, p: Pid) -> Vec<Iid> {
        let Some(pl) = self.game.players.get(p) else {
            return Vec::new();
        };
        pl.battle
            .iter()
            .map(|i| i.iid)
            .filter(|&s| s != iid && self.is_field_digimon(s))
            .collect()
    }
    /// Whether the cards under `iid` are §4-3-2 digivolution cards — read BEFORE the instance
    /// leaves. Only a Tamer's stored pile is not one (§4-3-2 / §4-8 define the card by the
    /// Digimon it sits under). A Tamer treated as a Digimon is
    /// both (Q2266/Q2267); that its stored pile then counts as digivolution cards is an INFERENCE
    /// from the current state (§4-8 defines the card by its placement — evidence B, open in
    /// `docs/rules-questions.md`). An Option or a face-down card on top keeps the answer: those
    /// piles were stacked under a Digimon and their rule trash still counts (the Q1921/Q2167
    /// inference recorded above `trash_instance`).
    pub(super) fn under_cards_are_digivolution_cards(&self, iid: Iid) -> bool {
        !(self.is_tamer_top(iid) && !self.is_field_digimon(iid))
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn zero_dp_deletion_names_only_reductions_effective_before_leaving() {
        static TARGET: CardDef = CardDef {
            number: "T-DP-CAUSE",
            name: "Causemon",
            card_type: CardType::Digimon,
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![
            &TARGET,
            crate::cards::card("BT13-099").unwrap(),
            crate::cards::card("BT1-062").unwrap(),
        ]);
        for immunity in [
            None,
            Some(Immunity::DpReductionByOpponentEffects),
            Some(Immunity::OpponentAllEffects),
        ] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["T-DP-CAUSE".into()]));
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            sim.apply_op(
                crate::OpData::ModifyDp {
                    iid: 1,
                    delta: -2000,
                    duration: crate::DurationData::ThisTurn,
                },
                Some(crate::sim::EffectSource::effect(
                    "BT13-099",
                    crate::sim::BoxIdx::Effect(0),
                )),
                1,
                0,
            )
            .unwrap();
            if let Some(immunity) = immunity {
                sim.apply_op(
                    crate::OpData::GrantImmunity {
                        targets: vec![1],
                        immunity,
                        duration: crate::DurationData::ThisTurn,
                    },
                    None,
                    0,
                    0,
                )
                .unwrap();
            }
            sim.apply_op(
                crate::OpData::ModifyDp {
                    iid: 1,
                    delta: -5000,
                    duration: crate::DurationData::ThisTurn,
                },
                Some(crate::sim::EffectSource::effect(
                    "BT1-062",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .unwrap();
            assert!(sim.rule_check_step().unwrap());
            let causes: Vec<_> = sim
                .events
                .iter()
                .filter_map(|e| match e {
                    ClientEvent::Deleted {
                        cause: Cause::DpZero,
                        by_cards,
                        by,
                        ..
                    } => {
                        assert!(by.is_none());
                        Some(by_cards.clone())
                    }
                    _ => None,
                })
                .collect();
            let expected: Vec<String> = if immunity.is_some() {
                vec!["BT1-062".into()]
            } else {
                vec!["BT13-099".into(), "BT1-062".into()]
            };
            assert_eq!(causes, vec![expected]);
            assert!(sim.game.players[0].battle.is_empty());
        }
    }

    #[test]
    fn two_trash_copies_offer_both_prevention_sources() {
        static DORU: CardDef = CardDef {
            number: "T-DORU",
            name: "ドルグレモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&DORU, &crate::cards::card_bt17_067::CARD]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["T-DORU".into()]));
        game.players[0].trash = vec!["BT17-067".into(); 2];
        let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
        let decision = sim
            .delete(1, Cause::Effect, Some(1), None, 0)
            .unwrap_err()
            .0;
        let DecisionKind::ChooseReaction { options } = decision.kind else {
            panic!("expected the two-copy reaction menu: {decision:?}");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(options[0].copy_position.as_ref().unwrap().en, "Trash 1");
        assert_eq!(options[1].copy_position.as_ref().unwrap().en, "Trash 2");
    }

    #[test]
    fn a_reaction_on_an_equal_numbered_under_card_keeps_its_source_role() {
        static EFFECT: Effect = Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        );
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["SAME".into(); 2]));
        let sim = crate::sim::Sim::new(&mut game, &registry, &[]);
        let origin = Some(EffectOrigin::Card(
            sim.game.players[0].battle[0].stack[0].card.identity,
        ));
        let view = sim.effect_reaction_option(origin, Some(1), "SAME", &EFFECT);
        assert_eq!(view.card, "SAME");
        assert_eq!(view.inherited_from.as_deref(), Some("SAME"));
        assert_eq!(view.copy_position.unwrap().en, "Digivolution card 1");
    }

    // A 1-card ＜Armor Purge＞ Digimon whose `[On Deletion]` would draw 1 — the draw is the
    // canary proving the trigger does NOT fire on the §16-19 single-card pay-out.
    static AP: CardDef = CardDef {
        number: "T-AP",
        name: "Armormon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        properties: &[Property::ArmorPurge],
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // A Digimon card with NO printed DP — a §17-1-3-2-1 stray once it sits in the battle area.
    static STRAY: CardDef = CardDef {
        number: "T-STRAY",
        name: "Straymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // N2 (BT21-101 Gaiamon shape): a host that prints ＜Link +1＞ but has NO `[Link]` box.
    static LINKPLUS: CardDef = CardDef {
        number: "T-LINKPLUS",
        name: "Linkplusmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        properties: &[Property::Blocker, Property::LinkPlus(1)],
        ..CardDef::EMPTY
    };
    // A digivolution card carrying a `[Link]` box with the §4-9-5 default limit 1.
    static LC1: CardDef = CardDef {
        number: "T-LC1",
        name: "Linkcard1mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };

    fn inst(iid: Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance {
            iid,
            stack: cards
                .iter()
                .map(|c| StackCard::up((c.to_string()).into()))
                .collect(),
            links: Vec::new(),
            suspended,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    // Retightened : the §16-19 glossary says "Digimon with no
    // digivolution cards can't activate this effect" — a single-card ＜Armor Purge＞ stack
    // is never OFFERED the gate. The battle deletion goes straight through: `Deleted`
    // fires and the `[On Deletion]` canary draw runs.
    #[test]
    fn single_card_armor_purge_not_offered_deletion_proceeds() {
        let reg = Registry::new(vec![&AP, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].battle.push(inst(10, &["T-AP"], true));
        g.players[1].deck = vec!["T-AP".into()]; // the canary draw source
        let mut e = Engine::new(g, &reg);
        // The 9000 attacker beats the 3000 defender → would-be-deleted → NO Armor Purge
        // gate (1-card stack is unpayable) → the deletion resolves without a pause.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "left the field"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-AP".to_string()],
            "the deleted stack went to the trash"
        );
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "[On Deletion] fired (the canary draw)"
        );
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Deleted { .. })),
            "an unprevented deletion logs the Deleted event"
        );
    }

    // A §17-1-3-2 stray trash must emit the `LeftField` display fact — it used
    // to bypass the shared leave path and vanish from the board with no event for the UI.
    // Revert the `trash_instance` routing and this fails.
    #[test]
    fn rule_check_stray_trash_emits_left_field() {
        let reg = Registry::new(vec![&STRAY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-STRAY"], false));
        let mut e = Engine::new(g, &reg);
        // Any settling action runs the §17 rule check; Pass is the simplest.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "the DP-less stray was trashed"
        );
        assert_eq!(c.players[0].trash, vec!["T-STRAY".to_string()]);
        assert!(
            e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::LeftField {
                    card: CardRef { iid: Some(1), .. },
                    to: Zone::Trash,
                    ..
                }
            )),
            "the stray's exit is visible to the UI"
        );
    }

    // M7: a board observer — `When::WouldLeave` on ANOTHER instance — reacting to a
    // definite leave with ops (the draw canary), never preventing it. Scopes itself away from
    // its own host like a real observer card would.
    static WOBS: CardDef = CardDef {
        number: "T-WOBS",
        name: "WatchLeavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if !members
                        .iter()
                        .any(|m| Some(m.iid.clone()) != ctx.self_iid.clone())
                    {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A plain Lv.5 victim for the observer tests (no prevention of its own).
    static VIC: CardDef = CardDef {
        number: "T-VIC",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A DP'd under-card so the prevented ＜Armor Purge＞ victim survives as a real Digimon.
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // M7: when another Digimon's deletion is DEFINITE, a `When::WouldLeave` board observer on
    // the owner's side fires its ops (draw 1) — and the deletion still happens (observers
    // never replace the leave).
    #[test]
    fn would_leave_observer_fires_on_another_deletion_without_preventing() {
        let reg = Registry::new(vec![&WOBS, &VIC, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].battle.push(inst(5, &["T-WOBS"], false));
        g.players[1].battle.push(inst(6, &["T-VIC"], true));
        g.players[1].deck = vec!["T-VIC".into(), "T-VIC".into()]; // the draw canary source
        let mut e = Engine::new(g, &reg);
        // 9000 vs 3000 → the victim's deletion is definite (no prevention anywhere).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(6),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 6),
            "the observer must NOT prevent the deletion"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-VIC".to_string())
        );
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "the WouldLeave observer fired exactly once (draw 1)"
        );
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Deleted { .. })),
            "the deletion itself still resolves"
        );
    }

    #[test]
    fn prevented_leave_still_fires_pending_observers() {
        let reg = Registry::new(vec![&WOBS, &AP, &UNDER, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].battle.push(inst(5, &["T-WOBS"], false));
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER", "T-AP"], true));
        g.players[1].deck = vec!["T-VIC".into()]; // would feed the canary draw if it fired
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::AwaitDecision // the §16-19 Armor Purge yes/no
        );
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the purge prevented the deletion — the Digimon stays (as the lowered top)"
        );
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "Q5906: prevention does not cancel the observer"
        );
        assert!(c.players[1].deck.is_empty());
    }

    // ── N9 (ST22-10): security-zone WouldLeave prevent + effect-trash [Security] chain ──

    // The guard: a face-up security card that, when a friendly card would leave OTHER THAN in
    // battle, may trash ITSELF (via its `Ctx::security_slot`) to prevent the leave — and whose
    // `[Security]` effect (draw 1) chains when an effect trashes it from security.
    static SECG: CardDef = CardDef {
        number: "T-SECG",
        name: "Guardmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        security_effects_on_effect_trash: true,
        effects: &[
            Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if members.iter().all(|member| member.battle) {
                            return Ok(crate::OutcomeData::Nothing); // the card's own "other than in battle" scope
                        }
                        let Some((player, index)) = ctx.security_slot() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if !ctx.pick_yesno()? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::TrashThisSecurityCardAt {
                                player,
                                index,
                            }],
                            replace: crate::ReplaceData::PreventLeaves {
                                targets: members
                                    .iter()
                                    .filter(|member| !member.battle)
                                    .map(|member| member.iid.clone())
                                    .collect(),
                            },
                        }))
                    },
                },
            ),
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    // p1's `[Main]` deleter / bouncer / miller aimed at p0's iid 6 (the VIC fixture).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(6),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BNC: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(6),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static MILL: CardDef = CardDef {
        number: "T-MILL",
        name: "Millmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn guard_setup(actor: &'static str) -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(6, &["T-VIC"], false));
        g.players[0].security = vec![SecCard::up("T-SECG".into())];
        g.players[0].deck = vec!["T-VIC".into(), "T-VIC".into()];
        g.players[1].battle.push(inst(20, &[actor], false));
        g
    }

    // N9b+c (revert-proof anchor): an opponent EFFECT deletion (battle=false) reaches the
    // face-up security guard, which prevents the leave by trashing itself — and the
    // effect-trash chains its [Security] draw. Revert the security-responder scan in
    // `try_prevent_general_leave` and no decision is offered / the victim dies → fails.
    #[test]
    fn security_guard_prevents_effect_deletion_and_chains_security() {
        let reg = Registry::new(vec![&SECG, &DEL, &VIC]);
        let g = guard_setup("T-DEL");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 20 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("paused");
        assert_eq!(d.chooser, 0, "the guard's owner answers");
        assert!(matches!(d.kind, DecisionKind::YesNo));
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 6),
            "the deletion was prevented"
        );
        assert!(c.players[0].security.is_empty(), "the guard paid itself");
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SECG".to_string())
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the effect-trash chained the guard's [Security] draw"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Deleted { .. })),
            "a prevented deletion logs no Deleted event"
        );
    }

    // N9a (battle flag at the deletion emit site): an in-battle deletion carries
    // `battle = true`, so the guard's own "other than in battle" scope declines — no
    // decision, the victim dies, the guard stays. Revert the `cause == Cause::Battle`
    // threading in `try_prevent_leave` and the guard wrongly asks → fails.
    #[test]
    fn security_guard_ignores_battle_deletion() {
        let reg = Registry::new(vec![&SECG, &BIG, &VIC]);
        let mut g = guard_setup("T-BIG");
        // Make the victim attackable (suspended) and let BIG fight it: 9000 vs 3000.
        g.players[0].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(6),
            }),
            StepResult::Idle,
            "battle=true → the guard never asks"
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 6));
        assert_eq!(c.players[0].security.len(), 1, "the guard stays put");
    }

    // N9a (battle flag at the bounce emit site): an effect bounce is battle=false — the
    // guard prevents it just like an effect deletion.
    #[test]
    fn security_guard_prevents_effect_bounce() {
        let reg = Registry::new(vec![&SECG, &BNC, &VIC]);
        let g = guard_setup("T-BNC");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 20 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 6),
            "the bounce was prevented"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SECG".to_string())
        );
        assert_eq!(c.players[0].hand.len(), 1, "[Security] chained");
    }

    // N9b §15-14-5: a FACE-DOWN copy of the guard is not live — no offer, the victim dies.
    #[test]
    fn face_down_guard_is_not_polled() {
        let reg = Registry::new(vec![&SECG, &DEL, &VIC]);
        let mut g = guard_setup("T-DEL");
        g.players[0].security = vec![SecCard::down("T-SECG".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 6));
        assert_eq!(c.players[0].security.len(), 1, "face-down guard untouched");
        assert!(c.players[0].hand.is_empty(), "no [Security] chain");
    }

    // N9c: `Op::TrashSecurityTop` on a flagged card activates its [Security] effects.
    #[test]
    fn trash_security_top_on_flagged_card_activates_security() {
        let reg = Registry::new(vec![&SECG, &MILL, &VIC]);
        let mut g = guard_setup("T-MILL");
        g.players[0].security = vec![SecCard::down("T-SECG".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].security.is_empty());
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SECG".to_string())
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the effect-trash activated [Security] (draw 1)"
        );
    }

    // N9c: the §13 check path is NOT hooked — a checked flagged card activates its
    // [Security] exactly ONCE (through the normal check flow), not twice.
    #[test]
    fn security_check_does_not_double_fire_flagged_security() {
        let reg = Registry::new(vec![&SECG, &BIG, &VIC]);
        let mut g = guard_setup("T-BIG");
        g.players[0].battle.clear(); // no defender — a clean player attack
        g.players[0].security = vec![SecCard::down("T-SECG".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SECG".to_string())
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "exactly one [Security] draw — the check path is not double-hooked"
        );
    }

    // ── L1-8: §17-1-3-2-6 link-requirement rule check + the -5 trim's event ──

    // A link card requiring a Lv.4+ host.
    static RLINK: CardDef = CardDef {
        number: "T-RLINK",
        name: "Reqlinkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        link: Some(LinkReq {
            min_level: Some(4),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // Two condition-free link cards (distinct numbers so "oldest first" is observable).
    static VL1: CardDef = CardDef {
        number: "T-VL1",
        name: "Vlinkonemon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static VL2: CardDef = CardDef {
        number: "T-VL2",
        name: "Vlinktwomon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    // §17-1-3-2-6: a link card whose `[Link Condition]` the host's CURRENT top no longer
    // meets is trashed at the rule check — here a ＜De-Digivolve＞ drops the host from Lv.4
    // to Lv.3 under a `min_level: 4` link. While the condition holds, the check keeps it.
    // Revert the -6 re-validation in `rule_check_step` (the old code only trimmed the
    // over-limit excess) and the link card survives → this fails.
    #[test]
    fn rule_check_trashes_link_whose_condition_fails() {
        let reg = Registry::new(vec![&RLINK, &L4, &L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut host = inst(1, &["T-L3", "T-L4"], false);
        host.links.push("T-RLINK".into());
        g.players[0].battle.push(host);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // Control: with the Lv.4 top the condition holds — the rule check keeps the link.
        sim.settle().expect("no pause");
        assert_eq!(sim.game.players[0].battle[0].links.len(), 1);
        // ＜De-Digivolve 1＞: the Lv.4 top goes to the trash, the Lv.3 becomes the top.
        sim.apply_op(crate::OpData::DeDigivolve { iid: 1, max: 1 }, None, 1, 0)
            .expect("no pause");
        sim.settle().expect("no pause");
        let events = sim.take_events();
        drop(sim);
        assert_eq!(g.players[0].battle[0].stack(), vec!["T-L3".to_string()]);
        assert!(
            g.players[0].battle[0].links.is_empty(),
            "§17-1-3-2-6: the unmet link requirement trashed the link card"
        );
        assert!(
            g.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-RLINK".to_string())
        );
        assert!(
            events.iter().any(|ev| matches!(
                ev,
                ClientEvent::StackTrashed { card, cards, .. }
                    if card.iid == Some(1) && cards == &vec!["T-RLINK".to_string()]
            )),
            "the -6 trash emits the StackTrashed display fact"
        );
    }

    // A printed top Link +1 raises capacity; a buried Link condition does not change it.
    #[test]
    fn n2_link_plus_raises_max_links() {
        let reg = Registry::new(vec![&LINKPLUS, &LC1]);
        let mut g = Game::new();
        let mut host = inst(1, &["T-LINKPLUS"], false);
        host.links.push("T-LC1".into());
        g.players[0].battle.push(host);
        // A host with a Link card underneath and a Link +1 top.
        let mut combo = inst(2, &["T-LC1", "T-LINKPLUS"], false);
        combo.links.push("T-LC1".into());
        g.players[0].battle.push(combo);
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        assert_eq!(
            sim.reader().link_limit(1),
            2,
            "＜Link +1＞ with no [Link] box raises max links to 2"
        );
        assert_eq!(
            sim.reader().link_limit(2),
            2,
            "a Link card under a Link +1 top does not change its capacity"
        );
    }

    // §17-1-3-2-5: the over-limit trim trashes the OLDEST excess link card (limit 1 here)
    // and — display improvement — emits `StackTrashed` naming it (the trim used to be
    // silent).
    #[test]
    fn rule_check_trims_excess_links_player_chosen_with_event() {
        // D3 (Q6370): the §17-1-3-2-5 excess trim is the OWNER's pick — over the
        // limit by one with two survivors, the rule check pauses on a ChooseCards and trashes
        // exactly the chosen link card.
        let reg = Registry::new(vec![&VL1, &VL2, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut host = inst(1, &["T-L4"], false);
        host.links = vec!["T-VL1".into(), "T-VL2".into()];
        g.players[0].battle.push(host);
        // Unanswered: the trim must PAUSE on the owner's link pick (Q6370 revert-proof: the
        // oldest-first trim never asked).
        {
            let mut g2 = g.clone();
            let mut sim = crate::sim::Sim::new(&mut g2, &reg, &[]);
            let err = sim
                .settle()
                .expect_err("the trim asks the owner which link to trash");
            assert!(matches!(err.0.kind, DecisionKind::ChooseCards { .. }));
            assert_eq!(err.0.chooser, 0, "the host's owner picks");
        }
        // Answered with index 1 (the NEWEST link): exactly that card is trashed.
        let answers = [Answer::Indices(vec![1])];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
        sim.settle().expect("answered — no further pause");
        let events = sim.take_events();
        drop(sim);
        assert_eq!(
            g.players[0].battle[0].links,
            vec!["T-VL1".to_string()],
            "the UNCHOSEN (oldest) link card stays — the player's pick decides, not age"
        );
        assert_eq!(
            g.players[0].trash,
            vec!["T-VL2".to_string()],
            "the chosen link card was trashed"
        );
        assert!(events.iter().any(|ev| matches!(
            ev,
            ClientEvent::StackTrashed { card, cards, .. }
                if card.iid == Some(1) && cards == &vec!["T-VL2".to_string()]
        )));
    }

    // ── A5: `When::WouldLeaveBoard` — the board-wide leave PREVENT ──

    // The guardian (ST23-05 shape): "[Once Per Turn] when one of your [GD] trait Digimon
    // would leave the battle area, by trashing the top card of your security stack, you may
    // prevent that." Cause-unqualified (no "other than in battle"); cost fail-closed on an
    // empty security stack (§15-7-2 unpayable ⇒ not offered).
    static GUARD: CardDef = CardDef {
        number: "T-GUARD",
        name: "Guardmon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    let targets: Vec<InstanceRef> = members
                        .iter()
                        .filter(|m| m.facts.as_ref().is_some_and(|d| d.has_trait("GD")))
                        .map(|m| m.iid.clone())
                        .collect();
                    if targets.is_empty() {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    // §15-7-2 fail-closed: an empty security stack can't pay the trash cost.
                    if ctx.game.security_len(ctx.controller) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    if !ctx.pick_yesno()? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        }],
                        replace: crate::ReplaceData::PreventLeaves { targets },
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A [GD] trait victim (no prevention of its own).
    static GDVIC: CardDef = CardDef {
        number: "T-GDVIC",
        name: "GDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TEST_GD],
        ..CardDef::EMPTY
    };
    // A [GD] Digimon CARRYING the board box itself — "including the leaver" coverage.
    static GDSELF: CardDef = CardDef {
        number: "T-GDSELF",
        name: "GDSelfmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TEST_GD],
        effects: GUARD.effects,
        ..CardDef::EMPTY
    };

    fn a5_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g
    }

    fn sec(n: usize) -> Vec<SecCard> {
        (0..n).map(|_| SecCard::down("T-VIC".into())).collect()
    }

    // A5: a §14 BATTLE deletion is prevented by the board guardian (cause-unqualified — the
    // card has no "other than in battle"), the security-top cost is paid, and the victim
    // survives. Revert the board scan in `try_prevent_general_leave` → no decision is offered
    // and the victim dies → fails.
    #[test]
    fn board_prevent_stops_battle_deletion_and_pays_security_cost() {
        let reg = Registry::new(vec![&GUARD, &GDVIC, &BIG]);
        let mut g = a5_game();
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].battle.push(inst(5, &["T-GUARD"], false));
        g.players[1].battle.push(inst(6, &["T-GDVIC"], true));
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        // 9000 vs 3000 → the GD victim would be deleted in battle → the guardian asks.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(6),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the battle deletion was prevented"
        );
        assert_eq!(c.players[1].security.len(), 1, "the cost was paid");
        assert_eq!(
            c.players[1].trash,
            vec!["T-VIC".to_string()],
            "the trashed security card is the only trash entry (no deletion)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Deleted { .. })),
            "a prevented deletion logs no Deleted event"
        );
    }

    // A5: an EFFECT bounce (`Op::ReturnToHand`) polls the same board scan — every
    // `try_prevent_general_leave` caller is covered, not just deletions.
    #[test]
    fn board_prevent_stops_effect_bounce() {
        let reg = Registry::new(vec![&GUARD, &GDVIC]);
        let mut g = a5_game();
        g.players[1].battle.push(inst(5, &["T-GUARD"], false));
        g.players[1].battle.push(inst(6, &["T-GDVIC"], false));
        g.players[1].security = sec(1);
        let answers = [Answer::Bool(true)];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
        // p0's effect bounces p1's GD Digimon.
        sim.apply_op(
            crate::OpData::ReturnToHand { iid: 6 },
            Some(crate::sim::EffectSource::effect(
                "T-BIG",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("the supplied yes resumes the poll");
        drop(sim);
        assert!(
            g.players[1].battle.iter().any(|i| i.iid == 6),
            "the bounce was prevented"
        );
        assert!(g.players[1].hand.is_empty(), "nothing returned to hand");
        assert!(g.players[1].security.is_empty(), "the cost was paid");
    }

    // A5 §15-14-1: the guardian's `[Once Per Turn]` burns on the first acceptance — a SECOND
    // [GD] Digimon leaving the same turn is NOT protected (no second decision, it dies).
    #[test]
    fn board_prevent_opt_burns_after_first_acceptance() {
        let reg = Registry::new(vec![&GUARD, &GDVIC]);
        let mut g = a5_game();
        g.players[1].battle.push(inst(5, &["T-GUARD"], false));
        g.players[1].battle.push(inst(6, &["T-GDVIC"], false));
        g.players[1].battle.push(inst(7, &["T-GDVIC"], false));
        g.players[1].security = sec(2);
        let answers = [Answer::Bool(true)];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
        sim.apply_op(
            crate::OpData::Delete { iid: 6 },
            Some(crate::sim::EffectSource::effect(
                "T-BIG",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("first poll consumes the yes");
        // The second deletion finds the OPT spent: NO decision (empty remaining answers
        // would otherwise pause) and the Digimon dies.
        sim.apply_op(
            crate::OpData::Delete { iid: 7 },
            Some(crate::sim::EffectSource::effect(
                "T-BIG",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no second decision — the OPT is burned");
        drop(sim);
        assert!(
            g.players[1].battle.iter().any(|i| i.iid == 6),
            "the first deletion was prevented"
        );
        assert!(
            !g.players[1].battle.iter().any(|i| i.iid == 7),
            "the second GD leaver is NOT protected (§15-14-1)"
        );
        assert_eq!(g.players[1].security.len(), 1, "exactly one cost paid");
    }

    // A5 §15-7: the prevent is optional — declining lets the leave proceed, nothing paid.
    #[test]
    fn board_prevent_decline_lets_the_leave_proceed() {
        let reg = Registry::new(vec![&GUARD, &GDVIC]);
        let mut g = a5_game();
        g.players[1].battle.push(inst(5, &["T-GUARD"], false));
        g.players[1].battle.push(inst(6, &["T-GDVIC"], false));
        g.players[1].security = sec(1);
        let answers = [Answer::Bool(false)];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
        sim.apply_op(
            crate::OpData::Delete { iid: 6 },
            Some(crate::sim::EffectSource::effect(
                "T-BIG",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("the supplied no resumes the poll");
        drop(sim);
        assert!(
            !g.players[1].battle.iter().any(|i| i.iid == 6),
            "declined → deleted"
        );
        assert_eq!(g.players[1].security.len(), 1, "nothing paid on decline");
    }

    // A5: the card-side gate — a leaver WITHOUT the trait never reaches the yes/no (no
    // decision at all), and the deletion resolves untouched.
    #[test]
    fn board_prevent_ignores_non_matching_leaver() {
        let reg = Registry::new(vec![&GUARD, &VIC]);
        let mut g = a5_game();
        g.players[1].battle.push(inst(5, &["T-GUARD"], false));
        g.players[1].battle.push(inst(6, &["T-VIC"], false));
        g.players[1].security = sec(1);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::Delete { iid: 6 },
            Some(crate::sim::EffectSource::effect(
                "T-BIG",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no decision for a trait-less leaver");
        drop(sim);
        assert!(!g.players[1].battle.iter().any(|i| i.iid == 6));
        assert_eq!(g.players[1].security.len(), 1, "no cost paid");
    }

    // A5: the board scan INCLUDES the leaver itself — a [GD] Digimon carrying its own board
    // box prevents its own deletion (distinct from the self-keyed `When::WouldLeave`).
    #[test]
    fn board_prevent_includes_the_leaver_itself() {
        let reg = Registry::new(vec![&GDSELF]);
        let mut g = a5_game();
        g.players[1].battle.push(inst(6, &["T-GDSELF"], false));
        g.players[1].security = sec(1);
        let answers = [Answer::Bool(true)];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
        sim.apply_op(
            crate::OpData::Delete { iid: 6 },
            Some(crate::sim::EffectSource::effect(
                "T-BIG",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("the supplied yes resumes the poll");
        drop(sim);
        assert!(
            g.players[1].battle.iter().any(|i| i.iid == 6),
            "the leaver's own board box prevented its deletion"
        );
        assert!(g.players[1].security.is_empty(), "the cost was paid");
    }

    // BUG 8 §16-27: a GRANTED ＜Fortitude＞ (not a printed icon) must still trigger the free replay.
    // `TOPMON` (the deleted top) has NO printed ＜Fortitude＞; the buried `FORT_GRANTER` under-card
    // grants the host ＜Fortitude＞ via a `Scope::This` inherited persistent. The host HAS a
    // digivolution card (the granter) and HAS ＜Fortitude＞ (granted) — deleting it by effect must
    // replay `TOPMON` from the trash for free. Revert the fix (gate on the deleted top's PRINTED
    // properties only) and the granted ＜Fortitude＞ is missed → no replay → the assertion fails.
    #[test]
    fn granted_fortitude_replays_a_deleted_digimon() {
        static TOPMON: CardDef = CardDef {
            number: "T-TOPMON",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY // NO printed Fortitude
        };
        // A buried digivolution card that grants the HOST ＜Fortitude＞ (a `Scope::This` inherited
        // persistent). It both gives the host a digivolution card AND the granted keyword.
        static FORT_GRANTER: CardDef = CardDef {
            number: "T-FORTGR",
            name: "Fortgrantmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Keyword(Property::Fortitude)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&TOPMON, &FORT_GRANTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.next_iid = 30;
        // Stack bottom→top: FORT_GRANTER (buried, grants Fortitude), TOPMON (top).
        g.players[0]
            .battle
            .push(inst(1, &["T-FORTGR", "T-TOPMON"], false));
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // Delete by an opponent effect.
        let deleted = sim
            .delete(
                1,
                Cause::Effect,
                Some(1),
                Some(crate::sim::EffectSource::effect(
                    "T-OPP",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
            )
            .expect("no pause");
        sim.settle().expect("settle");
        drop(sim);
        assert!(deleted, "the deletion went through (no prevention)");
        // ＜Fortitude＞ replayed the deleted TOP (TOPMON) as a FRESH single-card instance; its former
        // digivolution card (FORT_GRANTER) stayed in the trash.
        let replays: Vec<&Instance> = g.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("T-TOPMON"))
            .collect();
        assert_eq!(
            replays.len(),
            1,
            "granted ＜Fortitude＞ replayed the deleted Digimon"
        );
        assert_eq!(
            replays[0].stack().len(),
            1,
            "the replay is a fresh Digimon (no digivolution cards)"
        );
        assert!(
            g.players[0].trash.iter().any(|x| x == "T-FORTGR"),
            "the former digivolution card stays in the trash"
        );
        assert!(
            !g.players[0].trash.iter().any(|x| x == "T-TOPMON"),
            "the replayed top left the trash"
        );
    }

    // BUG 6: `try_prevent_leave` must thread its `generation` (not a hardcoded 0) into the
    // prevent-cost ops, so a deletion paid as the cost enqueues its derived `[On Deletion]` at the
    // leave's generation tier (§15-4-3 nested-first), like the sibling `try_prevent_general_leave`.
    // `PREVENTER` has a `When::WouldBeDeleted` immediate that prevents (for any cause) by deleting
    // iid 2; `SACRIFICE` (iid 2) carries an `[On Deletion]`. Calling `try_prevent_leave` with
    // generation 5 must enqueue SACRIFICE's `[On Deletion]` in the caller's batch (5). Revert the fix (hardcoded 0) and it lands at generation 0 → the assertion fails.
    #[test]
    fn prevent_cost_threads_generation_into_derived_deletion_triggers() {
        static PREVENTER: CardDef = CardDef {
            number: "T-PREVENTER",
            name: "Preventermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            effects: &[Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    // For any cause: prevent the leave by deleting iid 2 (the sacrifice) as the cost.
                    run: |ctx| {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::Delete {
                                iid: ctx.game.test_reference(2),
                            }],
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static SACRIFICE: CardDef = CardDef {
            number: "T-SACRIFICE",
            name: "Sacrificemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            effects: &[Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&PREVENTER, &SACRIFICE]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PREVENTER"], false));
        g.players[0].battle.push(inst(2, &["T-SACRIFICE"], false));
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // Poll the would-be-leave at a NON-ZERO generation (5). The prevent cost deletes iid 2.
        let prevented = sim
            .try_prevent_leave(1, Cause::Effect, Some(1), 5)
            .expect("no pause (the cost has no decision)");
        drop(sim);
        assert!(
            prevented,
            "the leave was prevented by the delete-iid-2 cost"
        );
        assert!(
            !g.players[0].battle.iter().any(|i| i.iid == 2),
            "the sacrifice (iid 2) was deleted to pay the cost"
        );
        // The sacrifice's `[On Deletion]` is pending — in the leave's generation (5), NOT 0.
        let pe = g
            .pending
            .iter()
            .find(|p| p.source == "T-SACRIFICE")
            .expect("the sacrifice's [On Deletion] is enqueued");
        assert_eq!(
            pe.generation, 5,
            "the prevent-cost deletion's [On Deletion] inherits the leave's generation (5), \
             not the hardcoded 0"
        );
    }
}

#[cfg(test)]
mod keyword_cost_tests {
    use super::*;

    const BASE: CardDef = CardDef {
        number: "T-KW-UNDER",
        name: "Under",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = BASE;
    static EVADE_CARD: CardDef = CardDef {
        number: "T-KW-EVADE",
        properties: &[Property::Evade],
        ..BASE
    };
    static BARRIER_CARD: CardDef = CardDef {
        number: "T-KW-BARRIER",
        properties: &[Property::Barrier],
        ..BASE
    };
    static ARMOR_CARD: CardDef = CardDef {
        number: "T-KW-ARMOR",
        properties: &[Property::ArmorPurge],
        ..BASE
    };

    // Defensive stale-entry controls, not assertions that a legal action can choose an
    // unpayable keyword. Both the serial Yes gate and the menu's accepted entry are exercised.
    fn actual_cost(kw: PreventKw, card: &'static CardDef) {
        let registry = Registry::new(vec![&UNDER, card]);
        for payable in [true, false] {
            for pre_answered in [false, true] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.turn_count = 2;
                let stack = if kw == PreventKw::ArmorPurge && payable {
                    vec![UNDER.number.into(), card.number.into()]
                } else {
                    vec![card.number.into()]
                };
                let mut instance = Instance::new(1, stack);
                instance.suspended = kw == PreventKw::Evade && !payable;
                game.players[0].battle.push(instance);
                if kw == PreventKw::Barrier && payable {
                    game.players[0].security = vec![UNDER.number.into()];
                }
                let answers = if pre_answered {
                    vec![]
                } else {
                    vec![Answer::Bool(true)]
                };
                let mut sim = Sim::new(&mut game, &registry, &answers);
                assert_eq!(
                    sim.run_keyword_reaction(1, kw, 0, pre_answered, false)
                        .unwrap(),
                    payable
                );
                let successes: Vec<_> = sim
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        ClientEvent::EffectActivated {
                            source,
                            inherited_from,
                            timing: Some(EffectTiming::Prevent),
                            prevent_kw: Some(tag),
                            ..
                        } if tag == kw.tag() => Some((source, inherited_from)),
                        _ => None,
                    })
                    .collect();
                assert_eq!(successes.len(), usize::from(payable));
                if payable {
                    assert_eq!(successes[0].0.iid, Some(1));
                    assert_eq!(successes[0].0.card.as_deref(), Some(card.number));
                    assert!(
                        successes[0].1.is_none(),
                        "Armor's former top remains the actor, not an inherited donor"
                    );
                }
                assert_eq!(
                    sim.game.players[0].battle.len(),
                    1,
                    "failed Armor cost cannot trash a bare host"
                );
                match kw {
                    PreventKw::Evade => assert!(sim.game.players[0].battle[0].suspended),
                    PreventKw::Barrier => {
                        assert!(sim.game.players[0].security.is_empty());
                        assert_eq!(sim.game.players[0].trash.len(), usize::from(payable));
                    }
                    PreventKw::ArmorPurge => {
                        assert_eq!(
                            sim.game.players[0].battle[0]
                                .stack()
                                .last()
                                .map(String::as_str),
                            Some(if payable { UNDER.number } else { card.number })
                        );
                        assert_eq!(
                            sim.game.players[0].trash,
                            if payable {
                                vec![card.number.to_string()]
                            } else {
                                vec![]
                            }
                        );
                        assert!(
                            !sim.events
                                .iter()
                                .any(|event| matches!(event, ClientEvent::Deleted { .. }))
                        );
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    #[test]
    fn evade_requires_actual_suspend() {
        actual_cost(PreventKw::Evade, &EVADE_CARD);
    }
    #[test]
    fn barrier_requires_actual_security_removal() {
        actual_cost(PreventKw::Barrier, &BARRIER_CARD);
    }
    #[test]
    fn armor_requires_actual_top_payment() {
        actual_cost(PreventKw::ArmorPurge, &ARMOR_CARD);
    }
}

/// Where a leaving pile's cards go, which decides which face-down slots become public as the
/// instance leaves (§4-7-9: a face-down card's secrecy ends when it reaches a public zone,
/// Q6173).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PileExit {
    /// Every card goes to a public place (the trash, a link slot, a face-up digivolution card):
    /// every face-down slot is disclosed.
    Disclose,
    /// The top moves on with its own face (hand, deck, security, under another card) and the
    /// rest is trashed: every face-down slot but the top is disclosed.
    DiscloseUnder,
    /// The whole pile is stacked again with each card's face kept (DNA digivolution, §8-2-2):
    /// nothing is disclosed.
    KeepFaces,
}

impl PileExit {
    /// The stack positions of `inst` this exit makes public.
    fn disclosed(self, inst: &Instance) -> Vec<usize> {
        let top = inst.stack.len().saturating_sub(1);
        inst.stack
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                c.face_down
                    && match self {
                        PileExit::Disclose => true,
                        PileExit::DiscloseUnder => *i != top,
                        PileExit::KeepFaces => false,
                    }
            })
            .map(|(i, _)| i)
            .collect()
    }
}

impl Reader<'_> {
    /// All source cards for display; payment eligibility comes from the shared trash guard read.
    pub(super) fn fragment_pool(&self, iid: Iid) -> Vec<(usize, CardId)> {
        let Some((p, ix)) = self.find_instance(iid) else {
            return Vec::new();
        };
        let pile = self
            .game
            .players
            .get(p)
            .and_then(|pl| pl.battle.get(ix))
            .map_or(0, |inst| inst.stack.len().saturating_sub(1));
        (0..pile)
            .filter_map(|pos| {
                Some((
                    pos,
                    self.game
                        .players
                        .get(p)?
                        .battle
                        .get(ix)?
                        .stack
                        .get(pos)?
                        .card
                        .number()
                        .clone(),
                ))
            })
            .collect()
    }
    /// §4-9-5 / §16-40: default capacity plus every effective Link +x copy.
    pub(super) fn link_limit(&self, iid: Iid) -> usize {
        self.keyword_abilities(iid)
            .into_iter()
            .filter_map(|ability| match ability.property {
                Property::LinkPlus(value) => Some(value as usize),
                _ => None,
            })
            .fold(1usize, usize::saturating_add)
    }
}

impl Reader<'_> {
    pub(super) fn is_trash_target(&self, iid: Iid) -> bool {
        let Some((p, ix)) = self.find_instance(iid) else {
            return false;
        };
        let inst = &self.game.players[p].battle[ix];
        // §17-1-3-2-4 ("face-down cards on the field" are trash targets) is the sibling test
        // `top_is_face_down`, run alongside this one by the rule check.
        // §17-1-3-2-1: a Digimon card (incl. a field Digi-Egg, §4-3-1) in the battle area
        // WITHOUT DP — the exact complement of the §17-1-3-1 deletion path's DP test, so the
        // two are disjoint by construction rather than by comment. Reading the printed `dp`
        // field here instead of [`Self::has_dp`] is what made them overlap: a BT22-007 Mother
        // Eater under its own treat-as-16000 grant prints no DP, so this sweep trashed it while
        // `effective_dp` reported 16000 (§15-12-1 — DP given to a DP-less card IS its original
        // DP, so it is not a "Digimon without DP").
        let Some(def) = self.board.live_top(self.registry, inst.iid) else {
            return false;
        };
        // §17-1-3-2-2 / Q1921: a surfaced Option leaves with its whole pile, without deletion.
        if def.is_option() {
            return !self.board.is_battle_option(self.registry, iid);
        }
        def.is_digimon() && !self.has_dp(iid)
    }
}

impl Reader<'_> {
    /// The side to blame for `iid` being at 0 DP, when every reduction came from the
    /// same player's cards. Mixed sides leave it unstated rather than picking one — the note
    /// would otherwise read "the opponent's" over a list that includes your own card.
    /// The sole DP reducer's registered box, when exactly one card is to blame. `cause` alone
    /// names the CARD; without the box the dialog picks whichever slice the extractor yields,
    /// which for a multi-box card is routinely one that cannot change DP at all.
    pub(super) fn sole_reducer_box(&self, iid: Iid) -> Option<ReducerBox> {
        // §15-15-5: the same LIVE reductions `dp_reducers` names — a dormant one must not decide
        // which box the dialog quotes any more than it may decide which card it blames.
        let live = crate::state::live_dp_reductions(self.board, self.registry, iid);
        let (first, rest) = live.split_first()?;
        // §4-3-3 vs §4-3-5 join the sameness test: BT24-036 reduces DP from a printed
        // `[On Deletion]` AND from a `[Link Effect][On Deletion]`, so two reductions can agree on
        // card and timing and still be different boxes — which one the dialog quotes is then a
        // coin flip, and "no box" beats the wrong box.
        let same = rest.iter().all(|a| {
            a.source == first.source
                && a.effect_ref == first.effect_ref
                && a.invoked_from == first.invoked_from
                && a.when == first.when
                && a.inherited == first.inherited
                && a.link == first.link
                && a.granted == first.granted
        });
        same.then_some(ReducerBox {
            effect_ref: first.effect_ref.clone(),
            invoked_from: first.invoked_from.clone(),
            when: first.when,
            inherited: first.inherited,
            link: first.link,
            granted: first.granted,
        })
    }
    pub(super) fn sole_reducer_owner(&self, iid: Iid) -> Option<Pid> {
        let live = crate::state::live_dp_reductions(self.board, self.registry, iid);
        let (first, rest) = live.split_first()?;
        rest.iter()
            .all(|a| a.source_owner == first.source_owner)
            .then_some(first.source_owner)
    }
}
