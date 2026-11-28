//! Shared per-card authoring helpers, re-exported via [`crate::cards::prelude`].
//! Pure, zero-panic read helpers over the game state — never mutate, never index
//! out of range. (Plus a few shared *effect bodies* for effects printed identically on
//! more than one card, kept here as the single source rather than copied per card.)

use crate::cards::prelude::{
    Applied, Board, DigivolutionTrash, DigivolvePayment, DnaSourceCand, DnaSourceSlots, Duration,
    Event, Filter, Iid, InstanceRead, Op, OptionUseSource, Outcome, PickLocation, Replace,
    RevealBatch, RevealRoute, SelectedSource, SelectedUnderCard, SelectionSource, Simultaneous,
    UnderCardPlacement, UnderCardSet,
};
use crate::*;

/// §15-8-3-8: the original host's traits are fixed when its source card is trashed.
pub fn trashed_from_host_with_traits(ctx: &Ctx, traits: &[&crate::TraitRef]) -> bool {
    matches!(&ctx.event, Event::ThisDigivolutionCardTrashed { source_host, .. }
        if traits.iter().any(|t| source_host.matches_trait(t)))
}

/// Field hosts use their current Digimon identity, including cards treated as Digimon.
pub fn digimon_instances<'a>(
    ctx: &Ctx<'a>,
    filter: Filter,
) -> impl Iterator<Item = InstanceRead<'a>> {
    let board = ctx.game;
    ctx.all_digimons(filter)
        .into_iter()
        .filter_map(move |iid| board.instance(&iid))
}

pub(crate) use crate::decision::prompt::catalog::common::BLAST_DIGIVOLVE_PROMPT;
pub(crate) use crate::decision::prompt::catalog::common::CARD_PLACEMENT_PICK;
pub(crate) use crate::decision::prompt::catalog::common::GROUP_BLAST_DNA_FIELD;
pub(crate) use crate::decision::prompt::catalog::common::GROUP_BLAST_DNA_HAND;
pub(crate) use crate::decision::prompt::catalog::common::OPTIONAL_DIGIVOLVE_CARD_PICK;

/// A trash copy saves one matching member by successfully digivolving it.
pub(crate) use crate::decision::prompt::catalog::common::TRASH_PREVENT_PICK;

pub fn trash_prevent_targets(ctx: &Ctx, name: &crate::NameRef) -> Vec<Iid> {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return vec![];
    };
    let targets: Vec<Iid> = members
        .iter()
        .filter(|member| {
            member.kind == LeaveKind::Deleted
                && member.facts.as_ref().is_some_and(|facts| {
                    facts.owner == ctx.controller && facts.is_digimon && facts.matches_name(name)
                })
        })
        .map(|member| member.iid.clone())
        .collect();
    targets
}

/// Choose the single protected member after the printed cost has succeeded.
pub fn prevent_one_leave(ctx: &Ctx, targets: &[Iid]) -> RunResult {
    use crate::decision::prompt::catalog::common::PICK;
    let candidates: Vec<Iid> = targets
        .iter()
        .filter(|&iid| ctx.game.instance(iid).is_some())
        .cloned()
        .collect();
    let Some(iid) = (match candidates.as_slice() {
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(candidates, 1, 1, &PICK)?
            .first()
            .cloned(),
    }) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::replace(Replace::PreventLeaves {
        targets: vec![iid],
    }))
}

/// The two halves of a granted "this Digimon and any of your other Digimon" DNA window
/// (BT20-036 「このデジモンと他の自分のデジモンで」).
use crate::decision::prompt::catalog::common::GROUP_THIS_DIGIMON;
use crate::decision::prompt::catalog::common::GROUP_YOUR_OTHER_DIGIMON;

// Shared prompts for the shared helper bodies below — the helper's pick reads the same regardless
// of caller, so the prompt is authored once here (a card that needs a more precise wording calls a
// `_prompt` helper variant instead, e.g. a reveal that adds two cards of different colours).
use crate::decision::prompt::catalog::common::ADD_TO_HAND_PROMPT;
use crate::decision::prompt::catalog::common::DNA_GATE_PROMPT;
use crate::decision::prompt::catalog::common::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::common::DRAW_TRASH_PROMPT;
pub(crate) use crate::decision::prompt::catalog::common::GATED_PLAY_PICK_PROMPT;
pub(crate) use crate::decision::prompt::catalog::common::PLACE_UNDER_GATE_PROMPT;
pub(crate) use crate::decision::prompt::catalog::common::PLACE_UNDER_HOST_PROMPT;
use crate::decision::prompt::catalog::common::PLAY_FREE_GATE_PROMPT;
use crate::decision::prompt::catalog::common::PLAY_FREE_PICK_PROMPT;
use crate::decision::prompt::catalog::common::PLAY_FROM_ZONE_PROMPT;
use crate::decision::prompt::catalog::common::RETURN_FROM_TRASH_PROMPT;

/// The "trash 1 card in your hand" half of a "＜Draw N＞. Then, trash 1 card in your hand." body:
/// the pick over the LIVE hand, so it belongs in the continuation AFTER the draw has applied.
/// Empty when the hand is empty. §3-1-2-2-1: neither player — the deck's owner included — may look
/// at the deck, so the card the draw is about to take cannot be offered before it is drawn
/// (evidence A−); Q1795 orders the draw first and the trash out of the enlarged hand.
pub fn trash_one_in_hand(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let p = ctx.controller;
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    if hand.is_empty() {
        return Ok(Vec::new());
    }
    let pick = ctx
        .pick_from_cards_prompt(hand, 1, 1, &DRAW_TRASH_PROMPT)?
        .first()
        .copied()
        .unwrap_or(0);
    Ok(vec![Op::TrashFromHand {
        player: p,
        indices: vec![pick],
    }])
}

/// The opponent's actual hand trash decides whether the controller may play a purple Lv.3.
pub fn opponent_may_trash_else_play_purple_lv3(
    ctx: &Ctx,
    trash_prompt: &'static PromptRef,
) -> RunResult {
    fn play(ctx: &Ctx) -> RunResult {
        play_one_card_from_zones_step(ctx, &[Zone::Trash], |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().equal_to(3)
                && d.printed_colors().contains(&Color::Purple)
        })
    }
    let opponent = 1 - ctx.controller;
    let indices = ctx.pick_zone_cards_for_prompt(
        opponent,
        opponent,
        CardZone::Hand,
        CardFilter::any(),
        0,
        1,
        trash_prompt,
    )?;
    if indices.is_empty() {
        return play(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: opponent,
            indices,
        }],
        move |ctx, applied| {
            if applied.count(0) == 0 {
                play(ctx)
            } else {
                Ok(Outcome::Nothing)
            }
        },
    ))
}

/// Shared `[When Attacking]` body "Trigger ＜Draw 1＞. Then, trash 1 card in your hand."
/// (ST6-03 Gabumon / ST6-06 Garurumon — identical inherited effects). Two steps: the draw is
/// step 1, the trash pick reads the hand it produced (see [`trash_one_in_hand`]). Both steps run
/// inside one `run_effect`, so the player is still asked exactly once.
pub fn draw_one_then_trash_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _applied| {
            let ops = trash_one_in_hand(ctx)?;
            Ok(if ops.is_empty() {
                Outcome::Nothing
            } else {
                Outcome::Sequence(ops)
            })
        },
    ))
}

/// Match the frozen opposing battler even when both battlers were deleted.
pub fn opponent_digimon_deleted_in_battle_by(
    ctx: &Ctx,
    matches: impl Fn(&crate::CardAtEventData<crate::CardIdentities>) -> bool,
) -> bool {
    ctx.event.deletions().iter().any(|member| {
        member.owner != ctx.controller
            && member.cause == Cause::Battle
            && member.facts.as_ref().is_some_and(|facts| facts.is_digimon)
            && member.battle_opponent.as_ref().is_some_and(|opponent| {
                opponent.facts.owner == ctx.controller
                    && opponent.facts.is_digimon
                    && matches(&opponent.facts)
            })
    })
}

/// Shared scope predicate for ST7's red line: true when the just-resolved deletion was an
/// **opponent's Digimon** (ANY cause) on the listener's **own turn** — the
/// `[Your Turn][Once Per Turn] When an opponent's Digimon is deleted` window shared by
/// ST7-01 Gigimon / ST7-03 Guilmon / ST7-05 Growlmon / ST7-08 WarGrowlmon. Read inside a
/// `When::OnAnyDeletion` `run`.
///
/// Two scope gates beyond "opponent's, on your turn":
/// - reacts to deletion by ANY cause (so it does NOT filter on `event.cause`, unlike ST3
///   Tokomon/Patamon which say "by dropping to 0 DP" and gate on `Cause::DpZero`);
/// - the deleted card must actually be **a Digimon** (or a field DigiEgg, §4-3-1) — a deleted
///   Tamer/Option does NOT count. ST3's `Cause::DpZero` gate makes that card-type check
///   implicit (only Digimon have DP, so only Digimon drop to 0); reacting to ANY cause means
///   we must check the deleted card's type ourselves (a `[Delete]` effect can hit a Tamer).
pub fn opponent_digimon_deleted_on_your_turn(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && ctx
            .event
            .deletions()
            .iter()
            .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
}

/// 「特徴に「水棲」を含む」 — a CONTAINS match on the Japanese trait, so 水棲型, 水棲哺乳類型,
/// 水棲獣人型 and 古代水棲獣人型 all qualify. Every card printing this clause reads it through
/// here; a card whose clause adds another trait (e.g. 「TS」, 「海獣型」) ORs that test in beside.
pub fn has_aqua_trait(d: &impl CardTraits, aqua: &'static crate::TraitRef) -> bool {
    aqua.matches(d)
}

/// Shared inherited `[End of Your Turn]` body "You may DNA digivolve this Digimon and one of
/// your other Digimon in play into a Digimon card in your hand by paying its DNA digivolve
/// cost." — printed identically on ST9-08 Wormmon, ST10-02 Salamon, ST10-04 Gatomon (C: a
/// granted DNA digivolution offered at end of your turn). "This Digimon" = the carrying
/// instance (`self_iid`). The player may combine it with one OTHER friendly Digimon into a
/// DNA-capable hand card; the engine re-validates the pair via `dna_cost` (no-op if it doesn't
/// satisfy the card's `[DNA Digivolve]` requirement), so this only pre-filters to DNA-capable
/// hand cards + other friendly Digimon — it does NOT re-implement the requirement match.
pub fn end_of_turn_granted_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn] only
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Need at least one OTHER friendly Digimon and one DNA-capable hand card to offer anything.
    if ctx
        .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && !d.dna().is_empty())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE_PROMPT, |ctx| {
        // Keep the host fixed; the executor orders both stacks by the printed DNA line.
        let partners: Vec<DnaSourceCand> = ctx
            .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
            .into_iter()
            .map(DnaSourceCand::Field)
            .collect();
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates,
            },
            DnaSourceSlots::Slots {
                slots: [vec![DnaSourceCand::Field(host)], partners],
                headings: [GROUP_THIS_DIGIMON.clone(), GROUP_YOUR_OTHER_DIGIMON.clone()],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The shared header of a merged "one reveal, several roles" window
/// ([`Ctx::pick_roles_from_revealed_prompt`]). Each role carries its own card-authored label
/// (the ACTION + target), so the window-level sentence is deliberately generic — a per-card
/// restatement of the role labels joined by "and" would add nothing and multiply the
/// terminology surface by four languages per card.
pub(crate) use crate::decision::prompt::catalog::common::REVEAL_ROLES_WINDOW;

/// Test-only: answer a [`DecisionKind::ChooseRevealedRoles`] window the way the serial tests
/// answered each question in turn — take each group's eligible options greedily up to its max,
/// skipping whatever an earlier role already took (the window's unconditional exclusivity).
#[cfg(test)]
pub fn greedy_role_answer(roles: &[RevealRole]) -> Answer {
    let mut taken: Vec<usize> = Vec::new();
    let sets: Vec<Vec<usize>> = roles
        .iter()
        .map(|role| {
            let mut set: Vec<usize> = Vec::new();
            for g in &role.groups {
                let avail: Vec<usize> = g
                    .eligible
                    .iter()
                    .copied()
                    .filter(|i| !taken.contains(i) && !set.contains(i))
                    .collect();
                set.extend(avail.into_iter().take(g.max as usize));
            }
            taken.extend(set.iter().copied());
            set
        })
        .collect();
    Answer::RoleIndices(sets)
}

/// The offsets `accept` allows — a [`RevealGroup::eligible`] list, asked of the REVEALED card so a
/// reveal-scoped level or name counts. Exclusion of an offset an earlier group already
/// took belongs in `accept`, next to the rest of the condition.
pub fn revealed_offsets_where(
    revealed: &[RevealedCard],
    accept: impl Fn(&RevealedCard) -> bool,
) -> Vec<DeckOffset> {
    revealed
        .iter()
        .filter(|r| accept(r))
        .map(|r| r.offset)
        .collect()
}

/// Joint-satisfiability pre-filter for TWO capacity-1 MANDATORY roles over one candidate pool
/// (Q1798/Q2992/Q3409: "add as many as possible" = the bipartite max matching). The merged
/// window's own validation caps a DRAINED later role at empty, which would let the first role
/// legally starve the second of its only candidate — so the first role's eligible list is
/// restricted to picks that keep the second role fillable. When a single card is BOTH roles'
/// only candidate, the first role keeps it — §15-1-2 resolves a single effect in the order
/// written, and Q4750's family confirms that reading for the analogous add-then-place template
/// (its rulings cover exactly this single-shared-card case) — so the tie-break is unchanged. Reads only the candidate SETS (never the answer), so it
/// composes with the merged one-window model.
pub fn joint_first_role_cands<T: Clone + PartialEq>(a: &[T], b: &[T]) -> Vec<T> {
    if b.is_empty() {
        return a.to_vec();
    }
    let filtered: Vec<T> = a
        .iter()
        .filter(|i| b.iter().any(|j| j != *i))
        .cloned()
        .collect();
    if filtered.is_empty() {
        // Empty ⟺ a == b == one shared card: only one add is possible and the first role
        // takes it — filtering here would silently reroute the card to the second role.
        a.to_vec()
    } else {
        filtered
    }
}

#[cfg(test)]
mod joint_filter_tests {
    use super::*;

    #[test]
    fn joint_first_role_cands_contract() {
        let o = |ns: &[usize]| ns.iter().map(|&n| DeckOffset(n)).collect::<Vec<_>>();
        // b empty → a passes through unfiltered (the "role B absent / no candidate" case).
        assert_eq!(joint_first_role_cands(&o(&[0, 1]), &o(&[])), o(&[0, 1]));
        // b has candidates besides a's picks → filter is a no-op (max matching stays 2).
        assert_eq!(joint_first_role_cands(&o(&[0, 1]), &o(&[2, 3])), o(&[0, 1]));
        assert_eq!(joint_first_role_cands(&o(&[0, 1]), &o(&[1, 2])), o(&[0, 1]));
        // b a singleton that is NOT in a → no conflict, no filtering.
        assert_eq!(joint_first_role_cands(&o(&[0, 1]), &o(&[5])), o(&[0, 1]));
        // b's ONLY candidate sits in a with an alternative → that candidate leaves a.
        assert_eq!(joint_first_role_cands(&o(&[0, 1]), &o(&[0])), o(&[1]));
        // a == b == one shared card → tie-break: the FIRST role keeps it (never emptied).
        assert_eq!(joint_first_role_cands(&o(&[0]), &o(&[0])), o(&[0]));
    }
}

#[cfg(test)]
mod colors_can_all_differ_tests {
    use super::*;

    const R: &[Color] = &[Color::Red];
    const B: &[Color] = &[Color::Blue];
    const RB: &[Color] = &[Color::Red, Color::Blue];
    const BY: &[Color] = &[Color::Blue, Color::Yellow];

    #[test]
    fn colors_can_all_differ_contract() {
        // Pair shape (AD1-020): illegal only when both cards are mono-colour of the same colour.
        assert!(!colors_can_all_differ(&[R, R]));
        assert!(colors_can_all_differ(&[R, B]));
        assert!(
            colors_can_all_differ(&[R, RB]),
            "overlap is not disjoint-illegal"
        );
        assert!(
            colors_can_all_differ(&[RB, RB]),
            "Q6099: red + blue references"
        );
        // Matching must REASSIGN, not fail on greedy order (dual first, then the mono it took from).
        assert!(colors_can_all_differ(&[RB, R]));
        // Group shape: the referenced colours must be distinct across the WHOLE selection.
        assert!(
            !colors_can_all_differ(&[RB, RB, RB]),
            "only 2 colours to go around"
        );
        assert!(
            !colors_can_all_differ(&[R, B, RB]),
            "the dual has no colour left"
        );
        assert!(colors_can_all_differ(&[R, RB, BY]), "red, blue, yellow");
        // Degenerate inputs stay permissive (no panic, no false block).
        assert!(colors_can_all_differ(&[]));
        assert!(colors_can_all_differ(&[&[], R]));
        assert!(
            !colors_can_all_differ(&[&[], R, R]),
            "colourless skip leaves the mono clash"
        );
    }
}

/// The revealed card sitting at a DECK offset.
///
/// Not `revealed[o]`: the slice is indexed by POSITION, and the two numbers part company as soon
/// as the registry fails to resolve one of the revealed cards. Indexing the list with an offset is
/// the bug found in EX7-048 — a silent downgrade and an out-of-range index in the same
/// expression — so the lookup that is always right lives here instead of being re-derived.
pub fn revealed_at(revealed: &[RevealedCard], offset: DeckOffset) -> Option<&RevealedCard> {
    revealed.iter().find(|r| r.offset == offset)
}

/// The LIST positions of the revealed cards a candidate list picked out, recovered from the DECK
/// offsets it carries.
///
/// Pick `min..=max` of the revealed cards that `accept` takes, and hand back their DECK OFFSETS.
///
/// The generalisation of [`pick_one_revealed_where`]: "you may play 1" (0..=1), "any number"
/// (0..=n) and the mandatory single add are one question with different bounds.
/// each of these built its own `cands` → `opts` → `pick_from_cards_prompt` → map-back-to-offset
/// block, which meant the pick saw only the candidates and the player never learned what the
/// reveal had passed over — a fifth of all reveals showed no reveal row at all.
///
/// `max` is clamped to the candidate count, so a caller may pass the whole reveal size without
/// checking. No candidates at all is `Ok(vec![])`, never a pause: the effect simply does nothing.
pub fn pick_cards_from_revealed_where(
    ctx: &Ctx,
    revealed: &[RevealedCard],
    accept: impl Fn(&RevealedCard) -> bool,
    min: u8,
    max: u8,
    prompt: &PromptRef,
) -> Result<Vec<DeckOffset>, NeedDecision> {
    // POSITIONS in `revealed`, not deck offsets: `pick_from_revealed_counted` indexes the list
    // with these, and the two numbers only coincide while the registry knows every revealed card
    // (`reveal_top_of` drops one it does not, leaving a hole in the positions but not the offsets).
    let eligible = revealed_positions_where(revealed, accept);
    if eligible.is_empty() {
        return Ok(Vec::new());
    }
    let cap = max.min(eligible.len().min(u8::MAX as usize) as u8);
    let chosen = ctx.pick_from_revealed_counted(revealed, &eligible, min, cap, prompt)?;
    Ok(chosen
        .iter()
        .filter_map(|&k| eligible.get(k))
        .filter_map(|i| revealed.get(i.0))
        .map(|r| r.offset)
        .collect())
}

/// The POSITIONS in `revealed` that `accept` takes — what a pick or a gate marks as offered.
///
/// Distinct from [`revealed_offsets_where`], which returns DECK offsets for the ops to consume.
/// The two agree card-for-card until the registry fails to resolve one of the revealed cards, at
/// which point the offsets keep counting the gap and the positions do not. Ops want offsets; the
/// dialog wants positions.
pub(crate) fn revealed_positions_where(
    revealed: &[RevealedCard],
    accept: impl Fn(&RevealedCard) -> bool,
) -> Vec<RevealPosition> {
    revealed
        .iter()
        .enumerate()
        .filter(|(_, r)| accept(r))
        .map(|(i, _)| RevealPosition(i))
        .collect()
}

/// Reveal-and-add helper (M-C): pick 1 of the revealed cards that `accept` allows, returning its
/// offset for `to_hand_offsets` (0 = deck top, the [the owned reveal batch] convention).
///
/// The candidates and the list the player sees come from the SAME `revealed` slice, so they
/// cannot describe different cards — the reason needed a guard checking they agreed.
/// `accept` is where exclusion lives too (`r.offset != already_taken`), which is why the caller
/// no longer builds a parallel `Vec` of its own.
///
/// Forced when exactly one card qualifies; `Ok(None)` when none does (the effect skips the pick).
pub fn pick_one_revealed_where(
    ctx: &Ctx,
    revealed: &[RevealedCard],
    accept: impl Fn(&RevealedCard) -> bool,
    prompt: &PromptRef,
) -> Result<Option<DeckOffset>, NeedDecision> {
    let eligible: Vec<RevealPosition> = revealed
        .iter()
        .enumerate()
        .filter(|(_, r)| accept(r))
        .map(|(i, _)| RevealPosition(i))
        .collect();
    if eligible.is_empty() {
        return Ok(None);
    }
    let candidates: Vec<&RevealedCard> =
        eligible.iter().filter_map(|i| revealed.get(i.0)).collect();
    let chosen = ctx.pick_from_revealed_prompt(revealed, &eligible, prompt)?;
    Ok(chosen
        .first()
        .and_then(|&i| candidates.get(i))
        .map(|r| r.offset))
}

/// [`pick_one_revealed_where`] with the shared "add 1 to your hand" wording — for the cards whose
/// pick needs no more explanation than that.
pub fn pick_one_revealed(
    ctx: &Ctx,
    revealed: &[RevealedCard],
    accept: impl Fn(&RevealedCard) -> bool,
) -> Result<Option<DeckOffset>, NeedDecision> {
    pick_one_revealed_where(ctx, revealed, accept, &ADD_TO_HAND_PROMPT)
}

/// Shared body for "Trash the top `n` cards of your deck. Then, return 1 [filter] Digimon card
/// from your trash to your hand." (ST10-13 Junomon `[When Digivolving]`, ST10-15 Darkness Wave
/// `[Main]`). Two steps: the mill is step 1, the return picks from the trash it produced. Q749
/// (ST10-15): a card this effect just trashed IS a legal return target — because it is really in
/// the trash by then, not because the mill was predicted. The return is mandatory when any
/// candidate matches (forced when exactly one). `accept` is the per-card filter on a candidate's
/// `CardDef`.
pub fn trash_top_then_return_from_trash(
    ctx: &Ctx,
    n: u8,
    accept: fn(LiveCard<'_>) -> bool,
) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n,
        }],
        move |ctx, _| return_one_digimon_from_trash(ctx, accept),
    ))
}

/// Resolve the return step against the current trash, after its caller's preceding operations.
pub fn return_one_digimon_from_trash(ctx: &Ctx, accept: fn(LiveCard<'_>) -> bool) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(&accept))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let chosen = ctx.pick_from_cards_prompt(opts, 1, 1, &RETURN_FROM_TRASH_PROMPT)?;
    let Some((idx, _)) = chosen.first().and_then(|&j| cands.get(j)) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![*idx],
    }]))
}

/// A0a (ST12): the recurring "[Huckmon] in its name OR [Royal Knight] in its traits" predicate —
/// the Jesmon-deck synergy filter. Name uses the §A7 alias-aware view; trait uses the rule-trait
/// view. Shared by ST12-04/06/12/13/14's reveal/board/grant predicates.
pub fn huckmon_or_rk(
    c: &impl CardTraits,
    huckmon: &'static crate::NameRef,
    royal_knight: &'static crate::TraitRef,
) -> bool {
    huckmon.matches(c) || royal_knight.matches(c)
}

/// The `Scope`-predicate form of the two shared ST12 filters above.
///
/// A `Scope` recipient predicate is a `fn(&LiveCard<'_>) -> bool` — a HIGHER-RANKED function
/// pointer, which a generic `fn(&impl CardFacts)` cannot be coerced to (coercing it would pin the
/// carrier's lifetime, and the fold hands the predicate a fresh one on every read). So the
/// carrier-agnostic body stays where every other caller reads it, and the board grant reaches it
/// through a concrete adapter rather than through a copy of the rule.
pub fn huckmon_or_rk_recipient(
    d: &FieldCard<'_>,
    huckmon: &'static crate::NameRef,
    royal_knight: &'static crate::TraitRef,
) -> bool {
    huckmon_or_rk(d, huckmon, royal_knight)
}

/// The `Scope`-recipient adapter for [`sistermon_digimon`] — see [`huckmon_or_rk_recipient`].
pub fn sistermon_digimon_recipient(d: &FieldCard<'_>, sistermon: &'static crate::NameRef) -> bool {
    d.is_digimon() && sistermon.matches(d)
}

/// A0d (ST12): "[Huckmon] OR [Sistermon] in its name OR [Royal Knight] in its traits" — the
/// three-way reveal/waiver predicate (ST12-15 From Master to Disciple, ST12-16 Quake! Blast!).
pub fn huckmon_sistermon_or_rk(
    c: &impl CardTraits,
    huckmon: &'static crate::NameRef,
    sistermon: &'static crate::NameRef,
    royal_knight: &'static crate::TraitRef,
) -> bool {
    huckmon.matches(c) || sistermon.matches(c) || royal_knight.matches(c)
}

/// A0c (ST12-08/10): "a Digimon card with [Sistermon] in its name" — the play-from-zone filter
/// for SaviorHuckmon / Jesmon's "play 1 [Sistermon] Digimon for free".
pub fn sistermon_digimon(def: &impl CardFacts, sistermon: &'static crate::NameRef) -> bool {
    def.is_digimon_card() && sistermon.matches(def)
}

/// A0a (ST12): whether `controller` has a battle-area Digimon (§4-3-1 incl. egg) whose top card
/// passes `accept` — "while you have a Digimon with [X] in play". Used by ST12-12 Sistermon Blanc's
/// conditional ＜Decoy＞ grant, ST12-14 Aus Generics, and ST12-16's colour-requirement waiver.
pub fn controls_field_digimon<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
    accept: impl Fn(&FieldCard<'_>) -> bool,
) -> bool {
    let registry = registry.read_registry();

    // The predicate is handed the LIVE view, so "a Digimon with [X] in play" answers
    // from the board (a recoloured/renamed/treated top counts as what it now is). A shared
    // generic `fn(&impl CardFacts)` rule is passed as `|d| shared_rule(d)` — a generic fn item
    // pins its inner lifetime and does not coerce (higher-ranked limit, re-verified
    // for the `impl Fn` position).
    game.battle(controller).any(|inst| {
        game.live_top(registry, inst.iid())
            .is_some_and(|d| d.is_digimon() && accept(&d))
    })
}

/// A0a (ST15-15): whether `controller` has ANY battle-area card (Digimon OR Tamer — Tamers sit in
/// the battle area too) whose top card passes `accept`. Unlike [`controls_field_digimon`] this does
/// NOT require the card to be a field Digimon, so it can ask "while you have a Tamer with [Tai
/// Kamiya] in its name in play". Used by ST15-15's colour-requirement waiver.
pub fn controls_field_card<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
    accept: impl Fn(&FieldCard<'_>) -> bool,
) -> bool {
    let registry = registry.read_registry();

    // Live view — see `controls_field_digimon` for the predicate-shape rules.
    game.battle(controller).any(|inst| {
        game.live_top(registry, inst.iid())
            .is_some_and(|d| accept(&d))
    })
}

/// The top card of battle-area instance `iid` as the rules read it NOW (`None` if not on the
/// board / unknown) — : a [`LiveCard`], not the printed def, so a card file can only ASK
/// questions of a field card (`name_is` / `has_color` / `dp()` / `is_digimon()` /
/// `is_level_at_least(n)` / `has_keyword(kw)` …, or an explicit `printed_*` read where the text
/// genuinely wants the print). Reading a printed FIELD off it does not compile — which is the
/// door EX2-009's "is my Tamer red" bug walked through.
pub fn top_card_def<'g, B: ScopedBoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> Option<FieldCard<'g>> {
    let registry = registry.read_registry();

    game.live_top(registry, iid)
}

/// [`top_card_def`] widened to the BREEDING area (battle OR breeding top): the read for scans
/// that deliberately walk battle ∪ breeding, or the breeding area itself. Only the persistent
/// effects allowed in the recipient's zone contribute to its budgeted [`FieldCard`] answers.
pub fn field_top_card_def<'g, B: ScopedBoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> Option<FieldCard<'g>> {
    let registry = registry.read_registry();

    game.live_field_top(registry, iid)
}

