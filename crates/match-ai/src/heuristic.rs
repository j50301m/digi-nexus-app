//! [`HeuristicBot`] (medium) — generic TCG priorities over the masked view.
//!
//! It scores each legal action by deck-agnostic principles (digivolve to raise DP, attack
//! favourably without trading down, develop the board, don't pass for free) and takes the best,
//! breaking ties randomly. It reads only the masked [`PlayerView`], so it can never see the
//! opponent's hand — opponent board DP is public and fair game.

use engine_core::{
    Action, Answer, AttackTarget, CardDef, Decision, DecisionKind, HandView, Iid, NoEffectReason,
    Pid, PlayerView, PromptText, Registry, WarningKind,
};

use crate::answer::{Scorer, construct_decision_answer};
use crate::brain::{BotBrain, BotChoice, BotInput};
use crate::rng::SplitMix64;

/// Medium difficulty.
pub struct HeuristicBot;

impl BotBrain for HeuristicBot {
    fn decide(
        &self,
        input: BotInput<'_>,
        registry: &Registry,
        rng: &mut SplitMix64,
    ) -> Option<BotChoice> {
        match input {
            BotInput::Act { view, legal } => {
                decide_act(view, legal, registry, rng).map(BotChoice::Act)
            }
            BotInput::Answer { view, decision } => {
                decide_answer(view, decision, rng).map(BotChoice::Answer)
            }
        }
    }
}

fn decide_act(
    view: &PlayerView,
    legal: &[Action],
    registry: &Registry,
    rng: &mut SplitMix64,
) -> Option<Action> {
    if legal.is_empty() {
        return None;
    }
    let me = view.viewer;
    let mut best: Option<(i64, Action)> = None;
    for a in legal {
        let score = score_action(a, view, me, registry);
        let take = match &best {
            None => true,
            Some((bs, _)) => score > *bs || (score == *bs && rng.bool()),
        };
        if take {
            best = Some((score, a.clone()));
        }
    }
    best.map(|(_, a)| a)
}

fn decide_answer(view: &PlayerView, decision: &Decision, rng: &mut SplitMix64) -> Option<Answer> {
    if let DecisionKind::ChooseMode { labels, .. } = &decision.kind
        && let Some(i) = preferred_mode(labels)
    {
        return Some(Answer::Number(i as i32));
    }
    // The leave-reaction menu — activate the FIRST option the next rule check would
    // not immediately undo (saving the Digimon is almost always worth a keyword cost); when
    // every option would be undone (a DpZero prevent the §17 re-check voids) or none exist,
    // decline rather than burn resources for nothing. moved that mark from a `futile`
    // field on each option to the shared warning list, keyed by option index.
    if let DecisionKind::ChooseReaction { options } = &decision.kind {
        let undone = |i: usize| {
            decision.prompt.warnings.iter().any(|w| {
                w.option == Some(i)
                    && w.kind == WarningKind::NoEffect(NoEffectReason::UndoneImmediately)
            })
        };
        let k = (0..options.len())
            .find(|&i| !undone(i))
            // decline (options.len() = activate-none sentinel)
            .unwrap_or(options.len());
        return Some(Answer::Number(k as i32));
    }
    let scorer = DpScorer::from_view(view);
    construct_decision_answer(decision, rng, Some(&scorer))
}

/// Prefer acting in a mode choice over doing nothing (e.g. breeding: hatch / move over
/// nothing). Falls through to the baseline (random) when no label hints at a better choice.
/// Matches on the `en` field: engine-system slugs are uniform across languages, and a
/// card-authored label's English text carries the same hints as before.
fn preferred_mode(labels: &[PromptText]) -> Option<usize> {
    // Case-insensitive: breeding labels are lowercase slugs ("hatch"/"nothing"), but a card's
    // mode labels are display text (e.g. "Hatch a Digi-Egg") — match both.
    if let Some(i) = labels
        .iter()
        .position(|l| l.en.to_lowercase().contains("hatch"))
    {
        return Some(i);
    }
    labels
        .iter()
        .position(|l| !l.en.is_empty() && !l.en.to_lowercase().contains("nothing"))
}

/// Prior-scale price of each memory point pushed past the §6-5 pass baseline. Sized so a
/// hard-play that overshoots by even a couple of points already ranks below `Pass`: the prior
/// only has to ORDER candidates (the search's `evaluate` does the precise pricing), and a body
/// the opponent gets a free extra turn to answer is not worth its DP.
const OVERPASS_PRIOR_W: i64 = 30;

