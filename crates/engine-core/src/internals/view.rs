//! `PlayerView`: a hidden-information-filtered, serializable snapshot of a committed
//! [`Game`] from one player's seat, for a server to hand to that player.
//!
//! The raw `Game` is fully public; this is the filter that enforces what each player may
//! see. Opponent hand / deck / egg-deck / security contents and the A7 hidden zone are
//! reduced to counts; a field stack is public (§4-7-4/5). Instance `iid`s are
//! kept (they are position handles the UI echoes back in actions, not hidden info).

use crate::card_numbers;
use crate::{
    AttackUnsuspendedScope, Board, CardFacts, CardId, CardType, Color, EngineFault, Game, Iid,
    Immunity, Instance, Modifier, Phase, Pid, Property, Registry, Restriction,
};
use crate::{PromptText, UnderCardGuard};
use serde::{Deserialize, Serialize};

mod field_effects;
pub(in crate::internals) use field_effects::timed_aura_origin;
mod lasting_effects;
#[cfg(test)]
mod lasting_effects_tests;
pub use field_effects::{
    FieldEffectCondition, FieldEffectExpiry, FieldEffectOrigin, FieldEffectView,
};
pub use lasting_effects::{InstanceEffectKind, InstanceEffectState, InstanceEffectView};

/// A committed game as one player sees it. `players` is indexed by absolute [`Pid`] (0/1);
/// the UI orients the board using `viewer`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerView {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub field_effects: Vec<FieldEffectView>,
    pub viewer: Pid,
    pub turn: Pid,
    pub phase: Phase,
    /// §4-1 shared memory marker, from player 0's view (`+` = toward p0); the UI flips the
    /// sign for `viewer`.
    pub memory: i32,
    pub turn_count: u32,
    #[serde(default, alias = "winner")]
    pub result: Option<crate::GameResult>,
    pub players: [PlayerSideView; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assembly_notes: Vec<(CardId, crate::PromptText)>,
}

/// Printed numbers for a visible hand card, for client display and AI scoring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrintedCardStats {
    pub dp: Option<i32>,
    pub play_cost: Option<i32>,
    pub use_cost: Option<i32>,
}

impl PlayerView {
    pub fn winner(&self) -> Option<Pid> {
        self.result.and_then(crate::GameResult::winner)
    }

    pub fn hand_card_stats(
        &self,
        player: Pid,
        index: usize,
        registry: &Registry,
    ) -> Option<PrintedCardStats> {
        let HandView::Owned(hand) = &self.players.get(player)?.hand else {
            return None;
        };
        registry.display_stats(hand.get(index)?)
    }
}

/// One player's areas as seen by the viewer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerSideView {
    /// Whether this side is the viewer's own.
    pub is_viewer: bool,
    // Public zones — visible to both players.
    pub trash: Vec<CardId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trash_count: Option<usize>,
    pub battle: Vec<InstanceView>,
    pub breeding: Vec<InstanceView>,
    // Private / count-only zones.
    pub hand: HandView,
    /// Original-zone total, including cards temporarily unavailable for selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand_count: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub declared_cards: Vec<DeclaredCardView>,
    pub deck_count: usize,
    pub egg_deck_count: usize,
    /// Security stack size (face-up cards included). §13 only reveals a card on a check, so
    /// face-DOWN contents are hidden from BOTH players — the owner included — and appear in
    /// this count only.
    pub security_count: usize,
    /// M8: the FACE-UP security cards, public to BOTH seats (§3-7; §15-14-5 keeps their
    /// `{Security}` effects live). Face-down cards never appear here. `#[serde(default)]`
    /// keeps a pre-M8 serialized view loadable.
    #[serde(default)]
    pub security_faceup: Vec<SecurityFaceUp>,
    /// A7 set-aside face-down zone size (hidden from the opponent).
    pub hidden_count: usize,
    /// Omniscient replay only: the full deck, in engine-internal order. `None` in
    /// every live `player_view` (a deck is hidden even from its owner) — `#[serde(default,
    /// skip_serializing_if)]` keeps the live wire shape byte-identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<Vec<CardId>>,
    /// Omniscient replay only: the full egg deck. `None` in every live view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egg_deck: Option<Vec<CardId>>,
    /// Omniscient replay only: the WHOLE security stack (face-down included), TOP
    /// first — what a live view hides from both seats (§13). `None` in every live view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_full: Option<Vec<CardId>>,
    /// Omniscient replay only: the A7 set-aside face-down contents. `None` in every
    /// live view (hidden from the opponent there — `hidden_count` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<Vec<CardId>>,
}

/// M8: one face-up card in a security stack. `from_top` is the card's position counted
/// from the TOP of the stack — `0` = the top card (the next one a §13 check reveals).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SecurityFaceUp {
    pub from_top: usize,
    pub card: CardId,
}

/// The viewer sees their own hand cards; an opponent's hand is a count only.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum HandView {
    Owned(Vec<CardId>),
    Hidden { count: usize },
}

impl PlayerSideView {
    pub fn hand_count(&self) -> usize {
        self.hand_count.unwrap_or(match &self.hand {
            HandView::Owned(hand) => hand.len(),
            HandView::Hidden { count } => *count,
        })
    }
}

/// A publicly disclosed card reserved outside selectable zone slots.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeclaredCardView {
    pub card: CardId,
    pub from: crate::CardZone,
}