/// §2-3-1-2 "\[name\] is in its digivolution cards": whether a card NAMED `name` (printed name ∪
/// `also_named`, exact match — see [`crate::name_is`]) sits strictly BELOW the active top of
/// battle-area instance `iid`. This is a NAME reference, never a trait one — the recurring X
/// Antibody idiom "if \[Foo\] or \[X Antibody\] is in this Digimon's digivolution cards" (Q1827/
/// Q1829/Q4320 …) is asking about a card's NAME, so callers must NOT also OR in
/// `base_traits(..).any(|t| t == "X抗体")`; a card whose TRAIT is X Antibody but whose
/// NAME is not does not satisfy this, and vice versa (BT9-109, a card literally named "X Antibody"
/// with no such trait, DOES satisfy it).
///
/// Reads the digivolution cards' PRINTED [`CardDef`]s (via the registry), not any live/effective
/// name — and that is deliberate, not a shortcut: [`crate::BuffKind::OverrideCardInfo`]'s name half
/// lives on [`crate::Instance::buffs`], a single flat list scoped to the WHOLE instance (read by the
/// private `name_override` / `name_matches_is` pair in `state.rs`), and every reader of it resolves
/// against the instance's CURRENT TOP card — there is no per-stack-position storage, so no mechanism
/// exists (today) to rename a card buried under the active top. The "field name reads must go
/// through the effective/live projection" rule (see `crates/engine-core/AGENTS.md`) is about the TOP of a
/// stack, which can change identity via digivolving/override; a buried digivolution card has no such
/// live identity to override, so its printed `CardDef` name is the correct — and only possible —
/// read.
pub fn name_in_under_cards(ctx: &Ctx, iid: Iid, name: &crate::NameRef) -> bool {
    // The `stack.len-1` top guard is now the window's own index
    // domain — there is no index that reaches the top through `under_cards`.
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| name.matches(&d))
    })
}

/// The one field lookup both under-card helpers use — battle area first, then breeding, so
/// "which digivolution cards does `host` have" has the same answer for the check and the pick.
/// A sole surviving member needs no choice; multiple members remain the player's choice.
pub fn pick_one_surviving_member(
    ctx: &Ctx,
    members: Vec<Iid>,
    prompt: &'static PromptRef,
) -> Result<Option<Iid>, NeedDecision> {
    let members: Vec<_> = members
        .into_iter()
        .filter(|iid| ctx.game.instance(iid).is_some())
        .collect();
    match members.as_slice() {
        [only] => Ok(Some(only.clone())),
        _ => Ok(ctx
            .pick_from_iids_prompt(members, 1, 1, prompt)?
            .first()
            .cloned()),
    }
}

/// The controller's members of a play batch, or their one digivolution subject.
pub fn your_played_or_digivolved(ctx: &Ctx) -> Vec<Iid> {
    match ctx.event.clone() {
        Event::CardsPlayed { .. } => ctx
            .event
            .digimon_plays()
            .filter(|play| play.player == ctx.controller)
            .map(|play| play.iid.clone())
            .collect(),
        Event::Digivolved { iid, .. } => crate::find_instance(ctx.game, &iid)
            .filter(|(owner, _)| *owner == ctx.controller)
            .map(|_| iid)
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

fn field_instance<'g>(ctx: &Ctx<'g>, host: Iid) -> Option<InstanceRead<'g>> {
    ctx.game
        .instance(&host)
        .or_else(|| (0..2usize).find_map(|p| ctx.game.breeding(p).find(|inst| inst.iid() == host)))
}

/// Whether any face-up digivolution card of `host` satisfies `accept`.
///
/// The payability pre-check a cost site needs BEFORE its gate, since the pick itself may only be
/// asked after it (an `activation_gate` has to be a run's first question).
pub fn any_under_card(ctx: &Ctx, host: Iid, accept: impl Fn(LiveCard<'_>) -> bool) -> bool {
    field_instance(ctx, host)
        .is_some_and(|inst| inst.under_cards(ctx.registry).any(|(_, d)| accept(d)))
}

/// The digivolution card of `host` the PLAYER chooses among the face-up ones `accept` admits,
/// reported as the real slot index (§15-10: "1 card" is a chosen target; §15-11-1: a target is
/// chosen, then affected. Evidence A−). `None` when nothing qualifies.
///
/// An optional clause's `activation_gate` is asked BEFORE this call, never after.
pub fn pick_under_card(
    ctx: &Ctx,
    host: Iid,
    accept: impl Fn(LiveCard<'_>) -> bool,
    prompt: &PromptRef,
) -> Result<Option<SelectedUnderCard>, NeedDecision> {
    Ok(ctx
        .choose_under_cards_where_prompt(&host, accept, 1, 1, prompt)?
        .first()
        .cloned())
}

/// A1① (ST12-04 Huckmon / ST12-06 BaoHuckmon inherited): "[All Turns] While this Digimon has
/// [Huckmon] in its name or [Royal Knight] in its traits, it gets +1000 DP." The condition reads the carrying instance’s current top card.
pub fn inherited_huckmon_rk_condition(
    pctx: &PersistentCtx,
    huckmon: &'static crate::NameRef,
    royal_knight: &'static crate::TraitRef,
) -> bool {
    pctx.this_card()
        .is_some_and(|d| huckmon_or_rk(&d, huckmon, royal_knight))
}

/// ST14 (Beelzemon line): whether a card has the [Wizard] or [Demon Lord] trait (rule-trait
/// aware). The recurring gate across Yaamon (ST14-01 inherited), Witchmon (ST14-06), and Baalmon
/// (ST14-07).
pub fn wizard_or_demon_lord(
    def: &impl CardTraits,
    wizard: &'static crate::TraitRef,
    demon_lord: &'static crate::TraitRef,
) -> bool {
    wizard.matches(def) || demon_lord.matches(def)
}

/// ST14 (Witchmon ST14-06 / Baalmon ST14-07 inherited): "[Your Turn] While this Digimon has the
/// [Wizard] or [Demon Lord] trait, it gets +2000 DP." The condition reads the carrying instance’s current top-card traits.
pub fn inherited_wizard_dl_condition(
    pctx: &PersistentCtx,
    wizard: &'static crate::TraitRef,
    demon_lord: &'static crate::TraitRef,
) -> bool {
    pctx.this_card()
        .is_some_and(|d| wizard_or_demon_lord(&d, wizard, demon_lord))
}

/// A0b (ST12-13/15): "Reveal the top `n` cards of your deck. Add 1 card for which `accept` is true
/// among them to your hand. **Trash the rest.**" The add is mandatory when any candidate matches
/// (forced when exactly one).
pub fn reveal_add_one_trash_rest(
    ctx: &Ctx,
    n: u8,
    accept: impl Fn(&RevealedCard) -> bool + 'static,
) -> RunResult {
    reveal_add_one_trash_rest_then(ctx, n, accept, |_| Ok(Outcome::Nothing))
}

/// Route the revealed batch before running the following processing.
pub fn reveal_add_one_trash_rest_then(
    ctx: &Ctx,
    n: u8,
    accept: impl Fn(&RevealedCard) -> bool + 'static,
    after: impl FnOnce(&Ctx) -> RunResult + 'static,
) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        n,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, accept)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::then_sequence(
                vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::Trash,
                }],
                move |ctx, _| after(ctx),
            ))
        },
    ))
}

/// A0c (generic, ST15-08): "You may play 1 card for which `accept` is true from `zones` (your hand
/// and/or trash) without paying its memory cost." Builds the candidate list across the given zones
/// (in order), lets the player pick ≤1 (optional "you may"), and plays it `free` BY ITS OWN CARD
/// TYPE (`Op::PlayCardFromZone` — a Digimon enters the battle area, a Tamer enters as a Tamer
/// instance). Only [`Zone::Hand`] / [`Zone::Trash`] are scanned; others are ignored. The card-type
/// is entirely up to `accept`, so this covers "play 1 [Agumon] OR 1 Tamer with [Tai Kamiya]" (a
/// mixed Digimon/Tamer candidate set).
pub fn play_one_card_from_zones(
    ctx: &Ctx,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
) -> RunResult {
    let cands = play_zone_candidates(ctx, zones, accept);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
    let zones = candidate_zones(&cands);
    // optional "you may" — zoned so the UI tags each candidate hand/trash (same card in both → distinct).
    let pick = ctx.for_play(
        ctx.controller,
        if matches!(cands.first(), Some((Zone::Trash, ..))) {
            CardZone::Trash
        } else {
            CardZone::Hand
        },
        ctx.pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLAY_FROM_ZONE_PROMPT),
    )?;
    play_picked_card(ctx, &cands, &pick)
}

/// As [`play_one_card_from_zones`] but a "you may play" clause gated by an explicit **activate?**
/// yes/no (labeled with `activate`), so the player sees a clear yes/no THEN the card pick — instead
/// of one ambiguous optional pick — which matters when an effect chains several "you may" clauses
/// (decision-UX rule, /197). Once they opt in, the card pick is mandatory (already chosen to
/// play). No candidates → no prompt at all (`Outcome::Nothing`).
pub fn play_one_card_from_zones_gated(
    ctx: &ActivationCtx,
    zones: &[Zone],
    accept: impl Fn(LiveCard<'_>) -> bool,
    activate: &PromptRef,
) -> RunResult {
    Ok(ops_or_nothing(
        pick_free_play_from_zones_gated(ctx, zones, accept, activate)?
            .into_iter()
            .collect(),
    ))
}

/// Select one free-play operation without discarding an arbitrary outcome's continuation.
pub fn pick_free_play_from_zones_gated(
    ctx: &ActivationCtx,
    zones: &[Zone],
    accept: impl Fn(LiveCard<'_>) -> bool,
    activate: &PromptRef,
) -> Result<Option<Op>, NeedDecision> {
    let cands = play_zone_candidates(ctx, zones, accept);
    if cands.is_empty() {
        return Ok(None);
    }
    ctx.activate_selection(activate, |selection| {
        pick_free_play_candidates(selection, &cands, 1)
    })
    .map(Option::flatten)
}

/// The hand+trash candidate set for a "play 1 card for which `accept` is true" clause, as
/// `(zone, index-in-zone, card)` triples in `zones` order. Only [`Zone::Hand`]/[`Zone::Trash`] are
/// scanned; others are ignored. Shared by [`play_one_card_from_zones`] and its gated variant.
fn play_zone_candidates(
    ctx: &Ctx,
    zones: &[Zone],
    accept: impl Fn(LiveCard<'_>) -> bool,
) -> Vec<(Zone, usize, CardId)> {
    let p = ctx.controller;
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for &zone in zones {
        let cards = match zone {
            Zone::Hand => &ctx.game.own_hand(),
            Zone::Trash => &ctx.game.trash(p),
            _ => continue,
        };
        for (i, c) in cards.iter().enumerate() {
            if ctx.registry.get(c).is_some_and(&accept) {
                cands.push((zone, i, c.clone()));
            }
        }
    }
    cands
}

/// The per-option source zone (parallel to the candidate list), mapped from the board [`Zone`] to
/// the decision-facing [`CardZone`] so the UI can tag each candidate "hand"/"trash". Only Hand/Trash
/// reach here (the candidate scan ignores other zones); anything else degrades to `Hand`.
///
/// Returns **empty** when every candidate shares one zone (the common single-zone case, e.g. a
/// hand-only pick): the tag only disambiguates a pick that actually SPANS zones, so a single-zone
/// pick stays untagged (`ChooseCards.zones` empty ⇒ the FE shows no zone badge, as before).
fn candidate_zones(cands: &[(Zone, usize, CardId)]) -> Vec<CardZone> {
    if cands.windows(2).all(|w| w[0].0 == w[1].0) {
        return Vec::new(); // 0/1 candidate, or all from the same zone — nothing to disambiguate
    }
    cands
        .iter()
        .map(|(z, _, _)| match z {
            Zone::Trash => CardZone::Trash,
            _ => CardZone::Hand,
        })
        .collect()
}

/// Turn a `pick_from_cards` result over the [`play_zone_candidates`] list into the free-play op
/// (`Op::PlayCardFromZone` by the card's own type). Empty pick → `Outcome::Nothing`.
fn play_picked_card(ctx: &Ctx, cands: &[(Zone, usize, CardId)], pick: &[usize]) -> RunResult {
    Ok(ops_or_nothing(
        picked_free_play_op(ctx, cands, pick).into_iter().collect(),
    ))
}

fn picked_free_play_op(ctx: &Ctx, cands: &[(Zone, usize, CardId)], pick: &[usize]) -> Option<Op> {
    let (zone, index, _) = pick.first().and_then(|&j| cands.get(j))?;
    Some(Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: ctx.controller,
        zone: *zone,
        index: *index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    })
}

/// M9c (BT10-089 Akari / BT10-090 Zenjiro): "You may play 1 `accept` Digimon **from your
/// hand or from under one of your Tamers** without paying its memory cost." ONE optional clause over
/// TWO sources: a labeled yes/no gate (offered iff at least one candidate exists across both zones),
/// then a single mandatory labeled pick over the combined list. A hand pick free-plays via
/// `Op::PlayCardFromZone { free: true }`; an under-Tamer pick free-plays via
/// `Op::PlayUnderTamerCardAsDigimon`. Under-Tamer scan mirrors [`free_option_candidates`] (face-up
/// Tamer top, cards strictly below it). (Q2021/Q2022: NOT from a Tamer-digivolved Digimon's
/// digivolution cards — those sit under a *Digimon*, not under a Tamer, so the scan never sees them.)
pub fn gated_free_play_from_hand_or_under_tamer(
    ctx: &ActivationCtx,
    accept: impl Fn(LiveCard<'_>) -> bool,
    gate: &PromptRef,
    pick: &PromptRef,
) -> RunResult {
    let ok = |card: &str| ctx.registry.get(card).is_some_and(&accept);
    let mut cands: Vec<SelectionSource> = Vec::new();
    for (i, card) in ctx.game.own_hand().iter().enumerate() {
        if ok(card) {
            cands.push(SelectionSource::Hand(i));
        }
    }
    // `battle(controller)` hands out `InstanceRead`s, and the
    // under-card walk carries its own index, so the hand-written `stack_idx + 1 < len` guard
    // (the thing that had to be right at every one of these sites) is gone.
    for inst in ctx.game.battle(ctx.controller) {
        let tamer_top =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !tamer_top {
            continue;
        }
        for (stack_idx, def) in inst.under_cards(ctx.registry) {
            if accept(def) {
                cands.push(SelectionSource::Under {
                    host: inst.iid(),
                    position: stack_idx,
                });
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(gate, |ctx| {
        let Some(source) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.choose_card_sources_prompt(&cands, (1, 1), pick),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match source {
            SelectedSource::Hand(index) => Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            SelectedSource::Under(card) => Op::PlayUnderTamerCardAsDigimon { card },
            SelectedSource::Trash(_) | SelectedSource::Link { .. } => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// M2 (BT10-009/013/024/111): the shared ＜Material Save N＞ (§16-21) effect body —
/// authored as the card's `When::WouldBeDeletedSelf` `run`. "When this Digimon would be deleted, you
/// may place N of its digivolution cards that match one of this card's own DigiXros material specs
/// under 1 of your Tamers." (The deletion then proceeds, trashing whatever remains.) Reads the
/// dying card's printed `digixros` slot specs, filters the dying instance's own UNDER-cards to those
/// matching ANY spec, gates the whole processing (§16-21 "optional, but if processed, place the
/// specified number whenever possible"), locks the pick to min(N, matching), then a Tamer, and
/// emits a single
/// [`Op::SaveDigivolutionCardsUnderTamer`] (atomic move). Returns `Outcome::Nothing` (the window is
/// non-preventing — the engine continues the deletion regardless). No-op (returns `Nothing`) when
/// the card has no DigiXros specs, no matching under-cards, or no Tamer in play.
///
/// `n` is the ＜Material Save＞ cap; the caller passes the [`crate::Property::MaterialSave`] value.
/// `gate` labels the §16-21 activation question and `prompt` the "which cards to save" pick. Both
/// come from the card because the window opens while THIS Digimon is leaving: a shared sentence
/// could not name the keyword the player is reading off this card, and a gate that says neither
/// which keyword nor when it fires is a blind yes/no at the worst moment to ask one.
pub fn material_save(
    ctx: &ActivationCtx,
    n: u8,
    gate: &PromptRef,
    prompt: &PromptRef,
) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The dying card's printed DigiXros material specs (read from its current top — the card with
    // the ＜Material Save＞ icon). If it's not a DigiXros card there is nothing to match.
    let Some(card) =
        top_card_def(ctx.game, ctx.registry, &self_iid).filter(|card| card.has_digixros())
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx.game.instance(&self_iid) else {
        return Ok(Outcome::Nothing);
    };
    // The "skip the active top" branch is not written here any more —
    // `under_cards` cannot yield it.
    let matching: Vec<(usize, CardId)> = host
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _, material)| card.accepts_xros_material(material))
        .map(|(i, id, _)| (i, id.to_string()))
        .collect();
    if matching.is_empty() || n == 0 {
        return Ok(Outcome::Nothing);
    }
    // The controller's battle-area Tamers (the destination — "under 1 of your Tamers").
    let tamers: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if tamers.is_empty() {
        return Ok(Outcome::Nothing); // no Tamer to save under
    }
    let cap = (n as usize).min(matching.len()) as u8;
    let locations: Vec<_> = matching
        .iter()
        .map(|&(position, _)| (self_iid.clone(), position))
        .collect();
    let Some((selected, tamer)) = ctx
        .activate_selection(gate, |selection| {
            selection.for_ordered_placement(
                selection.choose_under_transfer_prompt(
                    &locations,
                    (cap, cap),
                    false,
                    &tamers,
                    prompt,
                    &MATERIAL_SAVE_TAMER_PROMPT,
                ),
                &[CardZone::Battle],
            )
        })?
        .flatten()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::SaveDigivolutionCardsUnderTamer {
            from: self_iid,
            tamer,
            cards: UnderCardSet::Chosen(selected),
            order: PlacementOrder::Selected,
        },
    ]))
}

/// M2: the destination-Tamer pick prompt shared by every ＜Material Save＞ card.
pub(crate) use crate::decision::prompt::catalog::common::UNDER_RETURN_PICK;

pub(crate) use crate::decision::prompt::catalog::common::MATERIAL_SAVE_TAMER_PROMPT;

/// ST17 (01/07): whether `player` controls a battle-area **green Tamer** ("If you have a green
/// Tamer, …"). Tamers sit in the battle area; this checks each instance's top card.
pub fn controls_green_tamer<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player).any(|inst| {
        top_card_def(game, registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Green))
    })
}

/// ST17 (02/03/04/05/06) inherited "[All Turns] While this Digimon is suspended, it gets +1000 DP."
/// The condition reads the carrying instance’s suspended state (§4-13).
pub fn inherited_suspended_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| inst.suspended())
}
/// ST17 (06/07/08/12): the Duration for an effect's "… until the end of their/your opponent's
/// turn", chosen by WHEN it fires. On YOUR turn (`game.turn == controller`) the opponent's turn is
/// next, so it must survive this turn's transition → [`Duration::UntilNextTurn`] (ages to `ThisTurn`
/// at the upcoming turn end, expiring at the end of the opponent's turn). On the OPPONENT's turn
/// (e.g. a ＜Blocker＞ becoming suspended, or an Option's `[Security]`) "their turn" is the CURRENT
/// turn → [`Duration::ThisTurn`]. Reading the live turn here expresses "the opponent's turn"
/// precisely regardless of which turn the trigger fired on (the engine has no single such literal).
pub fn until_their_turn_end(ctx: &Ctx) -> Duration {
    if ctx.game.turn() == ctx.controller {
        Duration::UntilNextTurn
    } else {
        Duration::ThisTurn
    }
}

/// "＜De-Digivolve 1＞ 1 of your opponent's Digimon for each/every X" — a REPEATED processing, not
/// one multi-select: `times` rounds of "choose 1, then process it", each round choosing on the
/// board the previous round left behind. The same Digimon may be chosen again while it is still a
/// legal target (Q3521/Q3522), and the between-rounds state counts (Q2982: a card revealed by the
/// first ＜De-Digivolve＞ can stop the second). §15-10-2-3's "never the same card twice" governs
/// choosing SEVERAL cards at once, which this is not.
///
/// Not for the "to 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for each X" printings — those
/// fix one target for independent one-card peels (Q3134/Q5628) — nor for "＜De-Digivolve N＞ M of your opponent's
/// Digimon", which is one simultaneous M-card choice.
pub fn repeat_de_digivolve_1(ctx: &Ctx, times: usize, prompt: &'static PromptRef) -> RunResult {
    if times == 0 {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, prompt)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let ops = vec![Op::DeDigivolve { iid, max: 1 }];
    if times == 1 {
        return Ok(Outcome::Sequence(ops));
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        repeat_de_digivolve_1(ctx, times - 1, prompt)
    }))
}

/// ST15-08 Greymon `[Security]` predicate: "1 [Agumon] OR 1 Tamer card with [Tai Kamiya] in its
/// name". `[Agumon]` is the exact-name Digimon (§A7 alias-aware), the Tamer is name-CONTAINS.
pub fn agumon_or_tai_tamer(
    def: &impl CardFacts,
    agumon: &'static crate::NameRef,
    tai: &'static crate::NameRef,
) -> bool {
    (def.is_digimon_card() && agumon.matches(def)) || (def.is_tamer_card() && tai.matches(def))
}

/// Whether the battle-area instance `iid` is currently suspended. An instance that is
/// NOT on the field reads as `true`: every caller is a "by suspending this card" cost
/// guard, and an absent card can no longer pay — failing closed skips the effect
/// (§15-7-2 cost unpayable ⇒ no benefit).
pub fn is_suspended<'g, B: BoardRead<'g>>(
    game: B,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> bool {
    game.instance(iid).is_none_or(|inst| inst.suspended())
}

/// M2: the zone-aware [`is_suspended`] — checks the BATTLE **or** BREEDING instance
/// (＜Training＞'s "by suspending this Digimon" cost is also payable while raising in the breeding
/// area). Same fail-closed contract: an absent card reads as suspended (§15-7-2 cost unpayable).
pub fn is_field_suspended(game: Board<'_>, iid: Iid) -> bool {
    match crate::find_field_instance(game, iid) {
        Some((p, crate::FieldZone::Battle, ix)) => {
            game.battle(p).nth(ix).is_none_or(|i| i.suspended())
        }
        Some((p, crate::FieldZone::Breeding, ix)) => {
            game.breeding(p).nth(ix).is_none_or(|i| i.suspended())
        }
        None => true,
    }
}

/// M2 ＜Training＞ §15-8-4 legality gate: the ability may be declared only while SELF is an
/// UNSUSPENDED field Digimon not prohibited from suspending (the "by suspending this Digimon" §15-7-2
/// cost must be payable). Wired as the `Effect::condition` of every ＜Training＞ box so `legal_actions`
/// never offers an unpayable activation. Reads self via `find_field_instance` (battle OR breeding).
pub fn training_condition(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    !is_field_suspended(ctx.game, me.clone()) && !ctx.restricted(&me, Restriction::Suspend)
}

/// The ＜Training＞ activation gate. "By suspending" is the §15-7 cost, so declaring the `[Main]`
/// must ask before it suspends — §15-4-3 pre-answers it for the pending-choice selector.
use crate::decision::prompt::catalog::common::TRAINING_GATE;

/// M2 ＜Training＞: "(In the main phase, by suspending this Digimon, place your deck's top
/// card face down as this Digimon's bottom digivolution card. This effect can also activate in the
/// breeding area.)" Wire it on every ＜Training＞ card as a `When::Main` / `ActiveAt::Top` effect with
/// `condition: Some(training_condition)`, and set `main_in_breeding: true` on the [`CardDef`] so the
/// breeding-area activation is legal (§3-4-7 opt-in). §15-8-4-4-1: activation-type, so the pre-check
/// is a legality rule.
pub const TRAINING_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: Some(EffectCondition::AtActivation(training_condition)),
    stages: &EffectStage::By(CostClause {
        clause: CostClauseId::Training,
        offer: CostOffer::Optional(&TRAINING_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(host) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlaceFacedownAsDigivolution {
                player: ctx.controller,
                host,
                source: FacedownSource::DeckTop,
            }]))
        }),
    }),
};

/// Which end of the play-cost order a card's "the highest / lowest play cost" names — see
/// [`extreme_play_cost_iids`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extreme {
    Highest,
    Lowest,
}

/// ADR-0012 operation 3: the members of `candidates` tied at the HIGHEST (or LOWEST) play cost —
/// the whole "delete all of your opponent's Digimon with the highest play cost" family, computed
/// once, in one place.
///
/// Two rules ride on it, and both are easier to get wrong by hand than to get right here:
///
/// * **The yardstick is the CURRENT play cost** ([`crate::PlayCostQuestion::Extreme`], ruling ㊻ —
///   derived B+/A−, nearest neighbour Q5248: "the highest play cost" is re-judged continuously
///   rather than locked in when the effect activates). NOT the printed cost the total-cost BUDGET
///   family reads (Q1785) — different operation, different answer.
/// * **One yardstick per comparison.** Every candidate is priced by the same accessor, so no
///   candidate can be measured differently from its rivals. BT24-065 was the counter-example: the
///   Digimon it had just ＜De-Digivolve＞d was priced by a PREDICTION of its post-peel print while
///   its rivals were priced live, and the wrong Digimon died.
///
/// * **Only a card that HAS a play cost is in the comparison** (ruling 56, core evidence **Q843**:
///   "Digi-Egg cards don't have play costs, so they can't be played" by an effect naming "a play
///   cost of 4 or less" — absence is not the value 0). Q6025 and Q5796 say the same thing from the
///   two directions this helper serves: with only cost-less Digimon on the board there is no
///   highest play cost Digimon at all ("If your opponent doesn't have a highest play cost
///   Digimon…"), and "choose … with the highest play cost" answers "you can't choose your
///   opponent's Digimon". Q6026: a later arrival that DOES have a cost becomes the highest on its
///   own, un-rivalled by the cost-less ones. The LOWEST direction rides the same rule (grade A−:
///   no Q&A puts the question that way round, so it is Q843's general proposition applied through
///   Q1460's symmetric definition of "the lowest play cost") — letting `None` into `min()` would
///   invent a value the game does not have.
///
/// An empty `candidates` — or one where NO candidate has a play cost — returns empty: the caller's
/// cue that the "delete all with the highest…" clause has nothing to do.
pub fn extreme_play_cost_iids(ctx: &Ctx, candidates: Vec<Iid>, end: Extreme) -> Vec<Iid> {
    let cost = |iid: &Iid| {
        ctx.game
            .play_cost(crate::PlayCostQuestion::Extreme, ctx.registry, iid)
    };
    let values = candidates.iter().map(|iid| cost(&iid.clone()));
    let target = match end {
        Extreme::Highest => CardNumber::highest(values),
        Extreme::Lowest => CardNumber::lowest(values),
    };
    candidates
        .into_iter()
        .filter(|iid| cost(&iid.clone()).equal_to(target))
        .collect()
}

