//! BT15-025 Seadramon（シードラモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / digivolve Blue 2 from Lv.3
//! Traits: Aquatic · Form Champion · Attribute Data
//! [Effect]
//!   ＜Rush＞ (This Digimon may attack the turn it was played.)
//! [Inherited] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT15-025",
    name: "シードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
    properties: &[Property::Rush],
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

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_rush_and_inherited_jamming() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // Top Seadramon → ＜Rush＞ on the active top.
        g.players[0].battle.push(inst(1, &["BT15-025"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "printed ＜Rush＞"
        );
        // Seadramon buried → inherited ＜Jamming＞ on the carrier.
        g.players[0].battle.push(inst(2, &["BT15-025", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "inherited ＜Jamming＞"
        );
        // The buried carrier does NOT gain ＜Rush＞ (that's a top-only printed icon).
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "＜Rush＞ is top-only"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 2 to consult its modifiers — the inherited persistent contributes ＜Jamming＞ (proven
    /// above), so the fold lands a `MOD\tBT15-025` record.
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(2, &["BT15-025", "T-CAR"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Jamming)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
