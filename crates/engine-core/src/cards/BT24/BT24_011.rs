//! BT24-011 Cyclonemon（サイクロモン） — Digimon / Red / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Dragonkin]/[Iliad]/[TS].
//! Digivolve: Red Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Rush＞ ＜Raid＞
//! [Inherited]
//!   ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's
//!   unsuspended Digimon with the highest DP.)
//! [Security] (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT24-011",
    name: "サイクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Rush, Property::Raid],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Rush＞/＜Raid＞ live on the TOP card; inherited ＜Raid＞ reaches the carrier.
    #[test]
    fn printed_and_inherited_keywords() {
        let reg = Registry::new(vec![&CARD, &L4]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-011"])); // Cyclonemon as the top
        g.players[0].battle.push(inst(2, &["BT24-011", "T-L4"])); // buried under a host
        g.players[0].battle.push(inst(3, &["T-L4"])); // control
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "printed ＜Rush＞ on top"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "printed ＜Raid＞ on top"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Raid),
            "inherited ＜Raid＞ on the carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "printed ＜Rush＞ does NOT leak from a buried card (§4-3-3)"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Raid),
            "control has no ＜Raid＞"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 2 to consult its modifiers — the inherited persistent contributes ＜Raid＞ (proven
    /// above), so the fold lands a `MOD\tBT24-011` record.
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &L4, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(2, &["BT24-011", "T-L4"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Raid)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