/// §4-3-2: how many **digivolution cards** the instance `self_iid` currently has —
/// every card in its stack BELOW the top (the top is the active Digimon itself).
/// `0` if the instance can't be found or its stack is empty (B1 zero-panic).
///
/// Used by "while this Digimon has N or more digivolution cards" /
/// "for every 2 digivolution cards" persistent effects (read in `Persistent::apply`).
pub fn digivolution_card_count<'g, B: BoardRead<'g>>(
    game: B,
    self_iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> usize {
    // §4-3-2: every card under the top is a digivolution card, face-down ones included (§4-7-9
    // hides their information, not their count or position).
    game.instance(self_iid)
        .map_or(0, |inst| inst.digivolution_len())
}

#[cfg(test)]
mod digivolution_count_tests {
    use super::*;

    // §4-3-2 counts a face-down digivolution card like any other; there is no second count.
    #[test]
    fn the_rule_count_includes_the_face_down_cards() {
        let mut g = Game::new();
        g.players[0].battle.push(
            Instance::new(1, vec!["T-CNT".into(), "T-CNT".into()])
                .with_facedown_digivolution(vec!["T-CNT".into(), "T-CNT".into()]),
        );
        g.players[0].battle.push(
            Instance::new(2, vec!["T-CNT".into()]).with_facedown_digivolution(vec!["T-CNT".into()]),
        );
        assert_eq!(digivolution_card_count(&g, 1), 3);
        assert_eq!(digivolution_card_count(&g, 2), 1);
        assert_eq!(digivolution_card_count(&g, 99), 0);
    }
}

/// (EX6-006 Gate of Deadly Sins / EX6-073 Ogudomon): count the DISTINCT NAMES among the
/// digivolution cards of instance `self_iid` that satisfy `keep` — the "N cards with different names"
/// gate the [Seven Great Demon Lords] return-cost / cost-cut reads. Name distinctness follows §2-3-1-4:
/// the trailing " ACE" is NOT part of the name (Q3824 — [Beelzemon] and [Beelzemon ACE] are the SAME
/// name), while an X-Antibody in the name IS part of it (Q3695 — [Leviamon] and [Leviamon (X Antibody)]
/// are DISTINCT). Face-down digivolution cards (§4-7-9, identity hidden) are excluded — a "with
/// different names" gate can't read a face-down card's name. `0` for an unknown instance. Scans BOTH
/// the battle area AND the breeding area, since EX6-006 Gate of Deadly Sins is a breeding-area host
/// that reads its own digivolution cards.
pub fn distinct_named_dv_count<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    self_iid: Iid,
    keep: fn(LiveCard<'_>) -> bool,
) -> usize {
    let registry = registry.read_registry();

    // Battle ∪ breeding through the board handle, so no `&Player` and
    // no raw stack is named here at all.
    for p in 0..2usize {
        for inst in game.battle(p).chain(game.breeding(p)) {
            if inst.iid() != self_iid {
                continue;
            }
            let mut names: Vec<crate::NameIdentity<'static>> = Vec::new();
            for (_, def) in inst.under_cards(registry) {
                if !keep(def) {
                    continue;
                }
                // §2-3-1-4 plus 完全同一名称: dedup by name IDENTITY, not by string.
                let key = def.name_identity();
                if !names.contains(&key) {
                    names.push(key);
                }
            }
            return names.len();
        }
    }
    0
}

/// N3 (BT22-038/060/061): how many FACE-DOWN §4-3-2 digivolution cards the instance
/// `self_iid` currently has — drives the "for each of its face-down digivolution cards" cost
/// reduction (038/061) and +DP (060). `0` for an unknown / non-battle instance (B1 zero-panic).
pub fn facedown_digivolution_count<'g, B: BoardRead<'g>>(
    game: B,
    self_iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> usize {
    game.instance(self_iid)
        .map_or(0, |inst| inst.face_down_under_count())
}

use crate::decision::prompt::catalog::common::EGG_DIGIVOLVE_HAND_GATE;
use crate::decision::prompt::catalog::common::EGG_DIGIVOLVE_HAND_PICK;

/// (EX9-005/055): how many cards NAMED [Negamon] sit in `controller`'s trash or among
/// their Digimon's FACE-UP digivolution cards. The bare "[Negamon]" icon is a §2-3-1-2 name
/// reference ("effect text using only brackets references cards matching the bracketed name"),
/// distinct from the broader "[Negamon] in its text" form Q4746 defines (`has_negamon_in_text`);
/// Q4744 only settles the arithmetic (1 in trash + 1 in digivolution cards = 2). `0` for an
/// unknown player.
///
/// A FACE-DOWN digivolution card named Negamon does NOT count (see
/// `docs/rulings/zones-and-visibility.md`, grade A−): §4-7-9/10 gives a face-down card under
/// another "no card information (can't be referenced)", so "[Negamon]" cannot be answered for
/// it — the same model as BT10-093. Cards can count face-down slots with
/// `facedown_digivolution_count` (EX9-009 / EX9-017 / BT22-038).
pub fn count_negamon_named<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    controller: Pid,
    negamon: &'static crate::NameRef,
) -> usize {
    let registry = registry.read_registry();

    let named = |c: &CardId| registry.get(c).is_some_and(|d| negamon.matches(&d));
    let in_trash = game.trash(controller).iter().filter(|c| named(c)).count();
    // "your Digimon's digivolution cards" spans BOTH the battle and breeding areas (§4-3-1: a
    // breeding-area Digimon is a Digimon on the field). `under_cards` yields the face-up
    // digivolution cards only — a face-down slot has no name to match, by the rule above.
    let in_dv: usize = game
        .battle(controller)
        .chain(game.breeding(controller))
        .map(|i| {
            i.under_cards(registry)
                .filter(|(_, d)| negamon.matches(d))
                .count()
        })
        .sum();
    in_trash + in_dv
}

/// Own-hand candidates use the same payment and actual preparation as their executor.
/// Keep slot indexes and unknown paths; this does not waive requirements or pay the cost.
pub fn normal_hand_digivolution_candidates(
    ctx: &Ctx,
    host: Iid,
    payment: DigivolvePayment,
    accept: impl Fn(LiveCard<'_>) -> bool,
) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, card)| {
            ctx.registry
                .get(card)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && accept(d))
                && ctx.hand_digivolution_payment_allows(&host, *index, &payment.clone())
        })
        .map(|(index, card)| (index, card.clone()))
        .collect()
}

/// The carrier may digivolve into a matching hand card with this payment reduced by one.
/// Other lawful reductions combine in the same preparation (Q4741); the caller gates its box.
pub fn egg_digivolve_into_hand(
    ctx: &ActivationCtx,
    host: Iid,
    verx: &crate::TraitRef,
    requirements: &crate::EvolutionRef,
) -> RunResult {
    let cands = normal_hand_digivolution_candidates(
        ctx,
        host.clone(),
        Payment::PrintedCost { discount: 1 },
        |d| verx.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EGG_DIGIVOLVE_HAND_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &EGG_DIGIVOLVE_HAND_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: requirements.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub(crate) use crate::decision::prompt::catalog::common::PLACE_ONE_HAND_FACEDOWN;

/// Choose a hand card for a mandatory placement step.
pub fn place_one_hand_facedown_required_step(
    ctx: &Ctx,
    me: Iid,
) -> Result<Option<Op>, NeedDecision> {
    place_one_hand_facedown(ctx, me, false)
}

pub fn place_one_hand_facedown_step(ctx: &Ctx, me: Iid) -> Result<Option<Op>, NeedDecision> {
    place_one_hand_facedown(ctx, me, true)
}

fn place_one_hand_facedown(ctx: &Ctx, me: Iid, optional: bool) -> Result<Option<Op>, NeedDecision> {
    if ctx.game.own_hand().is_empty() {
        return Ok(None);
    }
    let picked = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Hand,
        CardFilter::any(),
        u8::from(!optional),
        1,
        &PLACE_ONE_HAND_FACEDOWN,
    )?;
    let Some(&idx) = picked.first() else {
        return Ok(None);
    };
    Ok(Some(Op::PlaceFacedownAsDigivolution {
        player: ctx.controller,
        host: me,
        source: FacedownSource::Hand { index: idx },
    }))
}

pub(crate) use crate::decision::prompt::catalog::common::PLACE_ONE_TRASH_DIGIMON_FACEDOWN;

/// The DISTINCT printed colours among a battle Digimon's digivolution cards (its stack BELOW the top,
/// in first-seen order). The single reader for "for each colour in its digivolution cards" (+DP:
/// EX1-022/EX8-045/BT18-102) and "the same colour as any of its digivolution cards" (delete: EX9-074).
/// §4-3-2 under-cards contribute their PRINTED colours (a buried card is just a card). Empty for an
/// unknown / non-battle / bare-stack instance (B1 zero-panic). Consolidates four drifted per-card
/// copies (EX1-022 / EX8-045 / BT18-018 / BT18-102) into one.
pub fn colors_under<'g, B: BoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> Vec<Color> {
    let registry = registry.read_registry();

    let mut seen: Vec<Color> = Vec::new();
    if let Some(inst) = game.instance(iid) {
        for (_, d) in inst.under_cards(registry) {
            for col in d.printed_colors() {
                if !seen.contains(col) {
                    seen.push(*col);
                }
            }
        }
    }
    seen
}

/// How many DISTINCT printed colours are among `iid`'s digivolution cards — `colors_under().len()`.
/// "For each colour in its digivolution cards" (BT18-018/102, EX1-022, EX8-045).
pub fn distinct_colors_under<'g, B: BoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> usize {
    let registry = registry.read_registry();

    colors_under(game, registry, iid).len()
}

/// The official term **"2-color"** on a digivolve line: the SOURCE has EXACTLY two distinct
/// colours RIGHT NOW — ruled, not read. BT12-090 **Q2226** answers "No, you can't" to a 3-color
/// Digimon with blue and green meeting "2-color blue and green", and Q2225 confirms an effect-given
/// colour counts toward the pair (Q1728/Q1729 say the same for the count itself). Official text
/// keeps a separate phrase, "2 or more colors" (P-122 Q4235), for the inclusive reading — so a
/// three-colour source (Q1729's state) is REFUSED even when it contains every colour the line
/// names. See `docs/rulings/identity-and-text.md` for the grade A evidence and its caveat:
/// Q2226's carrier is a trigger condition, not a digivolve line; the official term is the same, the
/// carrier is not.
///
/// Stage C (Q10): a plain `ConditionalDigivolveFrom::from_pred`. It used to be a
/// `from_instance_pred` — a second, `PersistentCtx`-shaped channel that existed only because
/// `from_pred` saw the print; once `from_pred` started taking the live card there were two ways to
/// say one thing, so the other one is gone. [`CardFacts::color_count`] is the single colour count.
///
/// The bare count is the whole colour half of BT16-102 Magnamon (X Antibody)'s `[Digivolve] 2-color
/// w/[Magnamon] in name: Cost 5` (the name half is `from_name_contains`); lines that also name a
/// colour go through [`source_has_exactly_two_colours_including`].
pub fn source_has_exactly_two_colours(d: &LiveCard<'_>) -> bool {
    d.color_count() == 2
}

/// [`source_has_exactly_two_colours`] AND one of the two is `color` — "2-color w/<color>".
pub fn source_has_exactly_two_colours_including(d: &LiveCard<'_>, color: Color) -> bool {
    source_has_exactly_two_colours(d) && d.has_color(color)
}

/// The colour half of `[Special Digivolution Condition] [Digivolve] N from Lv.X
/// **2-color w/green**` (EX4-029/031/057/059 Antylamon & Cherubimon, EX4-036/037 BlackRapidmon &
/// BlackMegaGargomon; JP 「緑を含む2色のLv.X」) — the count rule of
/// [`source_has_exactly_two_colours`] (Q2226) with green as the named colour. The six cards' own
/// Q&A (Q3484/Q3485) fix only the LEVEL half, which those cards AND with this.
pub fn source_is_two_colour_with_green(d: &LiveCard<'_>) -> bool {
    source_has_exactly_two_colours_including(d, Color::Green)
}

/// Group heading, quoted from EX9-007's faces (every caller prints the same clause).
use crate::decision::prompt::catalog::common::GROUP_DM_CARD;
use crate::decision::prompt::catalog::common::PLACE_VERX_HOST;

/// M3 (EX9-007/014/023/035/058): "[On Play] Reveal the top 3 cards of your deck. Among them,
/// add 1 card with the [DM] trait to the hand and place 1 card with the `verx` trait face down as the
/// bottom digivolution card of any of your Digimon with the [DM] trait. Return the rest to the bottom
/// of the deck." Q4750: the HAND add is resolved FIRST — the face-down place then picks from the
/// REMAINING revealed cards, so a single card carrying BOTH [DM] and `verx` must be added to hand (it
/// can't be diverted to the face-down pile). Both adds are forced up to their available maximum (≤1);
/// the face-down place is skipped when no eligible card remains or no [DM] Digimon is on the field.
pub fn reveal_add_dm_place_verx(
    ctx: &Ctx,
    verx: &'static crate::TraitRef,
    verx_group: &'static HeadingRef,
    dm: &'static crate::TraitRef,
) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let hand_cards: Vec<_> = reveal.iter().filter(|card| dm.matches(*card)).collect();
            let hosts: Vec<_> = ctx
                .all_digimons(Filter::your_digimon().with_trait(dm))
                .into_iter()
                .filter_map(|iid| ctx.iid_top_card(&iid).map(|card| (iid, card)))
                .collect();
            let place_cards: Vec<_> = reveal
                .iter()
                .filter(|card| !hosts.is_empty() && verx.matches(*card))
                .collect();
            if hand_cards.is_empty() && place_cards.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let place_start = hand_cards.len();
            let host_start = place_start + place_cards.len();
            let groups = vec![
                PromptGroup {
                    label: GroupLabel::Text(GROUP_DM_CARD.clone()),
                    eligible: (0..place_start).collect(),
                    min: u8::from(!hand_cards.is_empty()),
                    max: 1,
                },
                PromptGroup {
                    label: GroupLabel::Text(verx_group.clone()),
                    eligible: (place_start..host_start).collect(),
                    min: 0,
                    max: 1,
                },
                PromptGroup::selection(
                    &PLACE_VERX_HOST,
                    (host_start..host_start + hosts.len()).collect(),
                    (0, 1),
                ),
            ];
            let hand_choices: Vec<_> = if hand_cards.is_empty() {
                vec![None]
            } else {
                (0..hand_cards.len()).map(Some).collect()
            };
            let mut combinations = Vec::new();
            for hand in hand_choices {
                let remaining: Vec<_> = place_cards
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| {
                        hand.and_then(|index| hand_cards.get(index))
                            .is_none_or(|chosen| chosen.offset != card.offset)
                    })
                    .map(|(index, _)| index)
                    .collect();
                if remaining.is_empty() {
                    combinations.push(hand.into_iter().collect());
                } else {
                    for place in remaining {
                        for host in 0..hosts.len() {
                            let mut selected: Vec<_> = hand.into_iter().collect();
                            selected.extend([place_start + place, host_start + host]);
                            combinations.push(selected);
                        }
                    }
                }
            }
            let candidates: Vec<_> = hand_cards.iter().chain(&place_cards).copied().collect();
            let selected = ctx.with_revealed(
                &reveal,
                ctx.pick_revealed_and_hosts_prompt(
                    &candidates,
                    &hosts,
                    groups,
                    combinations,
                    &REVEAL_ROLES_WINDOW,
                ),
            )?;
            let to_hand = selected
                .iter()
                .filter_map(|&index| hand_cards.get(index).map(|card| card.offset))
                .collect();
            let placed = selected.iter().find_map(|&index| {
                index
                    .checked_sub(place_start)
                    .and_then(|index| place_cards.get(index))
                    .map(|card| card.offset)
            });
            let host = selected.iter().find_map(|&index| {
                index
                    .checked_sub(host_start)
                    .and_then(|index| hosts.get(index))
                    .map(|(iid, _)| iid.clone())
            });
            let to_facedown = host.zip(placed).map(|(host, offset)| (host, vec![offset]));
            Ok(Outcome::Sequence(vec![{
                let mut routes = vec![RevealRoute::Hand(to_hand)];
                if let Some((host, offsets)) = to_facedown {
                    routes.push(RevealRoute::Under {
                        host,
                        offsets,
                        face_down: true,
                        tamer_only: false,
                    });
                }
                Op::RouteRevealed {
                    batch,
                    routes,
                    rest: RevealRemainder::DeckBottom,
                }
            }]))
        },
    ))
}

/// "Trash any N digivolution cards under your opponent's Digimon" (EX7-021 / EX7-023 and kin) —
/// one flat pick of exactly `min(n, available)` cards spread freely across every opponent Digimon
/// (Q2394). Choose across the opponents' digivolution cards and trash them together.
pub fn trash_any_n_dv_under_opponent(
    ctx: &Ctx,
    n: usize,
    prompt: &'static PromptRef,
) -> Result<Vec<Op>, NeedDecision> {
    let opp = 1 - ctx.controller;
    let hosts: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
        })
        .map(|inst| inst.iid())
        .collect();
    trash_chosen_under_slots(ctx, &hosts, n, prompt)
}

/// Choose one simultaneous set; unviewable face-down slots remain card backs (§4-7-9).
pub fn trash_chosen_under_slots(
    ctx: &Ctx,
    hosts: &[Iid],
    n: usize,
    prompt: &PromptRef,
) -> Result<Vec<Op>, NeedDecision> {
    let available: usize = hosts
        .iter()
        .filter_map(|host| ctx.game.instance(host))
        .map(|inst| inst.digivolution_len())
        .sum();
    let want = u8::try_from(n.min(available)).unwrap_or(u8::MAX);
    if want == 0 {
        return Ok(Vec::new());
    }
    Ok(Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
        cards: ctx.choose_under_slots_prompt(hosts, want, want, prompt)?,
        count: None,
    })
    .into_ops())
}

pub fn cost_reduce_per_facedown_by_trait(
    ctx: &IncomingDigivolutionCtx,
    source_trait: &crate::TraitRef,
) -> RunResult {
    let Event::WouldDigivolve { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };

    if !ctx.digivolving_digimon_sources().contains(iid) {
        return Ok(Outcome::Nothing);
    }
    let source_has_trait =
        top_card_def(ctx.game, ctx.registry, iid.clone()).is_some_and(|d| source_trait.matches(&d));
    if !source_has_trait {
        return Ok(Outcome::Nothing);
    }
    let reduce = facedown_digivolution_count(ctx.game, iid.clone()) as i32;
    if reduce <= 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(reduce)))
}

/// (BT22-001/004/043/044/054): whether ANY card in `placed` (the ids just placed under a
/// Digimon, read from [`Event::UnderPlaced`]'s `placed`) is a DIGIMON card with one of `traits` in
/// its effective traits — the shared gate for the "when effects place Digimon cards with the
/// [CS]/[Aqua]/[Sea Animal] trait in this Digimon's digivolution cards" self-reactors.
pub fn placed_digimon_has_trait<'registry>(
    placed: &[CardId],
    registry: impl RegistryRead<'registry>,
    traits: &[&crate::TraitRef],
) -> bool {
    let registry = registry.read_registry();

    placed.iter().any(|c| {
        registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && traits.iter().any(|t| t.matches(&d))
        })
    })
}

use crate::decision::prompt::catalog::common::CS_CYCLE_GATE;

/// (BT22 ＜CS-cycle＞, BT22-043/044/054/069): the shared inherited `[Main][OPT]` body — the
/// §15-7 cost "by placing this Digimon's TOP stacked card as its BOTTOM digivolution card"
/// ([`Op::PlaceOwnTopStackAsBottomDigivolution`]) then ＜Draw 1＞. Pair with a per-card `condition`
/// (`cs_cycle_cond_cs` / `cs_cycle_cond_night_claw_light_fang`) so `can_activate_main` offers it only
/// when the carrier has ≥2 stacked cards AND the required self-trait. §15-8-4: each `[Main]` box is
/// its own OPTIONAL declaration, but `activate_main` runs EVERY `[Main]` box of the instance in one
/// action — so this self-costed, board-mutating box gates itself with a yes/no (declining is
/// `Outcome::Nothing`, which never burns the §15-14-1 OPT). Without the gate, activating an
/// unrelated printed `[Main]` on the same stack (e.g. BT22-010 Meramon over BT22-044 Palmon) would
/// force-cycle the top card away.
pub(crate) static CS_CYCLE_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&CS_CYCLE_GATE),
    payment: CostPlan::One(CostPart::CycleTopToBottom {
        host: CostPlacementHost::This,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

/// The ＜CS-cycle＞ §15-7 place cost is payable iff the carrier has ≥2 stacked cards (a top
/// to move + a card beneath to become the new active top).
pub fn cs_cycle_payable(ctx: &Ctx) -> bool {
    ctx.self_iid
        .clone()
        .clone()
        .and_then(|iid| ctx.game.instance(&iid))
        .is_some_and(|inst| inst.stack_len() >= 2)
}

/// The `condition` core for the ＜CS-cycle＞ inherited `[Main]` — payable (`cs_cycle_payable`)
/// AND the carrier's top card has one of `traits` (the "this [CS] / [Night Claw]/[Light Fang] trait
/// Digimon" self-qualifier, read from effective traits so a treated-as grant counts).
fn cs_cycle_cond(ctx: &Ctx, traits: &[&crate::TraitRef]) -> bool {
    let Some(iid) = ctx.self_iid.clone() else {
        return false;
    };
    cs_cycle_payable(ctx)
        && top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| traits.iter().any(|t| t.matches(&d)))
}

/// `condition` for BT22-043/044/054's inherited ＜CS-cycle＞ `[Main]` ("this [CS] trait Digimon").
pub fn cs_cycle_cond_cs(ctx: &Ctx, cs: &'static crate::TraitRef) -> bool {
    cs_cycle_cond(ctx, &[cs])
}

/// `condition` for BT22-069's inherited ＜CS-cycle＞ `[Main]` ("this [Night Claw] or [Light
/// Fang] trait Digimon").
pub fn cs_cycle_cond_night_claw_light_fang(
    ctx: &Ctx,
    night: &'static crate::TraitRef,
    light: &'static crate::TraitRef,
) -> bool {
    cs_cycle_cond(ctx, &[night, light])
}

/// §15-7-4 / Q1920: only source cards that an effect can trash pay a chosen cost.
pub fn trashable_digivolution_card_count(ctx: &Ctx, host: Iid) -> usize {
    ctx.game
        .digivolution_trash_positions(ctx.registry, &host, true)
        .open
        .len()
}

/// Return the exact Digi-Burst cost card after the burst effect resolves (Q1155).
pub fn digiburst_return_self_to_hand(ctx: &Ctx) -> RunResult {
    let Event::TrashedAsDigiBurstCost { owner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: *owner,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// §2-3-1-3: a card with 「グレイモン」 in its name. Paired with
/// board iteration / candidate building where the AND-only [`Filter`] cannot go. Alias-aware via
/// [`crate::name_contains`].
///
/// The English faces add "(other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon])",
/// which the Japanese ones do not: ドルグレモン / デクスドルグレモン / ヴリトラモン simply do not
/// hold 「グレイモン」, so the clause is the English printing restoring a reading its own name
/// spelling broke.
pub fn greymon_named(def: &impl CardFacts, greymon: &'static crate::NameRef) -> bool {
    greymon.matches(def)
}

/// ST13 Legend-Arms: a card with the `[Legend-Arms]` trait (the §A7 rule-trait view).
pub fn legend_arms(def: &impl CardTraits, legend_arms_trait: &'static crate::TraitRef) -> bool {
    legend_arms_trait.matches(def)
}

/// ST13 host predicate: a card that is **black OR has `[Legend-Arms]`** (ST13-02/03 place-under
/// host eligibility). The AND-only [`Filter`] can't express the OR, so this fn pointer is paired
/// with [`Ctx::pick_from_iids`] over a hand-built candidate set.
pub fn black_or_legend_arms(
    def: &impl CardTraits,
    legend_arms_trait: &'static crate::TraitRef,
) -> bool {
    def.printed_colors().contains(&Color::Black) || legend_arms(def, legend_arms_trait)
}

/// ST13 host predicate: a card that is **red OR has `[Legend-Arms]`** (ST13-09/11 place-under
/// host eligibility). Mirror of [`black_or_legend_arms`].
pub fn red_or_legend_arms(
    def: &impl CardTraits,
    legend_arms_trait: &'static crate::TraitRef,
) -> bool {
    def.printed_colors().contains(&Color::Red) || legend_arms(def, legend_arms_trait)
}

/// ST13 reveal/play predicate: "a Digimon card with `[Legend-Arms]` in its traits and a play cost
/// of 7 or less" — the card the Legend-Arms reveal effects (ST13-02/05/09/14) may play for free.
pub fn legend_arms_digimon_le7(
    def: &impl CardTraits,
    legend_arms_trait: &'static crate::TraitRef,
) -> bool {
    def.is_digimon_card() && legend_arms(def, legend_arms_trait) && def.is_play_cost_at_most(7)
}

/// (BT5-072): whether `def` carries a PRINTED `[On Deletion]` effect (`When::OnDeletion`
/// on its OWN effect list, top-box reading). A bare-`&CardDef` predicate — paired with
/// `Ctx::pick_from_cards_prompt` over a trash/hand candidate list. "Printed" = the card's own
/// `def.effects`, ignoring whatever may sit under it on the field (Q1349 reads BT5-072's "with an
/// [On Deletion] effect" as the printed card's own). Use [`has_on_deletion_in_stack`] for the
/// §4-15-2 inherited-inclusive field reading (BT5-031).
pub fn has_on_deletion_top(def: &impl CardFacts) -> bool {
    // Q1349: a card whose ONLY `[On Deletion]` is inherited (`ActiveAt::Inherited`) does NOT
    // qualify — the printed reading is the card's own TOP-box effect.
    def.effects()
        .iter()
        .any(|e| e.when == When::OnDeletion && e.active_at == ActiveAt::Top)
}

/// (BT5-031): whether the FIELD instance `iid` has an `[On Deletion]` effect ANYWHERE in
/// its stack (§4-3-3 / §4-15-2: a Digimon also has its digivolution cards' inherited effects, so an
/// `[On Deletion]` printed on an under-card counts). Scans the top card's printed effects AND each
/// digivolution card's `ActiveAt::Inherited` `When::OnDeletion` boxes — the field-reading mirror of
/// [`has_on_deletion_top`]. A non-field / unknown `iid` reads `false` (no-panic). Use this for "an
/// opponent's Digimon with an [On Deletion] effect"; use [`has_on_deletion_top`] for the printed-card
/// reading (BT5-072).
pub fn has_on_deletion_in_stack<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    // NEW-5: delegate to the ONE canonical positional reader (which also covers GRANTED /
    // installed `[On Deletion]` per Q3208 — a superset of the pre-NEW-5 stack-only scan).
    game.has_on_deletion(registry, &iid)
}

/// An optional placement with no following By-dependent processing.
pub fn place_self_under(
    ctx: &ActivationCtx,
    host_accept: impl Fn(&FieldCard<'_>) -> bool,
) -> Result<Option<Op>, NeedDecision> {
    let Some(source) = ctx.self_iid.clone() else {
        return Ok(None);
    };
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(source.clone())))
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_accept(&d)))
        .collect();
    if hosts.is_empty() {
        return Ok(None); // can't pay the placement cost → the [On Play] does nothing
    }
    ctx.activate_selection(&PLACE_UNDER_GATE_PROMPT, |ctx| {
        let host = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &PLACE_UNDER_HOST_PROMPT)?
            .into_iter()
            .next();
        Ok(host.map(|host| Op::PlaceUnderAsDigivolution { source, host }))
    })
    .map(|selected| selected.unwrap_or(None))
}

/// Choose destinations only after earlier processing of this owned public batch has completed.
/// The existing return operation handles the remaining slots; selected/consumed cards are absent.
pub fn return_owned_revealed_top_or_bottom(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    Ok(Outcome::Sequence(vec![
        return_owned_revealed_top_or_bottom_op(ctx, batch)?,
    ]))
}

/// Single routing op for callers whose independent tail must read after the return.
pub fn return_owned_revealed_top_or_bottom_op(
    ctx: &Ctx,
    batch: RevealBatch,
) -> Result<Op, NeedDecision> {
    use crate::decision::prompt::catalog::common::{
        GROUP_RETURN_REVEALED_BOTTOM, GROUP_RETURN_REVEALED_TOP, RETURN_REVEALED_BOTTOM,
        RETURN_REVEALED_PICK, RETURN_REVEALED_TOP,
    };
    let revealed = ctx.revealed(&batch.clone());
    let offsets: Vec<_> = revealed.iter().map(|card| card.offset).collect();
    let count = offsets.len().min(255) as u8;
    let roles = vec![
        RevealRoleSpec {
            label: RETURN_REVEALED_TOP.clone(),
            groups: vec![RevealGroup::selection(
                &GROUP_RETURN_REVEALED_TOP,
                offsets.clone(),
                (0, count),
            )],
        },
        RevealRoleSpec {
            label: RETURN_REVEALED_BOTTOM.clone(),
            groups: vec![RevealGroup::selection(
                &GROUP_RETURN_REVEALED_BOTTOM,
                offsets,
                (count, count),
            )],
        },
    ];
    // The mandatory second role takes every card not assigned to the optional top role.
    // Each role's click order is already top-first, so no later ordering question is needed.
    let selected = ctx.pick_roles_from_revealed_prompt(&revealed, roles, &RETURN_REVEALED_PICK)?;
    Ok(Op::ReturnRevealedOrdered {
        batch,
        to_top_offsets: selected.first().cloned().unwrap_or_default(),
        to_bottom_offsets: selected.get(1).cloned().unwrap_or_default(),
    })
}

/// Where the cards a reveal did not play go once the play step is over.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RevealRest {
    /// 「残りはデッキの下に戻す」— ordered by the effect controller.
    DeckBottom,
    /// 「残りは手札に加える」
    Hand,
    /// 「残りは破棄する」
    Trash,
}

