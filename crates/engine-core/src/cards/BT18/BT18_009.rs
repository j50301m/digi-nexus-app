//! BT18-009 Shamanmon（シャーマモン） — Digimon / Red / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Demon].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [All Turns] Your opponent can't gain memory other than by Tamer effects.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2910 — this effect affects the OPPONENT player: their memory no longer increases by any
//!      effect except Tamer effects. Q2911 (Marcus-as-Digimon gaining memory) — no published ruling;
//!      covered by the lock's Tamer-source exemption (a [Marcus Damon] effect is a Tamer effect even
//!      when the Tamer is treated as a Digimon).
//!
//! - The `[All Turns]` box is purely declarative: G1 `RuleLock::OpponentMemoryGain` in the `rules`
//!   family (`TurnScope::Always`, `ActiveAt::Top`). While Shamanmon is an active battle-area TOP
//!   card, its controller's OPPONENT's NON-Tamer effect memory gains are full no-ops (the whole
//!   matrix — Tamer-source exemption, rule-processing untouched, losses untouched — lives in
//!   `Sim::memory_gain_suppressed` / the `Op::GainMemory`+`Op::SetMemory` handlers; identical to
//!   ST21-02 Gomamon). No effects/decisions here; the tests prove the DECLARATION end-to-end.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT18-009",
    name: "シャーマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON],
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

    // A DIGIMON whose effect gains its controller 1 memory at the start of their main phase — the
    // non-Tamer source the lock must block.
    static D_GAIN: CardDef = CardDef {
        number: "T-DGAIN",
        name: "Gainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
        colors: &[Color::Blue],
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

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &D_GAIN, &T_GAIN])
    }

    /// p1's start-of-main: `gainer` sits on p1's field; Shamanmon optionally on p0's field. The result
    /// `memory` is p0-signed (a p1 gain shows as a NEGATIVE value).
    fn run_p1_start_of_main(gainer: &str, holder_has_shamanmon: bool) -> i32 {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's main phase is about to start
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        if holder_has_shamanmon {
            g.players[0].battle.push(inst(1, "BT18-009"));
        }
        g.players[1].battle.push(inst(5, gainer));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        e.committed().memory
    }

    #[test]
    fn lock_blocks_opponents_non_tamer_effect_gain() {
        // Control: without Shamanmon the Digimon-sourced gain lands (memory -1 for p1)…
        assert_eq!(run_p1_start_of_main("T-DGAIN", false), -1);
        // …with Shamanmon on the opponent's field the same gain is a full no-op.
        assert_eq!(
            run_p1_start_of_main("T-DGAIN", true),
            0,
            "[All Turns] lock: the opponent's non-Tamer effect gain is suppressed"
        );
    }

    #[test]
    fn lock_exempts_tamer_effect_gain() {
        assert_eq!(
            run_p1_start_of_main("T-TGAIN", true),
            -1,
            "a Tamer-sourced gain passes the printed exemption (Q2910)"
        );
    }

    #[test]
    fn holders_own_gains_are_unaffected() {
        // The lock binds the holder's OPPONENT only: p0 owns both Shamanmon and the gainer.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, "BT18-009"));
        g.players[0].battle.push(inst(2, "T-DGAIN"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "the holder's own effect gain still lands"
        );
    }
}
