//! BT1-033 Dolphmon（ルカモン） — Blue Lv.4 Digimon, DP 4000, play cost 4, Champion, [Sea Animal], Vaccine.
//! Digivolve: cost 2 from a Lv.3 Blue.
//! Effect: (none)
//! Inherited: [Your Turn] While your opponent has a Digimon with no digivolution cards in play,
//!            this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-033",
    name: "ルカモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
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
            condition: |pctx| {
                !pctx
                    .matching(InstanceFilter::opponent_digimon().max_digivolution_cards(0))
                    .is_empty()
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier sitting over Dolphmon (Dolphmon is the digivolution card below).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A lone Lv.3 opponent (no digivolution cards) — triggers the +1000.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A neutral blue base to give an opponent stack digivolution cards (so it has ≥1 under it).
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_1000_while_opponent_has_a_no_digivolution_digimon() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // controller's own turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-033", "T-CARR"])); // Dolphmon under carrier
        g.players[1].battle.push(stack_of(10, &["T-FOE"])); // no digivolution cards
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // 4000 + 1000
    }

    #[test]
    fn no_bonus_when_opponent_stack_has_digivolution_cards() {
        // The opponent's only Digimon has a digivolution card under it ⇒ condition fails.
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-033", "T-CARR"]));
        g.players[1].battle.push(stack_of(10, &["T-BASE", "T-FOE"])); // has 1 digivolution card
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // base DP only
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → [Your Turn] gate fails
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-033", "T-CARR"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT1-033` record.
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // controller's own turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-033", "T-CARR"])); // Dolphmon under carrier
        g.players[1].battle.push(stack_of(10, &["T-FOE"])); // no digivolution cards
        g.players[0].battle.push(stack_of(2, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