/// The prior: what this action is worth on the board, minus the memory it concedes.
///
/// Shared with `search`, which uses it to rank candidate actions before spending replay budget
/// on them — one prior, two consumers. The two halves are also exposed separately because the
/// search must be able to re-rank a costly line WITHOUT hiding it (see `search::pick_actions`).
pub(crate) fn score_action(a: &Action, view: &PlayerView, me: Pid, registry: &Registry) -> i64 {
    action_value(a, view, me, registry) - action_penalty(a, view, me, registry)
}

/// The board value of `a`, ignoring what it costs — deck-agnostic priorities only.
pub(crate) fn action_value(a: &Action, view: &PlayerView, me: Pid, registry: &Registry) -> i64 {
    match a {
        Action::Digivolve {
            hand_idx, target, ..
        } => {
            // Digivolving draws a card (§8-1-3) and usually raises DP — strongly favoured;
            // weight by how much DP it adds to the target.
            let gain =
                (hand_card_dp(view, me, *hand_idx, registry) - field_dp(view, *target)).max(0);
            150 + gain / 1000
        }
        Action::PlayFromHand { idx, .. } => 60 + hand_card_dp(view, me, *idx, registry) / 1000,
        Action::Attack { attacker, target } => score_attack(view, *attacker, target),
        Action::ActivateMain { .. } => 70,
        // M7: a `[Hand][Main]` activation (e.g. burying a card under a host for value) —
        // a beneficial in-hand action, scored like the field `[Main]` activation.
        Action::ActivateHandMain { .. } => 70,
        // M13: a `{Trash}[Main]` activation — same value class as the other
        // effect activations.
        Action::ActivateTrashMain { .. } => 70,
        Action::UseOption { .. } => 65,
        Action::DigiXros { .. }
        | Action::Assembly { .. }
        | Action::DnaDigivolve { .. }
        | Action::BurstDigivolve { .. }
        | Action::AppFusion { .. }
        | Action::Link { .. } => 80,
        Action::AdvancePhase => 5,
        Action::Pass => 1,
        // The system turn-opening step — never offered in legal_actions, so the
        // brain can never pick it; scored like the other non-moves for exhaustiveness.
        Action::OpenTurn => 0,
    }
}

/// The §6-5 memory overshoot `a` would concede, as a prior-scale penalty (0 for free actions).
///
/// The composite-cost actions (DigiXros / Assembly / DNA / Burst / App Fusion / Link) are not
/// priced here: their cost depends on the materials the action template hasn't chosen yet, so a
/// printed-cost guess would be wrong in both directions. They keep their flat value, and
/// hard/expert price them properly by simulating. Backlog.
fn action_penalty(a: &Action, view: &PlayerView, me: Pid, registry: &Registry) -> i64 {
    let cost = match a {
        Action::Digivolve { hand_idx, .. } => digivolve_cost(view, me, *hand_idx, registry),
        Action::PlayFromHand { idx, .. } => play_cost(view, me, *idx, registry),
        Action::UseOption { hand_idx, .. } => use_cost(view, me, *hand_idx, registry),
        _ => return 0,
    };
    overpass_penalty(view, me, cost)
}

fn score_attack(view: &PlayerView, attacker: Iid, target: &AttackTarget) -> i64 {
    let atk = field_dp(view, attacker);
    match target {
        // Attacking the player chips security — direct progress toward the win condition.
        AttackTarget::Player => 90,
        AttackTarget::Digimon(t) => {
            let def = field_dp(view, *t);
            if atk > def {
                130 // kill and survive
            } else if atk == def {
                30 // mutual trade
            } else {
                -40 // suicide attack — avoid
            }
        }
    }
}

/// The definition of the bot's own hand card at `idx` (`None` if the hand is masked — the bot
/// never scores an action out of the opponent's hand — or the index / card is unknown).
fn hand_card_def(
    view: &PlayerView,
    me: Pid,
    idx: usize,
    registry: &Registry,
) -> Option<&'static CardDef> {
    let side = view.players.get(me)?;
    let HandView::Owned(hand) = &side.hand else {
        return None;
    };
    registry.get(hand.get(idx)?)
}

/// The printed DP of the bot's hand card at `idx` (0 if missing / no DP).
fn hand_card_dp(view: &PlayerView, me: Pid, idx: usize, registry: &Registry) -> i64 {
    view.hand_card_stats(me, idx, registry)
        .and_then(|d| d.dp)
        .unwrap_or(0) as i64
}

/// The memory this action would concede past the §6-5 pass baseline, as a prior penalty.
///
/// Passing already hands the opponent 3, so only the overshoot beyond that is charged — an
/// action that lands memory at 3-or-less on the opponent's side costs the bot nothing it
/// wasn't going to give up by ending its turn anyway.
fn overpass_penalty(view: &PlayerView, me: Pid, cost: i64) -> i64 {
    let mem_me = i64::from(if me == 0 {
        view.memory
    } else {
        view.memory.saturating_neg()
    });
    cost.saturating_sub(mem_me)
        .saturating_sub(3)
        .max(0)
        .saturating_mul(OVERPASS_PRIOR_W)
}