/// A battle/breeding-area instance as seen by the viewer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstanceView {
    pub iid: Iid,
    pub suspended: bool,
    pub played_this_turn: bool,
    pub stack: StackView,
    pub links: LinksView,
    /// Effective DP in the actual field zone; absent when this card has no DP.
    pub effective_dp: Option<i32>,
    /// Continuous modifiers active in this instance's field zone, for the inspector.
    pub modifiers: Vec<ModifierView>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protected_sources: Vec<ProtectedSource>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acquired_effects: Vec<AcquiredEffectsView>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lasting_effects: Vec<InstanceEffectView>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AcquiredEffectsView {
    pub source: CardId,
    /// One-based digivolution position counted from the bottom.
    pub position: usize,
    pub copies: usize,
    pub effects: Vec<crate::EffectRef>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProtectedSource {
    /// One-based position from the bottom, identical to the source list.
    pub position: usize,
    pub opponent_only: bool,
    pub name: Option<PromptText>,
    pub alias: bool,
}

/// A serializable display projection of one active [`Modifier`]. Carries stable machine
/// tags (the engine enum-variant names), not localized prose — the UI maps them to
/// `play.kw.*` / `play.immune.*` / `play.restrict.*` and falls back to the raw tag.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ModifierView {
    DigivolveToLevel(u8),
    AttackUnsuspendedLevelAtMost(u8),
    /// A DP delta currently applied (already summed into `effective_dp`; listed for the
    /// inspector's "why").
    Dp(i32),
    /// An ORIGINAL-DP override currently applied ("change the original DP to N") —
    /// the base `effective_dp` was computed from, before the `Dp` deltas.
    BaseDp(i32),
    /// A granted keyword. `value` is set only for `<Security Attack +N>`.
    Keyword {
        name: String,
        value: Option<i32>,
    },
    /// A prohibiting (immunity) effect, e.g. tag `"Deletion"` → "can't be deleted".
    Immune(String),
    UnderCardGuard(PromptText),
    /// An action restriction, e.g. tag `"Attack"` → "can't attack".
    Restrict(String),
    /// NEW-5: an ADDED colour ("[Your Turn] also treated as [colour]", BT3-014/040).
    /// `tag` is the colour name (`"Yellow"` / `"Blue"` / …) — shown as a "treated as [colour]"
    /// chip in the inspector.
    Color(String),
    /// N2 (BT16-060): a turn-scoped PLAY-COST delta currently applied to this board
    /// instance (already folded into `effective_play_cost`; listed for the inspector's "why").
    /// Appended last so a paused save predating this variant stays loadable.
    PlayCost(i32),
    /// The wrapped contribution LOST its §15-12 competition — it is listed (a player may
    /// still want to know the effect happened) but it is not the one in force. Only the client can
    /// tell, because [`crate::InfoOrigin`] never crosses the wire; `not_in_force` decides.
    /// A replay frozen before this variant (stores `PlayerView` as jsonb) still
    /// deserializes because this is an ADDITION: serde's default externally-tagged form matches a
    /// variant by NAME (`{"Superseded": …}`), so old rows simply never carry the tag. Appending it
    /// last is house style, not the reason.
    Superseded(Box<ModifierView>),
    /// The colours a card-info override REPLACED the printed ones with (BT11-043
    /// KingSukamon, Q2080 "original colour is white") — colour tags, same vocabulary as
    /// [`Self::Color`]. Before this the chip said only that a change happened.
    OverrideColors(Vec<String>),
    /// The name a card-info rename put on this card. Resolved through the one
    /// `resolve_name_slot` — the `Modifier` carries only a handle into the recipient's own buffs
    /// which is why the projection needs the instance, not just the modifier.
    NameOverride(String),
    /// The DP an "also treated as a Digimon with N DP" grant supplies (BT12-092). The
    /// number matters on its own: §17-1-3-1 deletes a Digimon whose DP reaches 0, so a Tamer's
    /// player has to see how much it is carrying.
    TreatedAsDigimon(i32),
    /// The DP FLOOR a "can't have less than N DP" effect imposes (EX11-070 Unchained,
    /// Q5941). Appended last, same additive contract as the variants above it.
    MinDp(i32),
    /// The granted trait in UI language order: en, ja, zh-Hant, zh-Hans.
    AddTrait([String; 4]),
    AddTiming {
        from: crate::When,
        added: crate::When,
    },
}

/// An instance's pile, bottom first, one slot per card with its face. The card count is public
/// (§4-3-2); a face-down slot's identity is projected for the owner and the finished-game
/// replay only (§4-7-10), as `card: None` for anyone else. The single-variant enum is kept for
/// the WRITE shape: `{"Visible":{"stack":[..]}}` is what every live frame and every replay
/// frame holds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StackView {
    Visible { stack: Vec<StackSlotView> },
}

/// One slot of a field instance's pile, bottom to top. A face-down slot carries its identity
/// only when the viewer may see it (§4-7-10: the owner; an omniscient replay) — otherwise
/// `card` is `None` and the client draws a card back.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StackSlotView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardId>,
    #[serde(default)]
    pub face_down: bool,
}

/// Link cards: plugged in face up (§4-9), so always visible. The `Hidden { count }` variant
/// followed the deleted face-down-instance flag and is gone; the enum stays for the
/// same wire-compatibility reason as [`StackView`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LinksView {
    Visible(Vec<CardId>),
}

/// How much of a side a projection may reveal — the single knob that distinguishes the live
/// per-seat [`player_view`] from the full-information [`omniscient_view`], so the
/// projection has exactly ONE implementation (engine.md: no second copy of the board read).
#[derive(Clone, Copy)]
enum Vis {
    /// The viewer's OWN side under live play: hand + the face-down slots of this side's piles
    /// (§4-7-10) are visible, but the owner still can't see their own face-down security (§13)
    /// or deck order.
    Own,
    /// The OPPONENT's side under live play: private zones are counts only.
    Opponent,
    /// Omniscient replay: every zone revealed — both hands, deck order, full
    /// security, A7 set-aside. ONLY produced by [`omniscient_view`] for a FINISHED match;
    /// [`player_view`] never yields it (no live leak). (The face-down slots ride the same
    /// `reveals_hand_and_stored` gate as the owner's live view.)
    All,
}

impl Vis {
    /// Hand cards + the face-down slots of this side's piles (§4-7-10 "the owner may view it").
    fn reveals_hand_and_stored(self) -> bool {
        !matches!(self, Vis::Opponent)
    }
    /// Zones hidden even from their owner in live play (deck order, full security, A7
    /// set-aside) — replay-only.
    fn reveals_private_zones(self) -> bool {
        matches!(self, Vis::All)
    }
}

/// A hidden-information-filtered view of `game` from `viewer`'s seat — the read-only
/// projection a server hands to that player (symmetric with [`crate::legal_actions`]; both
/// are free-function projections over a committed [`Game`]). `viewer` out of range defaults
/// to seat 0 (defensive — never panics).
pub fn player_view(
    game: &Game,
    viewer: Pid,
    registry: &Registry,
) -> Result<PlayerView, EngineFault> {
    crate::state::query_board_cached(game, viewer, registry, |board| {
        player_view_on(board, viewer, registry)
    })
}

fn player_view_on(board: Board<'_>, viewer: Pid, registry: &Registry) -> PlayerView {
    let game = board.raw();
    let viewer = if viewer < 2 { viewer } else { 0 };
    let vis = |seat: Pid| {
        if seat == viewer {
            Vis::Own
        } else {
            Vis::Opponent
        }
    };
    PlayerView {
        field_effects: field_effects::field_effects(game, registry),
        assembly_notes: assembly_notes(board, viewer, registry),
        viewer,
        turn: game.turn,
        phase: game.phase,
        memory: game.memory,
        turn_count: game.turn_count,
        result: game.result,
        players: [
            side_view(0, viewer == 0, vis(0), board, registry),
            side_view(1, viewer == 1, vis(1), board, registry),
        ],
    }
}

/// Full-information projection of a FINISHED match for replay. Symmetric with
/// [`player_view`], but every hidden ZONE is revealed for BOTH sides: both hands, deck order,
/// full security stacks, and the A7 set-aside. The face-down slots of a pile are revealed here
/// the way they are to their owner live — through the one `reveals_hand_and_stored` gate
/// (§4-7-10; see [`Vis::All`]).
/// `perspective` sets only the board ORIENTATION (`viewer` / each side's `is_viewer`) — both
/// sides are fully revealed regardless, so a client can flip perspective without re-fetching.
///
/// Read-only and NEVER used for an in-progress match: the live path always goes through
/// [`player_view`], so this cannot become a hidden-information leak. `perspective` out of
/// range defaults to seat 0.
pub fn omniscient_view(
    game: &Game,
    perspective: Pid,
    registry: &Registry,
) -> Result<PlayerView, EngineFault> {
    crate::state::query_board_cached(game, perspective, registry, |board| {
        omniscient_view_on(board, perspective, registry)
    })
}

