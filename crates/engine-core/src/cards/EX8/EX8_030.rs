//! EX8-030 Tapirmon（バクモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, Vaccine,
//! [Holy Beast][NSo].
//! Digivolve: Yellow Lv.2: Cost 0 (printed same-colour cost-area line).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[NSo] trait: Cost 0 (trait-gated line).
//! [Effect]
//!   [All Turns] Your opponent can't gain memory other than by Tamer effects.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3913 — the lock stops the OPPONENT PLAYER's memory increasing by any effect except a Tamer
//!     effect (it binds the gainer/opponent player).
//!   Q3914 — a card treated as BOTH Digimon and Tamer counts as a Tamer effect too, so a gain via
//!     such a card's effect is exempt (still lands).
//!
//! - digivolve: the printed Yellow Lv.2 line (`colors:[Yellow]`) + the [Special Digivolution
//!   Condition] trait-gated line (no colours, [NSo] required) — both cost 0.
//! - the `[All Turns]` box is purely declarative: G1 `RuleLock::OpponentMemoryGain` in the `rules`
//!   family (`TurnScope::Always`, `ActiveAt::Top`). The whole behaviour lives in
//!   `Sim::memory_gain_suppressed`: while Tapirmon is an active battle-area TOP card, its
//!   controller's OPPONENT's non-Tamer effect gains are full no-ops; Tamer-sourced gains (and
//!   effects on cards treated as Tamers, Q3914) are exempt; rule-processing gains and memory losses
//!   are untouched. No decisions here — the tests prove the DECLARATION end-to-end via real actions,
//!   mirroring ST21-02 Gomamon (same wording).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX8-030",
    name: "バクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed same-colour cost-area line: Yellow Lv.2 cost 0.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[NSo] trait: Cost 0 (trait-gated, no colours).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::NSO],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentMemoryGain,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn gain_one(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }

    // A DIGIMON whose effect gains its controller 1 memory at the start of their main phase —
    // the non-Tamer source the lock must block.
    static D_GAIN: CardDef = CardDef {
        number: "T-DGAIN",
        name: "Gainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gain_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    // The same gain from a TAMER — the printed "other than by Tamer effects" exemption.
    static T_GAIN: CardDef = CardDef {
        number: "T-TGAIN",
        name: "Gaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gain_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    // [NSo] / non-[NSo] Lv.2 sources for the two digivolution lines.
    static NSO_EGG: CardDef = CardDef {
        number: "T-NEGG",
        name: "Nsoegg",
        card_type: CardType::Digimon,
        colors: &[Color::Purple], // off-colour on purpose: the trait line is trait-gated, not yellow
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static YELLOW_EGG: CardDef = CardDef {
        number: "T-YEGG",
        name: "Yellowegg",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Off-colour AND trait-less — matches NEITHER line.
    static RED_EGG: CardDef = CardDef {
        number: "T-REGG",
        name: "Redegg",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &D_GAIN,
            &T_GAIN,
            &NSO_EGG,
            &YELLOW_EGG,
            &RED_EGG,
        ])
    }

    /// Start-of-main driver: p1 has a `gainer` (start-of-main gain 1); if `holder_has_tapirmon`,
    /// p0 (p1's opponent) has Tapirmon on the field. Returns p0-signed memory (p1 gain = negative).
    fn run_p1_start_of_main(gainer: &str, holder_has_tapirmon: bool) -> i32 {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's main phase is about to start
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        if holder_has_tapirmon {
            g.players[0].battle.push(inst(1, &["EX8-030"]));
        }
        g.players[1].battle.push(inst(5, &[gainer]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        e.committed().memory
    }

    #[test]
    fn lock_blocks_opponents_non_tamer_effect_gain() {
        // Control: without Tapirmon the Digimon-sourced gain lands (memory -1 for p1)…
        assert_eq!(run_p1_start_of_main("T-DGAIN", false), -1);
        // …with Tapirmon on the opponent's field the same gain is a full no-op.
        assert_eq!(
            run_p1_start_of_main("T-DGAIN", true),
            0,
            "[All Turns] lock: the opponent's non-Tamer effect gain is suppressed"
        );
    }

    #[test]
    fn lock_exempts_tamer_effect_gain() {
        // Q3914 lineage: a Tamer-sourced gain passes the printed exemption.
        assert_eq!(
            run_p1_start_of_main("T-TGAIN", true),
            -1,
            "a Tamer effect gain is exempt"
        );
    }

    #[test]
    fn holders_own_gains_are_unaffected() {
        // The lock binds the holder's OPPONENT only: p0 owns both Tapirmon and the gainer.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX8-030"]));
        g.players[0].battle.push(inst(2, &["T-DGAIN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "the holder's own effect gain still lands"
        );
    }

    #[test]
    fn digivolve_lines_yellow_and_nso_for_cost_0() {
        // Two lines: the printed Yellow Lv.2 line (a yellow, trait-less egg is a source) and the
        // trait-gated [NSo] line (an off-colour [NSo] egg is a source). Only an off-colour trait-less
        // egg (red) matches neither.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-NEGG"])); // purple [NSo] → trait line
        g.players[0].battle.push(inst(2, &["T-YEGG"])); // yellow, no trait → Yellow line
        g.players[0].battle.push(inst(3, &["T-REGG"])); // red, no trait → neither line
        g.players[0].hand = vec!["EX8-030".into()];
        g.players[0].deck = vec!["T-DGAIN".into()]; // §8-1-3 draw
        let legal = legal_actions(&g, &reg).expect("board query settles");
        let dv = |target: crate::Iid| Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target,
        };
        assert!(
            legal.contains(&dv(1)),
            "off-colour [NSo] egg → the trait line"
        );
        assert!(
            legal.contains(&dv(2)),
            "trait-less yellow Lv.2 → the Yellow line"
        );
        assert!(
            !legal.contains(&dv(3)),
            "trait-less off-colour (red) Lv.2 matches neither"
        );

        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 5, "cost 0 — memory unchanged");
    }
}
