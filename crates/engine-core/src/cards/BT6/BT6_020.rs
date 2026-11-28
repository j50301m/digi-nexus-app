//! BT6-020 Gizamon（ギザモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Sea Animal], Virus.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn] While your opponent has no Digimon with digivolution cards in play, this
//!            Digimon gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q1414, Q1413.

use crate::cards::prelude::*;

/// True when the persistent's controller's OPPONENT has at least one battle-area Digimon WITH
/// digivolution cards (a stack longer than its single top). Static read (no effective DP/keyword).
fn opponent_has_digimon_with_digivolution(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        inst.digivolution_len() >= 1
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

fn inherited_dp_condition(pctx: &PersistentCtx) -> bool {
    !opponent_has_digimon_with_digivolution(pctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT6-020",
    name: "ギザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::SEA_ANIMAL],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_2000_when_opponent_has_none_with_digivolution() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        // Carrier = T-TOP (5000) over Gizamon; opponent has a BARE Digimon (no digivolution cards).
        g.players[0].battle.push(stack_of(1, &["BT6-020", "T-TOP"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "+2000 — opponent has none with digi"
        );

        // Q1414: also met when the opponent has NO Digimon at all.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.players[0]
            .battle
            .push(stack_of(1, &["BT6-020", "T-TOP"]));
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            7000,
            "+2000 — opponent has no Digimon"
        );
    }

    #[test]
    fn no_bonus_when_opponent_has_a_digimon_with_digivolution() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-020", "T-TOP"]));
        // opponent Digimon WITH a digivolution card (stack len 2).
        g.players[1].battle.push(stack_of(10, &["T-OUND", "T-OPP"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "no bonus");
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // [Your Turn] off
        g.players[0].battle.push(stack_of(1, &["BT6-020", "T-TOP"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT6-020` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-020", "T-TOP"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