fn omniscient_view_on(board: Board<'_>, perspective: Pid, registry: &Registry) -> PlayerView {
    let game = board.raw();
    let perspective = if perspective < 2 { perspective } else { 0 };
    PlayerView {
        field_effects: field_effects::field_effects(game, registry),
        assembly_notes: assembly_notes(board, perspective, registry),
        viewer: perspective,
        turn: game.turn,
        phase: game.phase,
        memory: game.memory,
        turn_count: game.turn_count,
        result: game.result,
        players: [
            side_view(0, perspective == 0, Vis::All, board, registry),
            side_view(1, perspective == 1, Vis::All, board, registry),
        ],
    }
}

// Presentation keeps inspected cards at their source positions without making them selectable
// through the rules' Security-zone readers. Only original face-up cards enter the public list.
fn security_for_view(game: &Game, player: Pid) -> Vec<crate::SecCard> {
    let mut cards = game.players[player].security.clone();
    for batch in game
        .owned_reveals
        .iter()
        .rev()
        .flatten()
        .filter(|batch| batch.player == player)
    {
        let Some(inspection) = &batch.security else {
            continue;
        };
        let at = inspection.return_at.min(cards.len());
        let held = batch.slots.iter().enumerate().filter_map(|(offset, card)| {
            card.as_ref().map(|card| crate::SecCard {
                card: card.clone(),
                faceup: inspection.kind == crate::state::SecurityRevealKind::PrivateInspection
                    && inspection.faces.get(offset).copied().unwrap_or(false),
            })
        });
        cards.splice(at..at, held);
    }
    cards
}

fn side_view(
    player: Pid,
    is_viewer: bool,
    vis: Vis,
    board: Board<'_>,
    registry: &Registry,
) -> PlayerSideView {
    let game = board.raw();
    let p = &game.players[player];
    let security = security_for_view(game, player);
    PlayerSideView {
        is_viewer,
        trash: card_numbers(&p.trash),
        trash_count: Some(p.trash.len() + game.declared_count(crate::ZoneId::Trash(player))),
        // Field instances use zone-aware effective information.
        battle: p
            .battle
            .iter()
            .map(|i| instance_view(i, board, registry, true, vis))
            .collect(),
        breeding: p
            .breeding
            .iter()
            .map(|i| instance_view(i, board, registry, false, vis))
            .collect(),
        hand: if vis.reveals_hand_and_stored() {
            HandView::Owned(card_numbers(&p.hand))
        } else {
            HandView::Hidden {
                count: game.hand_count(player),
            }
        },
        hand_count: Some(game.hand_count(player)),
        declared_cards: game
            .declared_cards
            .iter()
            .filter_map(|held| {
                let (owner, card, from) = held.public_card()?;
                if owner != player {
                    return None;
                }
                Some(DeclaredCardView {
                    card: card.clone(),
                    from,
                })
            })
            .collect(),
        deck_count: game.deck_count(player),
        egg_deck_count: p.egg_deck.len(),
        security_count: game.security_count(player),
        // M8: face-up security is public to BOTH seats (no `is_viewer` gate); the stack's
        // `Vec` tail is its top, so enumerate in reverse for top-first positions.
        security_faceup: security
            .iter()
            .rev()
            .enumerate()
            .filter(|(_, s)| s.faceup)
            .map(|(i, s)| SecurityFaceUp {
                from_top: i,
                card: s.card.number().clone(),
            })
            .collect(),
        hidden_count: p.hidden.len(),
        // The zones hidden even from their owner in live play — populated only for
        // an omniscient replay projection (`reveals_private_zones`), `None` otherwise.
        deck: vis.reveals_private_zones().then(|| card_numbers(&p.deck)),
        egg_deck: vis
            .reveals_private_zones()
            .then(|| card_numbers(&p.egg_deck)),
        // TOP first — the `security` Vec tail is its top (matches `security_faceup.from_top`).
        security_full: vis.reveals_private_zones().then(|| {
            security
                .iter()
                .rev()
                .map(|s| s.card.number().clone())
                .collect()
        }),
        hidden: vis.reveals_private_zones().then(|| card_numbers(&p.hidden)),
    }
}

fn instance_view(
    inst: &Instance,
    board: Board<'_>,
    registry: &Registry,
    in_battle: bool,
    // The reveal policy for this instance's side (threaded from `side_view`). Drives the
    // §4-7-10 "owner may view the stored pile" gate.
    vis: Vis,
) -> InstanceView {
    let game = board.raw();
    // The stack and the link cards are public for every field instance (U3: there is
    // no face-down instance to mask).
    // §4-7-9/10: every slot's position and face are public; a face-down slot's identity goes to
    // the owner (and the omniscient replay) alone.
    let reveals = vis.reveals_hand_and_stored();
    let stack = StackView::Visible {
        stack: inst
            .stack
            .iter()
            .map(|c| StackSlotView {
                card: (!c.face_down || reveals).then(|| c.card.number().clone()),
                face_down: c.face_down,
            })
            .collect(),
    };
    let links = LinksView::Visible(card_numbers(&inst.links));
    let printed_dp =
        crate::FieldCard::at(game, registry, inst.iid).and_then(|c| c.printed_dp().raw());
    let (mods, buff_positions) =
        crate::state::modifiers_with_buff_origins(board, registry, inst.iid);
    // `base_dp_from(..).is_some()` IS `has_dp`, asked against the modifiers already in hand
    // instead of collecting them a second time — same answer, one implementation.
    let effective_dp = board.dp_from_modifiers(inst.iid, printed_dp, &mods);
    // Every contribution is listed; the ones not in force are wrapped so the inspector can strike
    // them out — the DP field shows ONE number and the client cannot work out which chip it came
    // from. Widening the list above put DP deltas on DP-less cards in reach, which is why
    // `not_in_force` judges those too rather than the list quietly dropping them.
    let mut modifiers: Vec<ModifierView> = mods
        .iter()
        .zip(crate::not_in_force(printed_dp, &mods))
        .filter_map(|(m, lost)| {
            let v = modifier_view(m, inst)?;
            if lost {
                Some(ModifierView::Superseded(Box::new(v)))
            } else {
                Some(v)
            }
        })
        .collect();
    // Collision's engine-level grant is absent from the per-card modifier fold.
    if in_battle
        && !mods.contains(&Modifier::Keyword(Property::Blocker))
        && board.live_top(registry, inst.iid).is_some_and(|c| {
            c.is_digimon()
                && !c.printed_properties().contains(&Property::Blocker)
                && c.has_keyword(Property::Blocker)
        })
    {
        modifiers.push(ModifierView::Keyword {
            name: "Blocker".into(),
            value: None,
        });
    }
    // A sourceless field restriction ("your Digimon can't be blocked this turn") binds this card
    // without a buff on it; the player still has to see it.
    if in_battle {
        for r in crate::state::timed_field_restrictions_on(board, registry, inst.iid) {
            if !mods.contains(&Modifier::Restrict(r)) {
                modifiers.push(restriction_view(&r));
            }
        }
    }
    InstanceView {
        iid: inst.iid,
        suspended: inst.suspended,
        played_this_turn: inst.played_this_turn,
        stack,
        links,
        effective_dp,
        modifiers,
        acquired_effects: acquired_effects(inst, game, registry, in_battle),
        lasting_effects: lasting_effects::instance_effects(
            inst,
            board,
            registry,
            in_battle,
            &mods,
            &buff_positions,
            printed_dp,
        ),
        protected_sources: protected_sources(
            inst,
            registry,
            &mods,
            in_battle
                && board
                    .live_top(registry, inst.iid)
                    .is_some_and(|c| c.is_digimon()),
        ),
    }
}