/// "Reveal the top `n`, play 1 card `accept` allows without paying the cost, route the rest" —
/// as an owned reveal: the batch holds the cards, the chosen card is played straight from it
/// (its slot is consumed only when the play really went through), and only then are the cards
/// still held routed. `mandatory` is 「登場させる」 vs 「登場できる」. `after` runs on the board the
/// routing left — the 「その後」 step of the same box.
pub fn reveal_then_play_one(
    ctx: &Ctx,
    n: u8,
    rest: RevealRest,
    mandatory: bool,
    accept: fn(&RevealedCard) -> bool,
    after: fn(&Ctx) -> RunResult,
) -> RunResult {
    let p = ctx.controller;
    let rest = match rest {
        RevealRest::DeckBottom => RevealRemainder::DeckBottom,
        RevealRest::Hand => RevealRemainder::Hand,
        RevealRest::Trash => RevealRemainder::Trash,
    };
    Ok(Outcome::reveal(p, n, rest, move |ctx, batch| {
        let revealed = ctx.revealed(&batch);
        let prompt = if mandatory {
            &PLAY_FREE_PICK_PROMPT
        } else {
            &PLAY_FREE_GATE_PROMPT
        };
        // No candidate ⇒ no pause (the play is simply skipped, mandatory or not).
        let played = ctx
            .for_play(
                p,
                CardZone::Deck,
                pick_cards_from_revealed_where(
                    ctx,
                    &revealed,
                    accept,
                    u8::from(mandatory),
                    1,
                    prompt,
                ),
            )?
            .first()
            .copied();
        let mut ops = Vec::new();
        if let Some(offset) = played {
            ops.push(Op::PlayRevealedCardWithPayment {
                batch: batch.clone(),
                offset,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                enters_suspended: false,
            });
        }
        ops.push(Op::RouteRevealed {
            batch,
            routes: vec![],
            rest,
        });
        Ok(Outcome::then_sequence(ops, move |ctx, _applied| after(ctx)))
    }))
}

/// The CURRENT level of `self_iid`'s **top** card — the active Digimon's level (today a
/// pass-through of the print via `effective_level`; the hook the level questions share).
/// `None` if the instance / card can't be found (B1 zero-panic) **or the card has no level at
/// all** — §2-9-2 says "no Lv. printed, or Lv.-, is no level", and ruling 57 invariant A forbids
/// reading that as level 0: a level-less Digimon satisfies neither "level N or lower" nor
/// "level N or higher" (**Q2807**), and a value derived from its level cannot be produced at all
/// (**Q3796**). Used by "while this Digimon is level N or higher" persistent effects (read in
/// `Persistent::apply`, which has both `game` and `registry` — e.g. ST4-01 Motimon's inherited
/// level-6 DP buff).
pub fn top_level<'g>(
    game: Board<'g>,
    registry: impl RegistryRead<'g>,
    self_iid: Iid,
) -> CardNumber<u8> {
    let registry = registry.read_registry();

    game.instance(&self_iid)
        .and_then(|inst| top_card_def(game, registry, inst.iid()))
        .map_or(CardNumber::ABSENT, |d| d.effective_level())
}

use crate::decision::prompt::catalog::common::LIBERATOR_PLAY_GATE;

/// "a card with the [LIBERATOR] trait and a play cost of 4 or less" — the LIBERATOR-line
/// `[Security]` play filter shared by ST18-08 Galemon and ST19-08 ShoeShoemon.
pub fn liberator_le4(d: &impl CardTraits, liberator: &'static crate::TraitRef) -> bool {
    liberator.matches(d) && d.is_play_cost_at_most(4)
}

/// ST18-08 / ST19-08 `[Security]`: "You may play 1 card with the [LIBERATOR] trait and a play cost of
/// 4 or less from your hand or trash without paying the cost." (Gated yes/no then the card pick.)
pub fn play_liberator_le4_security(
    ctx: &ActivationCtx,
    liberator: &'static crate::TraitRef,
) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| liberator_le4(&d, liberator),
        &LIBERATOR_PLAY_GATE,
    )
}

use crate::decision::prompt::catalog::common::TRASH_PUPPET_GATE;
use crate::decision::prompt::catalog::common::TRASH_PUPPET_PICK;

/// "By trashing 1 <matching> card in your hand, ＜Draw 2＞." — the shared body behind the ST19
/// [Puppet] pair and ST21-07. The optional §15-7 cost is gated yes/no (decision-UX rule), then
/// the player picks WHICH matching hand card to trash (mandatory once opted in). No matching
/// card in hand ⇒ no offer. `accept` filters the hand by [`CardDef`]; `gate`/`pick` label the
/// two decisions per card.
pub const fn trash_one_in_hand_draw_two(
    accept: fn(&Ctx, LiveCard<'_>) -> bool,
    gate: &'static PromptRef,
    pick: &'static PromptRef,
) -> CostClause {
    CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(gate),
        payment: CostPlan::One(CostPart::TrashHand {
            accept,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: pick,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 2,
            }]))
        }),
    }
}

pub const fn puppet_trash_draw(accept: fn(&Ctx, LiveCard<'_>) -> bool) -> CostClause {
    trash_one_in_hand_draw_two(accept, &TRASH_PUPPET_GATE, &TRASH_PUPPET_PICK)
}

/// ST18 (10 GrandGalemon / 15 Anemoi Embrace) "If this effect suspended your Digimon" gate — the
/// SIDE half: whether `target` (the Digimon the effect is about to suspend) is one of the
/// controller's OWN Digimon that is currently UNSUSPENDED. Must be read BEFORE the suspend op (the
/// post-op board no longer tells "was already suspended" apart from "was just suspended"); the
/// other half — whether the suspend ACTUALLY happened (immunity / `Restriction::Suspend`) — is read
/// from the applied report inside the continuation, never predicted here. Shared so the
/// two cards don't each reach through `ctx.game.battle(..)`.
pub fn effect_suspends_your_digimon(ctx: &Ctx, target: Iid) -> bool {
    crate::find_instance(ctx.game, &target).is_some_and(|(p, _)| p == ctx.controller)
        && ctx.game.instance(&target).is_some_and(|i| !i.suspended())
}

/// ST20 (03/04/09/10/11): the total number of DISTINCT colours among `player`'s battle-area
/// Tamers whose top card passes `accept` ("your Tamers with the [ADVENTURE] trait have 3 or
/// more total colors" — a two-colour Tamer contributes both its colours). Counts each colour
/// once across all matching Tamers; pass `|_| true` for the unfiltered "your Tamers" wording.
pub fn tamer_total_colors<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    player: Pid,
    accept: impl Fn(&FieldCard<'_>) -> bool,
) -> usize {
    tamer_colors(game, registry, player, accept).len()
}

pub fn tamer_colors<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    player: Pid,
    accept: impl Fn(&FieldCard<'_>) -> bool,
) -> Vec<Color> {
    let registry = registry.read_registry();

    const ALL: [Color; 7] = [
        Color::Red,
        Color::Blue,
        Color::Yellow,
        Color::Green,
        Color::Black,
        Color::Purple,
        Color::White,
    ];
    let mut seen = [false; 7]; // one slot per `Color` variant
    for inst in game.battle(player) {
        let Some(def) = top_card_def(game, registry, inst.iid()) else {
            continue;
        };
        if !def.is_tamer() || !accept(&def) {
            continue;
        }
        // CURRENT colours: a recoloured Tamer contributes what it is now.
        for (slot, color) in ALL.iter().enumerate() {
            if def.has_color(*color) {
                seen[slot] = true;
            }
        }
    }
    ALL.into_iter()
        .zip(seen)
        .filter_map(|(color, present)| present.then_some(color))
        .collect()
}

/// The two shared Tamer-colour helpers answer the Tamer's CURRENT colours. They are
/// called from 27 card files, so the current-vs-printed question is pinned once here, at the
/// helper; each revert-to-`printed_colors()` mutation goes red on its own test.
#[cfg(test)]
mod tamer_colour_helper_tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T444-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T444-GT",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T444-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    static GREEN_DIGIMON: CardDef = CardDef {
        number: "T444-GD",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.into()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&RED_TAMER, &GREEN_TAMER, &BLUE_TAMER, &GREEN_DIGIMON])
    }

    /// "If you have a green Tamer": a printed-red Tamer an effect made green IS one; a
    /// printed-green Tamer whose colours an effect overrode to red is NOT (the override
    /// replaces the print, Q2080). A green Digimon never counts — it is not a Tamer.
    #[test]
    fn controls_green_tamer_answers_the_tamers_current_colour() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T444-RT"));
        g.players[0].battle.push(inst(2, "T444-GD"));
        assert!(
            !controls_green_tamer(crate::state::Board::full(&g, 0), &reg, 0),
            "a printed-red Tamer (and a green non-Tamer) is no green Tamer"
        );

        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::ThisTurn,
        ));
        assert!(
            controls_green_tamer(crate::state::Board::full(&g, 0), &reg, 0),
            "the Tamer is green NOW (§2-2 gained colour)"
        );
        assert!(
            !controls_green_tamer(crate::state::Board::full(&g, 0), &reg, 1),
            "the opponent controls no Tamer at all"
        );

        let mut overridden = inst(3, "T444-GT"); // printed GREEN
        overridden.buffs_mut().push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: None,
                colors: vec![Color::Red],
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(overridden);
        assert!(
            !controls_green_tamer(crate::state::Board::full(&g, 0), &reg, 1),
            "a printed-green Tamer overridden to red is not green now"
        );
    }

    /// "your Tamers' total colors": a printed-mono Tamer given a second colour contributes
    /// both; a Tamer whose colours were overridden contributes the override, not the print.
    /// The `accept` filter still applies on top.
    #[test]
    fn tamer_total_colors_counts_the_tamers_current_colours() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T444-BT")); // printed BLUE only
        g.players[0].battle.push(inst(2, "T444-GD")); // a green Digimon: never a Tamer
        assert_eq!(
            tamer_total_colors(crate::state::Board::full(&g, 0), &reg, 0, |_| true),
            1,
            "blue"
        );

        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::ThisTurn,
        ));
        assert_eq!(
            tamer_total_colors(crate::state::Board::full(&g, 0), &reg, 0, |_| true),
            2,
            "blue + the gained green"
        );

        let mut overridden = inst(3, "T444-GT"); // printed GREEN, [ADVENTURE]
        overridden.buffs_mut().push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: None,
                colors: vec![Color::Yellow],
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(overridden);
        assert_eq!(
            tamer_total_colors(crate::state::Board::full(&g, 0), &reg, 0, |_| true),
            3,
            "blue + green (gained) + yellow (override) — green is not counted twice, and the \
             overridden Tamer's printed green adds nothing"
        );
        assert_eq!(
            tamer_total_colors(crate::state::Board::full(&g, 0), &reg, 0, |d| d
                .matches_trait(&crate::TraitRef::test_exact("アドベンチャー"))),
            1,
            "the accept filter keeps only the [ADVENTURE] Tamer, which is yellow now"
        );
        assert_eq!(
            tamer_total_colors(crate::state::Board::full(&g, 0), &reg, 1, |_| true),
            0
        );
    }
}

/// ST20: a card with the `[ADVENTURE]` trait (the §A7 rule-trait view) — the set's recurring
/// predicate (the shared trigger box, ST20-06's hand filter, ST20-09's Tamer filter, …).
pub fn adventure(c: &impl CardTraits, adventure_trait: &'static crate::TraitRef) -> bool {
    adventure_trait.matches(c)
}

/// §16-24: inherited ＜Alliance＞ applies to its host.
pub const INHERITED_ALLIANCE: Persistent = Persistent {
    active_at: ActiveAt::Inherited,
    scope: Scope::This,
    turn: TurnScope::Always,
    apply: PersistentApply::Conditional {
        condition: |_| true,
        grants: &[Modifier::Keyword(Property::Alliance)],
    },
};

/// §11-2-7-2/3, Q6081: the prohibition applies while this card is the top card on your turn.
pub const YOUR_TURN_ATTACK_TARGET_LOCK: Persistent = Persistent {
    active_at: ActiveAt::Top,
    scope: Scope::This,
    turn: TurnScope::YourTurn,
    apply: PersistentApply::Conditional {
        condition: |_| true,
        grants: &[Modifier::Restrict(Restriction::AttackTargetChange)],
    },
};

/// §11-2-7-2/3, Q6081: the inherited prohibition applies during the host's turn.
pub const INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK: Persistent = Persistent {
    active_at: ActiveAt::Inherited,
    scope: Scope::This,
    turn: TurnScope::YourTurn,
    apply: PersistentApply::Conditional {
        condition: |_| true,
        grants: &[Modifier::Restrict(Restriction::AttackTargetChange)],
    },
};

/// The GRANT form of [`INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK`]: "this Digimon's attack
/// target can't change" for a stated span, handed out by a resolving effect — AD1-011's DNA rider
/// ("until the end of the turn") and BT13-029's `[When Attacking]` box ("for the turn", once the
/// 8-cards-in-hand condition has been read). Same restriction, same single engine read; the
/// live-span is the `duration` parameter rather than a different spelling of the lock.
pub const fn attack_target_lock_for(iid: Iid, duration: Duration) -> Op {
    Op::Restrict {
        iid,
        restriction: Restriction::AttackTargetChange,
        duration,
    }
}

// Prompts for the ST20-04/06/09 shared trigger box below.
pub(crate) use crate::decision::prompt::catalog::common::ADVENTURE_ALLIANCE_PICK;

pub(crate) use crate::decision::prompt::catalog::common::ADVENTURE_ATTACKER_PICK;

/// M4 (ST20-04/06/09, printed identically): "[Your Turn] [Once Per Turn] When your other Digimon
/// are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains
/// ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack." Registered as ONE
/// `When::WhenPlayedOrYouDigivolve` effect so both event halves share a single §15-14-1
/// `[Once Per Turn]` key.
///
/// The ADVENTURE condition limits the Alliance grant. Q4699 preserves the independent
/// optional attack after another Digimon without that trait is played or digivolves.
// (EX12-015/029/056): the shared "1 of your other [SW] trait Digimon may gain
// ＜Alliance＞ … and attack" step prompts.
use crate::decision::prompt::catalog::common::SW_ALLIANCE_PICK;

/// (EX12-015 Gokuumon / EX12-029 Sagomon / EX12-056 Cho-Hakkaimon) THE shared "Then, 1
/// of your OTHER [SW] trait Digimon may gain ＜Alliance＞ for the turn and attack." step —
/// labeled yes/no gate, then ONE pick that does BOTH (Q6737/6761/6852: the chosen Digimon can't
/// decline the attack — it "attacks if possible", so the grant lands and `Op::ForceAttack`'s
/// executor re-checks §11-2 legality, fizzling the attack half fail-closed when it became
/// impossible). Callers invoke this continuation after their primary effect has resolved.
pub fn other_sw_alliance_then_attack(
    ctx: &Ctx,
    self_iid: Option<Iid>,
    sw: &'static crate::TraitRef,
) -> RunResult {
    let candidates = ctx.all_digimons(Filter::your_digimon().with_trait(sw).exclude(self_iid));
    if candidates.is_empty() {
        return Ok(Outcome::Nothing); // no other [SW] Digimon → the optional step is silently skipped
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(candidates, 0, 1, &SW_ALLIANCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Alliance,
            duration: Duration::ThisTurn, // "for the turn"
        }],
        move |_, _| {
            Ok(Outcome::Sequence(vec![Op::ForceAttack {
                attacker: target,
                end_of_turn: false,
                suspend: true,
                digimon_only: false,
            }]))
        },
    ))
}

/// (EX12-032 WereGarurumon / EX12-044 Angewomon) "if this Digimon's stack has 2 or more
/// same-level cards" — Q6768/Q6808: 2+ cards with the SAME printed level anywhere among ALL the
/// stacked cards INCLUDING the top (e.g. a level 5 top with a level 5 digivolution card, or two
/// level 5 under-cards). Levelless cards (Options/Tamers in the stack) never pair.
pub fn stack_has_same_level_pair<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    let Some(inst) = game.instance(&iid) else {
        return false;
    };
    // This read INCLUDES the top on purpose (Q6768/Q6808), and it
    // wants the top's PRINTED level — which is exactly what `LiveCard::printed_level` is for.
    let levels: Vec<_> = inst
        .under_cards(registry)
        .map(|(_, d)| d.printed_level())
        .chain(top_card_def(game, registry, iid).map(|d| d.printed_level()))
        .collect();
    levels
        .iter()
        .enumerate()
        .any(|(i, level)| levels[i + 1..].iter().any(|other| level.equal_to(*other)))
}

pub fn adventure_ally_alliance_then_attack(
    ctx: &Ctx,
    adventure_trait: &'static crate::TraitRef,
) -> RunResult {
    // `[Your Turn]`: the box is live only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let subjects: Vec<Iid> = your_played_or_digivolved(ctx)
        .into_iter()
        .filter(|iid| *iid != self_iid)
        .collect();
    if subjects.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Q4699: the trait condition belongs to Alliance, not the independent attack.
    if subjects.into_iter().any(|iid| {
        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| adventure(&d, adventure_trait))
    }) && let Some(target) =
        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &ADVENTURE_ALLIANCE_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::Alliance,
                duration: Duration::ThisTurn,
            }],
            |ctx, _| adventure_optional_attack(ctx),
        ));
    }
    adventure_optional_attack(ctx)
}

fn adventure_optional_attack(ctx: &Ctx) -> RunResult {
    let attackers: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect();
    if attackers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(attackers, 0, 1, &ADVENTURE_ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}

/// ST22 (08/09/11 Plug-In Options): "While you have a Tamer, you can ignore this card's color
/// requirements." — the A6 `color_waiver` predicate, live while the controller has ANY
/// battle-area Tamer (top card `CardType::Tamer`; the wording names no colour/trait, unlike
/// ST16-15/ST20-14). The card is in hand (no field instance), so this reads only the
/// controller's board.
pub fn tamer_color_waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| d.is_tamer())
}

// Prompts for the shared Plug-In `[Main]` self-link below — the clause reads identically on
// ST22-08/09/11, so the gate/pick wording is authored once here.
use crate::decision::prompt::catalog::common::PLUG_IN_LINK_GATE;
use crate::decision::prompt::catalog::common::PLUG_IN_LINK_TARGET;

/// L1-6 (ST22-08/09/11 Plug-In `[Main]`): "You may link this card to 1 of your Digimon without
/// paying the cost." — the shared gated self-link head of the three Plug-In `[Main]` boxes.
/// Candidates are the controller's battle-area Digimon whose CURRENT top satisfies `card`'s own
/// `[Link Condition]` (the single legality source `Reader::link_condition_ok` — "without paying
/// the cost" waives ONLY the cost, never the condition). Decision UX: a labeled yes/no gate
/// first, then the mandatory target pick (no candidate ⇒ both skipped). Returns the chosen
/// target; the CALLER must emit `Op::LinkThisCard { target }` as the FIRST op of its box (the
/// L1-6 marker attaches in op order, and the link must precede the "Then" ops).
///
/// `None` = no candidate / declined. Per the ja wording 「リンクできる。その後、…」 the
/// follow-up "Then, …" clause is a separate sentence (not a 「〜することで」 cost), so the
/// caller's Then-ops run EITHER WAY — declining the link never cancels them.
pub fn main_gated_self_link(
    ctx: &ActivationCtx,
    card: &'static str,
) -> Result<Option<Iid>, NeedDecision> {
    let card_id: CardId = card.to_string();
    let cands: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .map(|i| i.iid())
        .filter(|iid| ctx.link_condition_ok(&card_id, ctx.controller, iid))
        .collect();
    if cands.is_empty() {
        return Ok(None);
    }
    ctx.activate_selection(&PLUG_IN_LINK_GATE, |ctx| {
        Ok(ctx
            .pick_from_iids_prompt(cands, 1, 1, &PLUG_IN_LINK_TARGET)?
            .into_iter()
            .next())
    })
    .map(|selected| selected.unwrap_or(None))
}

/// ST22 (01/04/05/06/07): "Option cards with the [Onmyōjutsu] or [Plug-In] trait" — the A7
/// rule-trait view, oracle `digi_types` spellings (macron ō, hyphen).
pub fn onmyojutsu_or_plug_in(
    d: &impl CardTraits,
    onmyojutsu: &'static crate::TraitRef,
    plug_in: &'static crate::TraitRef,
) -> bool {
    onmyojutsu.matches(d) || plug_in.matches(d)
}

/// N3 (ST22-04/05/06): the "use 1 Option card … from your hand or under your Tamers without
/// paying the cost" candidate scan — Option cards in the controller's HAND or stored UNDER
/// their Tamers (below the Tamer top, ＜Material Save＞-style storage) that match `eligible`
/// AND pass [`Ctx::option_usable_free`] (usable as an Option with the §4-22 colour requirement
/// met or waived — "without paying the cost" waives only the cost).
#[derive(Clone, Copy)]
pub enum FreeOptionSources {
    Hand,
    HandOrUnderSelf,
    HandOrUnderTamer,
}

pub fn free_option_candidates(
    ctx: &Ctx,
    sources: FreeOptionSources,
    eligible: impl Fn(LiveCard<'_>) -> bool,
) -> Vec<(SelectionSource, CardId)> {
    let mut out = Vec::new();
    let ok = |card: &str| {
        ctx.registry.get(card).is_some_and(&eligible)
            && ctx.option_usable_free(ctx.controller, card)
    };
    for (i, card) in ctx.game.own_hand().iter().enumerate() {
        if ok(card) {
            out.push((SelectionSource::Hand(i), card.clone()));
        }
    }
    if matches!(sources, FreeOptionSources::Hand) {
        return out;
    }
    for inst in ctx.game.battle(ctx.controller) {
        let allowed = match sources {
            FreeOptionSources::Hand => false,
            FreeOptionSources::HandOrUnderSelf => ctx.self_iid.as_ref() == Some(&inst.iid()),
            FreeOptionSources::HandOrUnderTamer => {
                top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
            }
        };
        if !allowed {
            continue;
        }
        for (stack_idx, source_id, _def) in inst.under_cards_with_ids(ctx.registry) {
            if ok(source_id) {
                out.push((
                    SelectionSource::Under {
                        host: inst.iid(),
                        position: stack_idx,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    out
}

/// N3 (ST22-04/05/06): the shared "you may use 1 [matching] Option … without paying the cost"
/// step — empty candidates ⇒ silently skipped; otherwise the per-card labeled yes/no `gate`,
/// then the mandatory labeled `pick`, then `Op::UseOptionFree`. Pushing into `ops` (rather
/// than returning an Outcome) lets the caller prepend/append sibling clauses in one box.
pub fn gated_free_option_use(
    ctx: &ActivationCtx,
    sources: FreeOptionSources,
    ops: &mut Vec<Op>,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    gate: &PromptRef,
    pick: &PromptRef,
) -> Result<(), NeedDecision> {
    let cands = free_option_candidates(ctx, sources, eligible);
    if cands.is_empty() {
        return Ok(());
    }
    ctx.activate_selection(gate, |ctx| {
        pick_free_option_use(ctx, ops, cands, pick, false)
    })
    .map(|selected| selected.unwrap_or(()))
}

/// Optional Option use in a continuation; declining skips only this step.
pub fn free_option_use_step(
    ctx: &Ctx,
    sources: FreeOptionSources,
    ops: &mut Vec<Op>,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    pick: &PromptRef,
) -> Result<(), NeedDecision> {
    let cands = free_option_candidates(ctx, sources, eligible);
    if cands.is_empty() {
        return Ok(());
    }
    pick_free_option_use(ctx, ops, cands, pick, true)
}

/// The half both free-use helpers share: the mandatory labeled pick over `cands`, then
/// `Op::UseOptionFree` for whichever source was chosen.
fn pick_free_option_use(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    cands: Vec<(SelectionSource, CardId)>,
    pick: &PromptRef,
    optional: bool,
) -> Result<(), NeedDecision> {
    let sources: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
    let Some(selected) = ctx
        .choose_card_sources_prompt(&sources, (u8::from(!optional), 1), pick)?
        .first()
        .cloned()
    else {
        return Ok(());
    };
    let source = match selected {
        SelectedSource::Hand(index) => OptionUseSource::Hand(index),
        SelectedSource::Under(card) => OptionUseSource::UnderInstance { card },
        SelectedSource::Trash(_) | SelectedSource::Link { .. } => return Ok(()),
    };
    ops.push(Op::UseOptionFree {
        player: ctx.controller,
        source,
        payment: Payment::WithoutPaying,
        used_to_security: false,
        waive_color: false,
    });
    Ok(())
}

/// M9d (BT10-012/015/026 Shoutmon X4B/X5B + DeckerGreymon): the shared "you may place 1
/// `eligible` Digimon **from your hand or from under one of your Tamers** under `host` as its bottom
/// digivolution card" step. ONE optional clause over TWO sources (§4-4-2; not a digivolution): a
/// labeled yes/no gate (offered iff at least one candidate exists across both zones), then a single
/// mandatory labeled pick across the combined candidate list. The chosen source dictates the op —
/// `Op::PlaceHandCardUnderAsDigivolution { bottom: true }` for a hand card,
/// `Op::PlaceUnderTamerStackCardUnderDigimon { bottom: true }` for an under-Tamer card. Returns the
/// placement operations only. Callers must apply them before reading the host or choosing a
/// follow-up; an empty list means the optional step was declined or unavailable. Under-Tamer scan mirrors
/// [`free_option_candidates`] (face-up Tamer top, candidates strictly below it).
pub fn gated_place_under_as_digivolution(
    ctx: &ActivationCtx,
    host: Iid,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    gate: &PromptRef,
    pick: &PromptRef,
) -> Result<Vec<Op>, NeedDecision> {
    let is_target = |card: &str| {
        ctx.registry
            .get(card)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && eligible(d))
    };
    let mut cands = Vec::new();
    for (i, card) in ctx.game.own_hand().iter().enumerate() {
        if is_target(card) {
            cands.push(SelectionSource::Hand(i));
        }
    }
    for inst in ctx.game.battle(ctx.controller) {
        if !top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()) {
            continue;
        }
        for (position, source_id, _card) in inst.under_cards_with_ids(ctx.registry) {
            if is_target(source_id) {
                cands.push(SelectionSource::Under {
                    host: inst.iid(),
                    position,
                });
            }
        }
    }
    if cands.is_empty() {
        return Ok(Vec::new());
    }
    ctx.activate_selection(gate, |ctx| {
        let Some(source) = ctx
            .choose_card_sources_prompt(&cands, (1, 1), pick)?
            .first()
            .cloned()
        else {
            return Ok(Vec::new());
        };
        let op = match source {
            SelectedSource::Hand(hand_index) => Op::PlaceHandCardUnderAsDigivolution {
                host,
                hand_index,
                bottom: true,
            },
            SelectedSource::Under(card) => Op::PlaceUnderTamerStackCardUnderDigimon {
                card,
                dest_host: host,
                bottom: true,
            },
            SelectedSource::Trash(_) | SelectedSource::Link { .. } => return Ok(Vec::new()),
        };
        Ok(vec![op])
    })
    .map(|selected| selected.unwrap_or(Vec::new()))
}

/// The actions authorized by this effect's sentence, independent of its card predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayUsePermission {
    PlayOnly,
    UseOnly,
    PlayOrUse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayUseAction {
    Play,
    Use,
}

impl PlayUsePermission {
    /// §4-6: DUAL cards can be used as Options, but cannot be played to the field.
    pub fn action_for(self, def: LiveCard<'_>) -> Option<PlayUseAction> {
        let action = if def.dual().is_some() || def.printed_card_type() == CardType::Option {
            PlayUseAction::Use
        } else if matches!(def.printed_card_type(), CardType::Digimon | CardType::Tamer) {
            PlayUseAction::Play
        } else {
            return None;
        };
        match (self, action) {
            (Self::PlayOnly, PlayUseAction::Use) | (Self::UseOnly, PlayUseAction::Play) => None,
            _ => Some(action),
        }
    }
}

/// Activate, then choose a hand card for the authorized discounted action.
/// Discounts never waive Option color requirements (§4-22).
pub fn gated_play_or_use_discounted(
    ctx: &ActivationCtx,
    ops: &mut Vec<Op>,
    permission: PlayUsePermission,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    discount: i32,
    gate: &PromptRef,
    pick: &PromptRef,
) -> Result<(), NeedDecision> {
    gated_play_or_use(
        ctx,
        &[Zone::Hand],
        ops,
        permission,
        eligible,
        Some(discount),
        Ask::Activation(ctx, gate),
        pick,
    )
}

/// Optional authorized hand-card action without paying; color requirements still apply.
pub fn play_or_use_free(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    permission: PlayUsePermission,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    pick: &PromptRef,
) -> Result<(), NeedDecision> {
    gated_play_or_use(
        ctx,
        &[Zone::Hand],
        ops,
        permission,
        eligible,
        None,
        Ask::None,
        pick,
    )
}

/// Optional discounted play/use after the effect has already activated.
pub fn play_or_use_discounted_step(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    permission: PlayUsePermission,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    discount: i32,
    pick: &PromptRef,
) -> Result<(), NeedDecision> {
    gated_play_or_use(
        ctx,
        &[Zone::Hand],
        ops,
        permission,
        eligible,
        Some(discount),
        Ask::Secondary,
        pick,
    )
}

/// Whether the optional card choice also needs a separate effect activation.
enum Ask<'a, 'game> {
    None,
    Activation(&'a ActivationCtx<'game>, &'a PromptRef),
    Secondary,
}

/// Choose one authorized free play/use from the printed hand/trash sources.
pub fn gated_free_play_or_use_from_zones(
    ctx: &ActivationCtx,
    zones: &[Zone],
    permission: PlayUsePermission,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    gate: &PromptRef,
    pick: &PromptRef,
) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use(
        ctx,
        zones,
        &mut ops,
        permission,
        eligible,
        None,
        Ask::Activation(ctx, gate),
        pick,
    )?;
    Ok(ops_or_nothing(ops))
}
#[allow(clippy::too_many_arguments)] // Source zones and payment are independent printed constraints.
fn gated_play_or_use(
    ctx: &Ctx,
    zones: &[Zone],
    ops: &mut Vec<Op>,
    permission: PlayUsePermission,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    discount: Option<i32>,
    ask: Ask<'_, '_>,
    pick: &PromptRef,
) -> Result<(), NeedDecision> {
    let cands = play_zone_candidates(ctx, zones, |def| {
        eligible(def) && permission.action_for(def).is_some()
    });
    let cands = cands
        .into_iter()
        .filter(|(_, _, card)| {
            ctx.registry.get(card).is_some_and(|def| {
                permission.action_for(def) != Some(PlayUseAction::Use)
                    || ctx.option_usable_free(ctx.controller, card)
            })
        })
        .collect::<Vec<_>>();
    if cands.is_empty() {
        return Ok(());
    }
    let minimum = u8::from(matches!(ask, Ask::Activation(..)));
    let cards = cands.iter().map(|(_, _, card)| card.clone()).collect();
    let source = if matches!(cands.first(), Some((Zone::Trash, ..))) {
        CardZone::Trash
    } else {
        CardZone::Hand
    };
    let select = |selection: &Ctx<'_>| {
        selection.for_play_where(
            selection.controller,
            source,
            selection.pick_from_cards_zoned_prompt(
                cards,
                candidate_zones(&cands),
                minimum,
                1,
                pick,
            ),
            |def| permission.action_for(def) == Some(PlayUseAction::Play),
        )
    };
    let picked = match ask {
        Ask::Activation(activation, gate) => activation
            .activate_selection(gate, select)?
            .unwrap_or_default(),
        Ask::None | Ask::Secondary => select(ctx)?,
    };
    let Some((zone, index, card)) = picked.first().and_then(|i| cands.get(*i)) else {
        return Ok(());
    };
    let Some(action) = ctx
        .registry
        .get(card)
        .and_then(|def| permission.action_for(def))
    else {
        return Ok(());
    };
    if action == PlayUseAction::Use {
        let source = match zone {
            Zone::Hand => OptionUseSource::Hand(*index),
            Zone::Trash => OptionUseSource::Trash(*index),
            _ => return Ok(()),
        };
        ops.push(Op::UseOptionFree {
            player: ctx.controller,
            source,
            payment: Payment::from_optional_discount(discount),
            used_to_security: false,
            waive_color: false,
        });
    } else {
        ops.push(Op::PlayCardFromZone {
            player: ctx.controller,
            zone: *zone,
            index: *index,
            payment: Payment::from_optional_discount(discount),
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        });
    }
    Ok(())
}
/// ST23: the [Glowing Dawn] rule-trait predicate (§A7 view), shared by most of the set.
pub fn glowing_dawn(def: &impl CardTraits, dawn: &'static crate::TraitRef) -> bool {
    dawn.matches(def)
}

/// ST24: the [DATA SQUAD] rule-trait predicate (§A7 view), shared by the whole set
/// (oracle `digi_types` spelling — all caps, ja「セイバーズ」).
pub fn data_squad(def: &impl CardTraits, data_squad_trait: &'static crate::TraitRef) -> bool {
    data_squad_trait.matches(def)
}

/// ST23: the [BEATBREAK] rule-trait predicate — ＜Use Req.＞ waivers and e-Pulse's filters.
pub fn beatbreak(def: &impl CardTraits, beatbreak_trait: &'static crate::TraitRef) -> bool {
    beatbreak_trait.matches(def)
}

/// Opposing battle-area Digimon and Tamers, regardless of orientation (§1-3-3).
pub fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

// ── ST23-04/08 (Murasamemon / Monarchlizamon): the mirror pair's shared clauses ──
// Oracle-verified word-for-word identical in en AND ja on both cards (only the first half of
// the [On Play][When Digivolving] box differs), so the Then-half and the inherited box are
// authored once here. Prompts the per-card tests assert are `pub`.

pub(crate) use crate::decision::prompt::catalog::common::GLOWING_DAWN_TRASH_GATE;

use crate::decision::prompt::catalog::common::GLOWING_DAWN_PLAY_PICK;

/// ST23-04/08: an independent `first` processing, then "if it's your turn, by trashing the bottom
/// face-down card from under any of your Tamers, you may play or use 1 [Glowing Dawn] trait card
/// from your hand with the cost reduced by 3."
/// * "if it's your turn" reads the LIVE turn — an [On Play] can resolve on the OPPONENT'S turn
///   (played by a [Security] effect), so the gate must never assume own-turn.
/// * The trash cost is offered whenever the cost itself is payable (§15-7-5, ruling 99) — a hand
///   with nothing the discounted play/use could land is no reason to withhold the choice. The card
///   is picked after the cost is paid, out of the hand the payment left.
pub(crate) static GLOWING_DAWN_COST_STAGES: EffectStage<&'static crate::TraitRef> =
    EffectStage::If {
        condition: |ctx, _| {
            if ctx.game.turn() != ctx.controller {
                return false;
            }
            true
        },
        then: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&GLOWING_DAWN_TRASH_GATE),
            payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
            benefit: &EffectStage::Process(|ctx, input| {
                let mut benefit = Vec::new();
                play_or_use_discounted_step(
                    ctx,
                    &mut benefit,
                    PlayUsePermission::PlayOrUse,
                    |d| glowing_dawn(&d, input.captured()),
                    3,
                    &GLOWING_DAWN_PLAY_PICK,
                )?;
                Ok(ops_or_nothing(benefit))
            }),
        }),
    };

/// A continuation whose operations are fixed independently of the preceding result.
/// Candidates, quantities and conditions depending on earlier processing need a fresh Ctx.
pub fn just(ops: Vec<Op>) -> impl FnOnce(&Ctx, &Applied) -> RunResult + 'static {
    move |_ctx, _applied| {
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    }
}

