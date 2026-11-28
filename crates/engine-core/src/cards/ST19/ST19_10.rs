//! ST19-10 ExTyrannomon（エクスティラノモン） — Yellow/Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Puppet],
//! Vaccine.
//! Digivolve: Yellow Lv.4: Cost 4 / Green Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Tyrannomon]/[Raremon] in name: Cost 3
//!         ＜Armor Purge＞ (When this Digimon would be deleted, by trashing this Digimon's top stacked
//!         card, it isn't deleted.)
//!         [Special Play Condition] DigiXros-2: Lv.4 w/[Tyrannomon]/[Raremon] in name × Lv.4 w/[Puppet]
//!         trait
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!            card, it isn't deleted.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST19-10",
    name: "エクスティラノモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed: from a Lv.4 of either colour, cost 4.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition]: Lv.4 w/[Tyrannomon] or [Raremon] in name, cost 3.
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("ティラノモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("レアモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::ArmorPurge],
    // DigiXros-2: Lv.4 named [Tyrannomon]/[Raremon] × Lv.4 [Puppet] trait — the two name alternatives
    // become two requirement lines (each: a name slot + the shared [Puppet] Lv.4 slot).
    digixros: &[
        XrosReq {
            materials: &[
                XrosMaterialSpec {
                    name: crate::NameRequirement::Contains(&["ティラノモン"]),
                    level: Some(4),
                    ..XrosMaterialSpec::EMPTY
                },
                XrosMaterialSpec {
                    traits: &["パペット型"],
                    level: Some(4),
                    ..XrosMaterialSpec::EMPTY
                },
            ],
            cost_reduction: 2,
            distinct_numbers: false,
            distinct_names: false,
        },
        XrosReq {
            materials: &[
                XrosMaterialSpec {
                    name: crate::NameRequirement::Contains(&["レアモン"]),
                    level: Some(4),
                    ..XrosMaterialSpec::EMPTY
                },
                XrosMaterialSpec {
                    traits: &["パペット型"],
                    level: Some(4),
                    ..XrosMaterialSpec::EMPTY
                },
            ],
            cost_reduction: 2,
            distinct_numbers: false,
            distinct_names: false,
        },
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TYRANNO: CardDef = CardDef {
        number: "T-TYR",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PUP4: CardDef = CardDef {
        number: "T-P4",
        name: "Puppet4",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // W5 DigiXros-2: place a Lv.4 [Tyrannomon] (hand) × a Lv.4 [Puppet] (battle) under ExTyrannomon;
    // base cost 7 − 2×2 = 3.
    #[test]
    fn digixros_places_named_and_puppet_materials_and_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &TYRANNO, &PUP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        // ExTyrannomon hand idx 0, Tyrannomon hand idx 1, Puppet4 on the field (iid 1).
        g.players[0].hand = vec!["ST19-10".into(), "T-TYR".into()];
        g.players[0].battle = vec![inst(1, &["T-P4"])];
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Battle(1),
            ],
        });
        assert_eq!(r, StepResult::Idle, "DigiXros resolves with no decision");
        let c = e.committed();
        // ExTyrannomon entered with the two materials underneath (a 3-card stack).
        let ex = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("ST19-10"))
            .expect("ExTyrannomon on the field");
        assert_eq!(
            ex.stack().len(),
            3,
            "2 materials placed under the DigiXros card"
        );
        // Cost = 7 − 2×2 = 3 paid (p0-signed marker drops by 3).
        assert_eq!(
            before_mem - c.memory,
            3,
            "DigiXros -2 per material: 7 − 4 = 3 paid"
        );
    }

    // A single material that fits neither name slot's pair (only a [Puppet], no named Lv.4) still
    // DigiXroses (§7-2-2-4 "any number"): one [Puppet] placed → cost 7 − 2 = 5.
    #[test]
    fn digixros_with_only_puppet_material_is_allowed() {
        let reg = Registry::new(vec![&CARD, &PUP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST19-10".into()];
        g.players[0].battle = vec![inst(1, &["T-P4"])];
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Battle(1)],
        });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            before_mem - e.committed().memory,
            5,
            "1 material: 7 − 2 = 5 paid"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Barrier＞ (proven
    /// via `has_keyword` below), so the fold lands a `MOD\tST19-10` record. ExTyrannomon is
    /// buried (not the active top), so its printed ＜Armor Purge＞ box does not apply here, and
    /// ＜Barrier＞'s own "trash security" cost is only payable against a `Cause::Battle` deletion,
    /// so the effect-caused deletion resolves without raising a decision.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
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
        let reg = Registry::new(vec![&CARD, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["ST19-10", "T-HOST"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