fn acquired_effects(
    inst: &Instance,
    game: &Game,
    registry: &Registry,
    in_battle: bool,
) -> Vec<AcquiredEffectsView> {
    let mut out: Vec<AcquiredEffectsView> = Vec::new();
    if !in_battle {
        return out;
    }
    let Some((owner, _)) = crate::state::find_instance(game, inst.iid) else {
        return out;
    };
    for (source, set) in crate::state::acquired_effect_sets(&inst.stack, registry, game.turn, owner)
    {
        let effects = set.text_refs();
        if effects.is_empty() {
            continue;
        }
        let Some(position) = inst
            .stack
            .iter()
            .position(|slot| std::ptr::eq(&slot.card, source.donor))
            .map(|i| i + 1)
        else {
            continue;
        };
        if let Some(existing) = out
            .iter_mut()
            .find(|row| row.position == position && row.effects == effects)
        {
            existing.copies += 1;
        } else {
            out.push(AcquiredEffectsView {
                source: source.donor.number().clone(),
                position,
                copies: 1,
                effects,
            });
        }
    }
    out.sort_by_key(|row| std::cmp::Reverse(row.position));
    out
}

fn protected_name(name: &'static str) -> PromptText {
    PromptText::new(
        crate::display_name::display_name_for("", name, 0),
        crate::display_name::display_name_for("", name, 1),
        crate::display_name::display_name_for("", name, 2),
        crate::display_name::display_name_for("", name, 3),
    )
}

fn protected_sources(
    inst: &Instance,
    registry: &Registry,
    mods: &[Modifier],
    is_digimon: bool,
) -> Vec<ProtectedSource> {
    if !is_digimon {
        return Vec::new();
    }
    let blanket = mods.contains(&Modifier::Immune(Immunity::DigivolutionTrashByEffects));
    inst.stack
        .iter()
        .take(inst.under_len())
        .enumerate()
        .filter_map(|(index, slot)| {
            let def = slot.face_up().and_then(|id| registry.get(id));
            let guard = mods.iter().find_map(|m| match m {
                Modifier::UnderCardTrashGuard(g) if def.is_some_and(|d| g.protects(d)) => Some(*g),
                _ => None,
            });
            if !blanket && guard.is_none() {
                return None;
            }
            let name = guard.map(|UnderCardGuard::NameIs(query)| query.display_token());
            Some(ProtectedSource {
                position: index + 1,
                opponent_only: guard.is_none(),
                alias: name.is_some_and(|name| def.is_some_and(|d| d.name != name)),
                name: name.map(protected_name),
            })
        })
        .collect()
}

/// The witness [`crate::CardInfo::for_display`] demands. Its field is private, so ONLY this
/// module can build one — which is what makes "the raw payload is readable here and nowhere
/// else" a compile error rather than a convention. Card files are `include!`d into this crate,
/// so `pub(crate)` alone would leave them free to read a contribution's value with the
/// §15-12-1-3 ranking skipped; `pub(in crate::view)` cannot express the restriction because
/// `card_def::persistent` is a sibling of this module, not a descendant.
pub(crate) struct DisplayOnly(());