pub(crate) use crate::decision::prompt::catalog::common::GLOWING_DAWN_EOA_GATE;

/// ST23-04/08 inherited: "[End of Attack] [Once Per Turn] By trashing the bottom face-down
/// card from under any of your Tamers, this [Glowing Dawn] trait Digimon unsuspends." — a
/// self-trigger on the attacker's stack (the ST22-04 precedent). "this [Glowing Dawn] trait
/// Digimon" is a trait guard on the HOST: its CURRENT top must carry the trait (`top_card_def`
/// is None for an absent host, so the guard fails closed there too).
/// The same §15-7 trash cost; declined / unpayable / guard fails ⇒ `Outcome::Nothing`, so the
/// [Once Per Turn] is NOT spent. §15-7-5 (ruling 99): the cost is offered whenever it is payable —
/// an already-unsuspended host makes the unsuspend a no-op, not a reason to skip the question.
pub(crate) static GLOWING_DAWN_EOA_STAGES: EffectStage<&'static crate::TraitRef> =
    EffectStage::If {
        condition: |ctx, input| {
            let Some(host) = ctx.self_iid.clone() else {
                return false;
            };
            if !top_card_def(ctx.game, ctx.registry, host)
                .is_some_and(|d| glowing_dawn(&d, input.captured()))
            {
                return false;
            }
            true
        },
        then: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&GLOWING_DAWN_EOA_GATE),
            payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
            benefit: &EffectStage::Process(|ctx, _| {
                let Some(host) = ctx.self_iid.clone() else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: host }]))
            }),
        }),
    };

/// A completed suspension grants material sources only for the current play.
pub fn xros_permission_members(
    ctx: &Ctx,
    single_card: bool,
    traits: &[&crate::TraitRef],
) -> Vec<usize> {
    let Event::WouldBePlayed { members } = &ctx.event else {
        return vec![];
    };
    if single_card && members.len() != 1 {
        return vec![];
    }
    members
        .iter()
        .enumerate()
        .filter_map(|(index, member)| {
            (member.player == ctx.controller
                && ctx.registry.get(&member.card).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && !d.digixros().is_empty()
                        && (traits.is_empty() || traits.iter().any(|t| t.matches(&d)))
                }))
            .then_some(index)
        })
        .collect()
}

/// Tests the whole declaration; an unrestricted trigger fires once if any member matches.
pub fn own_play_matches(
    ctx: &Ctx,
    from: Option<PlayedFrom>,
    matches: impl Fn(LiveCard<'_>) -> bool,
) -> bool {
    let Event::WouldBePlayed { members } = &ctx.event else {
        return false;
    };
    members.iter().any(|member| {
        member.player == ctx.controller
            && from.is_none_or(|zone| member.from_zone == Some(zone))
            && ctx.registry.get(&member.card).is_some_and(&matches)
    })
}

/// Free plays still permit the preceding cost (Q4753; applied to these Tamers by inference).
pub fn adventure_play_discount_available(
    ctx: &Ctx,
    adventure_trait: &'static crate::TraitRef,
) -> bool {
    ctx.game.turn() == ctx.controller
        && own_play_matches(ctx, Some(PlayedFrom::Hand), |d| {
            d.printed_card_type() == CardType::Digimon && adventure(&d, adventure_trait)
        })
}

/// Mandatory reduction when the source has one of the printed names.
pub fn digisorption_flat_from_named(
    ctx: &IncomingDigivolutionCtx,
    reduce: i32,
    from_names: &[&crate::NameRef],
) -> RunResult {
    let source_named = ctx.digivolving_digimon_sources().iter().any(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| from_names.iter().any(|n| n.matches(&d)))
    });
    if !source_named {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(reduce)))
}

/// N1 pool-2 (BT2-088 Taiga): a `When::WouldDigivolve` reducer printed on a Tamer (a
/// DIFFERENT friendly instance than the one digivolving). "[Your Turn] When digivolving one of
/// your Digimon into a Digimon card in your hand for which `into_ok` holds, you may suspend THIS
/// Tamer to reduce the memory cost by `reduce`." Gate `[Your Turn]` + the in-hand `into` card's
/// predicate, then the §15-7-2 "by suspending this Tamer" cost (fail-closed if already suspended
/// / under a "can't suspend" restriction) behind a labeled yes/no →
/// `Replace::ReduceDigivolveCost(reduce)`. The mirror of [`adventure_play_discount_available`] on the
/// digivolve window.
pub fn tamer_digivolve_discount_available(ctx: &Ctx, into_ok: fn(LiveCard<'_>) -> bool) -> bool {
    let Event::WouldDigivolve {
        into,
        origin: DigivolveOrigin::Hand,
        ..
    } = &ctx.event
    else {
        return false;
    };
    ctx.game.turn() == ctx.controller
        && your_digimon_is_digivolving(ctx)
        && ctx
            .registry
            .get(into)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && into_ok(d))
}

/// E1 (BT12-087/091/093/094/096/097): the ＜Save＞-Tamer two-cost digivolve discount —
/// "[Your Turn] when digivolving one of your Digimon INTO a card with ＜Save＞ in its text, by
/// SUSPENDING this Tamer AND PLACING 1 card from under one of your Tamers as the bottom digivolution
/// card of that Digimon, reduce the digivolution cost by `reduce`." The TWO-cost-op extension of
/// [`tamer_digivolve_discount_available`] (which only suspends): the place-under-card is a SECOND cost-op,
/// gated §15-7-2 fail-closed on a placeable under-Tamer card existing (so the whole discount is not
/// offered when no under-Tamer card is available). The `into` predicate is `|d| d.prints_save` (the
/// N1 §4-23 reference). The digivolving instance ([`Event::WouldDigivolve`] `iid`) is the placement
/// host for a single-source evolution; DNA lets the player choose either actual source. The
/// second cost is chosen after the first cost has actually suspended this Tamer.
/// "a Digimon card with ＜Save＞ in its text" — the default digivolve-INTO predicate for the E1 BT12
/// ＜Save＞-Tamer discount (`prints_save` IS the §4-23 "in its text" superset for a Digimon card).
pub fn save_digimon(d: &impl CardFacts, save_query: &TextRef) -> bool {
    d.is_digimon_card() && save_query.matches(d)
}

/// The declaration's actual sources include one of your Digimon, including a chosen treat-as route.
pub fn your_digimon_is_digivolving(ctx: &Ctx) -> bool {
    ctx.digivolving_digimon_sources().iter().any(|iid| {
        ctx.game
            .battle(ctx.controller)
            .any(|instance| instance.iid() == *iid)
    })
}

pub fn tamer_digivolve_placement_available(ctx: &Ctx, into_pred: fn(LiveCard<'_>) -> bool) -> bool {
    let Event::WouldDigivolve { into, .. } = &ctx.event else {
        return false;
    };
    ctx.game.turn() == ctx.controller
        && your_digimon_is_digivolving(ctx)
        && ctx.registry.get(into).is_some_and(into_pred)
}

pub const fn tamer_digivolve_placement_payment(pick: &'static PromptRef) -> SuspendMaterial {
    SuspendMaterial::PlaceUnderTamerCard {
        destination: CostPlacementHost::Field {
            candidates: digivolving_placement_hosts,
            prompt: &PLACE_UNDER_HOST_PROMPT,
            auto_single: true,
        },
        accept: None,
        auto_single: true,
        prompt: pick,
        bottom: true,
    }
}

fn digivolving_placement_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.digivolving_digimon_sources()
        .iter()
        .filter(|&iid| {
            ctx.game
                .battle(ctx.controller)
                .any(|inst| inst.iid() == *iid)
        })
        .cloned()
        .collect()
}

/// Save moves the deleted card from its current trash position under a chosen Tamer.
/// Its original source anchor follows earlier steps; another same-number copy cannot replace it.
pub fn save_on_deletion(ctx: &ActivationCtx) -> RunResult {
    Ok(match save_on_deletion_choice(ctx, Some(ctx))? {
        Some(op) => Outcome::Sequence(vec![op]),
        None => Outcome::Nothing,
    })
}

/// Save as an optional processing step: declining it leaves the caller's independent tail active.
/// The selection and actual placement are shared with the standalone activation.
pub fn save_on_deletion_step(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    save_on_deletion_choice(ctx, None)
}

fn save_on_deletion_choice(
    ctx: &Ctx,
    activation: Option<&ActivationCtx>,
) -> Result<Option<Op>, NeedDecision> {
    let p = ctx.controller;
    let Some(idx) = ctx.deleted_card_trash_index() else {
        return Ok(None);
    };
    // "under one of your Tamers" — the controller's battle-area Tamers.
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if tamers.is_empty() {
        return Ok(None);
    }
    let picked = match activation {
        Some(activation) => activation
            .activate_selection(&SAVE_GATE_PROMPT, |selection| {
                selection.pick_from_iids_prompt(tamers, 1, 1, &SAVE_TAMER_PROMPT)
            })?
            .unwrap_or_default(),
        None => ctx.pick_from_iids_prompt(tamers, 0, 1, &SAVE_TAMER_PROMPT)?,
    };
    let Some(tamer) = picked.first().cloned() else {
        return Ok(None);
    };
    Ok(Some(Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: p,
        host: tamer,
        indices: vec![idx],
        below_top: false,
    }))
}

/// Mandatory placement after Save, using only the current trash and Tamer candidates.
/// The preceding Save may have been declined or failed; neither suppresses this step.
pub fn place_save_text_under_tamer(
    ctx: &Ctx,
    card_prompt: &PromptRef,
    host_prompt: &PromptRef,
    save_query: &TextRef,
) -> RunResult {
    let p = ctx.controller;
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    let cards: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry.get(id).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && save_query.matches(&d)
            })
        })
        .map(|(idx, id)| (idx, id.clone()))
        .collect();
    if tamers.is_empty() || cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let pairs: Vec<_> = (0..cards.len())
        .flat_map(|index| tamers.iter().map(move |host| (index, host.clone())))
        .collect();
    let Some((selected, host)) = ctx.pick_card_host_pair_prompt(
        cards.iter().map(|(_, card)| card.clone()).collect(),
        CardZone::Trash,
        &pairs,
        card_prompt,
        host_prompt,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((trash_index, _)) = cards.get(selected) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: p,
        host,
        indices: vec![*trash_index],
        below_top: false,
    }]))
}

use crate::decision::prompt::catalog::common::SAVE_GATE_PROMPT;
use crate::decision::prompt::catalog::common::SAVE_TAMER_PROMPT;

use crate::decision::prompt::catalog::common::DEMON_LORD_GATE_PICK;

/// (EX6-056 Beelzemon / 058 Creepymon / 060 Belphemon:Rage / 061 Leviamon): the shared
/// `[All Turns]` box "When this Digimon would leave the battle area other than by battle, place 1
/// [Seven Great Demon Lords] trait card from your trash as the bottom digivolution card of your
/// [Gate of Deadly Sins] in the breeding area." Register it on **`When::WouldLeaveSelf`** — the
/// leaving card's OWN run-ops-don't-prevent path (GG3/BT13-040), scanned ONLY on the leaving instance
/// (`poll_would_leave_observers`), so no self-iid guard is needed. It returns a placement op, NOT a
/// prevent (the Demon Lord still leaves). No-op when the leave is by battle, the controller has no
/// [Gate of Deadly Sins] in breeding, or no [Seven Great Demon Lords] card sits in the trash. Q3792:
/// the leaving Digimon itself is never a candidate — it isn't in the trash yet when this window
/// resolves. The text is a mandatory "place 1" (not "you may"), so a single labeled pick over the
/// trash SGDL cards, no yes/no gate.
pub fn demon_lord_leave_to_gate(
    ctx: &Ctx,
    gate_name: &'static crate::NameRef,
    sgdl: &'static crate::TraitRef,
) -> RunResult {
    let Event::WouldLeave { battle, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if battle {
        return Ok(Outcome::Nothing); // "other than by battle"
    }
    // The controller's [Gate of Deadly Sins] in the breeding area — its top card is named that
    // (name-alias aware). A digi-egg host in breeding; there is at most one breeding stack.
    let Some(gate) = ctx
        .game
        .breeding(ctx.controller)
        .find(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| gate_name.matches(&d))
        })
        .map(|i| i.iid())
    else {
        return Ok(Outcome::Nothing);
    };
    // No [Seven Great Demon Lords] card in the trash ⇒ nothing to place (the leaving card isn't in
    // the trash yet — Q3792, so it can never be a candidate here).
    let has_sgdl = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(|d| sgdl.matches(&d)));
    if !has_sgdl {
        return Ok(Outcome::Nothing);
    }
    let picked = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Trash,
        CardFilter::any().with_trait(sgdl),
        1,
        1,
        &DEMON_LORD_GATE_PICK,
    )?;
    let Some(&idx) = picked.first() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: ctx.controller,
        host: gate,
        indices: vec![idx],
        below_top: false, // §4-4-2 bottom digivolution card
    }]))
}

use crate::decision::prompt::catalog::common::DM_BREED_DELETE;
use crate::decision::prompt::catalog::common::DM_BREED_GATE;
use crate::decision::prompt::catalog::common::DM_BREED_PLAY;

/// Group heading, quoted from BT15-027's faces (every caller prints the same clause).
use crate::decision::prompt::catalog::common::GROUP_LV6_OR_HIGHER_CARD;
use crate::decision::prompt::catalog::common::REVEAL4_ADD2_LV6;

/// Shared `[On Play]` "reveal the top 4 cards of your deck, add 2 level-6-or-higher cards to
/// the hand, return the rest to the bottom of the deck" (BT15-027/050/062/077 — identical text).
/// Q2508/Q2529/Q2545/Q2565 — "add as many as possible": the add is MANDATORY up to the cap, so the
/// pick is FORCED to `min(eligible, 2)` (you can't decline an available add). Rest → deck bottom via
/// [the owned reveal batch]. A level-6+ card means a Digimon with a printed `level >= 6` (a Tamer/Option has
/// `level: None`, so it is never eligible, §2-9).
pub fn reveal_top4_add_up_to_2_level6(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let eligible: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, |d| d.is_level_at_least(6));
            // "add as many as possible" → FORCED to the available maximum (≤ 2): min == max.
            let n = eligible.len().min(2) as u8;
            let to_hand_offsets = if n == 0 {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_LV6_OR_HIGHER_CARD.clone()),
                        eligible,
                        min: n,
                        max: n,
                    }],
                    &REVEAL4_ADD2_LV6,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Shared `[End of Your Turn]` Dark-Masters-to-breeding box (BT15-027/050/062/077 — identical
/// text): "By deleting 1 of your Digimon, you may play 1 Digimon card with the [Dark Masters] trait
/// from your hand to an empty space in your breeding area without paying the cost." The §15-7 cost
/// (delete one of your battle Digimon) + the free breeding play ([`Op::PlayHandCardToBreeding`], which
/// suppresses `[On Play]`/"when played" per Q2530/Q2531). Offered whenever a battle Digimon exists to
/// delete — §15-7-5 (ruling 99): an occupied breeding area or a hand with no [Dark Masters] Digimon
/// only makes the post-cost half do nothing, which is the player's call, not a reason to withhold it.
///
/// §15-7-2: the free breeding play is the `Outcome::paid_sequence` continuation of the deletion — a
/// sacrifice that evades, is immune, or is redirected leaves the cost unpaid, and an unpaid "by"
/// condition grants nothing (Q4775). The play card is chosen INSIDE the continuation, on the board the
/// deletion left, so a blocked cost never asks for it.
pub static DARK_MASTERS_BREED: EffectStage<&'static crate::TraitRef> =
    EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DM_BREED_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            read: None,
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i.iid())
                            .is_some_and(|d| d.is_digimon())
                    })
                    .map(|i| i.iid())
                    .collect()
            },
            prompt: &DM_BREED_DELETE,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let p = ctx.controller;

            if ctx.game.breeding(p).next().is_some() {
                return Ok(Outcome::Nothing);
            }
            let hand_dm = dark_masters_hand_indices(ctx, input.captured());
            let play_opts: Vec<CardId> = hand_dm
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            if play_opts.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(&sel) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(play_opts, 0, 1, &DM_BREED_PLAY),
                )?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = hand_dm.get(sel) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayHandCardToBreeding {
                player: p,
                hand_index,
                payment: Payment::WithoutPaying,
            }]))
        }),
    });

/// Hand indices of `p`'s [Dark Masters] Digimon cards — the play half of
/// [`DARK_MASTERS_BREED`], read on the post-cost board.
fn dark_masters_hand_indices(ctx: &Ctx, dark_masters: &crate::TraitRef) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && dark_masters.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect()
}

use crate::decision::prompt::catalog::common::DEVA_BREED_PICK;

/// NEW-2 shared `[On Play]` Deva box (EX5-009/010/011/019/021/022/037/038/040/050/051/052 —
/// identical text): "Draw 1. Then, you may play 1 [Deva] trait Digimon card WITHOUT THE SAME NAME as
/// the cards in your battle area or trash from your hand to an empty space in your breeding area
/// without paying the cost." The `Draw 1` is MANDATORY (always returned) and is step 1; the optional
/// breeding play reads the hand that draw produced. The name-exclusion set (Q3531/Q3532) is the NAMES
/// already on your field — each battle instance's TOP card (Digimon / Tamer / placed Option, NOT its
/// digivolution or under-cards) — plus every name in your trash. The free breeding play
/// ([`Op::PlayHandCardToBreeding`]) suppresses `[On Play]`/"when played" per Q3533/Q3535 (summoning
/// sickness kept, Q3534). Only offered when breeding is EMPTY; otherwise the play is skipped but the
/// Draw still happens.
///
/// The "you may" is a mid-effect choice, not an activation decision: declining it leaves the
/// mandatory draw, so the effect cannot be skipped as a whole and the yes/no must not be swallowed
/// by a pending-selector pre-answer. It therefore lives in the continuation, after the candidate
/// list is known — with no candidate the whole clause is skipped and nothing is asked.
pub fn deva_draw_then_breed(ctx: &Ctx, deva: &'static crate::TraitRef) -> RunResult {
    let p = ctx.controller;
    let draw = Op::Draw { player: p, n: 1 };
    Ok(Outcome::then_sequence(vec![draw], move |ctx, _applied| {
        let p = ctx.controller;
        // The breeding-area condition belongs to the optional second clause. The draw always
        // completes first, including when breeding was already occupied.
        if ctx.game.breeding(p).next().is_some() {
            return Ok(Outcome::Nothing);
        }
        // Exclusion set: each battle instance's CURRENT names (a §15-12-2 rename folds in)
        // plus every trash card's printed name (loose cards ARE their print), keyed by name
        // IDENTITY — 完全同一名称 makes two cards printing one collision name different names.
        let mut excluded: std::collections::HashSet<crate::NameIdentity<'_>> =
            std::collections::HashSet::new();
        for inst in ctx.game.battle(p) {
            excluded.extend(ctx.game.name_identities(ctx.registry, &inst.iid()));
        }
        for c in ctx.game.trash(p) {
            if let Some(d) = ctx.registry.get(c) {
                excluded.insert(d.name_identity());
            }
        }
        let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
        let candidate_idx: Vec<usize> = hand
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && deva.matches(&d)
                        && !excluded.contains(&d.name_identity())
                })
            })
            .map(|(i, _)| i)
            .collect();
        if candidate_idx.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let play_opts: Vec<CardId> = candidate_idx
            .iter()
            .filter_map(|&i| hand.get(i).cloned())
            .collect();
        let Some(&sel) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(play_opts, 0, 1, &DEVA_BREED_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = candidate_idx.get(sel) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayHandCardToBreeding {
            player: p,
            hand_index,
            payment: Payment::WithoutPaying,
        }]))
    }))
}

/// NEW shared "delete 1 of your opponent's highest &lt;metric&gt; Digimon" (EX5-013
/// Zhuqiaomon highest DP / EX5-024 Azulongmon highest level / EX5-053 Baihumon highest play cost —
/// all `[On Deletion]`). Reads each opponent Digimon's EFFECTIVE `metric`, then deletes 1 tied at the
/// maximum: forced when the max is unique, player-chosen among ties (§ "choose 1"). No-op when the
/// opponent has no Digimon. `metric` is a non-capturing reader (e.g. `|ctx, i|
/// ctx.game.effective_play_cost(ctx.registry, i)`).
///
/// `metric` returns `Option`: `None` = "this candidate HAS no value on this axis", and such a
/// candidate does not enter the comparison at all (ruling 56 / Q843 for the play-cost axis — a
/// cost-less Digimon can neither win the extreme nor drag it, Q6025/Q5796). When NO candidate has a
/// value there is no extreme and nothing is deleted.
pub fn delete_one_highest_opponent(
    ctx: &Ctx,
    metric: fn(&Ctx, Iid) -> CardNumber<i32>,
    prompt: &'static PromptRef,
) -> RunResult {
    delete_one_extremum_opponent(ctx, metric, prompt, true)
}

/// (EX6-058 Creepymon): the MIN mirror of [`delete_one_highest_opponent`] — delete 1 of the
/// opponent's Digimon with the LOWEST `metric`, tie-broken by a labeled pick. Same shape as the max
/// variant (both delegate to `delete_one_extremum_opponent`); the caller reads the chosen target's
/// level BEFORE the returned `Op::Delete` applies if it needs the "trash N = level of deleted" tail.
pub fn delete_one_lowest_opponent(
    ctx: &Ctx,
    metric: fn(&Ctx, Iid) -> CardNumber<i32>,
    prompt: &'static PromptRef,
) -> RunResult {
    delete_one_extremum_opponent(ctx, metric, prompt, false)
}

