use super::*;
use crate::cards::prelude::{Event, Op, Outcome, PendingReplacement, Replace};

/// §15-7: pay the suspend cost before reducing this hand card's digivolution cost.
pub fn digisorption(
    ctx: &IncomingDigivolutionCtx,
    reduce: i32,
    gate: &PromptRef,
    pick: &PromptRef,
) -> RunResult {
    // The IN-HAND card this ＜Digisorption＞ is printed on: the effect that does the suspending, so
    // it answers both "may NEW-7 widen this pool" (it prints the keyword) and "whose effect is this"
    // for the §15-15-5 gate below.
    let Event::WouldDigivolve { into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.digivolving_digimon_sources().is_empty() {
        return Ok(Outcome::Nothing);
    }
    let skill = ctx.registry.raw().get(into);
    // NEW-7 (BT3-056 Ceresmon): your Digimon, WIDENED to the opponent's while a live
    // Ceresmon offers it on your turn — and only because `skill` prints ＜Digisorption＞.
    let cands = digisorption_suspend_candidates(
        ctx.runtime_board(),
        ctx.registry.raw(),
        ctx.controller,
        skill,
        ctx.rules_source(),
    );
    let opponent_available = digisorption_opponent_suspend_available(
        ctx.runtime_board(),
        ctx.registry.raw(),
        ctx.controller,
    );
    let gate = if opponent_available {
        &DIGISORPTION_OPPONENT_GATE
    } else {
        gate
    };
    if cands.is_empty() || !ctx.activation_gate(gate)? {
        return Ok(Outcome::Nothing);
    }
    let pick = if opponent_available {
        &DIGISORPTION_OPPONENT_PICK
    } else {
        pick
    };
    let cands = cands.into_iter().map(|iid| ctx.game.expose(iid)).collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, pick)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Prevent(PendingReplacement {
        cost_sequence: vec![Op::SuspendForDigisorption { iid }],
        replace: Replace::ReduceDigivolveCost(reduce),
    }))
}

/// The suspend-cost candidate pool for a "suspend 1 of your Digimon" digivolve-cost reduction, from
/// `controller`'s point of view. The pool STARTS as `controller`'s own field Digimon, exactly as
/// every such card is worded, and is widened to the opponent's ONLY by NEW-7 below.
///
/// `skill_source` is the card printing the effect that is about to suspend — the widen is derived
/// from ITS printed text, not from the caller's memory of which window it is in. BT3-056 Ceresmon
/// reads "When suspending Digimon **for a ＜Digisorption＞ skill**, you may suspend your opponent's
/// Digimon instead" (JA: 自分の**≪吸収進化≫**でレストさせるデジモンを相手のデジモンにできる), so a
/// suspend that is not part of a ＜Digisorption＞ skill is none of Ceresmon's business. BT3-103's
/// window ("suspend 1 of your Digimon, reduce the digivolve cost by 5") prints no such keyword and
/// therefore keeps an own-side-only pool — passing its `CardDef` here is what says so.
///
/// Taking the card rather than a bool is deliberate: a bool would put the ruling back in the
/// caller's hands (bug was exactly a caller inheriting a widen it had no right to), and
/// the printed ＜Digisorption＞ icon is a fact the registry already carries.
pub(in crate::internals) fn digisorption_suspend_candidates(
    game: Board<'_>,
    registry: &Registry,
    controller: Pid,
    skill_source: Option<&CardDef>,
    rules_source: Option<crate::sim::EffectSource<'_>>,
) -> Vec<Iid> {
    let mut cands = game.legal(registry, &Filter::your_digimon(), controller);
    if is_digisorption_skill(skill_source)
        && digisorption_opponent_suspend_available(game, registry, controller)
    {
        cands.extend(game.legal(registry, &Filter::opponent_digimon(), controller));
    }
    cands.retain(|&iid| can_pay_suspend(game, registry, controller, rules_source, iid));
    cands
}

/// Does `def` print ＜Digisorption＞? The one machine-readable answer to "is this suspend part of a
/// ＜Digisorption＞ skill", read off the `Property::Digisorption` icon the keyword's own cards carry
/// (`CardDef::properties`, via the one `has_digisorption` predicate) — 9 cards corpus-wide, none of
/// them the BT3-103 window. (EX1-071's window pays a trash cost and never reaches this pool.)
/// `None` (a source outside the registry) is not a ＜Digisorption＞ skill: fail CLOSED, since the
/// only thing this unlocks is taking an opponent's Digimon.
fn is_digisorption_skill(def: Option<&CardDef>) -> bool {
    def.is_some_and(crate::has_digisorption)
}

/// Available, unspent permission for this player's Digisorption selection.
pub fn digisorption_opponent_suspend_available(
    game: Board<'_>,
    registry: &Registry,
    controller: Pid,
) -> bool {
    game.digisorption_opponent_available(registry, controller)
}

use crate::decision::prompt::catalog::engine_card_def_digisorption::DIGISORPTION_OPPONENT_GATE;
use crate::decision::prompt::catalog::engine_card_def_digisorption::DIGISORPTION_OPPONENT_PICK;

/// A printed cost installed for the next matching digivolution this turn.
#[derive(Debug, serde::Serialize)]
pub struct NextDigivolutionCost {
    pub clause: CostClauseId,
    pub color: Option<Color>,
    pub reduce: i32,
    pub gate: &'static PromptRef,
    pub pick: &'static PromptRef,
    pub cost: DigisorptionCost,
}

/// Only a registered stage can issue this delayed payment.
#[derive(Clone, Debug, serde::Serialize)]
pub struct PendingDigisorptionWindow {
    pub(in crate::internals) declaration: &'static NextDigivolutionCost,
}

impl NextDigivolutionCost {
    pub(super) fn install(&'static self) -> Outcome {
        Outcome::Sequence(vec![Op::SetNextDigisorptionWindow {
            window: PendingDigisorptionWindow { declaration: self },
        }])
    }
}
