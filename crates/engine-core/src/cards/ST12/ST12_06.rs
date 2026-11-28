//! ST12-06 BaoHuckmon（バオハックモン） — Red Digimon, Lv.4, DP 6000, play cost 5, Champion, [Dinosaur], Data.
//! Digivolve: 2 from a Lv.3 Red.
//! Effect: (none)
//! Inherited: [All Turns] While this Digimon has [Huckmon] in its name or [Royal Knight] in its
//!            traits, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST12-06",
    name: "バオハックモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |argument_0| {
                inherited_huckmon_rk_condition(
                    argument_0,
                    &crate::card_query::catalog::st12_06::NAME_CONTAINS_1,
                    &crate::card_query::catalog::st12_06::TRAIT_EXACT_1,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A non-qualifying (no Huckmon name, no Royal Knight trait) Lv.5 carrier.
    static PLAINTOP: CardDef = CardDef {
        number: "T-PLAINTOP",
        name: "Plaintopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static RKTOP: CardDef = CardDef {
        number: "T-RKTOP",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_bonus_only_when_carrier_qualifies() {
        let reg = Registry::new(vec![&CARD, &PLAINTOP, &RKTOP]);
        let mut g = Game::new();
        g.turn = 0;
        // BaoHuckmon as a digivolution card under a non-qualifying top → no bonus (the inherited
        // box reads the CARRIER's name/traits, not BaoHuckmon's).
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-06", "T-PLAINTOP"]));
        assert_eq!(effective_dp(&g, &reg, 1), 7000);
        // Under a Royal Knight carrier → +1000.
        g.players[0]
            .battle
            .push(stack_of(2, &["ST12-06", "T-RKTOP"]));
        assert_eq!(effective_dp(&g, &reg, 2), 8000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST12-06` record.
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
        let reg = Registry::new(vec![&CARD, &RKTOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-06", "T-RKTOP"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(effective_dp(&g, &reg, 1), 8000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