/// Shared inner for [`delete_one_highest_opponent`] / [`delete_one_lowest_opponent`]: compute the
/// extremum of `metric` over the opponent's Digimon (`want_max` picks max, else min), collect the ties,
/// resolve a single labeled pick when >1 tie, and emit `Op::Delete`. No-op when the opponent has none.
fn delete_one_extremum_opponent(
    ctx: &Ctx,
    metric: fn(&Ctx, Iid) -> CardNumber<i32>,
    prompt: &'static PromptRef,
    want_max: bool,
) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let values = ids.iter().map(|i| metric(ctx, i.clone()));
    let extremum = if want_max {
        CardNumber::highest(values)
    } else {
        CardNumber::lowest(values)
    };
    let tied: Vec<Iid> = ids
        .into_iter()
        .filter(|i| metric(ctx, i.clone()).equal_to(extremum))
        .collect();
    let target = match tied.as_slice() {
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(tied, 1, 1, prompt)?
            .into_iter()
            .next(),
    };
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
        None => Outcome::Nothing,
    })
}

/// (AD1-002/015 "Tamer card with inherited effects"): whether `def` prints ANY
/// inherited-box content — a worded `ActiveAt::Inherited` effect, an inherited-active persistent
/// (incl. role-scoped inherited keyword grants), an inherited ＜Decode＞
/// ([`CardDef::inherited_decode`]), or the inherited-only digivolve surcharge
/// ([`CardDef::opponent_digivolve_surcharge`]). A static printed-text fact — reads a bare
/// `&CardDef` (the same in every zone).
pub fn has_inherited_effects(def: LiveCard<'_>) -> bool {
    def.has_inherited_box()
}

/// Inherited `[All Turns]` +1000 DP while THE CARRIER has [Pulsemon] in its text — printed identically
/// on the BT16 Pulsemon-line cards (039/043/055). §4-23-2: the carrier's text is its TOP card's, so
/// a buried [Pulsemon] card does not meet it. The top is read through `live_top`, which DOES
/// re-enter the modifier fold (a §15-12-2 rename is a modifier) — at the caller's remaining budget,
/// which keeps the condition within the caller’s board query.
pub fn inherited_pulsemon_condition(pctx: &PersistentCtx, text_query: &'static TextRef) -> bool {
    pctx.this_card()
        .is_some_and(|card| text_query.matches(&card))
}

// ── BT18-095/096/097 Frontier-Option shared bodies ───────────────────────────────────

use crate::decision::prompt::catalog::common::FRONTIER_DIGIVOLVE_HOST_PICK;
use crate::decision::prompt::catalog::common::FRONTIER_DIGIVOLVE_SRC_PICK;
use crate::decision::prompt::catalog::common::FRONTIER_HOST_PICK;
use crate::decision::prompt::catalog::common::FRONTIER_PLACE_PICK;

/// Q2880 (BT17-094/BT18-095/096/097 security): "a Tamer card with inherited effects" = a Tamer with
/// at least one INHERITED-scoped box (printed `[Inherited]` effect / inherited persistent /
/// security-debuff / digivolve-cost grant). A Tamer with ONLY a `[Security]` box does NOT qualify.
pub fn tamer_with_inherited(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

/// "[Hybrid] trait" on a bare `&CardDef` (printed) — derived from `Form::Hybrid` OR an explicit
/// "Hybrid" trait (`base_traits`), so a hand/trash card is matched the same wherever it sits.
fn is_hybrid_trait_card(d: &impl CardTraits, hybrid: &'static crate::TraitRef) -> bool {
    hybrid.matches(d)
}

/// Choose up to five differently named Hybrid cards and their Tamer destination together.
/// The placement settles before the following digivolution reads the Tamer's new sources.
pub fn place_hybrid_under_tamer(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    hybrid: &'static crate::TraitRef,
) -> Result<(), NeedDecision> {
    let p = ctx.controller;
    let hosts: Vec<_> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .filter_map(|i| ctx.iid_top_card(&i.iid()).map(|card| (i.iid(), card)))
        .collect();
    let mut sources = Vec::new();
    for (zone, cards) in [
        (CardZone::Hand, ctx.game.own_hand()),
        (CardZone::Trash, ctx.game.trash(p)),
    ] {
        for (index, card) in cards.iter().enumerate() {
            if let Some(def) = ctx.registry.get(card)
                && is_hybrid_trait_card(&def, hybrid)
            {
                sources.push((zone, index, card.clone(), def.name_identity()));
            }
        }
    }
    if hosts.is_empty() || sources.is_empty() {
        return Ok(());
    }
    let offset = sources.len();
    let options: Vec<_> = sources
        .iter()
        .map(|(_, _, card, _)| card.clone())
        .chain(hosts.iter().map(|(_, card)| card.clone()))
        .collect();
    let zones = sources
        .iter()
        .map(|(zone, _, _, _)| *zone)
        .chain(hosts.iter().map(|_| CardZone::Battle))
        .collect();
    let locations = sources
        .iter()
        .map(|_| None)
        .chain(hosts.iter().map(|(iid, _)| {
            Some(PickLocation {
                iid: iid.clone(),
                position: None,
            })
        }))
        .collect();
    let conflicts = sources
        .iter()
        .enumerate()
        .flat_map(|(left, (_, _, _, name))| {
            sources
                .iter()
                .enumerate()
                .skip(left + 1)
                .filter(move |(_, (_, _, _, other))| name == other)
                .map(move |(right, _)| [left, right])
        })
        .collect();
    let constraints = MaterialConstraints {
        eligible: (0..options.len())
            .map(|index| vec![usize::from(index >= offset)])
            .collect(),
        capacities: vec![5, 1],
        wildcards: Vec::new(),
        conflicts,
        limits: vec![
            MaterialLimit {
                indices: (0..offset).collect(),
                min: 1,
                max: 5,
            },
            MaterialLimit {
                indices: (offset..options.len()).collect(),
                min: 1,
                max: 1,
            },
        ],
    };
    let selected = ctx.for_ordered_placement(
        ctx.pick_materials_prompt(
            options,
            zones,
            locations,
            vec![
                GroupLabel::Text(FRONTIER_PLACE_PICK.text().clone()),
                GroupLabel::Text(FRONTIER_HOST_PICK.text().clone()),
            ],
            constraints,
            2,
            true,
            &FRONTIER_PLACE_PICK,
        ),
        &[CardZone::Battle],
    )?;
    let Some(host) = selected.iter().find_map(|&index| {
        index
            .checked_sub(offset)
            .and_then(|index| hosts.get(index))
            .map(|(iid, _)| iid.clone())
    }) else {
        return Ok(());
    };
    let cards = selected
        .into_iter()
        .filter_map(|index| sources.get(index))
        .map(|(zone, index, _, _)| {
            if *zone == CardZone::Hand {
                UnderCardPlacement::Hand {
                    index: *index,
                    bottom: true,
                }
            } else {
                UnderCardPlacement::Trash {
                    player: p,
                    index: *index,
                    bottom: true,
                }
            }
        })
        .collect();
    ops.extend(
        Simultaneous::PlaceCardsUnder {
            host,
            cards,
            order: PlacementOrder::Selected,
        }
        .into_ops(),
    );
    Ok(())
}

/// BT18-095/097: after placement, choose a current five-source Tamer and an actual
/// hand/trash copy of the named Digimon. Each option keeps its own zone index and label.
pub fn digivolve_named_onto_tamer(
    ctx: &Ctx,
    name: &crate::NameRef,
    requirements: &crate::EvolutionRef,
) -> RunResult {
    let p = ctx.controller;
    let hosts: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        // "cards under" a Tamer: digivolution cards face-up or face-down, plus the pile it
        // stores face-down (§4-7-9/10).
        .filter(|i| i.digivolution_len() >= 5)
        .map(|i| i.iid())
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let mut candidates: Vec<(Zone, usize, CardId)> = Vec::new();
    for (zone, cards) in [
        (Zone::Hand, ctx.game.own_hand()),
        (Zone::Trash, ctx.game.trash(p)),
    ] {
        for (index, card) in cards.iter().enumerate() {
            if ctx
                .registry
                .get(card)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && name.matches(&d))
            {
                candidates.push((zone, index, card.clone()));
            }
        }
    }
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let pairs: Vec<_> = (0..candidates.len())
        .flat_map(|index| hosts.iter().map(move |host| (index, host.clone())))
        .collect();
    let chosen = ctx
        .optional_selection(&FRONTIER_DIGIVOLVE_HOST_PICK, |selection| {
            selection.pick_card_host_pair_from_zones_prompt(
                candidates
                    .iter()
                    .map(|(zone, _, card)| {
                        (
                            card.clone(),
                            if *zone == Zone::Hand {
                                CardZone::Hand
                            } else {
                                CardZone::Trash
                            },
                        )
                    })
                    .collect(),
                &pairs,
                &FRONTIER_DIGIVOLVE_SRC_PICK,
                &FRONTIER_DIGIVOLVE_HOST_PICK,
            )
        })?
        .flatten();
    let Some((picked, host)) = chosen else {
        return Ok(Outcome::Nothing);
    };
    let Some((zone, index, _)) = candidates.get(picked) else {
        return Ok(Outcome::Nothing);
    };
    let op = match zone {
        Zone::Hand => Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index: *index,
            payment: Payment::WithoutPaying,
            requirements: requirements.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Zone::Trash => Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: host,
            trash_index: *index,
            payment: Payment::WithoutPaying,
            requirements: requirements.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        _ => return Ok(Outcome::Nothing),
    };
    Ok(Outcome::Sequence(vec![op]))
}

/// A breeding-area digivolution from an accepted Hand or Trash card without paying.
/// The exact printed-source executor prepares each candidate; a waiver preserves requirements.
/// With no legal candidate, this step asks nothing.
pub fn breeding_digivolve_free_gated(
    ctx: &ActivationCtx,
    ops: &mut Vec<Op>,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
    gate: &PromptRef,
    pick: &PromptRef,
    requirements: &crate::EvolutionRef,
) -> Result<(), NeedDecision> {
    breeding_digivolve_free(
        ctx,
        ops,
        zones,
        accept,
        Ask::Activation(ctx, gate),
        pick,
        requirements,
    )
}

/// Optional breeding digivolution after the effect has already activated.
pub fn breeding_digivolve_free_step(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
    pick: &PromptRef,
    requirements: &crate::EvolutionRef,
) -> Result<(), NeedDecision> {
    breeding_digivolve_free(ctx, ops, zones, accept, Ask::Secondary, pick, requirements)
}

/// As [`breeding_digivolve_free_step`], but for a host named by the caller — the shape a card
/// needs once its own cost has already moved that Digimon out of the breeding area.
pub fn digivolve_host_free_step(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
    host: Iid,
    pick: &PromptRef,
    requirements: &crate::EvolutionRef,
) -> Result<(), NeedDecision> {
    ops.extend(digivolve_free_for(
        ctx,
        zones,
        accept,
        host,
        Ask::Secondary,
        pick,
        requirements,
    )?);
    Ok(())
}

fn breeding_digivolve_free(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
    ask: Ask<'_, '_>,
    pick: &PromptRef,
    requirements: &crate::EvolutionRef,
) -> Result<(), NeedDecision> {
    let p = ctx.controller;
    // "1 of your Digimon in the breeding area" — the breeding instance whose top is a hatched
    // Digimon (§4-3-1 incl. egg). The engine keeps at most one breeding instance.
    let Some(host) = {
        ctx.game.breeding(p).find(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
        })
    }
    .map(|i| i.iid()) else {
        return Ok(());
    };
    ops.extend(digivolve_free_for(
        ctx,
        zones,
        accept,
        host,
        ask,
        pick,
        requirements,
    )?);
    Ok(())
}

fn digivolve_free_for(
    ctx: &Ctx,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
    host: Iid,
    ask: Ask<'_, '_>,
    pick: &PromptRef,
    requirements: &crate::EvolutionRef,
) -> Result<Option<Op>, NeedDecision> {
    // Preparation and execution must use the same origin, requirements and payment.
    let cands: Vec<(Zone, usize, CardId)> = play_zone_candidates(ctx, zones, accept)
        .into_iter()
        .filter(|(zone, index, _)| match zone {
            Zone::Hand => {
                ctx.printed_hand_digivolution_payment_allows(&host, *index, &Payment::WithoutPaying)
            }
            Zone::Trash => {
                ctx.trash_digivolution_payment_allows(&host, *index, &Payment::WithoutPaying)
            }
            _ => false,
        })
        .collect();
    // Ask nothing when there is nothing to ask about — a gate with no candidate is a question
    // whose every answer does the same thing.
    if cands.is_empty() {
        return Ok(None);
    }
    let minimum = u8::from(!matches!(ask, Ask::Secondary));
    let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
    let zone_tags = candidate_zones(&cands);
    let select = |selection: &Ctx<'_>| {
        selection.pick_from_cards_zoned_prompt(opts, zone_tags, minimum, 1, pick)
    };
    let picked = match ask {
        Ask::Activation(activation, gate) => activation
            .activate_selection(gate, select)?
            .unwrap_or_default(),
        Ask::None | Ask::Secondary => select(ctx)?,
    };
    let Some((zone, idx, _)) = picked.first().and_then(|&i| cands.get(i)) else {
        return Ok(None);
    };
    Ok(Some(match zone {
        Zone::Trash => Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: host,
            trash_index: *idx,
            payment: Payment::WithoutPaying,
            requirements: requirements.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        _ => Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index: *idx,
            payment: Payment::WithoutPaying,
            requirements: requirements.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
    }))
}

// ───────────── : "did this effect delete?" is read from the applied report ─────────────

/// The "Delete 1 …. If this effect didn't delete, X" shape (§B-1a). `target` is the
/// Digimon step 1 deletes, already picked by the caller (`None` = nothing was eligible, so the
/// effect "didn't delete" outright — Q1812 / Q5016 — and `fallback` runs at once). Otherwise
/// step 1 is `Op::Delete { target }` alone and the continuation reads `applied.deleted(target)`
/// on the post-op board: `fallback` runs only when the target did NOT leave as a deletion —
/// immunity, ＜Evade＞, ＜Armor Purge＞, a ＜Scapegoat＞ / ＜Decoy＞ sacrifice (Q3302 / Q3169: the
/// sacrifice is not "this effect"), a `Replace::MoveTo` redirect (spec E-1) — all read as "didn't
/// delete" (Q1814 / Q6863). `fallback` is step 2: it may pick with `pick_*_prompt` /
/// `pick_yesno_prompt`, never `activation_gate`.
pub fn delete_or_else(
    ctx: &Ctx,
    target: Option<Iid>,
    fallback: impl FnOnce(&Ctx) -> RunResult + 'static,
) -> RunResult {
    let Some(t) = target else {
        return fallback(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: t.clone() }],
        move |ctx, applied| {
            if applied.deleted(t) {
                Ok(Outcome::Nothing)
            } else {
                fallback(ctx)
            }
        },
    ))
}

/// Q5016–Q5018: one actual deletion in the simultaneous set skips the fallback.
pub fn delete_all_or_else(
    ctx: &Ctx,
    targets: Vec<Iid>,
    fallback: impl FnOnce(&Ctx) -> RunResult + 'static,
) -> RunResult {
    if targets.is_empty() {
        return fallback(ctx);
    }
    let deletes: Vec<Op> = Simultaneous::Delete { targets }.into_ops();
    Ok(Outcome::then_sequence(deletes, move |ctx, applied| {
        if applied.deleted_count() == 0 {
            fallback(ctx)
        } else {
            Ok(Outcome::Nothing)
        }
    }))
}

/// Optional free play in a continuation; one card choice, with an empty answer to decline.
pub fn play_one_card_from_zones_step(
    ctx: &Ctx,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
) -> RunResult {
    Ok(ops_or_nothing(
        pick_free_play_from_zones_step(ctx, zones, accept)?
            .into_iter()
            .collect(),
    ))
}

/// Select an optional play step without pre-answering it as the whole effect's activation.
pub fn pick_free_play_from_zones_step(
    ctx: &Ctx,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
) -> Result<Option<Op>, NeedDecision> {
    let cands = play_zone_candidates(ctx, zones, accept);
    if cands.is_empty() {
        return Ok(None);
    }
    pick_free_play_candidates(ctx, &cands, 0)
}

/// An optional processing inside an already-running effect; declining does not skip later clauses.
pub fn pick_free_play_from_zones_offered(
    ctx: &Ctx,
    zones: &[Zone],
    accept: fn(LiveCard<'_>) -> bool,
    prompt: &PromptRef,
) -> Result<Option<Op>, NeedDecision> {
    let cands = play_zone_candidates(ctx, zones, accept);
    if cands.is_empty() {
        return Ok(None);
    }
    ctx.optional_selection(prompt, |selection| {
        pick_free_play_candidates(selection, &cands, 1)
    })
    .map(Option::flatten)
}

fn pick_free_play_candidates(
    ctx: &Ctx,
    cands: &[(Zone, usize, CardId)],
    minimum: u8,
) -> Result<Option<Op>, NeedDecision> {
    let opts = cands.iter().map(|(_, _, c)| c.clone()).collect();
    let zones = candidate_zones(cands);
    let pick = ctx.for_play(
        ctx.controller,
        if matches!(cands.first(), Some((Zone::Trash, ..))) {
            CardZone::Trash
        } else {
            CardZone::Hand
        },
        ctx.pick_from_cards_zoned_prompt(opts, zones, minimum, 1, &GATED_PLAY_PICK_PROMPT),
    )?;
    Ok(picked_free_play_op(ctx, cands, &pick))
}

/// Test-only: run a `Paid`/`Then` chain with every step reported as having taken effect, and
/// return the ops it produces in order. Lets a pure-outcome test read one flat batch again.
#[cfg(test)]
pub fn flatten_paid<I: crate::IdentityFamily>(
    ctx: &Ctx,
    outcome: crate::OutcomeData<I>,
) -> Vec<crate::OpData<I>> {
    let mut out = Vec::new();
    let mut cur = outcome;
    for _ in 0..8 {
        let (ops, then) = match cur {
            crate::OutcomeData::Sequence(ops) => {
                out.extend(ops);
                return out;
            }
            crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
                cost, then, ..
            }) => (cost, then),
            crate::OutcomeData::ThenSequence { ops, then } => (ops, then),
            _ => return out,
        };
        let reports = vec![crate::OpReportData::Took; ops.len()];
        out.extend(ops);
        cur = match then(ctx, &crate::AppliedData::test_from_reports(reports)) {
            Ok(o) => o,
            Err(_) => return out,
        };
    }
    out
}

/// `Outcome::Sequence(ops)`, or `Outcome::Nothing` for an empty batch — the shape a step-2 fallback
/// returns when its own pick found no candidate.
pub fn ops_or_nothing(ops: Vec<Op>) -> Outcome {
    if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    }
}

/// Test-only: drive `e` through `action`, answering each pause with the next entry of `script`.
///
/// Why a script instead of the reactive loop the card corpus grew up on
/// (`match kind { ChooseCards{..} => Indices(vec![0]), YesNo => Bool(true), _ => … }`): that loop
/// answers a pause it has never seen exactly as it answers one it expects, so a pause appearing,
/// vanishing, or changing its candidate list all leave the test green. `trace.rs` exists because
/// that tolerance made a whole refactor unreviewable — a test too accommodating to notice a change
/// is also too accommodating to notice a bug.
///
/// So each pause must be named in advance, and three things that the reactive loop swallows are
/// failures here instead:
/// - a pause the script did not predict (rather than one absorbed by a `_ =>` arm),
/// - an answer the script never spent — the pause it was written for did not happen,
/// - reading the board mid-pause: this returns only once the engine is no longer awaiting, so a
///   following `e.committed` cannot be the pre-action board.
///
/// A wrong answer TYPE also terminates instead of spinning: the engine re-raises, the script runs
/// dry, and the panic names the pause it stopped on.
#[cfg(test)]
#[track_caller]
pub fn act_scripted(e: &mut Engine, action: Action, script: &[Answer]) {
    act_scripted_with(e, action, script, |_| {});
}

/// [`act_scripted`], plus `inspect` on each pause before it is answered — for the tests that
/// assert something about the QUESTION (that a pick carries its `PromptText`, that the candidate
/// list is exactly these cards) and not only about the board it leaves behind.
#[cfg(test)]
#[track_caller]
pub fn act_scripted_with(
    e: &mut Engine,
    action: Action,
    script: &[Answer],
    inspect: impl FnMut(&Decision),
) {
    drive_scripted(e, action, script, inspect, false);
}

#[cfg(test)]
#[track_caller]
fn drive_scripted(
    e: &mut Engine,
    action: Action,
    script: &[Answer],
    mut inspect: impl FnMut(&Decision),
    automatic_order: bool,
) {
    // An ILLEGAL action is a silent no-op — wrong phase, unaffordable cost, empty hand — and the
    // engine returns `Idle` having done nothing at all. That is indistinguishable from an effect
    // that ran and produced nothing, so a board built one field wrong would otherwise yield a test
    // that passes without ever reaching the card. Ask the same projection the server asks.
    //
    // DigiXros and Assembly are surfaced by `legal_actions` as INITIATION templates with the
    // material list empty — the picks arrive later as decisions — so a fully specified
    // one is never literally in the list. Compare its template form.
    let probe = match &action {
        Action::DigiXros {
            player, hand_idx, ..
        } => Action::DigiXros {
            player: *player,
            hand_idx: *hand_idx,
            materials: Vec::new(),
        },
        Action::Assembly {
            player, hand_idx, ..
        } => Action::Assembly {
            player: *player,
            hand_idx: *hand_idx,
            trash_indices: Vec::new(),
        },
        other => (*other).clone(),
    };
    let legal = crate::legal_actions(e.committed(), e.registry()).expect("board query settles");
    assert!(
        legal.contains(&probe),
        "{action:?} is not legal on this board, so driving it would do nothing at all. Fix the \
         setup (phase, memory, zone contents, whose turn it is) — the engine offers: {legal:?}",
    );
    let mut result = if automatic_order {
        act_with_placement_order(e, action)
    } else {
        e.act(action)
    };
    let mut spent = 0usize;
    let mut decision_steps = 0;
    while result == StepResult::AwaitDecision {
        decision_steps += 1;
        assert!(decision_steps <= 32, "decision loop did not advance");
        let pause = match e.decision() {
            Some(d) => {
                inspect(d);
                format!("{:?}", d.kind)
            }
            None => "<awaiting, but no decision is readable>".to_string(),
        };
        let Some(answer) = script.get(spent) else {
            panic!(
                "pause #{spent} is not in the script — the engine asked {pause}. Add the answer it \
                 needs, or fix the effect that raised a question this test did not expect."
            );
        };
        spent += 1;
        result = if automatic_order {
            resume_with_placement_order(e, answer.clone())
        } else {
            e.answer_choice(answer.clone())
        };
    }
    assert_eq!(
        spent,
        script.len(),
        "the script has {} unspent answer(s): the pauses they were written for never happened",
        script.len() - spent,
    );
}

/// Test-only: build the `Answer::Indices` for a single-window DNA
/// [`DecisionKind::ChooseGrouped`] by CARD NUMBER — the `target` from the first (target)
/// group, then each of `sources` from the source groups in order (first unused matching
/// option). An empty `sources` = the SlotsMin0 decline route (confirm with the target only).
#[cfg(test)]
pub fn dna_grouped_answer(
    options: &[CardId],
    groups: &[crate::PickGroup],
    target: &str,
    sources: &[&str],
) -> Answer {
    let mut picked: Vec<usize> = Vec::new();
    if let Some(g) = groups.first()
        && let Some(&i) = g
            .eligible
            .iter()
            .find(|&&i| options.get(i).is_some_and(|c| c == target))
    {
        picked.push(i);
    }
    for want in sources {
        if let Some(&i) = groups
            .iter()
            .skip(1)
            .flat_map(|g| g.eligible.iter())
            .find(|&&i| !picked.contains(&i) && options.get(i).is_some_and(|c| c == *want))
        {
            picked.push(i);
        }
    }
    Answer::Indices(picked)
}

/// Test-only: the per-option [`NoEffectReason`] the dry-run probe marks on the OPEN
/// decision, aligned to that decision's own option list — `None` where picking the option really
/// does something.
///
/// Card-side, this is a test of SHAPE rather than of §16-12: the probe answers a candidate and
/// reads the refusal the resulting op recorded, so it can only mark an option when the pick it
/// answers is the last question before its ops are applied. A card that asks anything else in
/// between pauses the probe with no op attempted and marks nothing at all — which is invisible in
/// a board assertion and visible only here.
#[cfg(test)]
pub fn probe_reasons(e: &Engine) -> Vec<Option<crate::NoEffectReason>> {
    let count = match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::ChooseDigimon { options, .. }) => options.len(),
        Some(DecisionKind::ChooseCards { options, .. }) => options.len(),
        _ => 0,
    };
    let warnings = e.probe_choice_warnings();
    (0..count)
        .map(|i| {
            warnings.iter().find_map(|w| match w.kind {
                crate::WarningKind::NoEffect(r) if w.option == Some(i) => Some(r),
                _ => None,
            })
        })
        .collect()
}

