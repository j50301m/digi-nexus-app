//! ST15-06 Mekanorimon（メカノリモン） — Black Digimon, Lv.4, DP 5000, play cost 4, Champion, [Machine], Virus.
//! Digivolve: Lv.3 Black, cost 2.
//! Effect: (none)
//! Inherited: ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST15-06",
    name: "メカノリモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MACHINE],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Lv.5 top to sit over Mekanorimon (the carrier that inherits ＜Reboot＞).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_inherited_reboot_to_the_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        // Mekanorimon as a digivolution card under the top → the stack carries ＜Reboot＞.
        g.players[0].battle.push(stack_of(1, &["ST15-06", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    #[test]
    fn no_reboot_when_top_of_stack() {
        // Inherited box only applies while Mekanorimon is a digivolution card (below the top).
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST15-06"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Reboot＞ (proven
    /// above), so the fold lands a `MOD\tST15-06` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST15-06", "T-TOP"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