/// Printed play cost of the hand card at `idx`.
fn play_cost(view: &PlayerView, me: Pid, idx: usize, registry: &Registry) -> i64 {
    view.hand_card_stats(me, idx, registry)
        .and_then(|d| d.play_cost)
        .unwrap_or(0)
        .into()
}

/// Printed use cost of the hand card at `idx` as an Option (§9-1) — a DUAL card pays its
/// Option side's cost, a plain Option its play cost.
fn use_cost(view: &PlayerView, me: Pid, idx: usize, registry: &Registry) -> i64 {
    view.hand_card_stats(me, idx, registry)
        .and_then(|d| d.use_cost)
        .unwrap_or(0)
        .into()
}

/// The cheapest PRINTED digivolve line of the hand card at `idx`.
///
/// An approximation on purpose: per-game reductions (memory Tamers, `digivolve_cost_mods`) and
/// which line actually applies to this target are engine state the masked view doesn't carry.
/// The prior only orders candidates — hard/expert then price the real cost by simulating, and
/// medium over-estimating a discounted card's cost is an accepted ranking error.
fn digivolve_cost(view: &PlayerView, me: Pid, idx: usize, registry: &Registry) -> i64 {
    hand_card_def(view, me, idx, registry)
        .and_then(|d| d.digivolve.iter().map(|r| r.cost).min())
        .unwrap_or(0)
        .into()
}

/// The live effective DP of the field instance `iid`, searched across both sides (0 if not
/// found / no DP). Opponent board DP is public, so this is fair to read.
fn field_dp(view: &PlayerView, iid: Iid) -> i64 {
    for side in &view.players {
        for inst in &side.battle {
            if inst.iid == iid {
                return inst.effective_dp.unwrap_or(0) as i64;
            }
        }
    }
    0
}

/// Ranks field picks by effective DP (prefer the biggest Digimon — a good default for both
/// "delete an opponent" and "buff an ally" style picks). Shared with `search`
/// to rank candidate answers.
pub(crate) struct DpScorer {
    dps: Vec<(Iid, i64)>,
}

impl DpScorer {
    pub(crate) fn from_view(view: &PlayerView) -> Self {
        let mut dps = Vec::new();
        for side in &view.players {
            for inst in &side.battle {
                dps.push((inst.iid, inst.effective_dp.unwrap_or(0) as i64));
            }
        }
        DpScorer { dps }
    }
}