/// (official Rule Changes ②): the "＜Draw 1＞ and gain N memory" family's two ops, in the
/// order the player is shown them — `["draw", "memory"]` for the current official text.
///
/// §15-1-2: "a single effect resolves in the ORDER WRITTEN", so the op order IS the resolution
/// order — this is the rule the reorder is enforcing, not a cosmetic preference. What today's board
/// state cannot tell you is which order ran: nothing in the engine currently branches on the two —
/// no `When` observes a memory change, the `CardAddedToHand` trigger enqueues are drained at the
/// next settle (after the whole op batch, either order), an effect draw on an empty deck is a
/// silent no-op rather than the §1-2-3-2 draw-phase deck-out, and the §6-1-4 turn-end check runs at
/// the end of the action. So the ONE surface that shows the §15-1-2 order today is the event stream
/// — the battle log line and the draw animation — which is the channel the official reorder exists
/// to fix, and the only place a test can read the order back.
///
/// Scoped to the events after the LAST `EffectActivated` so a play/use cost's own `MemoryChanged`
/// (emitted before any effect ran, `sim/play.rs`) is never mistaken for the gain.
#[cfg(test)]
pub fn draw_memory_order(e: &Engine) -> Vec<&'static str> {
    let evs = e.events();
    let start = evs
        .iter()
        .rposition(|ev| matches!(ev, ClientEvent::EffectActivated { .. }))
        .map_or(0, |i| i + 1);
    evs[start..]
        .iter()
        .filter_map(|ev| match ev {
            ClientEvent::Drew { .. } => Some("draw"),
            ClientEvent::MemoryChanged { .. } => Some("memory"),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::*;

    // A breeding-area Digimon whose printed line accepts nothing in hand or trash: the free
    // digivolve helper must not raise a question whose every answer does the same thing.
    static BD_EGG: CardDef = CardDef {
        number: "T-BD-EGG",
        name: "Breedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BD_MISMATCH: CardDef = CardDef {
        number: "T-BD-NO",
        name: "Nomatchmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        // A blue Lv.3 source only — the red Lv.3 in breeding never satisfies it.
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn the_breeding_free_digivolve_asks_nothing_with_no_candidate() {
        let reg = Registry::new(vec![&BD_EGG, &BD_MISMATCH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 100;
        g.players[0]
            .breeding
            .push(Instance::new(1, vec!["T-BD-EGG".to_string()]));
        g.players[0].hand = vec!["T-BD-NO".into()];
        let answers: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            None,
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let mut ops = Vec::new();
        let r = crate::cards::common::breeding_digivolve_free_gated(
            &ctx,
            &mut ops,
            &[Zone::Hand],
            |d| d.printed_card_type() == CardType::Digimon,
            &super::PLAY_FREE_GATE_PROMPT,
            &super::GATED_PLAY_PICK_PROMPT,
            &crate::EvolutionRef::test_mode(RequirementMode::test_respect()),
        );
        assert!(
            r.is_ok(),
            "no candidate ⇒ no question (an empty answer list would pause otherwise)"
        );
        assert!(ops.is_empty());
    }

    // ── Ruling 56 (2026-08-27): "no play cost" is NOT "play cost 0" ──
    //
    // Core evidence Q843 (ST18-08): an effect that plays "1 card … with a play cost of 4 or less"
    // cannot play a Digi-Egg — "No. Digi-Egg cards don't have play costs, so they can't be played".
    // Absence is OUTSIDE the play-cost order, exactly as a level-less card is outside the level
    // continuum (§2-9 / Q2807). For the EXTREME operation the same fact is stated directly by Q6025
    // ("If your opponent doesn't have a highest play cost Digimon…"), Q6026 and Q5796 ("You can't
    // choose your opponent's Digimon"); the LOWEST direction is grade A− — no Q&A puts the question
    // that way round, so it is Q843's general proposition read through Q1460's symmetric definition.
    //
    // Revert `extreme_play_cost_iids` to `.map(|iid| cost(iid))` + `== target` (i.e. let the
    // `Option` itself be compared) and the ∅/∅ and 3+3+no-cost rows below fail.
    static R56_COST3: CardDef = CardDef {
        number: "T-R56-3",
        name: "Cost Three",
        card_type: CardType::Digimon,
        play_cost: CardNumber::new(3),
        dp: CardNumber::new(3000),
        level: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static R56_COST5: CardDef = CardDef {
        number: "T-R56-5",
        name: "Cost Five",
        card_type: CardType::Digimon,
        play_cost: CardNumber::new(5),
        dp: CardNumber::new(5000),
        level: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A token: a field Digimon with NO printed play cost (BT24-065's Taomon Token shape).
    static R56_NOCOST: CardDef = CardDef {
        number: "T-R56-N",
        name: "Costless Token",
        card_type: CardType::Digimon,
        dp: CardNumber::new(4000),
        token: true,
        ..CardDef::EMPTY
    };

    /// Build a `Ctx` over an opponent board made of the given card numbers (iids 10, 11, 12 …) and
    /// return `(iids, extreme_highest, extreme_lowest)`.
    fn r56_extremes(cards: &[&'static str]) -> (Vec<crate::Iid>, Vec<crate::Iid>, Vec<crate::Iid>) {
        let reg = Registry::new(vec![&R56_COST3, &R56_COST5, &R56_NOCOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        let mut ids = Vec::new();
        for (n, card) in cards.iter().enumerate() {
            let iid = 10 + n as crate::Iid;
            g.players[1]
                .battle
                .push(Instance::new(iid, vec![(*card).to_string()]));
            ids.push(iid);
        }
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            None,
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let references: Vec<_> = ids
            .iter()
            .map(|&iid| ctx.game.test_reference(iid))
            .collect();
        let fixture_ids = |matches: Vec<InstanceRef>| {
            matches
                .into_iter()
                .map(|reference| {
                    *ids.iter()
                        .find(|&&iid| ctx.game.test_reference(iid) == reference)
                        .expect("candidate belongs to the fixture")
                })
                .collect()
        };
        let hi = fixture_ids(super::extreme_play_cost_iids(
            &ctx,
            references.clone(),
            super::Extreme::Highest,
        ));
        let lo = fixture_ids(super::extreme_play_cost_iids(
            &ctx,
            references,
            super::Extreme::Lowest,
        ));
        (ids, hi, lo)
    }

    #[test]
    fn r56_two_costless_have_no_highest_and_no_lowest() {
        let (_, hi, lo) = r56_extremes(&["T-R56-N", "T-R56-N"]);
        assert!(
            hi.is_empty(),
            "Q6025: no Digimon has a play cost → no highest exists"
        );
        assert!(lo.is_empty(), "the same fact from the other end (A−)");
    }

    #[test]
    fn r56_costless_plus_three_is_three_at_both_ends() {
        let (ids, hi, lo) = r56_extremes(&["T-R56-N", "T-R56-3"]);
        let three = ids[1];
        assert_eq!(
            hi,
            vec![three],
            "Q6026: the only priced Digimon IS the highest"
        );
        assert_eq!(
            lo,
            vec![three],
            "the cost-less one is not a 0 that would undercut it"
        );
    }

    #[test]
    fn r56_costless_plus_three_plus_five_picks_five_and_three() {
        let (ids, hi, lo) = r56_extremes(&["T-R56-N", "T-R56-3", "T-R56-5"]);
        assert_eq!(hi, vec![ids[2]], "5 is the highest");
        assert_eq!(
            lo,
            vec![ids[1]],
            "3 is the lowest — NOT the cost-less token"
        );
    }

    #[test]
    fn r56_three_three_costless_returns_both_threes_at_both_ends() {
        let (ids, hi, lo) = r56_extremes(&["T-R56-3", "T-R56-3", "T-R56-N"]);
        assert_eq!(hi, vec![ids[0], ids[1]], "both ties are returned (Q5249)");
        assert_eq!(
            lo,
            vec![ids[0], ids[1]],
            "and the cost-less one is in neither"
        );
    }

    // Q843 verbatim, on the ST18-08 / ST19-08 `[Security]` predicate itself: the effect plays "1 card
    // with the [LIBERATOR] trait and a play cost of 4 or less" from hand or trash. ST18-01 Bommon is
    // a [LIBERATOR] Digi-Egg card sitting in the SAME starter deck, and Digi-Egg cards reach the
    // trash — so this is live, not hypothetical. Revert `liberator_le4` to `play_cost.unwrap_or(0)`
    // and the Digi-Egg assertion fails.
    #[test]
    fn q843_liberator_le4_never_matches_a_costless_digi_egg() {
        let egg = crate::cards::card("ST18-01").expect("ST18-01 is in the registry");
        assert_eq!(egg.card_type, CardType::DigiEgg);
        assert!(!(egg.play_cost).exists());
        assert!(
            crate::test_base_traits(egg).any(|t| t == "リベレイター"),
            "it really is a [LIBERATOR] card — only the play cost keeps it out"
        );
        assert!(
            !super::liberator_le4(
                &crate::LiveCard::loose(egg),
                &crate::card_query::catalog::st18_08::TRAIT_EXACT_1
            ),
            "Q843: no play cost ⇒ not 'a play cost of 4 or less'"
        );
        // Control: a [LIBERATOR] card that DOES print a cost of 4 or less still matches.
        static LIB4: CardDef = CardDef {
            number: "T-LIB4",
            name: "Liberator Four",
            card_type: CardType::Digimon,
            traits: &[crate::TypeTrait::LIBERATOR],
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        assert!(super::liberator_le4(
            &crate::LiveCard::loose(&LIB4),
            &crate::card_query::catalog::st18_08::TRAIT_EXACT_1
        ));
    }

    // The same rule on the generic off-field candidate filter (`CardFilter`), which is the path
    // Q843's own effect walks: `max_play_cost(4)` must not admit a cost-less card, and
    // `min_play_cost(0)` must not admit it either — absence is on neither side of the order.
    #[test]
    fn q843_card_filter_play_cost_bounds_reject_a_costless_card() {
        assert!(
            !CardFilter::any()
                .max_play_cost(4)
                .matches(Some(LiveCard::loose(&R56_NOCOST))),
            "no play cost is not 'play cost 4 or less'"
        );
        assert!(
            !CardFilter::any()
                .min_play_cost(0)
                .matches(Some(LiveCard::loose(&R56_NOCOST))),
            "and not 'play cost 0 or more' either"
        );
        assert!(
            CardFilter::any()
                .max_play_cost(4)
                .matches(Some(LiveCard::loose(&R56_COST3)))
        );
        assert!(
            CardFilter::any()
                .min_play_cost(0)
                .matches(Some(LiveCard::loose(&R56_COST3)))
        );
    }

    // The FIELD half (`Filter`, ADR-0012 operation 1 `Threshold`): a token standing on the board has
    // no play cost, so a play-cost-bounded target filter never selects it.
    #[test]
    fn q843_field_filter_play_cost_bounds_reject_a_costless_token() {
        let reg = Registry::new(vec![&R56_COST3, &R56_NOCOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-R56-N".to_string()]));
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["T-R56-3".to_string()]));
        let le4 = crate::FilterData::opponent_digimon()
            .max_play_cost(4)
            .legal(&g, &reg, 0);
        assert_eq!(le4, vec![11], "the token is not 'play cost 4 or less'");
        let ge0 = crate::FilterData::opponent_digimon()
            .min_play_cost(0)
            .legal(&g, &reg, 0);
        assert_eq!(ge0, vec![11], "nor 'play cost 0 or more'");
    }

    // ── : the has_*_in_text predicates + has_inherited_effects ──

    // A minimal def carrying just the fields the predicates read (number / name / traits).
    const fn text_probe(number: &'static str, name: &'static str) -> CardDef {
        CardDef {
            number,
            name,
            ..CardDef::EMPTY
        }
    }

    #[test]
    fn omnimon_in_text_names_list_and_nonmember() {
        // NAME containment (alias substring): Omnimon Alter-S / Merciful Mode count.
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Omnimon)
                .matches(&text_probe("T-X1", "オメガモン Alter-S"))
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Omnimon)
                .matches(&text_probe("T-X2", "オメガモン：マーシフルモード"))
        );
        // TEXT members (number allowlist): the AD1 Greymon line + BT5 All Delete.
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Omnimon)
                .matches(&text_probe("AD1-001", "グレイモン"))
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Omnimon)
                .matches(&text_probe("BT5-110", "オールデリート"))
        );
        // Non-member.
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Omnimon)
                .matches(&text_probe("T-X3", "アグモン"))
        );
    }

    #[test]
    fn witchelny_in_text_trait_list_and_nonmember() {
        // TRAIT carrier: the [Witchelny] trait line prints the token (Q6051).
        static WIZ: CardDef = CardDef {
            traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::WITCHELNY],
            ..text_probe("T-WIZ", "Wizardmonish")
        };
        assert!(crate::TextRef::test_family(crate::TextFamily::Witchelny).matches(&WIZ));
        // TEXT members: AD1-017 Dynasmon / BT19-029 Tapirmon (inherited-only mention).
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Witchelny)
                .matches(&text_probe("AD1-017", "デュナスモン"))
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Witchelny)
                .matches(&text_probe("BT19-029", "バクモン"))
        );
        // Non-member.
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Witchelny)
                .matches(&text_probe("T-X4", "ウィザーモン"))
        );
    }

    #[test]
    fn knightmon_in_text_names_list_and_nonmember() {
        // NAME containment is the plain substring rule (Q6051: [DarkKnightmon] counts).
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon)
                .matches(&text_probe("T-X5", "ダークナイトモン"))
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon)
                .matches(&text_probe("T-X6", "ロードナイトモン"))
        );
        // TEXT members: GreyKnightsmon's NAME does not contain "Knightmon" — it is a list member.
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon)
                .matches(&text_probe("EX4-021", "グレイナイツモン"))
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon)
                .matches(&text_probe("BT10-092", "天野ネネ"))
        );
        // Non-members: "Knights"/"Craniamon" are not "Knightmon".
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Knightmon)
                .matches(&text_probe("T-X7", "クレニアムモン"))
        );
    }

    #[test]
    fn gammamon_and_lucemon_lists_gained_the_ad1_members() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Gammamon)
                .matches(&text_probe("AD1-007", "シリウスモン"))
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Lucemon)
                .matches(&text_probe("AD1-017", "デュナスモン"))
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Lucemon)
                .matches(&text_probe("AD1-018", "ロードナイトモン"))
        );
        // Other AD1 cards did not leak in.
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Gammamon)
                .matches(&text_probe("AD1-016", "大門大"))
        );
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Lucemon)
                .matches(&text_probe("AD1-016", "大門大"))
        );
    }

    #[test]
    fn has_inherited_effects_reads_effects_and_persistents() {
        static INH_EFFECT: CardDef = CardDef {
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..text_probe("T-IE", "InhEffectmon")
        };
        static INH_PERSISTENT: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| Vec::new()),
            }],
            ..text_probe("T-IP", "InhPersistmon")
        };
        static TOP_ONLY: CardDef = CardDef {
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..text_probe("T-TO", "Toponlymon")
        };
        assert!(super::has_inherited_effects(LiveCard::loose(&INH_EFFECT)));
        assert!(super::has_inherited_effects(LiveCard::loose(
            &INH_PERSISTENT
        )));
        assert!(!super::has_inherited_effects(LiveCard::loose(&TOP_ONLY)));
        assert!(!super::has_inherited_effects(LiveCard::loose(
            &CardDef::EMPTY
        )));
    }

    // A single-zone pick (the common case: every candidate from one zone) carries NO zone tag, so
    // the existing hand-only / trash-only picks render unchanged; only a pick that SPANS zones tags
    // each candidate (so hand and trash copies are distinguishable — the ST23-15 case).
    #[test]
    fn candidate_zones_tags_only_a_multi_zone_pick() {
        let cand = |z| (z, 0usize, "X".to_string());
        assert!(super::candidate_zones(&[]).is_empty());
        assert!(super::candidate_zones(&[cand(Zone::Hand)]).is_empty());
        assert!(super::candidate_zones(&[cand(Zone::Hand), cand(Zone::Hand)]).is_empty());
        assert!(super::candidate_zones(&[cand(Zone::Trash), cand(Zone::Trash)]).is_empty());
        assert_eq!(
            super::candidate_zones(&[cand(Zone::Hand), cand(Zone::Trash)]),
            vec![CardZone::Hand, CardZone::Trash],
        );
    }

    // ── A4: `gated_play_or_use_discounted` — play OR use 1 hand card with the
    //    cost reduced ──

    static G_GATE: PromptRef = PromptRef::new("Play or use 1 green card, cost −3?", "", "", "");
    static G_PICK: PromptRef = PromptRef::new("Choose the card", "", "", "");

    // The granting Tamer (RED so it never satisfies the green §4-22 requirement itself).
    static GIVER: CardDef = CardDef {
        number: "T-GIVER",
        name: "Givertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let mut ops = Vec::new();
                    super::gated_play_or_use_discounted(
                        ctx,
                        &mut ops,
                        super::PlayUsePermission::PlayOrUse,
                        |d| d.printed_colors().contains(&Color::Green),
                        3,
                        &G_GATE,
                        &G_PICK,
                    )?;
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static P_DIGI: CardDef = CardDef {
        number: "T-PDIGI",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static P_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Green Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A DUAL: Digimon side play 5 / Option side use 4 (its [Main] draws 1).
    static P_DUAL: CardDef = CardDef {
        number: "T-PDUAL",
        name: "Green Dual",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        dual: Some(DualSide {
            name: "Test Option",
            colors: &[Color::Green],
            use_cost: CardNumber::new(4),
            option_effect: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            })],
        }),
        ..CardDef::EMPTY
    };
    // A green field Digimon satisfying the Option §4-22 colour requirement.
    static GREEN_D: CardDef = CardDef {
        number: "T-GRND",
        name: "Fieldgreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&GIVER, &P_DIGI, &P_OPT, &P_DUAL, &GREEN_D, &FILLER])
    }

    /// p0 main, memory 10, the GIVER Tamer (iid 1) on the field, `hand` in hand.
    fn game_with(hand: &[&str], green_field: bool) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-GIVER"]));
        if green_field {
            g.players[0].battle.push(inst(2, &["T-GRND"]));
        }
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g
    }

    // A4 helper: a picked Digimon routes to `Op::PlayCardFromZone { discount }` — §7-1-3
    // pays printed 5 − 3 = 2 (NOT free, NOT full). Gate yes → the (labeled, mandatory)
    // card pick → the play.
    #[test]
    fn helper_plays_digimon_with_discount() {
        let reg = registry();
        let mut e = Engine::new(game_with(&["T-PDIGI"], false), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid 5 − 3 = 2");
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["T-PDIGI"]),
            "the Digimon was played"
        );
    }

    // A4 helper: a picked Option routes to the discounted `Op::UseOptionFree` — §9-1-9 pays
    // printed 4 − 3 = 1, the option's own [Main] runs, §9-1-5 trash.
    #[test]
    fn helper_uses_option_with_discount() {
        let reg = registry();
        let mut e = Engine::new(game_with(&["T-POPT"], true), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "paid 4 − 3 = 1");
        assert_eq!(c.players[0].trash, vec!["T-POPT".to_string()], "§9-1-5");
        assert_eq!(c.players[0].hand.len(), 1, "the option's own draw");
    }

    // A4 §4-6-2: a picked DUAL has one route, not two. Its printed `Can't play to the field.`
    // leaves USE as the only side, so there is no mode to declare — the pick resolves straight
    // into the Option-side use at 4 − 3 = 1, and the card trashes. This used to raise a
    // play-or-use mode pick whose "play" branch the printed card forbids.
    #[test]
    fn helper_dual_goes_straight_to_the_option_side() {
        let reg = registry();
        let mut e = Engine::new(game_with(&["T-PDUAL"], true), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::Idle,
            "no mode pick — USE is the only side a DUAL card has here"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "Use: dual use_cost 4 − 3 = 1");
        assert_eq!(c.players[0].trash, vec!["T-PDUAL".to_string()]);
        assert!(c.players[0].battle.iter().all(|i| i.stack() != ["T-PDUAL"]));
    }

    // A4: a DUAL whose Option side fails the §4-22 colour requirement has NO route left — Play
    // is not one (`Can't play to the field.`), so it is not a candidate at all and the step
    // never even opens its gate. It used to fall back to playing it.
    #[test]
    fn helper_dual_without_colour_is_not_a_candidate() {
        let reg = registry();
        let g = game_with(&["T-PDUAL"], false);
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "no candidate, so no gate and no pick"
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-PDUAL".to_string()]);
        assert_eq!(c.memory, before);
        assert!(c.players[0].battle.iter().all(|i| i.stack() != ["T-PDUAL"]));
    }

    // A4 fail-closed candidates: a pure Option failing the colour requirement is no
    // candidate at all — with nothing else eligible the whole clause silently skips (no
    // gate, no pause, nothing changes).
    #[test]
    fn helper_colour_failing_option_is_no_candidate() {
        let reg = registry();
        let mut e = Engine::new(game_with(&["T-POPT"], false), &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "nothing paid");
        assert_eq!(c.players[0].hand, vec!["T-POPT".to_string()], "untouched");
    }

    // ── M-B (ST24-06/10): `trash_facedown_under_tamers_gated` — the ×N
    //    "by trashing 2 bottom face-down cards from under any of your Tamers" cost ──

    static MB_GATE: PromptRef = PromptRef::new("Trash 2 stored cards to draw 1?", "", "", "");
    // The paying actor: a [Main] Tamer whose draw is the "cost was paid" canary. Its own
    // store stays empty, so it is never a payment candidate itself.
    static MB_ACTOR: CardDef = CardDef {
        number: "T-MBACT",
        name: "Payertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(&MB_GATE),
                    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 2 }),
                    benefit: &EffectStage::Process(|ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    }),
                }),
            },
        )],
        ..CardDef::EMPTY
    };
    // A plain storage Tamer (no effects).
    static MB_STORE: CardDef = CardDef {
        number: "T-MBSTORE",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn mb_registry() -> Registry {
        Registry::new(vec![&MB_ACTOR, &MB_STORE, &FILLER])
    }

    /// p0 main: the actor (iid 1) + one storage Tamer per `stores` entry (iids 2, 3, …),
    /// each holding that many stored face-down cards.
    fn mb_game(stores: &[usize]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MBACT"]));
        for (k, &n) in stores.iter().enumerate() {
            let mut t = inst(2 + k as crate::Iid, &["T-MBSTORE"]);
            t.set_stored_facedown(vec!["T-FILL".into(); n]);
            g.players[0].battle.push(t);
        }
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g
    }

    // §15-7-3 no partial payment: total stored (1) < count (2) → the gate is never offered,
    // the whole clause silently skips. Revert the total guard → a gate pause appears here.
    #[test]
    fn trash_two_gate_not_offered_below_total() {
        let reg = mb_registry();
        let mut e = Engine::new(mb_game(&[1]), &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[1].stored_facedown().len(),
            1,
            "untouched"
        );
        assert!(c.players[0].trash.is_empty());
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "unpaid → no post-condition draw"
        );
    }

    // "Any of your Tamers": paying 2 across TWO Tamers (1 stored each) is the only legal
    // distribution, so the ×2 trash auto-resolves after the gate — no pick window.
    #[test]
    fn trash_two_across_two_tamers() {
        let reg = mb_registry();
        let mut e = Engine::new(mb_game(&[1, 1]), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision // the yes/no gate
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2, 3])), StepResult::Idle); // forced multiset → auto
        let c = e.committed();
        assert!(c.players[0].battle[1].stored_facedown().is_empty());
        assert!(c.players[0].battle[2].stored_facedown().is_empty());
        assert_eq!(c.players[0].trash.len(), 2, "both stored cards trashed");
        assert_eq!(c.players[0].hand.len(), 1, "paid → the draw");
    }

    // One Tamer holding BOTH cards: a single candidate is auto-picked twice — the gate is
    // the only pause.
    #[test]
    fn trash_two_from_same_tamer() {
        let reg = mb_registry();
        let mut e = Engine::new(mb_game(&[2]), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2, 2])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle[1].stored_facedown().is_empty());
        assert_eq!(c.players[0].trash.len(), 2);
        assert_eq!(c.players[0].hand.len(), 1);
    }

    // The window's per-Tamer caps enforce "can't over-trash a Tamer": a 1-stock Tamer has cap 1,
    // so it is offered at most once even for a ×2 trash (the old per-pick drain prediction, now a
    // cap). Here both trashes come from the 2-stock Tamer; the 1-stock Tamer keeps its card.
    #[test]
    fn multiset_caps_limit_each_tamer_to_its_stock() {
        let reg = mb_registry();
        let mut e = Engine::new(mb_game(&[1, 2]), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        // the window
        match e.decision().expect("multiset window").kind.selection_kind() {
            DecisionKind::ChooseDigimonMulti {
                options,
                count,
                caps,
            } => {
                assert_eq!(options, &vec![2, 3]);
                assert_eq!(*count, 2);
                assert_eq!(
                    caps,
                    &vec![1, 2],
                    "Tamer 2 cap 1 (its stock), Tamer 3 cap 2"
                );
            }
            other => panic!("expected ChooseDigimonMulti, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![3, 3])), StepResult::Idle); // both from Tamer 3
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[1].stored_facedown().len(),
            1,
            "Tamer 2 untouched"
        );
        assert!(
            c.players[0].battle[2].stored_facedown().is_empty(),
            "Tamer 3 paid both"
        );
        assert_eq!(c.players[0].trash.len(), 2);
        assert_eq!(c.players[0].hand.len(), 1);
    }

    // Declining the gate pays nothing: stores untouched, no draw.
    #[test]
    fn trash_two_gate_declined_is_unpaid() {
        let reg = mb_registry();
        let mut e = Engine::new(mb_game(&[1, 1]), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[1].stored_facedown().len(), 1);
        assert_eq!(c.players[0].battle[2].stored_facedown().len(), 1);
        assert!(c.players[0].trash.is_empty());
        assert_eq!(c.players[0].hand.len(), 0);
    }

    // ─────────────────────── Ruling 57 (2026-08-27) invariant A ───────────────────────
    //
    // "Having no X" never becomes "X = 0". Ruling 56 settled the PLAY-COST comparison; ruling 57
    // extends the same reading to DP and LEVEL, and to the SUM axis.
    //
    // * DP — §2-5-3 (a DP-less card's DP cannot be changed at all), **Q6480** (Link DP does not
    //   give a DP-less Digimon a DP), **Q6267** (a DP genuinely reduced to 0 is a DIFFERENT state,
    //   one §17-1-3-1 deletes). So `NoDP != DP(0)`.
    // * LEVEL — §2-9-2 ("no Lv., or Lv.-, is no level"), **Q2807** (a "Lv.-" card cannot be chosen
    //   into a "Lv. totalling 4 or less" pick), **Q3796** (EX6-058: no level on the deleted Digimon
    //   ⇒ "trash cards equal to its level" trashes NOTHING).
    // * SUM — **Q856** (ST19-08: a Digi-Egg cannot be played by a play-cost-bounded effect because
    //   "Digi-Egg cards don't have play costs") read through the isomorphic Q2807 level sum.
    static R57_DP5000_NOLEVEL: CardDef = CardDef {
        number: "T-R57-DPONLY",
        name: "DP Only",
        card_type: CardType::Digimon,
        dp: CardNumber::new(5000),
        token: true, // no play cost, no level — the BT22-TOKEN shape
        ..CardDef::EMPTY
    };
    static R57_NODP_LV4: CardDef = CardDef {
        number: "T-R57-LVONLY",
        name: "Level Only",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY // no DP — the BT18-086 Lucemon: Larva shape
    };
    /// Neither DP nor level (BT13-007 / BT22-007 / EX-006 / EX6-006 are the four real ones).
    static R57_NOTHING: CardDef = CardDef {
        number: "T-R57-NONE",
        name: "No DP No Level",
        card_type: CardType::Digimon,
        token: true,
        ..CardDef::EMPTY
    };
    static R57_PICK: PromptRef = PromptRef::new("t", "t", "t", "t");

    /// An opponent board of `cards` (iids 10, 11, …); returns the iids and a live `Game`/`Registry`
    /// pair the caller keeps alive while it builds a `Ctx`.
    fn r57_board(cards: &[&'static str]) -> (Game, Registry, Vec<crate::Iid>) {
        let reg = Registry::new(vec![
            &R57_DP5000_NOLEVEL,
            &R57_NODP_LV4,
            &R57_NOTHING,
            &R56_COST3,
            &R56_NOCOST,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        let ids = cards
            .iter()
            .enumerate()
            .map(|(n, card)| {
                let iid = 10 + n as crate::Iid;
                g.players[1]
                    .battle
                    .push(Instance::new(iid, vec![(*card).to_string()]));
                iid
            })
            .collect();
        (g, reg, ids)
    }

    fn r57_ctx<'a>(g: &'a Game, reg: &'a Registry, answers: &'a [Answer]) -> Ctx<'a> {
        Ctx::test_new(
            g,
            reg,
            None,
            None,
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            answers,
            0,
        )
    }

    /// The single iid a forced (untied) extremum deletes, or `None` for "there is no extremum".
    fn r57_deleted(outcome: RunResult) -> Option<InstanceRef> {
        match outcome.expect("no pause: the extremum is unique or absent") {
            crate::OutcomeData::Sequence(ops) => match ops.as_slice() {
                [crate::OpData::Delete { iid }] => Some(iid.clone()),
                [] => None,
                other => panic!("expected one delete, got {other:?}"),
            },
            crate::OutcomeData::Nothing => None,
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // ── (4) DP extremes ──

    /// `DP 5000 / NoDP` → the 5000 one is BOTH the highest and the lowest DP Digimon: the DP-less
    /// one is not a 0 that would take "lowest".
    ///
    /// REVERT-PROOF: point the metric back at `|c, i| Some(c.dp(i))` and the LOWEST half
    /// deletes the DP-less Digimon instead.
    #[test]
    fn r57_dp_extremes_skip_the_dp_less_digimon() {
        let (g, reg, ids) = r57_board(&["T-R57-DPONLY", "T-R57-LVONLY"]);
        let answers: [Answer; 0] = [];
        let ctx = r57_ctx(&g, &reg, &answers);
        let with_dp = ids[0];
        assert_eq!(
            r57_deleted(super::delete_one_highest_opponent(
                &ctx,
                |c, i| c.dp(&i),
                &R57_PICK
            )),
            Some(ctx.game.test_reference(with_dp)),
            "the only Digimon that HAS DP is the highest"
        );
        assert_eq!(
            r57_deleted(super::delete_one_lowest_opponent(
                &ctx,
                |c, i| c.dp(&i),
                &R57_PICK
            )),
            Some(ctx.game.test_reference(with_dp)),
            "and the lowest — §2-5-3 / Q6267: no DP is not DP 0"
        );
    }

    /// `NoDP / NoDP` → neither a highest nor a lowest DP Digimon EXISTS (the Q6025 shape, on the
    /// DP axis). Nothing is deleted.
    #[test]
    fn r57_two_dp_less_digimon_have_no_dp_extreme() {
        let (g, reg, _) = r57_board(&["T-R57-LVONLY", "T-R57-LVONLY"]);
        let answers: [Answer; 0] = [];
        let ctx = r57_ctx(&g, &reg, &answers);
        assert_eq!(
            r57_deleted(super::delete_one_highest_opponent(
                &ctx,
                |c, i| c.dp(&i),
                &R57_PICK
            )),
            None
        );
        assert_eq!(
            r57_deleted(super::delete_one_lowest_opponent(
                &ctx,
                |c, i| c.dp(&i),
                &R57_PICK
            )),
            None
        );
    }

    // ── (5) LEVEL extremes ──

    /// `Lv.4 / no level` → the levelled one is both the highest and the lowest.
    #[test]
    fn r57_level_extremes_skip_the_level_less_digimon() {
        let (g, reg, ids) = r57_board(&["T-R57-LVONLY", "T-R57-DPONLY"]);
        let answers: [Answer; 0] = [];
        let ctx = r57_ctx(&g, &reg, &answers);
        let levelled = ids[0];
        assert_eq!(
            r57_deleted(super::delete_one_highest_opponent(
                &ctx,
                |c, i| c.level(&i),
                &R57_PICK
            )),
            Some(ctx.game.test_reference(levelled))
        );
        assert_eq!(
            r57_deleted(super::delete_one_lowest_opponent(
                &ctx,
                |c, i| c.level(&i),
                &R57_PICK
            )),
            Some(ctx.game.test_reference(levelled)),
            "Q2807: a level-less card is outside the level continuum, not at its bottom"
        );
    }

    /// THE case the old `i32::MAX` sentinel got wrong: with NOTHING on the board carrying a level,
    /// every candidate tied at the sentinel and the effect deleted one of them. There is no lowest
    /// (nor highest) level at all, so nothing happens.
    ///
    /// REVERT-PROOF: restore the metric to
    /// `Some(top_card_def(..).map_or(CardNumber::ABSENT, |d| d.effective_level()).map(|l| l as i32).unwrap_or(i32::MAX))`
    /// and this deletes a level-less Digimon.
    #[test]
    fn r57_a_board_with_no_levels_has_no_level_extreme() {
        let (g, reg, _) = r57_board(&["T-R57-DPONLY", "T-R57-NONE"]);
        let answers: [Answer; 0] = [];
        let ctx = r57_ctx(&g, &reg, &answers);
        assert_eq!(
            r57_deleted(super::delete_one_lowest_opponent(
                &ctx,
                |c, i| c.level(&i),
                &R57_PICK
            )),
            None,
            "no levelled Digimon on the board ⇒ no lowest level exists"
        );
        assert_eq!(
            r57_deleted(super::delete_one_highest_opponent(
                &ctx,
                |c, i| c.level(&i),
                &R57_PICK
            )),
            None
        );
    }

    // ── (1) The play-cost SUM axis ──

    /// BT8-105's shape: "your opponent's Digimon whose play costs add up to 15 or less" over a
    /// board of `A` (no play cost) and `B` (play cost 3). Q856 / Q2807: `A` cannot be an ADDEND, so
    /// it is not offered — the only non-empty legal answer is `[B]`, not `[A]` and not `[A, B]`.
    ///
    /// REVERT-PROOF: put the `unwrap_or(0)` back in `Ctx::sum_axis_value` (and drop the
    /// play-cost arm of `choose_sum_capped`'s `retain`) and `A` reappears in `options`.
    #[test]
    fn r57_a_cost_less_member_is_not_an_addend_of_a_play_cost_budget() {
        let (g, reg, ids) = r57_board(&["T-R56-N", "T-R56-3"]);
        let answers: [Answer; 0] = [];
        let ctx = r57_ctx(&g, &reg, &answers);
        let (costless, three) = (ids[0], ids[1]);
        let pending = ctx
            .pick_from_iids_sum_capped_play_cost_prompt(
                ids.iter()
                    .map(|&iid| ctx.game.test_reference(iid))
                    .collect(),
                15,
                &R57_PICK,
            )
            .expect_err("a non-empty pool always asks");
        match pending.0.kind.selection_kind() {
            DecisionKind::ChooseDigimonSumCapped { options, .. } => assert_eq!(
                options.as_slice(),
                [three],
                "the cost-less Digimon is not a candidate at all"
            ),
            other => panic!("expected a sum-capped pick, got {other:?}"),
        }
        // And the recorded answer is re-validated against the same pool: naming the cost-less one
        // is rejected (the pick is raised again) while naming the priced one is accepted.
        let refused = [Answer::Iids(vec![costless])];
        let ctx = r57_ctx(&g, &reg, &refused);
        assert!(
            ctx.pick_from_iids_sum_capped_play_cost_prompt(
                ids.iter()
                    .map(|&iid| ctx.game.test_reference(iid))
                    .collect(),
                15,
                &R57_PICK
            )
            .is_err(),
            "a cost-less member cannot be spent out of the budget"
        );
        let accepted = [Answer::Iids(vec![three])];
        let ctx = r57_ctx(&g, &reg, &accepted);
        assert_eq!(
            ctx.pick_from_iids_sum_capped_play_cost_prompt(
                ids.iter()
                    .map(|&iid| ctx.game.test_reference(iid))
                    .collect(),
                15,
                &R57_PICK
            )
            .expect("the priced member fits the budget"),
            vec![ctx.game.test_reference(three)]
        );
    }
    #[test]
    fn action_authority_filters_and_routes_the_same_physical_hand_card() {
        use super::PlayUsePermission::{PlayOnly, PlayOrUse, UseOnly};
        let reg = registry();
        let g = game_with(
            &[
                "T-POPT", "T-PDIGI", "T-PDUAL", "T-GIVER", "T-FILL", "T-POPT",
            ],
            true,
        );
        for (permission, expected, hand_indices) in [
            (
                PlayOnly,
                vec!["T-PDIGI", "T-GIVER", "T-FILL"],
                vec![1, 3, 4],
            ),
            (UseOnly, vec!["T-POPT", "T-PDUAL", "T-POPT"], vec![0, 2, 5]),
            (
                PlayOrUse,
                vec![
                    "T-POPT", "T-PDIGI", "T-PDUAL", "T-GIVER", "T-FILL", "T-POPT",
                ],
                vec![0, 1, 2, 3, 4, 5],
            ),
        ] {
            let ctx = r57_ctx(&g, &reg, &[]);
            let pending = super::play_or_use_discounted_step(
                &ctx,
                &mut vec![],
                permission,
                |_| true,
                2,
                &G_PICK,
            )
            .unwrap_err();
            let DecisionKind::ChooseCards {
                options, min, max, ..
            } = &pending.0.kind
            else {
                panic!("card pick");
            };
            assert_eq!(options, &expected);
            assert_eq!((*min, *max), (0, 1));
            for (pos, hand_index) in hand_indices.into_iter().enumerate() {
                let answers = [Answer::Indices(vec![pos])];
                let ctx = r57_ctx(&g, &reg, &answers);
                let mut ops = vec![];
                super::play_or_use_discounted_step(
                    &ctx,
                    &mut ops,
                    permission,
                    |_| true,
                    2,
                    &G_PICK,
                )
                .unwrap();
                match ops.as_slice() {
                    [
                        crate::OpData::UseOptionFree {
                            source: crate::OptionUseSourceData::Hand(idx),
                            payment: Payment::PrintedCost { discount: 2 },
                            waive_color: false,
                            ..
                        },
                    ] => {
                        assert!(matches!(hand_index, 0 | 2 | 5));
                        assert_eq!(*idx, hand_index);
                    }
                    [
                        crate::OpData::PlayCardFromZone {
                            index,
                            payment: Payment::PrintedCost { discount: 2 },
                            ..
                        },
                    ] => {
                        assert!(matches!(hand_index, 1 | 3 | 4));
                        assert_eq!(*index, hand_index);
                    }
                    _ => panic!("wrong action or payment"),
                }
            }
            let answers = [Answer::Indices(vec![])];
            let mut ops = vec![];
            super::play_or_use_free(
                &r57_ctx(&g, &reg, &answers),
                &mut ops,
                permission,
                |_| true,
                &G_PICK,
            )
            .unwrap();
            assert!(ops.is_empty(), "declining never emits an action");
        }
        for permission in [PlayOnly, UseOnly, PlayOrUse] {
            let egg = CardDef {
                card_type: CardType::DigiEgg,
                ..CardDef::EMPTY
            };
            assert_eq!(permission.action_for(LiveCard::loose(&egg)), None);
        }
        for permission in [PlayOnly, UseOnly, PlayOrUse] {
            let g = game_with(&["T-POPT", "T-PDUAL"], false);
            let mut ops = vec![];
            super::gated_play_or_use_discounted(
                &(r57_ctx(&g, &reg, &[])).test_activation(),
                &mut ops,
                permission,
                |_| true,
                2,
                &G_GATE,
                &G_PICK,
            )
            .unwrap();
            assert!(
                ops.is_empty(),
                "neither action authority nor discounts waive colors"
            );
        }
    }
}

#[cfg(test)]
mod deck_privacy_tests {
    //! §3-1-2-2-1 "Neither player may look at the content or card order of these areas" + §3-2-2
    //! (the deck is a private area) for the two shared "A. Then, B" bodies: B's candidate list is
    //! the hand / trash A actually produced, never the deck cards A is about to move.
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-C449F",
        name: "Deckfillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DEVA: CardDef = CardDef {
        number: "T-C449D",
        name: "Devafillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };

    fn ctx_over<'a>(g: &'a Game, reg: &'a Registry, answers: &'a [Answer]) -> Ctx<'a> {
        Ctx::test_new(
            g,
            reg,
            Some(1),
            None,
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            answers,
            0,
        )
    }

    // `draw_one_then_trash_one`: the draw is step 1; with an empty hand step 2 finds nothing to
    // trash, however full the deck is.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&FILLER]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-C449F".into(), "T-C449F".into()];
        let answers = [Answer::Indices(vec![0])];
        let ctx = ctx_over(&g, &reg, &answers);
        let crate::OutcomeData::ThenSequence { ops, then } =
            draw_one_then_trash_one(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }

    // `trash_top_then_return_from_trash`: the mill is step 1; with an empty trash step 2 has no
    // return candidate, even though the deck is full of matching cards (Q749 makes a milled card a
    // legal target only once it is really in the trash).
    #[test]
    fn the_return_pool_is_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&FILLER]);
        let mut g = Game::new();
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-C449F".into(); 3];
        let answers = [Answer::Indices(vec![0])];
        let ctx = ctx_over(&g, &reg, &answers);
        let crate::OutcomeData::ThenSequence { ops, then } =
            trash_top_then_return_from_trash(&ctx, 3, |d| {
                d.printed_card_type() == CardType::Digimon
            })
            .expect("no pause")
        else {
            panic!("expected the two-step mill-then-return shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashTopDeck { player: 0, n: 3 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "cards still in the deck are not return candidates"
        );
    }

    // `deva_draw_then_breed`: the draw is step 1; the breeding play picks out of the hand it
    // produced, so a [Deva] card still in the deck is not a candidate.
    #[test]
    fn the_breed_pool_is_the_hand_not_the_deck() {
        let reg = Registry::new(vec![&FILLER, &DEVA]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-C449D".into(); 2];
        let answers = [Answer::Bool(true)];
        let ctx = ctx_over(&g, &reg, &answers);
        let crate::OutcomeData::ThenSequence { ops, then } =
            deva_draw_then_breed(&ctx, const { &crate::TraitRef::test_exact("デーヴァ") })
                .expect("no pause")
        else {
            panic!("expected the two-step draw-then-breed shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a [Deva] card still in the deck is not a breeding candidate"
        );
    }

    #[test]
    fn occupied_breeding_still_keeps_the_deva_draw_as_step_one() {
        let reg = Registry::new(vec![&FILLER, &DEVA]);
        let mut g = Game::new();
        g.players[0].hand = vec!["T-C449D".into()];
        g.players[0].deck = vec!["T-C449F".into(); 2];
        g.players[0]
            .breeding
            .push(Instance::new(9, vec!["T-C449F".into()]));
        let answers: [Answer; 0] = [];
        let ctx = ctx_over(&g, &reg, &answers);

        let crate::OutcomeData::ThenSequence { ops, then } =
            deva_draw_then_breed(&ctx, const { &crate::TraitRef::test_exact("デーヴァ") })
                .expect("the draw never pauses")
        else {
            panic!("occupied breeding must not bypass the mandatory draw");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no optional prompt"),
                crate::OutcomeData::Nothing
            ),
            "the optional breeding play is skipped only after the draw step"
        );
    }

    // "＜Draw 1＞. Then, you may play 1 [Deva] …": the draw is mandatory and asks nothing, so step 1
    // never pauses. With no playable [Deva] in the hand the draw produced, the whole "you may"
    // clause is skipped — a question whose yes could do nothing is never asked.
    #[test]
    fn no_playable_deva_asks_nothing_at_all() {
        let reg = Registry::new(vec![&FILLER, &DEVA]);
        let mut g = Game::new();
        g.players[0].hand = vec!["T-C449F".into()]; // not a [Deva]
        g.players[0].deck = vec!["T-C449D".into(); 2];
        let answers: [Answer; 0] = [];
        let ctx = ctx_over(&g, &reg, &answers);
        let crate::OutcomeData::ThenSequence { ops, then } =
            deva_draw_then_breed(&ctx, const { &crate::TraitRef::test_exact("デーヴァ") })
                .expect("step 1 never pauses")
        else {
            panic!("expected the two-step draw-then-breed shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no question"),
                crate::OutcomeData::Nothing
            ),
            "no candidate, so no yes/no — the empty answer tape proves nothing was asked"
        );
    }

    // With a playable [Deva] the clause offers one optional card choice.
    // The choice lives in the continuation, so step 1 still resolves without pausing.
    #[test]
    fn a_playable_deva_uses_one_optional_choice() {
        let reg = Registry::new(vec![&FILLER, &DEVA]);
        let mut g = Game::new();
        g.players[0].hand = vec!["T-C449D".into()];
        g.players[0].deck = vec!["T-C449F".into(); 2];
        let answers: [Answer; 0] = [];
        let ctx = ctx_over(&g, &reg, &answers);
        let crate::OutcomeData::ThenSequence { ops, then } =
            deva_draw_then_breed(&ctx, const { &crate::TraitRef::test_exact("デーヴァ") })
                .expect("step 1 never pauses")
        else {
            panic!("expected the two-step draw-then-breed shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        // The only pause is the optional card choice.
        let applied = crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]);
        let Err(need) = then(&ctx, &applied) else {
            panic!("a playable [Deva] must raise the you-may question");
        };
        assert!(
            matches!(
                need.0.kind,
                DecisionKind::ChooseCards { min: 0, max: 1, .. }
            ),
            "the continuation offers the optional card: {:?}",
            need.0
        );
        // The chosen card completes the free breeding play.
        let yes = [Answer::Indices(vec![0])];
        let ctx = ctx_over(&g, &reg, &yes);
        let crate::OutcomeData::ThenSequence { then, .. } =
            deva_draw_then_breed(&ctx, const { &crate::TraitRef::test_exact("デーヴァ") })
                .expect("step 1 never pauses")
        else {
            panic!("expected the two-step draw-then-breed shape");
        };
        let played = then(&ctx, &applied).expect("the answer consumed");
        assert!(
            matches!(&played, crate::OutcomeData::Sequence(ops)
                            if matches!(ops.as_slice(), [crate::OpData::PlayHandCardToBreeding { player: 0, hand_index: 0, payment: Payment::WithoutPaying,
            }])),
            "the chosen [Deva] is played to the breeding area: {played:?}"
        );
    }

    // Declining is not declining the effect: the mandatory draw has already happened in step 1.
    #[test]
    fn declining_the_breed_still_draws() {
        let reg = Registry::new(vec![&FILLER, &DEVA]);
        let mut g = Game::new();
        g.players[0].hand = vec!["T-C449D".into()];
        g.players[0].deck = vec!["T-C449F".into(); 2];
        let no = [Answer::Indices(vec![])];
        let ctx = ctx_over(&g, &reg, &no);
        let crate::OutcomeData::ThenSequence { ops, then } =
            deva_draw_then_breed(&ctx, const { &crate::TraitRef::test_exact("デーヴァ") })
                .expect("step 1 never pauses")
        else {
            panic!("a declined you-may must still leave the draw as step 1");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no further question"),
                crate::OutcomeData::Nothing
            ),
            "no is no to the play only"
        );
    }
}

