//! `legal_actions`: enumerate the current player's legal top-level [`Action`]s, for a
//! server/UI to render without re-deriving any rules.
//!
//! Candidate qualification and payment preparation are shared with actual execution.
//! The enumerator supplies candidate pools; it does not independently predict which
//! Would costs can be paid. Unknown future processing stays available to resolve.

use serde::{Deserialize, Serialize};

use crate::sim::{Reader, Sim};
use crate::{Action, AttackTarget, Game, Iid, LinkSource, Phase, Registry};

/// The memory cost a legal [`Action`] would pay, as the engine computes it at execution
/// time (board-conditional reductions / surcharges included) — so a UI can preview "how
/// much does this cost / where does the marker land" BEFORE the player commits. `min ==
/// max` for a fully-determined cost; they differ when the cost depends on choices made
/// after the action starts (a multi-line digivolve's line pick, a DigiXros's material
/// count). Interactive pay-to-reduce windows (§15-8-5 would-be-played / §8-1-2-4
/// would-digivolve / §10-1-2-3 would-link / §9-1 would-use) resolve after the action is
/// taken, so they are NOT folded in — the preview shows the pre-window cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionCost {
    pub min: i32,
    pub max: i32,
}

impl ActionCost {
    pub(crate) fn exact(cost: i32) -> Self {
        ActionCost {
            min: cost,
            max: cost,
        }
    }
}

/// The [`ActionCost`] preview for each of `actions`, index-aligned with the input (a
/// caller zips it with the `legal_actions` list it already holds). `None` = the action
/// pays no memory cost (attack / pass / phase advance / `[Main]` activations), or the
/// cost cannot be derived (out-of-range indices — treated as cost-free, mirroring the
/// executor's no-op stance).
pub fn action_costs(
    game: &Game,
    registry: &Registry,
    actions: &[Action],
) -> Result<Vec<Option<ActionCost>>, crate::EngineFault> {
    crate::state::query_board_cached(game, game.turn, registry, |board| {
        let sim = Reader::on(board, registry);
        actions.iter().map(|a| sim.action_cost(a)).collect()
    })
}

/// All legal top-level [`Action`]s for the player to act (the turn player) in `game`.
///
/// Assumes a started, **committed** game with no in-flight decision (during pregame
/// mulligan or while a [`crate::Decision`] is pending the engine drives the flow via
/// `Engine::begin`/`resume`, not this). Returns:
/// - `[]` when the game is already won;
/// - `[AdvancePhase]` outside the Main phase (hatching / moving a Digimon out of the
///   Breeding area are advance-phase decisions, not top-level actions);
/// - in the Main phase: `Pass` plus every legal play / digivolve /
///   link / option / activation / attack / DNA / burst / app-fusion, and a DigiXros
///   **initiator** per eligible hand card (the material subset is combinatorial, so the
///   UI assembles materials and `digixros` re-validates them — see
///   [`Reader::can_initiate_digixros`]).
pub fn legal_actions(game: &Game, registry: &Registry) -> Result<Vec<Action>, crate::EngineFault> {
    crate::state::query_board_cached(game, game.turn, registry, |board| {
        actions_on(board, registry)
    })
}