/// Project one engine [`Modifier`] to its serializable display form.
///
/// `inst` is the instance the modifier landed on: a [`Modifier::NameOverride`] carries a handle into
/// THAT instance's own buff list, so the name cannot be read from the modifier alone.
fn modifier_view(m: &Modifier, inst: &Instance) -> Option<ModifierView> {
    Some(match m {
        Modifier::BlitzAttackUnsuspended => return None,
        Modifier::Dp(d) => ModifierView::Dp(*d),
        // The client's modifier list shows EVERY contribution, so this projection
        // reads the raw payload (`for_display`) rather than resolving the §15-12-2-3 winner —
        // that is `base_dp_from`'s job, and the view's own DP field already carries its answer.
        Modifier::BaseDp(v) => ModifierView::BaseDp(v.for_display(DisplayOnly(()))),
        Modifier::Keyword(p) => {
            let (name, value) = property_tag(p);
            ModifierView::Keyword { name, value }
        }
        Modifier::Immune(i) => ModifierView::Immune(immunity_tag(i).to_string()),
        Modifier::Restrict(r) => restriction_view(r),
        // ST13-05 Durandamon: a checker-side marker (suppress checked Option `[Security]`); shown
        // as a restriction-style tag (it is a §15-1-3 prohibiting marker, no DP/keyword value).
        Modifier::SuppressCheckedOptionSecurity => {
            ModifierView::Restrict("SuppressCheckedOptionSecurity".into())
        }
        Modifier::AttackUnsuspended(scope) => attack_unsuspended_view(*scope),
        // NEW-2 (EX11-062): the "＜Vortex＞ can also attack players" permission marker —
        // no DP/keyword value, shown as a `Restrict`-style tag (it widens the ＜Vortex＞ window). Reuses
        // the existing string-tag variant, so no new `ModifierView` / frontend chip is needed.
        Modifier::VortexAttackPlayer => ModifierView::Restrict("VortexAttackPlayer".into()),
        Modifier::FlipNegativeSecurityAttack => {
            ModifierView::Restrict("FlipNegativeSecurityAttack".into())
        }
        // NEW-6 (EX11-070): the DP floor ("can't have less than N DP") — already folded into
        // the projected `effective_dp`; surfaces WHICH floor, since "DP floor" alone leaves
        // the player unable to tell what the clamp is. Several floors coexist (the highest binds) and
        // none of them is superseded by another — a floor that isn't binding is still in force, it
        // just isn't reached, which is why this is not ranked the way §15-12 card info is.
        Modifier::MinDp(floor) => ModifierView::MinDp(*floor),
        // NEW-5: an added colour — surfaced as its colour name tag.
        Modifier::AddColor(c) => ModifierView::Color(color_tag(c).into()),
        Modifier::AddTiming { from, added } => ModifierView::AddTiming {
            from: *from,
            added: *added,
        },
        Modifier::AddTrait(t) => ModifierView::AddTrait(std::array::from_fn(|lang| {
            crate::display_name::display_name(t, lang).into()
        })),
        // M4 (BT7-055): the granted unsuspend tax — shown as a tag (it gates the unsuspend
        // phase, not a continuous DP/keyword).
        Modifier::UnsuspendTax => ModifierView::Restrict("UnsuspendTax".into()),
        // M1 (BT9-009/011): the DP-deletion-cap raise — a numeric game-scope pool the helper
        // sums, not a continuous instance DP/keyword. Shown as a tag (the UI need not render the value
        // on the carrier; it only widens this controller's deletion picks).
        Modifier::DpDeletionCapBonus { .. } => ModifierView::Restrict("DpDeletionCapBonus".into()),
        // M9b / C1 (BT10-111): the one-turn DigiXros-wildcard permission — a marker read
        // only at the §7-2 material-fit site, shown as a tag (no continuous DP/keyword value).
        Modifier::XrosWildcard => ModifierView::Restrict("XrosWildcard".into()),
        // M1 (BT11-043): a card-info colour OVERRIDE. gives it its VALUE — which
        // colours it replaced the printed ones with. `effective_colors` shows the card's colours
        // NOW; this shows what THIS contribution did, which is the only way to read a board where
        // two overrides compete (strikes the loser, this says what each one said).
        Modifier::OverrideColors(set) => ModifierView::OverrideColors(
            set.for_display(DisplayOnly(()))
                .to_colors()
                .iter()
                .map(|c| color_tag(c).to_string())
                .collect(),
        ),
        // The NAME half of a card-info override. resolves the handle through the
        // one `resolve_name_slot` so the chip can say WHICH name. A stale/foreign slot cannot happen
        // today, but resolving it is fallible by construction, so it falls back to the bare tag
        // rather than inventing a name — and that tag is also what a legacy replay carries.
        Modifier::NameOverride(slot) => {
            match crate::state::resolve_name_slot(inst, slot.for_display(DisplayOnly(()))) {
                Some(name) => ModifierView::NameOverride(name.to_string()),
                None => ModifierView::Restrict("NameOverride".into()),
            }
        }
        // N4 (BT12-092 Marcus): the Tamer-as-Digimon marker. surfaces the DP it
        // grants — `effective_dp` shows the total, this shows what this grant contributed, and
        // §17-1-3-1 (a 0-DP Digimon is rule-deleted, Q2230) makes that number the player's business.
        Modifier::TreatedAsDigimon(dp) => {
            ModifierView::TreatedAsDigimon(dp.for_display(DisplayOnly(())))
        }
        // N2 (BT16-060): a turn-scoped board play-cost delta (already folded into
        // `effective_play_cost`; surfaced with its value for the inspector's "why").
        Modifier::PlayCost(d) => ModifierView::PlayCost(*d),
        // (BT9-109): the per-under-card trash guard on the carrier — a protection, so
        // it rides the existing `Immune` string-tag pipeline (a `play.immune.*` locale chip; no
        // new `ModifierView` variant / frontend component needed).
        Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(name)) => {
            ModifierView::UnderCardGuard(protected_name(name.display_token()))
        }
    })
}

/// Stable display tag for a [`Color`] (NEW-5 added-colour chip).
fn color_tag(c: &Color) -> &'static str {
    match c {
        Color::Red => "Red",
        Color::Blue => "Blue",
        Color::Yellow => "Yellow",
        Color::Green => "Green",
        Color::Black => "Black",
        Color::Purple => "Purple",
        Color::White => "White",
    }
}

/// Stable display tag (+ optional value) for a granted keyword [`Property`].
fn property_tag(p: &Property) -> (String, Option<i32>) {
    match p {
        Property::Succession { .. } => ("Succession".into(), None),
        Property::Blocker => ("Blocker".into(), None),
        Property::SecurityAttack(n) => ("SecurityAttack".into(), Some(*n)),
        Property::Rush => ("Rush".into(), None),
        Property::Reboot => ("Reboot".into(), None),
        Property::Jamming => ("Jamming".into(), None),
        Property::Piercing => ("Piercing".into(), None),
        Property::Retaliation => ("Retaliation".into(), None),
        Property::Raid => ("Raid".into(), None),
        Property::Evade => ("Evade".into(), None),
        Property::Barrier => ("Barrier".into(), None),
        Property::Blitz => ("Blitz".into(), None),
        Property::Decoy { .. } => ("Decoy".into(), None),
        Property::BlastDigivolve => ("BlastDigivolve".into(), None),
        Property::Overflow(n) => ("Overflow".into(), Some(i32::from(*n))),
        Property::ArtsDigivolve => ("ArtsDigivolve".into(), None),
        Property::Alliance => ("Alliance".into(), None),
        Property::ArmorPurge => ("ArmorPurge".into(), None),
        // V1/V2/W1: printed trigger keyword; N1 added `Kw::Vortex`, so it is now ALSO grantable
        // (BT21-095) — a granted Vortex surfaces here via `Modifier::Keyword(Property::Vortex)`.
        Property::Vortex => ("Vortex".into(), None),
        // Added `Kw::Collision` — now grantable (BT21-077 grants it to an opponent Digimon);
        // its force-block behaviour is engine-fixed in `Sim::run_attack` and reads the effective keyword.
        Property::Collision => ("Collision".into(), None),
        // Granted and printed Progress share the attacking recipient's protection reader.
        Property::Progress => ("Progress".into(), None),
        // N1: a detection-only printed icon (no `Kw` mirror, never granted) — listed for
        // exhaustiveness; its battle-by-digivolution-count rule is engine-fixed in `Sim::battle`.
        Property::Iceclad => ("Iceclad".into(), None),
        // N1/N2/N3: detection-only printed icons (no `Kw` mirror, never granted) — listed
        // for exhaustiveness; their behaviours are engine-fixed (＜Execute＞ in `Sim::execute_step`,
        // ＜Scapegoat＞ in `Sim::keyword_prevent_leave`, ＜Partition＞ in `Sim::partition_reaction`).
        Property::Execute => ("Execute".into(), None),
        // NEW-1: a detection-only printed icon (no `Kw` mirror, never granted) — listed
        // for exhaustiveness; the unrestricted end-of-turn attack is engine-fixed in `Sim::engage_step`.
        Property::Engage => ("Engage".into(), None),
        Property::Scapegoat => ("Scapegoat".into(), None),
        // NEW-2: grantable (`Kw::Guard` mirror, EX12-072) — a granted ＜Guard＞ surfaces
        // here via `Modifier::Keyword(Property::Guard)`; the sacrifice-to-prevent-leave behaviour is
        // engine-fixed in `Sim::guard_prevent_leave`.
        Property::Guard => ("Guard".into(), None),
        Property::Detach { .. } => ("Detach".into(), None),
        Property::Partition { .. } => ("Partition".into(), None),
        Property::Fortitude => ("Fortitude".into(), None),
        Property::Overclock { .. } => ("Overclock".into(), None),
        // M3: a detection-only printed icon (no `Kw` mirror, never granted) — listed
        // for exhaustiveness; the `n` is the burst count for display.
        Property::DigiBurst(n) => ("DigiBurst".into(), Some(i32::from(*n))),
        // M4: a detection-only printed icon (no `Kw` mirror, never granted); the `n` is
        // the printed −N digivolution-cost reduction for display.
        Property::Digisorption(n) => ("Digisorption".into(), Some(*n)),
        // M2: a printed-only icon (no `Kw` mirror, never granted) — the `n` is the
        // ＜Material Save＞ save cap for display.
        Property::MaterialSave(n) => ("MaterialSave".into(), Some(i32::from(*n))),
        // M8: a printed-only DigiXros-material permission (no `Kw` mirror, never granted)
        // — listed for exhaustiveness.
        Property::TrashDigiXrosMaterials => ("TrashDigiXrosMaterials".into(), None),
        // N2 (BT21-101): a printed-only ＜Link +x＞ max-link raise (no `Kw` mirror, never
        // granted) — the `x` is the printed raise for display.
        Property::LinkPlus(x) => ("LinkPlus".into(), Some(i32::from(*x))),
        // N1/N2: printed-only would-leave keywords (no `Kw` mirror, never granted — these
        // surface only as a printed-icon tag, never as a granted-modifier chip). The spec/count rides
        // the card text, not this display tag.
        Property::Decode { .. } => ("Decode".into(), None),
        Property::Fragment { count } => ("Fragment".into(), Some(i32::from(*count))),
        // A1 (BT25-034): grantable (`Kw::Ascension` mirror) — a granted ＜Ascension＞
        // surfaces here via `Modifier::Keyword(Property::Ascension)`; the deletion behaviour is
        // engine-fixed (a `PendingKind::Ascension` pending, body `Sim::ascension_reaction`).
        Property::Ascension => ("Ascension".into(), None),
    }
}

