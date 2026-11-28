//! BT6-021 ModokiBetamon（モドキベタモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Amphibian], Data.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [All Turns] Your opponent can't gain memory except with Tamer effects.
//! Inherited: (none)
//! Security: (none)
//!
//! The `[All Turns]` box is purely declarative: G1 `RuleLock::OpponentMemoryGain` in the `rules`
//! family (`TurnScope::Always`). While ModokiBetamon is an active battle-area TOP card, its
//! controller's OPPONENT's non-Tamer effect memory gains are full no-ops (§4-1-4; the JA keys the
//! lock on the GAINER). Tamer-sourced gains are exempt; rule processing / pay-cost / turn handover
//! are not effects and are never gated; memory losses are untouched. No `effects`, no decisions —
//! the whole behaviour lives in `Sim::memory_gain_suppressed`. Mirrors BT3-046 Terriermon.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-021",
    name: "モドキベタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::AMPHIBIAN],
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
    // A DIGIMON whose effect gains its controller 1 memory — the non-Tamer source the lock blocks.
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
    // The same gain from a TAMER — the printed "except with Tamer effects" exemption.
    static T_GAIN: CardDef = CardDef {
        number: "T-TGAIN",
        name: "Gaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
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

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    /// p1 (the holder's opponent) advances Breeding→Main; `gainer` sits on p1's field and gains 1
    /// memory at start of main. Returns the p0-signed memory (a p1 gain shows NEGATIVE). Mirrors the
    /// BT3-046 test harness.
    fn run_p1_start_of_main(gainer: &str, holder_present: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &D_GAIN, &T_GAIN]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        if holder_present {
            g.players[0].battle.push(inst(1, "BT6-021"));
        }
        g.players[1].battle.push(inst(5, gainer));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        e.committed().memory
    }

    #[test]
    fn blocks_opponent_digimon_memory_gain() {
        // Control: without ModokiBetamon the Digimon-sourced gain lands (memory -1 for p1)…
        assert_eq!(run_p1_start_of_main("T-DGAIN", false), -1);
        // …with ModokiBetamon on the opponent's field the same gain is a full no-op.
        assert_eq!(
            run_p1_start_of_main("T-DGAIN", true),
            0,
            "opponent non-Tamer gain suppressed"
        );
    }

    #[test]
    fn tamer_gain_is_exempt() {
        assert_eq!(
            run_p1_start_of_main("T-TGAIN", true),
            -1,
            "Tamer gain passes the exemption"
        );
    }
}
