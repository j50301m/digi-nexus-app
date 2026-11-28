//! BT2-074 Devimon（デビモン） — Purple Digimon, Lv.4, DP 4000, play cost 6, Champion, [Fallen Angel], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon
//!         it was battling.)
//! Inherited: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the
//!            Digimon it was battling.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-074",
    name: "デビモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    properties: &[Property::Retaliation],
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

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_retaliation_as_top_card() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["BT2-074"])); // Devimon is the top card
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_retaliation_as_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        // Devimon sits UNDER a top → the inherited box grants the carrier ＜Retaliation＞.
        g.players[0].battle.push(stack_of(1, &["BT2-074", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Retaliation＞
    /// (proven above), so the fold lands a `MOD\tBT2-074` record.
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
        g.players[0].battle.push(stack_of(1, &["BT2-074", "T-TOP"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