fn immunity_tag(i: &Immunity) -> &'static str {
    match i {
        Immunity::Deletion => "Deletion",
        Immunity::DeletionByEffects => "DeletionByEffects",
        Immunity::TrashByEffects => "TrashByEffects",
        Immunity::DeletionInBattle => "DeletionInBattle",
        Immunity::BeingAttacked => "BeingAttacked",
        Immunity::NonDeletionLeave => "NonDeletionLeave",
        Immunity::ReturnByEffects => "ReturnByEffects",
        Immunity::OpponentDigimonEffects => "OpponentDigimonEffects",
        Immunity::OpponentAllEffects => "OpponentAllEffects",
        Immunity::OtherEffectsOfType(category) => match category {
            CardType::Digimon => "OtherDigimonEffects",
            CardType::Tamer => "OtherTamerEffects",
            CardType::Option => "OtherOptionEffects",
            CardType::DigiEgg => "OtherDigiEggEffects",
        },
        Immunity::StackReturnByOpponentEffects => "StackReturnByOpponentEffects",
        Immunity::DpReduction => "DpReduction",
        Immunity::DeDigivolve => "DeDigivolve",
        Immunity::OpponentOptionEffects => "OpponentOptionEffects",
        Immunity::DigivolutionTrashByEffects => "DigivolutionTrashByEffects",
        Immunity::ReturnByOpponentEffects => "ReturnByOpponentEffects",
        Immunity::DpReductionByOpponentEffects => "DpReductionByOpponentEffects",
        Immunity::DeDigivolveByOpponentEffects => "DeDigivolveByOpponentEffects",
        Immunity::DeletionByOpponentEffects => "DeletionByOpponentEffects",
    }
}

fn attack_unsuspended_view(scope: AttackUnsuspendedScope) -> ModifierView {
    match scope {
        AttackUnsuspendedScope::Any => ModifierView::Restrict("AttackUnsuspended".into()),
        AttackUnsuspendedScope::NoDigivolutionCards => {
            ModifierView::Restrict("AttackUnsuspendedNoDigivolution".into())
        }
        AttackUnsuspendedScope::LevelAtMost(level) => {
            ModifierView::AttackUnsuspendedLevelAtMost(level)
        }
    }
}

fn restriction_view(r: &Restriction) -> ModifierView {
    if let Restriction::DigivolveToLevel(level) = r {
        return ModifierView::DigivolveToLevel(*level);
    }
    ModifierView::Restrict(restriction_tag(r).to_string())
}

fn restriction_tag(r: &Restriction) -> &'static str {
    match r {
        Restriction::Attack => "Attack",
        Restriction::OnlyAttackSuspended => "OnlyAttackSuspended",
        Restriction::Block => "Block",
        Restriction::AttackPlayers => "AttackPlayers",
        Restriction::AttackDigimon => "AttackDigimon",
        Restriction::Unblockable => "Unblockable",
        Restriction::UnblockableByNoDigivolutionCards => "UnblockableByNoDigivolutionCards",
        Restriction::Unsuspend => "Unsuspend",
        Restriction::Digivolve => "Digivolve",
        Restriction::DigivolveToLevel(_) => "DigivolveToLevel",
        Restriction::Suspend => "Suspend",
        Restriction::WhenDigivolvingEffects => "WhenDigivolvingEffects",
        Restriction::WhenAttackingEffects => "WhenAttackingEffects",
        Restriction::OnPlayEffects => "OnPlayEffects",
        Restriction::AttackTargetChange => "AttackTargetChange",
    }
}

