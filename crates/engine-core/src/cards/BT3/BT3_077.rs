//! BT3-077 Gazimon（ガジモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [All Turns] Your opponent can't gain memory except with Tamer effects.
//! Inherited: (none)
//! Security: (none)
//!
//! The `[All Turns]` box is purely declarative: G1 `RuleLock::OpponentMemoryGain` in the `rules`
//! family (`TurnScope::Always`, `ActiveAt::Top`) — the ST21-02 Gomamon idiom. While Gazimon is an
//! active battle-area TOP card, its controller's OPPONENT's non-Tamer-sourced memory gains are full
//! no-ops (§4-1-4; the lock keys on the gainer, Tamer-sourced gains are exempt whoever controls the
//! Tamer). The whole behaviour lives in `Sim::memory_gain_suppressed` / the `Op::GainMemory` +
//! `Op::SetMemory` handlers; this card only declares the lock.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-077",
    name: "ガジモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::MAMMAL],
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

    // A Digimon whose effect gains its controller 1 memory at the start of their main phase.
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

    // p1's start-of-main gain, with/without Gazimon on p0's (the opponent's) field.
    fn run_p1_start_of_main(gainer: &str, p0_has_gazimon: bool) -> i32 {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        if p0_has_gazimon {
            g.players[0].battle.push(inst(1, "BT3-077"));
        }
        g.players[1].battle.push(inst(5, gainer));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        e.committed().memory // p0-signed: a p1 gain is NEGATIVE
    }

    #[test]
    fn lock_blocks_opponents_non_tamer_effect_gain() {
        assert_eq!(
            run_p1_start_of_main("T-DGAIN", false),
            -1,
            "control: gain lands without Gazimon"
        );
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
            "a Tamer-sourced gain passes the printed exemption"
        );
    }
}
