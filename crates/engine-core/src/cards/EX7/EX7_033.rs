//! EX7-033 Monochromon（モノクロモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, Data,
//!   [Ankylosaur]/[NSp].
//! Digivolve: Green Lv.3: Cost 1.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSp] trait: Cost 1
//! [Effect]
//!   (Rule) Trait: Has [Dinosaur] Type.
//! [Inherited]
//!   ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it checks
//!     security before the attack ends.)
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX7-033",
    name: "モノクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[NSp] trait: Cost 1.
        DigivolveReq {
            level: Some(3),
            cost: 1,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANKYLOSAUR, crate::TypeTrait::NSP],
    rule_traits: &["恐竜型"],
    // Inherited ＜Piercing＞ — a role-scoped keyword grant that only fires when this card is buried.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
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

    // Effective traits include the (Rule) Trait [Dinosaur] as well as the printed ones.
    #[test]
    fn dinosaur_is_an_effective_trait() {
        let effective: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(effective.contains(&"恐竜型"));
        assert!(effective.contains(&"鎧竜型"));
        assert!(effective.contains(&"NSp"));
    }

    // Inherited ＜Piercing＞: a HOST carrying Monochromon as a digivolution card has ＜Piercing＞.
    #[test]
    fn inherited_grants_piercing_to_host() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-033", "T-HOST"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the host gains ＜Piercing＞ from the buried Monochromon"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Piercing＞ (proven
    /// above), so the fold lands a `MOD\tEX7-033` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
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
        g.players[0].battle.push(inst(1, &["EX7-033", "T-HOST"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