fn assembly_notes(
    board: Board<'_>,
    player: Pid,
    registry: &Registry,
) -> Vec<(CardId, crate::PromptText)> {
    let game = board.raw();
    let reader = crate::sim::Reader::on(board, registry);
    let mut notes = Vec::new();
    if let Some(side) = game.players.get(player) {
        for card in &side.hand {
            if notes.iter().any(|(id, _)| id == card.number()) {
                continue;
            }
            if let Some(note) =
                reader.assembly_unavailable(player, card.number(), crate::CardZone::Hand)
            {
                notes.push((card.number().clone(), note));
            }
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    #[test]
    fn legacy_views_keep_recorded_hands_without_inventing_disclosures() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0].hand = vec!["LEGACY".into()];
        for seat in [0, 1] {
            let mut raw =
                serde_json::to_value(player_view(&game, seat, &registry).unwrap()).unwrap();
            for side in raw["players"].as_array_mut().unwrap() {
                side.as_object_mut().unwrap().remove("hand_count");
                side.as_object_mut().unwrap().remove("trash_count");
                side.as_object_mut().unwrap().remove("declared_cards");
            }
            let view: PlayerView = serde_json::from_value(raw.clone()).unwrap();
            assert_eq!(view.players[0].hand_count(), 1);
            assert!(view.players[0].hand_count.is_none());
            assert!(view.players[0].trash_count.is_none());
            assert!(view.players[0].declared_cards.is_empty());
            assert_eq!(serde_json::to_value(view).unwrap(), raw);
        }
    }

    #[test]
    fn visible_hand_stats_preserve_absence_and_dual_use_cost() {
        use crate::{CardDef, CardNumber, DualSide};
        static ABSENT: CardDef = CardDef {
            number: "V-ABSENT",
            ..CardDef::EMPTY
        };
        static ZERO: CardDef = CardDef {
            number: "V-ZERO",
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        static DUAL: CardDef = CardDef {
            number: "V-DUAL",
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            dual: Some(DualSide {
                use_cost: CardNumber::new(2),
                name: "V-OPTION",
                colors: &[],
                option_effect: &[],
            }),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&ABSENT, &ZERO, &DUAL]);
        let mut game = Game::new();
        for player in &mut game.players {
            player.hand = vec!["V-ABSENT".into(), "V-ZERO".into(), "V-DUAL".into()];
        }
        let view = player_view(&game, 0, &registry).expect("board query settles");
        assert_eq!(
            view.hand_card_stats(0, 0, &registry),
            Some(PrintedCardStats {
                dp: None,
                play_cost: None,
                use_cost: None
            })
        );
        assert_eq!(
            view.hand_card_stats(0, 1, &registry).unwrap().play_cost,
            Some(0)
        );
        assert_eq!(
            view.hand_card_stats(0, 2, &registry),
            Some(PrintedCardStats {
                dp: Some(6000),
                play_cost: Some(5),
                use_cost: Some(2)
            })
        );
        assert!(view.hand_card_stats(1, 2, &registry).is_none());
        assert!(view.hand_card_stats(0, 3, &registry).is_none());
    }

    use super::*;
    use crate::SecCard;
    use crate::state::StackCard;

    #[test]
    fn collision_blocker_chip_respects_immunity_printed_icons_and_existing_grants() {
        use crate::{Buff, BuffKind, CardDef, CardType, Kw};
        static ATTACKER: CardDef = CardDef {
            number: "T-COLLISION",
            card_type: CardType::Digimon,
            properties: &[Property::Collision],
            ..CardDef::EMPTY
        };
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            card_type: CardType::Digimon,
            ..CardDef::EMPTY
        };
        static PRINTED: CardDef = CardDef {
            number: "T-PRINTED",
            card_type: CardType::Digimon,
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-TAMER",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&ATTACKER, &PLAIN, &PRINTED, &TAMER]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![ATTACKER.number.into()]));
        for (iid, card) in [
            (2, &PLAIN),
            (3, &PLAIN),
            (4, &PLAIN),
            (5, &PRINTED),
            (6, &TAMER),
        ] {
            g.players[1]
                .battle
                .push(Instance::new(iid, vec![card.number.into()]));
        }
        g.players[1].battle[1].buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentDigimonEffects),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle[2].buffs_mut().push(Buff::rule(
            BuffKind::Keyword(Kw::Blocker),
            crate::DurationData::Permanent,
        ));
        for attacking in [false, true] {
            g.current_attack = attacking
                .then(|| crate::AttackState::declared(1, 1, crate::AttackTargetData::Player));
            let view = player_view(&g, 0, &reg).expect("board query settles");
            let chips: Vec<_> = view.players[1].battle.iter().map(|i| i.modifiers.iter()
                .filter(|m| matches!(m, ModifierView::Keyword { name, .. } if name == "Blocker")).count()).collect();
            assert_eq!(chips, vec![usize::from(attacking), 0, 1, 0, 0]);
        }
    }

    // A field restriction has no buff on the card, but the player must see it on the card.
    #[test]
    fn a_field_restriction_shows_as_a_chip_on_every_covered_card() {
        static DGM: crate::CardDef = crate::CardDef {
            number: "T-VDGM",
            name: "Viewmon",
            card_type: crate::CardType::Digimon,
            colors: &[Color::Red],
            level: crate::CardNumber::new(3),
            dp: crate::CardNumber::new(2000),
            play_cost: crate::CardNumber::new(2),
            ..crate::CardDef::EMPTY
        };
        let reg = Registry::new(vec![&DGM]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-VDGM".into()]));
        g.players[1]
            .battle
            .push(Instance::new(2, vec!["T-VDGM".into()]));
        g.timed_field_restrictions
            .push(crate::state::TimedFieldRestriction {
                origin: None,
                controller: 0,
                restriction: Restriction::Unblockable,
                side: crate::AuraSide::Own,
                recipient: crate::FieldRecipient::All,
                provenance: None,
                until: crate::DurationData::ThisTurn,
            });
        let v = player_view(&g, 0, &reg).expect("board query settles");
        let chips = |p: usize, iid: Iid| -> Vec<ModifierView> {
            v.players[p]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .map(|i| i.modifiers.clone())
                .unwrap_or_default()
        };
        let own = chips(0, 1);
        assert!(
            own.len() == 1 && matches!(&own[0], ModifierView::Restrict(t) if t == "Unblockable"),
            "the covered side's card shows the restriction: {own:?}"
        );
        assert!(chips(1, 2).is_empty(), "the other side is not covered");
    }

    // M8: BOTH seats see the same face-up security list (it is public, §3-7), positions
    // counted from the TOP; face-down cards stay count-only — including for the owner.
    #[test]
    fn view_exposes_faceup_security_to_both_seats() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        // Stack bottom→top: DOWN-A, UP-B, DOWN-C (tail = top).
        g.players[0].security = vec![
            SecCard::down("T-A".into()),
            SecCard::up("T-B".into()),
            SecCard::down("T-C".into()),
        ];
        for viewer in 0..2 {
            let v = player_view(&g, viewer, &reg).expect("board query settles");
            let side = &v.players[0];
            assert_eq!(side.security_count, 3, "count covers the whole stack");
            assert_eq!(
                side.security_faceup,
                vec![SecurityFaceUp {
                    from_top: 1,
                    card: "T-B".into(),
                }],
                "only the face-up card is named, top-relative position (viewer {viewer})"
            );
        }
        // The owner's own face-down cards are NOT visible anywhere in the view: the only
        // security card ids a view carries are the face-up ones.
        let v = player_view(&g, 0, &reg).expect("board query settles");
        let json = serde_json::to_string(&v).expect("serialize");
        assert!(!json.contains("T-A") && !json.contains("T-C"));
        assert!(json.contains("T-B"));
    }

    fn slot(card: &str, face_down: bool) -> StackSlotView {
        StackSlotView {
            card: Some(card.to_string()),
            face_down,
        }
    }

    fn slots(v: &InstanceView) -> &[StackSlotView] {
        match &v.stack {
            StackView::Visible { stack } => stack,
        }
    }

    // §4-7-9/10: a face-down digivolution card has no card information for the opponent, but
    // its owner may look at it. Both seats see the slot (its position and its face); only the
    // owner's view carries the id, and the opponent's serialized view must not contain it.
    #[test]
    fn view_exposes_face_down_slot_ids_to_owner_only() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        let mut inst = Instance::new(7, Vec::new());
        inst.stack = vec![
            StackCard::down(("T-SECRET-A".to_string()).into()),
            StackCard::up(("T-UP".to_string()).into()),
            StackCard::down(("T-SECRET-B".to_string()).into()),
            StackCard::up(("T-TOP".to_string()).into()),
        ];
        g.players[0].battle.push(inst);
        let owner = player_view(&g, 0, &reg).expect("board query settles");
        assert_eq!(
            slots(&owner.players[0].battle[0]),
            &[
                slot("T-SECRET-A", true),
                slot("T-UP", false),
                slot("T-SECRET-B", true),
                slot("T-TOP", false)
            ],
            "the owner sees every slot in stacked order, face-down ones included (§4-7-10)"
        );
        let opp = player_view(&g, 1, &reg).expect("board query settles");
        assert_eq!(
            slots(&opp.players[0].battle[0]),
            &[
                StackSlotView {
                    card: None,
                    face_down: true
                },
                slot("T-UP", false),
                StackSlotView {
                    card: None,
                    face_down: true
                },
                slot("T-TOP", false)
            ],
            "the opponent sees the slots and their faces, never the face-down ids"
        );
        let json = serde_json::to_string(&opp).expect("serialize");
        assert!(
            !json.contains("T-SECRET"),
            "no face-down id leaks through the opponent's serialized view"
        );
        // The finished-match replay projection is full-information: same gate, so revealed.
        let omni = omniscient_view(&g, 1, &reg).expect("board query settles");
        assert_eq!(
            slots(&omni.players[0].battle[0]),
            slots(&owner.players[0].battle[0]),
            "omniscient replay reveals the face-down ids through the same gate"
        );
    }

    // M8 back-compat: a pre-M8 serialized `PlayerSideView` has no `security_faceup` field.
    // `#[serde(default)]` must load it as an empty vec — drop that attribute and this fails.
    #[test]
    fn pre_m8_side_view_without_security_faceup_still_deserializes() {
        let reg = Registry::new(vec![]);
        let g = Game::new();
        let v = player_view(&g, 0, &reg).expect("board query settles");
        let mut j = serde_json::to_value(&v.players[0]).expect("serialize");
        if let Some(obj) = j.as_object_mut() {
            obj.remove("security_faceup");
        }
        let side: PlayerSideView =
            serde_json::from_value(j).expect("pre-M8 side view (no security_faceup) must load");
        assert!(side.security_faceup.is_empty());
    }

    // The omniscient replay projection reveals BOTH sides fully — both hands, deck
    // order, full security, A7 set-aside, and face-down digivolution sources — while the live
    // per-seat `player_view` keeps the opponent's masked. Both must read the SAME engine board.
    #[test]
    fn omniscient_view_reveals_both_sides_player_view_does_not() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].hand = vec!["P0-H1".into()];
        g.players[1].hand = vec!["P1-H1".into(), "P1-H2".into()];
        g.players[1].deck = vec!["P1-D1".into(), "P1-D2".into()];
        g.players[1].security = vec![SecCard::down("P1-S1".into()), SecCard::down("P1-S2".into())];
        g.players[1].hidden = vec!["P1-X1".into()];
        // p1 has a battle instance: a field stack is public in EVERY projection (U3:
        // there is no face-down instance to mask).
        g.players[1]
            .battle
            .push(Instance::new(9, vec!["P1-B1".into()]));

        // Live view from seat 0: the opponent (p1) is all masked.
        let live = player_view(&g, 0, &reg).expect("board query settles");
        assert!(matches!(
            live.players[1].hand,
            HandView::Hidden { count: 2 }
        ));
        assert!(live.players[1].deck.is_none());
        assert!(live.players[1].security_full.is_none());
        assert!(live.players[1].hidden.is_none());
        assert!(
            slots(&live.players[1].battle[0]) == [slot("P1-B1", false)],
            "a field stack is public information (§4-7-4/5)"
        );
        // And the masked view never serializes any of the opponent's hidden ids.
        let live_json = serde_json::to_string(&live).expect("serialize");
        for id in ["P1-H1", "P1-D1", "P1-S1", "P1-X1"] {
            assert!(!live_json.contains(id), "live view must not leak {id}");
        }

        // Omniscient replay view: BOTH sides revealed.
        let omni = omniscient_view(&g, 0, &reg).expect("board query settles");
        assert_eq!(omni.viewer, 0, "perspective sets orientation only");
        match &omni.players[1].hand {
            HandView::Owned(h) => assert_eq!(h, &vec!["P1-H1".to_string(), "P1-H2".to_string()]),
            HandView::Hidden { .. } => panic!("opponent hand must be revealed in replay"),
        }
        match &omni.players[0].hand {
            HandView::Owned(h) => assert_eq!(h, &vec!["P0-H1".to_string()]),
            HandView::Hidden { .. } => panic!("own hand revealed too"),
        }
        assert_eq!(
            omni.players[1].deck.as_deref(),
            Some(&["P1-D1".to_string(), "P1-D2".to_string()][..])
        );
        // Security is revealed TOP-first (Vec tail = top).
        assert_eq!(
            omni.players[1].security_full.as_deref(),
            Some(&["P1-S2".to_string(), "P1-S1".to_string()][..])
        );
        assert_eq!(
            omni.players[1].hidden.as_deref(),
            Some(&["P1-X1".to_string()][..])
        );
        assert!(
            slots(&omni.players[1].battle[0]) == [slot("P1-B1", false)],
            "the same stack, the same way, in the replay view"
        );
    }

    fn bare_instance() -> Instance {
        Instance {
            iid: 1,
            stack: vec!["T-X".into()],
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

    // Review triage (item 7) asked for a test of `Modifier::NameOverride`'s projection;
    // Changed what it projects TO. The handle now resolves against the recipient's own
    // buffs, so the chip carries the name. (`ModifierView` has no `PartialEq`, so the value is read
    // back out through a `match` rather than `assert_eq!`.)
    #[test]
    fn a_name_override_projects_the_name_it_resolves_to() {
        let mut inst = bare_instance();
        inst.buffs.push(crate::Buff::rule(
            crate::BuffKind::OverrideCardInfo {
                name: Some("スカモン".into()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        let m = Modifier::NameOverride(crate::CardInfo::new(crate::NameSlot::new(0)));
        match modifier_view(&m, &inst).unwrap() {
            ModifierView::NameOverride(name) => assert_eq!(name, "スカモン"),
            other => panic!("expected ModifierView::NameOverride(\"Sukamon\"), got {other:?}"),
        }
    }

    // An unresolvable handle keeps the legacy bare tag rather than inventing a name — which
    // is also the shape a replay frozen carries, so the client needs it either way.
    #[test]
    fn an_unresolvable_name_override_keeps_the_bare_tag() {
        let m = Modifier::NameOverride(crate::CardInfo::new(crate::NameSlot::new(0)));
        match modifier_view(&m, &bare_instance()).unwrap() {
            ModifierView::Restrict(tag) => assert_eq!(tag, "NameOverride"),
            other => panic!("expected ModifierView::Restrict(\"NameOverride\"), got {other:?}"),
        }
    }
}