impl Scorer for DpScorer {
    fn iid_score(&self, iid: Iid) -> i64 {
        self.dps
            .iter()
            .find(|(i, _)| *i == iid)
            .map_or(0, |(_, d)| *d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::{
        CardDef, CardNumber, CardType, Color, DigivolveReq, Game, Instance, Phase, Registry,
        legal_actions, player_view,
    };

    static MEGA: CardDef = CardDef {
        number: "H-MEGA",
        name: "Mega",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static ROOKIE: CardDef = CardDef {
        number: "H-ROOKIE",
        name: "Rookie",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// A 12-cost digivolve line vs a 3-cost one — the Digivolve arm's expensive/cheap pair.
    static EVO_BIG: CardDef = CardDef {
        number: "H-EVOBIG",
        name: "EvoBig",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 12,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EVO_CHEAP: CardDef = CardDef {
        number: "H-EVOCHEAP",
        name: "EvoCheap",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// A 10-cost Option vs a 1-cost one — the UseOption arm's expensive/cheap pair.
    static OPT_BIG: CardDef = CardDef {
        number: "H-OPTBIG",
        name: "OptBig",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static OPT_CHEAP: CardDef = CardDef {
        number: "H-OPTCHEAP",
        name: "OptCheap",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.into()])
    }

    fn cost_registry() -> Registry {
        Registry::new(vec![
            &MEGA, &ROOKIE, &EVO_BIG, &EVO_CHEAP, &OPT_BIG, &OPT_CHEAP,
        ])
    }

    /// `seat`'s turn with a Rookie on its field and the four cost fixtures in hand, `memory`
    /// already expressed from `seat`'s own perspective.
    fn cost_view_game(seat: Pid, memory: i32) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = if seat == 0 { memory } else { -memory };
        crate::edit_players(&mut g, |players| {
            players[seat].battle.push(inst(1, "H-ROOKIE"));
        });
        crate::edit_players(&mut g, |players| {
            players[seat].hand = vec![
                "H-EVOBIG".into(),
                "H-EVOCHEAP".into(),
                "H-OPTBIG".into(),
                "H-OPTCHEAP".into(),
            ];
        });
        g
    }

    #[test]
    fn medium_does_not_hard_play_the_biggest_body_in_hand() {
        // The bug at medium: `score_action` read DP and ignored cost, so the 12-cost
        // 13000-DP body always outranked the 3-cost one — from memory 3 that hands the opponent
        // 9 memory for a whole extra turn. Every seed must pick the cheap play (idx 1).
        let reg = Registry::new(vec![&MEGA, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["H-MEGA".into(), "H-ROOKIE".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["H-ROOKIE".into(); 10];
        });
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["H-ROOKIE".into(); 10];
        });
        let view = player_view(&g, 0, &reg).expect("board query settles");
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::PlayFromHand { player: 0, idx: 0 }),
            "precondition: the hard-play must be on offer"
        );
        for seed in 0..8u64 {
            let mut rng = SplitMix64::seeded(seed);
            let choice = HeuristicBot.decide(
                BotInput::Act {
                    view: &view,
                    legal: &legal,
                },
                &reg,
                &mut rng,
            );
            assert!(
                matches!(
                    choice,
                    Some(BotChoice::Act(Action::PlayFromHand { idx: 1, .. }))
                ),
                "seed {seed}: must play the 3-cost body, got {choice:?}"
            );
        }
    }

    /// Prices EVERY cost-bearing action kind, not just `PlayFromHand`: an expensive
    /// digivolve line or Option use must rank below `Pass`, a cheap one above it. Drop the
    /// penalty from either arm and the corresponding pair collapses.
    #[test]
    fn the_prior_prices_digivolve_and_option_costs() {
        let reg = cost_registry();
        let g = cost_view_game(0, 3);
        let view = player_view(&g, 0, &reg).expect("board query settles");
        let pass = score_action(&Action::Pass, &view, 0, &reg);
        let evo = |hand_idx| {
            score_action(
                &Action::Digivolve {
                    player: 0,
                    hand_idx,
                    target: 1,
                },
                &view,
                0,
                &reg,
            )
        };
        let opt = |hand_idx| {
            score_action(
                &Action::UseOption {
                    player: 0,
                    hand_idx,
                },
                &view,
                0,
                &reg,
            )
        };
        assert!(
            evo(0) < pass,
            "a 12-cost digivolve line must rank below passing ({}, pass {pass})",
            evo(0)
        );
        assert!(
            evo(1) > pass,
            "a 3-cost digivolve line must stay well above passing ({})",
            evo(1)
        );
        assert!(
            opt(2) < pass,
            "a 10-cost Option use must rank below passing ({})",
            opt(2)
        );
        assert!(
            opt(3) > pass,
            "a 1-cost Option use must stay above passing ({})",
            opt(3)
        );
    }

    /// The prior must read memory from the ACTING seat's perspective. `PlayerView::memory` is
    /// p0-signed, so seat 1 needs the negation — and this engine has a history of getting
    /// direction flips backwards, so pin it: the identical board mirrored onto seat 1 must
    /// produce the identical prior.
    #[test]
    fn the_cost_penalty_is_seat_symmetric() {
        let reg = cost_registry();
        for (idx, label) in [(0usize, "expensive evo"), (1, "cheap evo")] {
            let a = |seat: Pid| {
                let g = cost_view_game(seat, 3);
                let view = player_view(&g, seat, &reg).expect("board query settles");
                score_action(
                    &Action::Digivolve {
                        player: seat,
                        hand_idx: idx,
                        target: 1,
                    },
                    &view,
                    seat,
                    &reg,
                )
            };
            assert_eq!(a(0), a(1), "{label}: seat 1 must be priced like seat 0");
        }
    }

    /// The §6-5 zero-crossing: a cost that lands memory exactly on opponent-side 3 is free
    /// (passing concedes the same), and the very next point costs exactly one unit. Pins the
    /// heuristic-side formula's boundary independently of `evaluate`'s.
    #[test]
    fn the_cost_penalty_starts_one_point_past_the_baseline() {
        let reg = cost_registry();
        // The Rookie costs 3: from memory 0 it lands exactly on opponent-side 3 (free); from
        // memory −1 it lands on 4, one point past.
        let at = |memory: i32| {
            let mut g = cost_view_game(0, memory);
            crate::edit_players(&mut g, |players| {
                players[0].hand = vec!["H-ROOKIE".into()];
            });
            let view = player_view(&g, 0, &reg).expect("board query settles");
            score_action(&Action::PlayFromHand { player: 0, idx: 0 }, &view, 0, &reg)
        };
        assert_eq!(
            at(0) - at(-1),
            OVERPASS_PRIOR_W,
            "the first point past opponent-side 3 must cost exactly one unit"
        );
        assert_eq!(
            at(1),
            at(0),
            "landing at or inside opponent-side 3 must cost nothing"
        );
    }
}
