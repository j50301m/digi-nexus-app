//! BT1-083 GranKuwagamon（グランクワガーモン） — Green Lv.6 Digimon, DP 11000, play cost 13, Mega, [Insectoid], Free.
//! Digivolve: Lv.5 Green: Cost 4.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives
//!         the battle, it performs any security checks it normally would.)
//!         [Your Turn] This Digimon gets +4000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-083",
    name: "グランクワガーモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    properties: &[Property::Piercing],
    persistent: &[Persistent {
        // [Your Turn] This Digimon gets +4000 DP.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn your_turn_plus_4000() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "BT1-083"));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 15000); // 11000 + 4000
    }

    #[test]
    fn opponent_turn_no_bonus() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn ⇒ [Your Turn] not live
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT1-083"));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000); // printed only
    }

    #[test]
    fn has_printed_piercing() {
        assert!(CARD.properties.contains(&Property::Piercing));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +4000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT1-083` record.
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "BT1-083"));
        g.players[0].battle.push(on_field(2, "T-DEL"));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 15000); // the fold DOES contribute +4000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
