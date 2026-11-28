//! BT21-040 Agumon（アグモン） — Digimon / Yellow·Red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Dinosaur]·[Hero].
//! Digivolve: Yellow·Red Lv.2: Cost 1. [Special Digivolution Condition] [Digivolve] [Koromon]/Lv.2
//!   w/[Hero] trait: Cost 0.
//! [Effect]
//!   [Your Turn] While your opponent has a level 6 or higher Digimon or you have 3 or more [Hero] trait
//!     Tamers with different names, this Digimon may digivolve into [ShineGreymon] in the hand for a
//!     digivolution cost of 4, ignoring digivolution requirements.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q6246.

use crate::cards::prelude::*;

/// O1 grant gate: "your opponent has a level 6 or higher Digimon, or you have 3 or more [Hero] trait
/// Tamers with different names". (Evaluated only from `Sim::digivolve_costs`, off the `collect_modifiers`
/// recursion path — direct board reads are safe, note.)
fn shinegreymon_window(ctx: &PersistentCtx) -> bool {
    // "your opponent has a level 6 or higher Digimon".
    let opp_lv6 = ctx
        .matching(InstanceFilter::opponent_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                .matches(|l| l >= 6)
        });
    if opp_lv6 {
        return true;
    }
    // "you have 3 or more [Hero] trait Tamers with different names" — one representative per
    // current-name group (§2-3-1: sharing ANY current name counts once), via shares_name.
    let mut reps: Vec<InstanceRef> = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let hero_tamer = top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
            d.is_tamer() && crate::card_query::catalog::bt21_040::TRAIT_EXACT_1.matches(&d)
        });
        if hero_tamer && !reps.iter().any(|r| ctx.shares_name(r, &inst.iid())) {
            reps.push(inst.iid());
        }
    }
    reps.len() >= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT21-040",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Yellow/Red Lv.2 cost 1 = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Koromon]: Cost 0.
        DigivolveReq {
            name_exact: Some("コロモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Hero] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::HERO],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "シャイングレイモン",
        into_pred: None,
        cost: 4,
        condition: shinegreymon_window,
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LV6: CardDef = CardDef {
        number: "T-OL6",
        name: "Big6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_LV5: CardDef = CardDef {
        number: "T-OL5",
        name: "Mid5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SHINE: CardDef = CardDef {
        number: "T-SHINE",
        name: "シャイングレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        // a printed Lv.5 line — IGNORED by the grant (a Lv.3 source jumps straight to it).
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        // §2-5-3: a DP-less top reads 0 and accumulates NOTHING, so the carrier needs a printed
        // base DP for the inherited +2000 to be observable.
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Grant fires when the opponent has a Lv.6+ Digimon: a Lv.3 Agumon jumps to ShineGreymon for cost 4,
    // ignoring its printed Lv.5 requirement.
    #[test]
    fn grant_fires_on_opponent_lv6() {
        let reg = Registry::new(vec![&CARD, &SHINE, &OPP_LV6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-040"], false));
        g.players[0].hand = vec!["T-SHINE".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OL6"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack(),
            vec!["BT21-040", "T-SHINE"],
            "ShineGreymon stacked via the grant"
        );
        assert_eq!(c.memory, 2, "the grant's cost 4 was paid (6 → 2)");
    }

    // No Lv.6 opponent and no Hero Tamers → the grant is off; a Lv.3 source can't meet the printed Lv.5
    // line → the digivolution is illegal (no-op).
    #[test]
    fn no_grant_without_condition() {
        let reg = Registry::new(vec![&CARD, &SHINE, &OPP_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-040"], false));
        g.players[0].hand = vec!["T-SHINE".into()];
        g.players[1].battle.push(inst(10, &["T-OL5"], false)); // Lv.5, not 6
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["BT21-040"],
            "unchanged"
        );
        assert_eq!(c.memory, 6, "nothing paid");
    }

    #[test]
    fn inherited_plus_2000() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-040", "T-FILL"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            1000 + 2000,
            "Fillmon top (1000) + 2000 inherited"
        );
    }
}