#[cfg(test)]
mod cost_offered_when_the_benefit_is_empty_tests {
    //! §15-7-5 (ruling 99, evidence A): a shared "by X, Y" body offers X whenever X itself is
    //! payable. Y having nothing to do is the player's call — the cost buys a trash-pile card, an
    //! `[On Deletion]` trigger, an empty slot — not a reason to withhold the question. Each case
    //! pins: the gate IS raised, answering yes really pays the cost, Y is skipped, and the §15-7-2
    //! "not executed" line ([`ClientEvent::ProcessingConditionUnmet`]) is NOT emitted — that
    //! sentence belongs to a cost that FAILED.
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-472-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// A plain Tamer holding the face-down cards the ST23 cost trashes.
    static STORE_TAMER: CardDef = CardDef {
        number: "T-472-ST",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// The shared `[End of Attack]` unsuspend body, hung on `When::Main` so a test can drive it
    /// directly — the body reads only `self_iid` and the board, never the event.
    static GD_UNSUSPEND: CardDef = CardDef {
        number: "T-472-GDU",
        name: "Unsuspendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &Capture::new(
                    |_, _| {
                        Ok(Some(
                            const { &crate::TraitRef::test_exact("グローイングドーン") },
                        ))
                    },
                    &GLOWING_DAWN_EOA_STAGES,
                )
                .stage(),
            },
        )],
        ..CardDef::EMPTY
    };
    /// The shared ST23-04/08 box with no independent first half — the trash cost and the
    /// discounted play/use alone.
    static GD_BOX: CardDef = CardDef {
        number: "T-472-GDB",
        name: "Dawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &Capture::new(
                    |_, _| {
                        Ok(Some(
                            const { &crate::TraitRef::test_exact("グローイングドーン") },
                        ))
                    },
                    &GLOWING_DAWN_COST_STAGES,
                )
                .stage(),
            },
        )],
        ..CardDef::EMPTY
    };
    /// The shared BT15 `[End of Your Turn]` box, on a TAMER so the Tamer is never itself a
    /// candidate for the "delete 1 of your Digimon" cost.
    static DM_ACTOR: CardDef = CardDef {
        number: "T-472-DM",
        name: "Mastertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &Capture::new(
                    |_, _| {
                        Ok(Some(
                            const { &crate::TraitRef::test_exact("ダークマスターズ") },
                        ))
                    },
                    &DARK_MASTERS_BREED,
                )
                .stage(),
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &FILLER,
            &STORE_TAMER,
            &GD_UNSUSPEND,
            &GD_BOX,
            &DM_ACTOR,
        ])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    /// A Tamer (iid 2) holding one stored face-down card — the ST23 cost's only payment source.
    fn stocked_tamer() -> Instance {
        let mut t = inst(2, "T-472-ST");
        t.push_facedown_bottom("T-472-F".into());
        t
    }

    fn unmet(e: &Engine) -> bool {
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
    }

    /// The gate is raised even though the host is ALREADY unsuspended, so the unsuspend it buys
    /// can do nothing. Paying really trashes the stored card.
    #[test]
    fn the_unsuspend_cost_is_offered_to_an_already_unsuspended_host() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, "T-472-GDU")); // unsuspended
        g.players[0].battle.push(stocked_tamer());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(
            d.kind.selection_kind(),
            DecisionKind::ChooseDigimon { .. }
        ));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle[1].stored_facedown().is_empty(),
            "the cost was paid"
        );
        assert_eq!(c.players[0].trash, vec!["T-472-F".to_string()]);
        assert!(!c.players[0].battle[0].suspended, "still unsuspended");
        assert!(!unmet(&e), "the cost was executed — no §15-7-2 line");
    }

    /// The same gate with an EMPTY hand: nothing the discounted play/use could land, and the
    /// cost is still offered.
    #[test]
    fn the_glowing_dawn_trash_is_offered_with_nothing_to_play() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, "T-472-GDB"));
        g.players[0].battle.push(stocked_tamer());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "an empty hand does not silence the cost"
        );
        assert!(matches!(
            e.decision().map(|d| d.kind.selection_kind()),
            Some(DecisionKind::ChooseDigimon { .. })
        ));
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::Idle,
            "the post-cost play asks nothing — there is no candidate"
        );
        let c = e.committed();
        assert!(c.players[0].battle[1].stored_facedown().is_empty());
        assert_eq!(c.players[0].trash, vec!["T-472-F".to_string()]);
        assert!(!unmet(&e));
    }

    /// The BT15 breeding box with an OCCUPIED breeding area and no [Dark Masters] card in hand:
    /// the sacrifice is still offered (its own `[On Deletion]` triggers are why a player might
    /// want it), and paying really deletes.
    #[test]
    fn the_dark_masters_sacrifice_is_offered_with_no_landing_spot() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, "T-472-DM"));
        g.players[0].battle.push(inst(3, "T-472-F")); // the only delete candidate
        g.players[0].breeding.push(inst(4, "T-472-F")); // breeding is NOT empty
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the delete cost is payable, so the gate is asked"
        );
        assert!(matches!(
            e.decision().map(|d| d.kind.selection_kind()),
            Some(DecisionKind::ChooseDigimon { .. })
        ));
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![3])),
            StepResult::Idle,
            "the post-cost play asks nothing — breeding is full and the hand holds no [Dark Masters]"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 3),
            "the sacrifice really happened"
        );
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "the occupied breeding area is untouched"
        );
        assert!(!unmet(&e));
    }
}

#[cfg(test)]
pub fn play_reveal_fixture(
    mut game: Game,
    registry: &Registry,
    card: &str,
    answers: Vec<Answer>,
) -> Game {
    game.players[0].hand = vec![card.into()];
    game.memory = 10;
    let mut engine = Engine::new(game, registry);
    let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
    let mut answers = answers.into_iter();
    let mut decision_steps = 0;
    while result == StepResult::AwaitDecision {
        decision_steps += 1;
        assert!(decision_steps <= 32, "decision loop did not advance");
        let decision = engine.decision().expect("pending decision");
        let answer = match decision.kind.selection_kind() {
            DecisionKind::OrderCards {
                selected,
                constraints,
                ..
            } => Answer::Indices(
                constraints
                    .complete_order(selected, &[])
                    .expect("legal order"),
            ),
            _ => answers.next().expect("fixture answer"),
        };
        result = engine.answer_choice(answer);
    }
    assert_eq!(result, StepResult::Idle);
    engine.committed().clone()
}

/// Drive unconstrained placement ordering through real, recorded answers.
#[cfg(test)]
fn finish_reveal_order(engine: &mut Engine<'_>, mut result: StepResult) -> StepResult {
    let mut decision_steps = 0;
    while result == StepResult::AwaitDecision {
        decision_steps += 1;
        assert!(decision_steps <= 32, "decision loop did not advance");
        let Some(decision) = engine.decision() else {
            break;
        };
        let DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        } = &decision.kind
        else {
            break;
        };
        let order = constraints
            .complete_order(selected, selected)
            .expect("valid default placement order");
        result = engine.answer_choice(Answer::Indices(order));
    }
    result
}

#[cfg(test)]
pub fn act_with_reveal_order(engine: &mut Engine<'_>, action: Action) -> StepResult {
    let result = engine.act(action);
    finish_reveal_order(engine, result)
}

#[cfg(test)]
pub fn resume_with_reveal_order(engine: &mut Engine<'_>, answer: Answer) -> StepResult {
    let result = engine.answer_choice(answer);
    finish_reveal_order(engine, result)
}

#[cfg(test)]
pub fn act_with_placement_order(engine: &mut Engine<'_>, action: Action) -> StepResult {
    act_with_reveal_order(engine, action)
}

#[cfg(test)]
pub fn resume_with_placement_order(engine: &mut Engine<'_>, answer: Answer) -> StepResult {
    resume_with_reveal_order(engine, answer)
}

/// Card behavior fixtures opt into the UI's default; ordering contracts answer explicitly.
#[cfg(test)]
#[track_caller]
pub fn act_scripted_with_placement_order(e: &mut Engine, action: Action, script: &[Answer]) {
    drive_scripted(e, action, script, |_| {}, true);
}

/// Keep the selected source and its payable printed digivolution route paired.
pub fn digivolve_self_hand_or_trash_with_trait(
    ctx: &ActivationCtx,
    trait_query: &'static crate::TraitRef,
    requirements: &crate::EvolutionRef,
    gate: &PromptRef,
    pick: &PromptRef,
) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = requirements.mode();
    let payment = Payment::PrintedCost { discount: 0 };
    let mut candidates = Vec::new();
    for zone in [CardZone::Hand, CardZone::Trash] {
        let slots = ctx.effect_digivolve_candidates(
            &host,
            zone,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|c| c.is_digimon_card() && trait_query.matches(&c),
        );
        for index in slots {
            let payable = if zone == CardZone::Hand {
                ctx.printed_hand_digivolution_payment_allows(&host, index, &payment)
            } else {
                ctx.trash_digivolution_payment_allows(&host, index, &payment)
            };
            let card = if zone == CardZone::Hand {
                ctx.game.own_hand().get(index)
            } else {
                ctx.game.trash(ctx.controller).get(index)
            };
            if let Some(card) = card.filter(|_| payable) {
                candidates.push((zone, index, card.clone()));
            }
        }
    }
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(gate, |selection| {
        let chosen = selection.pick_from_cards_zoned_prompt(
            candidates.iter().map(|(_, _, c)| c.clone()).collect(),
            candidates.iter().map(|(z, _, _)| *z).collect(),
            1,
            1,
            pick,
        )?;
        let Some((zone, index, _)) = chosen.first().and_then(|i| candidates.get(*i)) else {
            return Ok(Outcome::Nothing);
        };
        let op = if *zone == CardZone::Trash {
            Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: host,
                trash_index: *index,
                payment,
                requirements: mode,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }
        } else {
            Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: host,
                hand_index: *index,
                payment,
                requirements: mode,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Optional processing after an effect has already activated.
pub fn free_play_or_use_from_zones(
    ctx: &Ctx,
    zones: &[Zone],
    permission: PlayUsePermission,
    eligible: impl Fn(LiveCard<'_>) -> bool,
    pick: &PromptRef,
) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use(
        ctx,
        zones,
        &mut ops,
        permission,
        eligible,
        None,
        Ask::None,
        pick,
    )?;
    Ok(ops_or_nothing(ops))
}

/// A paid hand evolution chooses a legal host and destination on the current board.
pub fn digivolve_one_from_hand_step(
    ctx: &Ctx,
    payment: DigivolvePayment,
    requirements: &crate::EvolutionRef,
    accept: impl Fn(LiveCard<'_>) -> bool,
    offer: &PromptRef,
    host_prompt: &PromptRef,
    card_prompt: &PromptRef,
) -> RunResult {
    let mode = requirements.mode();
    let pairs = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter_map(|host| {
            let slots = ctx
                .effect_digivolve_candidates(
                    &host,
                    CardZone::Hand,
                    &mode,
                    LineScope::PrintedRequirements,
                    None,
                    &accept,
                )
                .into_iter()
                .filter(|i| ctx.printed_hand_digivolution_payment_allows(&host, *i, &payment))
                .collect::<Vec<_>>();
            (!slots.is_empty()).then_some((host, slots))
        })
        .collect::<Vec<_>>();
    if pairs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.optional_selection(offer, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(
                pairs.iter().map(|(h, _)| h.clone()).collect(),
                1,
                1,
                host_prompt,
            )?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((_, slots)) = pairs.iter().find(|(h, _)| h == &host) else {
            return Ok(Outcome::Nothing);
        };
        let cards = slots
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, card_prompt)?
            .first()
            .and_then(|i| slots.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index: index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

#[cfg(test)]
pub fn choice_obligation_game(memory: i32, next_iid: crate::Iid) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 6;
    game.memory = memory;
    game.next_iid = next_iid;
    game
}

#[cfg(test)]
pub fn choice_obligation_seat(mut game: Game, seat: Pid) -> Game {
    if seat == 1 {
        game.players.swap(0, 1);
        game.turn = 1 - game.turn;
        game.memory = -game.memory;
    }
    game
}

#[cfg(test)]
pub fn choice_obligation_until(
    engine: &mut Engine<'_>,
    mut result: StepResult,
    label: &PromptText,
) -> StepResult {
    for _ in 0..64 {
        if result != StepResult::AwaitDecision {
            return result;
        }
        let decision = engine.decision().expect("pending decision");
        if decision.prompt.label.as_ref() == Some(label) {
            return result;
        }
        let answer = match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        };
        result = resume_with_placement_order(engine, answer);
    }
    panic!("benefit was never reached");
}

#[cfg(test)]
pub fn choice_obligation_decline(engine: &mut Engine<'_>, registry: &Registry) -> StepResult {
    let decision = engine.decision().expect("benefit decision");
    let answer = match &decision.kind {
        DecisionKind::Optional { .. } => Answer::Optional(None),
        _ => match decision.kind.selection_kind() {
            DecisionKind::ChooseCards { .. } => Answer::Indices(vec![]),
            DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![]),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
            other => panic!("unexpected benefit selection: {other:?}"),
        },
    };
    let saved = serde_json::to_string(&engine.snapshot()).expect("serialize benefit pause");
    let mut restored = Engine::restore(
        serde_json::from_str(&saved).expect("restore benefit pause"),
        registry,
    );
    assert_eq!(restored.decision(), engine.decision());
    let expected = resume_with_placement_order(engine, answer.clone());
    assert_eq!(resume_with_placement_order(&mut restored, answer), expected);
    assert_eq!(
        serde_json::to_value(restored.committed()).unwrap(),
        serde_json::to_value(engine.committed()).unwrap()
    );
    assert_eq!(restored.events(), engine.events());
    let actions = |engine: &Engine<'_>| {
        engine
            .completed_steps()
            .iter()
            .map(|step| {
                (
                    step.actor,
                    step.turn_count,
                    serde_json::to_value(&step.action).unwrap(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(actions(&restored), actions(engine));
    expected
}