fn actions_on(board: crate::Board<'_>, registry: &Registry) -> Vec<Action> {
    let game = board.raw();
    if game.result.is_some() {
        return Vec::new();
    }
    let p = game.turn;
    if p >= 2 {
        return Vec::new(); // out-of-range turn id (defensive) → no actions
    }
    if game.phase != Phase::Main {
        return vec![Action::AdvancePhase];
    }

    // Reader supplies qualification without cloning each candidate board. Qualified
    // declarations then share the executor's actual preparation payability check.
    let sim = Reader::on(board, registry);

    let own: Vec<Iid> = game.players[p].battle.iter().map(|i| i.iid).collect();
    // §3-4-6 / §8-1: digivolution may also target a breeding-area Digimon (raising the egg
    // up its line). Attack / link / activate / DNA etc. stay battle-only.
    let own_breeding: Vec<Iid> = game.players[p].breeding.iter().map(|i| i.iid).collect();
    let opp: Vec<Iid> = game.players[1 - p].battle.iter().map(|i| i.iid).collect();
    let hand_len = game.players[p].hand.len();

    // `Pass` is the ONE turn-ending control in Main — `can_pass` is exactly
    // "phase == Main", and `AdvancePhase` here was a pure no-op whenever memory had not
    // crossed (§6-6-4 postpone), differing from `Pass` in nothing else (both force the
    // §16-16 end). The FE already hid it; offering it only baited bots into no-op turns
    // (three empty log entries guard ⑤ round). Non-Main phases keep
    // `AdvancePhase` as their sole control (incl. the chain-guard escape).
    let mut out = Vec::new();
    if sim.can_pass() {
        out.push(Action::Pass);
    }

    // Per hand card: play, use-as-option, activate a `[Hand][Main]`, initiate a DigiXros.
    for idx in 0..hand_len {
        if sim.can_play_from_hand(p, idx)
            && Sim::hand_play_prefix_payable(game, registry, p, idx, &[])
        {
            out.push(Action::PlayFromHand { player: p, idx });
        }
        if sim.can_use_option(p, idx) {
            out.push(Action::UseOption {
                player: p,
                hand_idx: idx,
            });
        }
        // M7: a Digimon card's `[Hand][Main]` activation (BT9-029/042/054).
        if sim.can_activate_hand_main(p, idx) {
            out.push(Action::ActivateHandMain {
                player: p,
                hand_idx: idx,
            });
        }
        if sim.can_initiate_digixros(p, idx) {
            out.push(Action::DigiXros {
                player: p,
                hand_idx: idx,
                materials: Vec::new(),
            });
        }
        // M1 §7-3: surface an Assembly initiation template (the UI fills the trash picks; the
        // material fit is re-validated in `Sim::assembly`) — mirrors the DigiXros surfacing above.
        if sim.can_initiate_assembly(p, idx) {
            out.push(Action::Assembly {
                player: p,
                hand_idx: idx,
                trash_indices: Vec::new(),
            });
        }
    }

    // `[Main]` activation per own field instance. M2: also over the BREEDING area — a
    // `main_in_breeding` card (＜Training＞ / Negamon `{Breeding}[Main]`) is activatable while raising
    // (`can_activate_main` gates breeding hosts on the opt-in; §3-4-7 keeps every other card dormant).
    for &iid in own.iter().chain(own_breeding.iter()) {
        if sim.can_activate_main(iid) {
            out.push(Action::ActivateMain { iid });
        }
    }

    // M13 (BT24-076; retro BT20-096): a `{Trash}[Main]` activation per own trash card
    // (Q5653 — activated while the card sits in the trash; the trash-zone ActivateHandMain mirror).
    for trash_idx in 0..game.players[p].trash.len() {
        if sim.can_activate_trash_main(p, trash_idx) {
            out.push(Action::ActivateTrashMain {
                player: p,
                trash_idx,
            });
        }
    }

    // Digivolve: hand card × own field target (battle OR breeding area).
    for idx in 0..hand_len {
        for &target in own.iter().chain(own_breeding.iter()) {
            if sim.can_digivolve(p, idx, target) {
                out.push(Action::Digivolve {
                    player: p,
                    hand_idx: idx,
                    target,
                });
            }
        }
    }

    // Link (§10-1-1): a hand `[Link]` card OR one of your battle cards (whose TOP declares
    // a `[Link]` box) × own battle Digimon (the breeding area can't hold link cards). The
    // self-pair (battle source == target) is rejected by the shared predicate.
    for idx in 0..hand_len {
        for &target in &own {
            let source = LinkSource::Hand(idx);
            if sim.can_link(p, source, target) {
                out.push(Action::Link {
                    player: p,
                    source,
                    target,
                });
            }
        }
    }
    for &battle in &own {
        for &target in &own {
            let source = LinkSource::Battle { battle };
            if sim.can_link(p, source, target) {
                out.push(Action::Link {
                    player: p,
                    source,
                    target,
                });
            }
        }
    }

    // DNA selects a material set; its legal top-to-bottom order is resolved during preparation.
    for (offset, &a) in own.iter().enumerate() {
        for &b in own.iter().skip(offset + 1) {
            for idx in 0..hand_len {
                if sim.can_dna_digivolve(p, idx, [a, b]) {
                    out.push(Action::DnaDigivolve {
                        player: p,
                        hand_idx: idx,
                        sources: [a, b],
                    });
                }
            }
        }
    }

    // Burst Digivolve: hand card × target × returned Tamer (both own field instances).
    for &target in &own {
        for &tamer in &own {
            if target == tamer {
                continue;
            }
            for idx in 0..hand_len {
                if sim.can_burst_digivolve(p, idx, target, tamer) {
                    out.push(Action::BurstDigivolve {
                        player: p,
                        hand_idx: idx,
                        target,
                        tamer,
                    });
                }
            }
        }
    }

    // §8-4: the shared matcher requires target == link_from: the host carries its own material.
    for &target in &own {
        for &link_from in &own {
            for idx in 0..hand_len {
                if sim.can_app_fusion(p, idx, target, link_from) {
                    out.push(Action::AppFusion {
                        player: p,
                        hand_idx: idx,
                        target,
                        link_from,
                    });
                }
            }
        }
    }

    // Attack: each own field Digimon vs the player or an opponent Digimon.
    for &attacker in &own {
        if sim.can_attack(attacker, AttackTarget::Player) {
            out.push(Action::Attack {
                attacker,
                target: AttackTarget::Player,
            });
        }
        for &t in &opp {
            if sim.can_attack(attacker, AttackTarget::Digimon(t)) {
                out.push(Action::Attack {
                    attacker,
                    target: AttackTarget::Digimon(t),
                });
            }
        }
    }

    out.retain(|action| Sim::declaration_payment_allows(game, registry, action));
    out
}
