//! BT25-079 Hyemon（ハイエモン） — Digimon / Purple / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Beast]/[BEATBREAK].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [All Turns] Players can't gain memory other than by Tamer effects.
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! (ja) 【お互いのターン】お互いはテイマーの効果以外でメモリーをプラスできない。
//!
//! Q&A references: Q6380, Q6381.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT25-079",
    name: "ハイエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::BEATBREAK],
    // [All Turns] Players can't gain memory other than by Tamer effects — the C5 symmetric lock.
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::MemoryGain,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    // [Inherited] ＜Retaliation＞ — a role-scoped keyword grant on the carrier.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A non-Tamer gainer: `[Main]` +2 memory (a DIGIMON effect — the lock binds it).
    static DGM_GAIN: CardDef = CardDef {
        number: "T-DGAIN",
        name: "Dgainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A TAMER gainer: the printed "other than by Tamer effects" exemption.
    static TAMER_GAIN: CardDef = CardDef {
        number: "T-TGAIN",
        name: "Tgain Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // The symmetric lock suppresses even the HOLDER's own non-Tamer gain (Q6380).
    #[test]
    fn lock_binds_the_holders_own_digimon_gain() {
        let reg = Registry::new(vec![&CARD, &DGM_GAIN, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-079"]));
        g.players[0].battle.push(inst(2, &["T-DGAIN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            6,
            "the Digimon-effect gain was suppressed"
        );
    }

    // "other than by Tamer effects": a Tamer-sourced gain still lands (Q6380/Q6381).
    #[test]
    fn tamer_effect_gain_stays_exempt() {
        let reg = Registry::new(vec![&CARD, &TAMER_GAIN, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-079"]));
        g.players[0].battle.push(inst(2, &["T-TGAIN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(e.committed().memory, 8, "a Tamer effect still gains");
    }

    // The lock binds the OPPONENT of the holder too (symmetric, Q6380).
    #[test]
    fn lock_binds_the_opponents_gain_too() {
        let reg = Registry::new(vec![&CARD, &DGM_GAIN, &PLAIN]);
        let mut g = base();
        g.turn = 1;
        g.memory = -6; // P0-VIEW axis: player 1 to act → their memory is NEGATIVE here
        g.players[0].battle.push(inst(1, &["BT25-079"])); // P0 holds the lock
        g.players[1].battle.push(inst(2, &["T-DGAIN"])); // P1 tries to gain
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            -6,
            "the opponent's Digimon-effect gain was suppressed"
        );
    }

    // [Inherited] ＜Retaliation＞ while buried as a digivolution card.
    #[test]
    fn inherited_retaliation_while_buried() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-079", "T-PLAIN"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "[Inherited] ＜Retaliation＞"
        );
        // Not granted while Hyemon itself is the TOP (the icon is inherited-only).
        g.players[0].battle.push(inst(2, &["BT25-079"]));
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Retaliation));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Retaliation＞
    /// (proven above), so the fold lands a `MOD\tBT25-079` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN, &DELETER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-079", "T-PLAIN"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
