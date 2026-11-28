//! ST21-02 Gomamon（ゴマモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie,
//! [Sea Beast][ADVENTURE], Vaccine, rarity U.
//! Digivolve: (a) [Special Digivolution Condition] Lv.2 w/[ADVENTURE] trait: Cost 0 (effect text)
//!            (b) Blue Lv.2: Cost 0 (the printed cost-area line. An earlier pass
//!                dropped it, believing the crawler had garbled the cost to 0; nothing was
//!                garbled — a promo printing was overwriting this card's base row).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[ADVENTURE] trait: Cost 0
//!         [All Turns] Your opponent can't gain memory other than by Tamer effects.
//! Inherited: (none)  /  Security: (none)
//! JA effect: 【お互いのターン】相手はテイマーの効果以外でメモリーをプラスできない。
//!
//! - The `[All Turns]` box is purely declarative: G1 `RuleLock::OpponentMemoryGain` in the
//!   `rules` family (`TurnScope::Always`).
//!   The whole behaviour lives in `Sim::memory_gain_suppressed` / the `Op::GainMemory` +
//!   `Op::SetMemory` handlers (sim/ops.rs): while Gomamon is an active battle-area TOP card,
//!   its controller's OPPONENT's effect gains by a non-Tamer source are full no-ops (§4-1-4
//!   gain = marker toward the gainer; JA「テイマーの効果以外で…プラスできない」keys the lock
//!   on the GAINER). Tamer-sourced gains are exempt whoever controls the Tamer; rule
//!   processing (pass §6-5-1 / pay-cost §4-2-2 / turn handover) is not an effect and is never
//!   gated; memory losses are untouched. No effects, no decisions here — the matrix is tested
//!   with the mechanism; the tests below prove the DECLARATION end-to-end via real actions.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST21-02",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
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
        },
    ],
    traits: &[crate::TypeTrait::SEA_BEAST, crate::TypeTrait::ADVENTURE],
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
    // [ADVENTURE] / non-[ADVENTURE] Lv.2 eggs for the digivolution line.
    static ADV_EGG: CardDef = CardDef {
        number: "T-AEGG",
        name: "Advegg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple], // off-colour on purpose: the line is trait-gated, not blue
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static BLUE_EGG: CardDef = CardDef {
        number: "T-BEGG",
        name: "Blueegg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Off-colour AND trait-less — matches NEITHER line (the trait line nor the Blue line).
    static RED_EGG: CardDef = CardDef {
        number: "T-REGG",
        name: "Redegg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &D_GAIN, &T_GAIN, &ADV_EGG, &BLUE_EGG, &RED_EGG])
    }

    /// Start-of-main driver: `holder_has_gomamon` puts Gomamon on p0's field; `gainer` (a
    /// card with a `[Start of Your Main Phase] gain 1 memory` effect) sits on p1's field and
    /// fires when p1's Breeding phase advances to Main.
    fn run_p1_start_of_main(gainer: &str, holder_has_gomamon: bool) -> i32 {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's main phase is about to start
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        if holder_has_gomamon {
            g.players[0].battle.push(inst(1, "ST21-02"));
        }
        g.players[1].battle.push(inst(5, gainer));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        e.committed().memory // p0-signed: a p1 gain shows as a NEGATIVE value
    }

    #[test]
    fn lock_blocks_opponents_non_tamer_effect_gain() {
        // Control first: without Gomamon the Digimon-sourced gain lands (memory -1 for p1)…
        assert_eq!(run_p1_start_of_main("T-DGAIN", false), -1);
        // …with Gomamon on the opponent's field the same gain is a full no-op.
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

    #[test]
    fn holders_own_gains_are_unaffected() {
        // The lock binds the holder's OPPONENT only: p0 owns both Gomamon and the gainer.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, "ST21-02"));
        g.players[0].battle.push(inst(2, "T-DGAIN"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "the holder's own effect gain still lands"
        );
    }

    #[test]
    fn digivolves_from_an_adventure_lv2_for_cost_0() {
        // Two digivolution lines now: (a) the [Special Digivolution Condition] trait line (any
        // colour, [ADVENTURE] required) — an off-colour [ADVENTURE] egg is a legal source; and
        // (b) the same-colour cost-area line (Blue Lv.2) — a trait-less BLUE egg is now a
        // legal source too. Only an off-colour, trait-less egg (red) matches neither.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, "T-AEGG")); // purple [ADVENTURE] → trait line
        g.players[0].battle.push(inst(2, "T-BEGG")); // blue, no trait → Blue line
        g.players[0].battle.push(inst(3, "T-REGG")); // red, no trait → neither line
        g.players[0].hand = vec!["ST21-02".into()];
        g.players[0].deck = vec!["T-DGAIN".into()]; // §8-1-3 draw
        let legal = legal_actions(&g, &reg).expect("board query settles");
        let dv = |target: crate::Iid| Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target,
        };
        assert!(
            legal.contains(&dv(1)),
            "off-colour [ADVENTURE] egg → the trait line"
        );
        assert!(
            legal.contains(&dv(2)),
            "a trait-less blue Lv.2 is NOW a source via the restored Blue Lv.2 line"
        );
        assert!(
            !legal.contains(&dv(3)),
            "a trait-less off-colour (red) Lv.2 matches neither line"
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
        let c = e.committed();
        assert_eq!(c.memory, 5, "cost 0 — memory unchanged");
        let stack = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the stack");
        assert_eq!(stack.stack_top().map(String::as_str), Some("ST21-02"));
    }
}
