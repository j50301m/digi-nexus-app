//! BT19-018 Swimmon（スイムモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Tropical Fish].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: ＜Evade＞ (When this Digimon would be deleted, by suspending this Digimon, it isn't
//!           deleted.)
//!         (Rule) Trait: Has [Aquatic] Type.
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//! Q&A: Q3074 — the (Rule) line means the card is always treated as also having [Aquatic] type.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT19-018",
    name: "スイムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::TROPICAL_FISH],
    rule_traits: &["水棲型"],
    properties: &[Property::Evade],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Evade＞ printed + [Aquatic] (Rule) trait surfaces alongside [Tropical Fish].
    #[test]
    fn evade_and_aquatic_rule_trait() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT19-018"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "prints ＜Evade＞"
        );
        let traits: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(
            traits.contains(&"熱帯魚型"),
            "keeps the printed [Tropical Fish] type"
        );
        assert!(
            traits.contains(&"水棲型"),
            "gains the [Aquatic] (Rule) type"
        );
    }

    // Inherited ＜Jamming＞ grants to the carrier when Swimmon is a digivolution card.
    #[test]
    fn inherited_jamming_grants_to_carrier() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT19-018", "T-CAR"])); // Swimmon under Carriermon
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞ grants to the carrier"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Jamming＞ (proven
    /// above), so the fold lands a `MOD\tBT19-018` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT19-018", "T-CAR"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
